//! Round 547: the CGI SAPI binary (sapi/cgi/cgi_main.c main()),
//! hand-written over the translated engine in harness.rs like
//! src/bin/php.rs (the CLI driver) and cli_server.rs (the -S
//! SAPI). The SAPI callbacks / ini table / init_request_info /
//! apache_* functions live in src/cgi.rs; this file carries
//! main()'s three php_getopt scans (the translated
//! main/getopt.c in main_getopt.rs, with cgi_main.c's OPTIONS
//! table) and the request dispatch.
//!
//! Round 552: the FastCGI accept loop is wired (cgi_main.c
//! main's bindpath / stdin-socket path over the translated
//! main/fastcgi.c in src/main_fastcgi.rs): -b <address:port>|
//! <port>|<unix-path> listens via fcgi_listen, a listening
//! socket on stdin is detected via fcgi_is_fastcgi, and the
//! loop serves requests until fcgi_accept_request fails,
//! PHP_FCGI_MAX_REQUESTS (default 500) is reached, or
//! apache_child_terminate() shuts it down; PHP_FCGI_CHILDREN
//! pre-forks serving children under a respawning parent,
//! PHP_FCGI_BACKLOG sizes the listen backlog. Plain CGI
//! (command line + CGI environment) is unchanged.

use std::ffi::{c_char, c_int, CString};
use std::io::{Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

use php_c2rust::harness::{self, LintSource};
use php_c2rust::main_getopt::{opt_struct, php_getopt, PHP_GETOPT_INVALID_ARG};
use php_c2rust::zend_alloc_shim_generated::sapi_globals;

const BEHAVIOR_STANDARD: u8 = 1;
const BEHAVIOR_HIGHLIGHT: u8 = 2;
const BEHAVIOR_LINT: u8 = 4;
const BEHAVIOR_STRIP: u8 = 5;

/// cgi_main.c OPTIONS (142-164).
fn options_table() -> Vec<opt_struct> {
    let entries: &[(u8, c_int, &[u8])] = &[
        (b'a', 0, b"interactive\0"),
        (b'b', 1, b"bindpath\0"),
        (b'C', 0, b"no-chdir\0"),
        (b'c', 1, b"php-ini\0"),
        (b'd', 1, b"define\0"),
        (b'e', 0, b"profile-info\0"),
        (b'f', 1, b"file\0"),
        (b'h', 0, b"help\0"),
        (b'i', 0, b"info\0"),
        (b'l', 0, b"syntax-check\0"),
        (b'm', 0, b"modules\0"),
        (b'n', 0, b"no-php-ini\0"),
        (b'q', 0, b"no-header\0"),
        (b's', 0, b"syntax-highlight\0"),
        (b's', 0, b"syntax-highlighting\0"),
        (b'w', 0, b"strip\0"),
        (b'?', 0, b"usage\0"),
        (b'v', 0, b"version\0"),
        (b'T', 1, b"timing\0"),
    ];
    let mut table: Vec<opt_struct> = entries
        .iter()
        .map(|(ch, need, name)| opt_struct {
            opt_char: *ch as c_char,
            need_param: *need,
            opt_name: name.as_ptr() as *mut c_char,
        })
        .collect();
    table.push(opt_struct {
        opt_char: b'-' as c_char,
        need_param: 0,
        opt_name: std::ptr::null_mut(),
    });
    table
}

/// php_cgi_usage (cgi_main.c): prog is basename(argv[0]),
/// fallback "php-cgi" when there is no slash.
fn usage(prog: &str) -> String {
    format!(
        "Usage: {prog} [-q] [-h] [-s] [-v] [-i] [-f <file>]\n       {prog} <file> [args...]\n  -a               Run interactively\n  -b <address:port>|<port> Bind Path for external FASTCGI Server mode\n  -C               Do not chdir to the script's directory\n  -c <path>|<file> Look for php.ini file in this directory\n  -n               No php.ini file will be used\n  -d foo[=bar]     Define INI entry foo with value 'bar'\n  -e               Generate extended information for debugger/profiler\n  -f <file>        Parse <file>.  Implies `-q'\n  -h               This help\n  -i               PHP information\n  -l               Syntax check only (lint)\n  -m               Show compiled in modules\n  -q               Quiet-mode.  Suppress HTTP Header output.\n  -s               Display colour syntax highlighted source.\n  -v               Version number\n  -w               Display source with stripped comments and whitespace.\n  -T <count>       Measure execution time of script repeated <count> times.\n"
    )
}

fn prog_name(argv0: &str) -> String {
    match argv0.rfind('/') {
        Some(i) => argv0[i + 1..].to_string(),
        None => "php-cgi".to_string(),
    }
}

fn c_str(bytes: &[c_char]) -> &str {
    unsafe { php_zend_helpers::c_cstr_from_ptr(bytes.as_ptr()) }
        .to_str()
        .unwrap_or("?")
}

/// php_print_version banner with the cgi-fcgi SAPI name.
fn print_version() {
    use php_c2rust::main_main;
    use php_c2rust::zend_builtin_functions;
    let version = c_str(&main_main::PHP_VERSION);
    let zend_version = c_str(&zend_builtin_functions::ZEND_VERSION);
    let date = env!("PHP_C2RUST_BUILD_DATE");
    println!("PHP {version} (cgi-fcgi) (built: {date}) (NTS)");
    println!("Copyright (c) The PHP Group");
    println!("Zend Engine v{zend_version}, Copyright (c) Zend Technologies");
    println!("    with Zend OPcache v{version}, Copyright (c), by Zend Technologies");
}

fn php_single_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            _ => out.push(c),
        }
    }
    out.push('\'');
    out
}

fn modules_snippet() -> String {
    "<?php\n$m = get_loaded_extensions();\nsort($m, SORT_STRING | SORT_FLAG_CASE);\necho \"[PHP Modules]\\n\";\nforeach ($m as $x) { echo $x, \"\\n\"; }\necho \"\\n[Zend Modules]\\n\";\n$z = get_loaded_extensions(true);\nsort($z, SORT_STRING);\nforeach ($z as $x) { echo $x, \"\\n\"; }\necho \"\\n\";\n"
        .to_string()
}

/// Parse one `-d name=value` pair (same rules as src/bin/php.rs
/// parse_d: no `=` means "1", one layer of quotes stripped,
/// `;` comment cut for alphanumeric-leading values).
fn parse_d(kv: &str) -> (String, String) {
    let Some((k, v)) = kv.split_once('=') else {
        return (kv.to_string(), "1".to_string());
    };
    if let Some(inner) = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('$') => out.push('$'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        return (k.to_string(), out);
    }
    match v.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
        Some(inner) => (k.to_string(), inner.to_string()),
        None => {
            let v = if v.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) {
                v.split(';').next().unwrap_or(v).trim_end()
            } else {
                v
            };
            (k.to_string(), v.to_string())
        }
    }
}

fn ini_refs(ini: &[(String, String)]) -> Vec<(&str, &str)> {
    ini.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

fn run_snippet(
    code: &str,
    ini: &[(String, String)],
    argv: &[String],
    filename: &str,
) -> i32 {
    let refs = ini_refs(ini);
    let (_out, rc) = { harness::run_script_named(code, filename, &refs, argv) };
    rc
}

fn getenv_present(name: &[u8]) -> bool {
    unsafe { !libc::getenv(name.as_ptr() as *const c_char).is_null() }
}

/// QUERY_STRING getopt skip (cgi_main.c main): a QUERY_STRING
/// without '=' whose urldecoded form's first non-space char is
/// '-' disables all getopt scanning (the classic CGI
/// argument-injection guard).
fn query_string_skips_getopt() -> bool {
    let qs = unsafe { libc::getenv(b"QUERY_STRING\0".as_ptr() as *const c_char) };
    if qs.is_null() {
        return false;
    }
    let bytes = unsafe { php_zend_helpers::c_cstr_from_ptr(qs) }.to_bytes();
    if bytes.contains(&b'=') {
        return false;
    }
    // urldecode: %XX and '+' -> ' '.
    let mut decoded: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => decoded.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = |b: u8| -> Option<u8> {
                    match b {
                        b'0'..=b'9' => Some(b - b'0'),
                        b'a'..=b'f' => Some(b - b'a' + 10),
                        b'A'..=b'F' => Some(b - b'A' + 10),
                        _ => None,
                    }
                };
                match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    (Some(h), Some(l)) => {
                        decoded.push(h * 16 + l);
                        i += 2;
                    }
                    _ => decoded.push(b'%'),
                }
            }
            b => decoded.push(b),
        }
        i += 1;
    }
    for &b in &decoded {
        if b == b' ' {
            continue;
        }
        return b == b'-';
    }
    false
}

struct Scan {
    optind: c_int,
    optarg: *mut c_char,
}

impl Scan {
    fn new() -> Self {
        Scan {
            optind: 1,
            optarg: std::ptr::null_mut(),
        }
    }
    /// One php_getopt step; returns the option char, -1 at end,
    /// PHP_GETOPT_INVALID_ARG on error.
    fn next(
        &mut self,
        argc: c_int,
        argv: *const *mut c_char,
        opts: *const opt_struct,
        show_err: c_int,
    ) -> c_int {
        {
        php_getopt(
            argc,
            argv,
            opts,
            &raw mut php_zend_helpers::ptr_mut(self).optarg,
            &raw mut php_zend_helpers::ptr_mut(self).optind,
            show_err,
            1,
        )
            }
    }
    fn optarg_string(&self) -> String {
        unsafe {
        if self.optarg.is_null() {
            String::new()
        } else {
            php_zend_helpers::c_cstr_from_ptr(self.optarg)
                .to_string_lossy()
                .into_owned()
        }
            }
    }
}

fn main() -> ExitCode {
    php_c2rust::register_zend_test_provider();
    let rc = main_inner();
    // Round 549: shared-module MSHUTDOWN at process exit
    // (C php_module_shutdown), after output printing.
    { php_c2rust::harness::shared_module_shutdown() };
    rc
}

fn main_inner() -> ExitCode {
    // cgi_main.c main: SIGPIPE ignored (aborted connections are
    // reported through php_handle_aborted_connection instead).
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
    // Byte-faithful argv (lossy only where a String is required,
    // like src/bin/php.rs).
    let argv_os: Vec<Vec<u8>> = std::env::args_os()
        .map(|a| a.as_os_str().as_bytes().to_vec())
        .collect();
    let argv: Vec<String> = argv_os
        .iter()
        .map(|a| String::from_utf8_lossy(a).into_owned())
        .collect();
    let argv0 = argv.first().cloned().unwrap_or_else(|| "php-cgi".to_string());
    let prog = prog_name(&argv0);
    // C argv for php_getopt (leaked; process-lifetime).
    let mut argv_ptrs: Vec<*mut c_char> = argv_os
        .iter()
        .map(|a| {
            CString::new(a.clone())
                .unwrap_or_else(|_| CString::new("").unwrap())
                .into_raw()
        })
        .collect();
    let argc = argv_ptrs.len() as c_int;
    let argv_c = argv_ptrs.as_mut_ptr();
    let opts = options_table();
    let opts_c = opts.as_ptr();

    // FastCGI stdin detection (cgi_main.c:1777): a listening
    // socket on stdin (mod_fastcgi style) means fastcgi mode
    // before any argument parsing; -b is then ignored.
    let mut fastcgi = { php_c2rust::cgi::is_fastcgi() };
    // CGI environment detection (cgi_main.c:1787-1797, only
    // when not fastcgi): any of SERVER_SOFTWARE / SERVER_NAME /
    // GATEWAY_INTERFACE / REQUEST_METHOD present.
    let cgi_env = !fastcgi
        && (getenv_present(b"SERVER_SOFTWARE\0")
            || getenv_present(b"SERVER_NAME\0")
            || getenv_present(b"GATEWAY_INTERFACE\0")
            || getenv_present(b"REQUEST_METHOD\0"));
    let skip_getopt = query_string_skips_getopt();

    // --- scan 1 (show_err=0): -c/-n/-d/-b/-s ---
    let mut ini_path: Option<String> = None;
    let mut no_ini = false;
    let mut ini_raw: Vec<String> = Vec::new();
    let mut bindpath: Option<String> = None;
    let mut behavior = BEHAVIOR_STANDARD;
    if !skip_getopt {
        let mut scan = Scan::new();
        loop {
            let c = { scan.next(argc, argv_c, opts_c, 0) };
            if c == -1 {
                break;
            }
            match c as u8 as char {
                'c' => ini_path = Some({ scan.optarg_string() }),
                'n' => no_ini = true,
                'd' => ini_raw.push({ scan.optarg_string() }),
                // cgi_main.c:1845-1849: bindpath only when not
                // already fastcgi (stdin socket).
                'b' => {
                    if !fastcgi {
                        bindpath =
                            Some({ scan.optarg_string() });
                    }
                }
                's' => behavior = BEHAVIOR_HIGHLIGHT,
                _ => {}
            }
        }
    }
    let ini: Vec<(String, String)> =
        ini_raw.iter().map(|kv| parse_d(kv)).collect();

    // SAPI + ini wiring: no HARDCODED_INI under CGI (core
    // defaults stand, like -S).
    harness::set_cgi_mode(true);
    // cgi_main.c:1874: dl() only in command-line mode.
    harness::set_cgi_dl(!cgi_env && !fastcgi && bindpath.is_none());
    harness::set_fcgi_mode(fastcgi || bindpath.is_some());
    let ini_entries = {
        let refs: Vec<&str> = ini_raw.iter().map(|s| s.as_str()).collect();
        harness::build_ini_entries(&refs)
    };
    unsafe {
        harness::set_ini_entries(&ini_entries);
        harness::set_executable_location(&argv0);
        if let Some(p) = &ini_path {
            harness::set_ini_file(p);
        }
        if no_ini {
            harness::set_no_ini();
        }
        // php_module_startup (cgi_main.c main, before the
        // force_redirect check and the request loop).
        harness::module_startup_only();
    }

    // force_redirect (cgi_main.c main): in CGI mode without
    // REDIRECT_STATUS (or the cgi.redirect_status_env variable)
    // the security alert prints with no headers, FAILURE.
    if cgi_env && { php_c2rust::cgi::force_redirect() } {
        let env_name = { php_c2rust::cgi::redirect_status_env() };
        let present = if !env_name.is_null()
            && unsafe { *env_name } != 0
        {
            unsafe { !libc::getenv(env_name).is_null() }
        } else {
            getenv_present(b"REDIRECT_STATUS\0")
        };
        if !present {
            print!(
                "<b>Security Alert!</b> The PHP CGI cannot be accessed directly.\n\n<p>This PHP CGI binary was compiled with force-cgi-redirect enabled.  This\nmeans that a page will only be served up if the REDIRECT_STATUS CGI variable is\nset, e.g. via an Apache Action directive.</p>\n<p>For more information as to <i>why</i> this behaviour exists, see the <a href=\"https://www.php.net/security.cgi-bin\">manual page for CGI security</a>.</p>\n<p>For more information about changing this behaviour or re-enabling this webserver,\nconsult the installation file that came with this distribution, or visit \n<a href=\"https://www.php.net/install.windows\">the manual page</a>.</p>\n"
            );
            let _ = std::io::stdout().flush();
            return ExitCode::from(255);
        }
    }

    // do_bind (cgi_main.c:1931-1952): PHP_FCGI_BACKLOG sizes
    // the listen backlog (default min(SOMAXCONN, 128));
    // fcgi_listen parses address:port / bare port / unix path.
    let mut fcgi_fd: c_int = 0;
    if let Some(bindpath) = &bindpath {
        let mut backlog = libc::SOMAXCONN.min(128);
        if let Ok(v) = std::env::var("PHP_FCGI_BACKLOG") {
            backlog = atoi_c(&v);
        }
        if !(-1..=libc::SOMAXCONN).contains(&backlog) {
            eprintln!(
                "Invalid backlog {backlog}, needs to be between -1 and {}",
                libc::SOMAXCONN
            );
            return ExitCode::from(255);
        }
        let cpath = CString::new(bindpath.as_str())
            .unwrap_or_else(|_| CString::new("").unwrap());
        fcgi_fd = {
            php_c2rust::main_fastcgi::fcgi_listen(cpath.as_ptr(), backlog)
        };
        if fcgi_fd < 0 {
            eprintln!(
                "Couldn't create FastCGI listen socket on port {bindpath}"
            );
            return ExitCode::from(255);
        }
        fastcgi = { php_c2rust::cgi::is_fastcgi() };
    }

    {
        php_c2rust::cgi::install_import_env_override();
    }

    // FastCGI setup (cgi_main.c:1958-2227): max_requests,
    // request struct, management vars, pre-fork children. The
    // parent process never reaches the request loop; serving
    // children (or the single process) fall through to scan 2.
    let mut fcgi_request: *mut php_c2rust::main_fastcgi::fcgi_request =
        std::ptr::null_mut();
    let mut max_requests: c_int = 500;
    if fastcgi {
        match fcgi_setup(fcgi_fd) {
            FcgiSetup::Serve {
                request,
                max_requests: mr,
            } => {
                fcgi_request = request;
                max_requests = mr;
            }
            FcgiSetup::ParentExit(rc) => {
                return ExitCode::from(rc as u8);
            }
            FcgiSetup::Fail => return ExitCode::from(255),
        }
    }

    // --- scan 2 (show_err=1): -T benchmark, -h/?/invalid usage ---
    let mut benchmark: Option<(i64, i64)> = None; // (warmup, repeats)
    let benchmark_start = std::time::Instant::now();
    if !skip_getopt {
        let mut scan = Scan::new();
        loop {
            let c = { scan.next(argc, argv_c, opts_c, 1) };
            if c == -1 {
                break;
            }
            if c == PHP_GETOPT_INVALID_ARG {
                // cgi_main.c:2262-2275: usage after destroying
                // the FastCGI request and shutting the library
                // down (the bind already happened).
                {
                    if !fcgi_request.is_null() {
                        php_c2rust::main_fastcgi::fcgi_destroy_request(
                            fcgi_request,
                        );
                    }
                    php_c2rust::main_fastcgi::fcgi_shutdown();
                }
                print!("{}", usage(&prog));
                let _ = std::io::stdout().flush();
                return ExitCode::from(1);
            }
            match c as u8 as char {
                'h' | '?' => {
                    {
                        if !fcgi_request.is_null() {
                            php_c2rust::main_fastcgi::fcgi_destroy_request(
                                fcgi_request,
                            );
                        }
                        php_c2rust::main_fastcgi::fcgi_shutdown();
                    }
                    print!("{}", usage(&prog));
                    let _ = std::io::stdout().flush();
                    return ExitCode::SUCCESS;
                }
                'T' => {
                    let arg = { scan.optarg_string() };
                    let (warmup, repeats) = match arg.split_once(',') {
                        Some((w, r)) => (
                            w.trim().parse::<i64>().unwrap_or(0),
                            r.trim().parse::<i64>().unwrap_or(0),
                        ),
                        None => (0, arg.trim().parse::<i64>().unwrap_or(0)),
                    };
                    benchmark = Some((warmup, repeats));
                }
                _ => {}
            }
        }
    }

    // --- FastCGI accept loop (cgi_main.c:2290-2626) ---
    if fastcgi {
        let exit_status = fcgi_accept_loop(
            fcgi_request,
            max_requests,
            behavior,
            &ini,
        );
        if benchmark.is_some() {
            let elapsed = benchmark_start.elapsed();
            eprintln!(
                "\nElapsed time: {}.{:06} sec",
                elapsed.as_secs(),
                elapsed.subsec_micros()
            );
        }
        return ExitCode::from(exit_status as u8);
    }

    // --- request loop (do_repeat; -T repeats) ---
    let (warmup, repeats) = benchmark.unwrap_or((0, 1));
    let total = if benchmark.is_some() {
        warmup + repeats
    } else {
        1
    };
    let mut start = std::time::Instant::now();
    let mut exit_status: i32 = 0;
    let mut iteration: i64 = 0;
    while iteration < total {
        iteration += 1;
        if benchmark.is_some() && iteration == warmup + 1 && warmup > 0 {
            start = std::time::Instant::now();
        }
        match run_once(
            &argv,
            argc,
            argv_c,
            opts_c,
            cgi_env,
            skip_getopt,
            behavior,
            &ini,
        ) {
            Ok(rc) => exit_status = rc,
            Err(rc) => return ExitCode::from(rc as u8),
        }
    }
    if benchmark.is_some() {
        let elapsed = start.elapsed();
        eprintln!(
            "\nElapsed time: {}.{:06} sec",
            elapsed.as_secs(),
            elapsed.subsec_micros()
        );
    }
    ExitCode::from(exit_status as u8)
}

/// One request (cgi_main.c do_repeat). Ok(rc) continues the -T
/// loop; Err(rc) terminates the process now (immediates -i/-m/-v
/// and the fopen 403/404 FAILURE).
#[allow(clippy::too_many_arguments)]
fn run_once(
    argv: &[String],
    argc: c_int,
    argv_c: *const *mut c_char,
    opts_c: *const opt_struct,
    cgi_env: bool,
    skip_getopt: bool,
    mut behavior: u8,
    ini: &[(String, String)],
) -> Result<i32, i32> {
    {
        php_c2rust::cgi::init_request_info(std::ptr::null_mut());
        // SG(server_context) = (void*)1 for plain CGI.
        php_zend_helpers::ptr_mut(sapi_globals.as_ptr()).server_context = 1 as *mut std::ffi::c_void;
    }
    let mut no_headers = false;
    let mut no_chdir = false;
    let mut script_file: Option<String> = None;
    let mut optind: usize = 1;

    // --- scan 3 (command line only, show_err=0) ---
    if !cgi_env && !skip_getopt {
        let mut scan = Scan::new();
        loop {
            let c = { scan.next(argc, argv_c, opts_c, 0) };
            if c == -1 {
                break;
            }
            match c as u8 as char {
                'a' => {
                    print!("Interactive mode enabled\n\n");
                    let _ = std::io::stdout().flush();
                }
                'C' => no_chdir = true,
                'e' => unsafe {
                    // ZEND_COMPILE_EXTENDED_INFO (1<<0).
                    (*php_c2rust::zend_compile::compiler_globals.as_ptr())
                        .compiler_options |= 1;
                },
                'f' => {
                    script_file = Some({ scan.optarg_string() });
                    no_headers = true;
                }
                'i' => {
                    harness::set_cgi_no_headers(no_headers);
                    let rc = run_snippet(
                        "<?php phpinfo(INFO_ALL);",
                        ini,
                        &[],
                        "",
                    );
                    return Err(rc);
                }
                'l' => {
                    no_headers = true;
                    behavior = BEHAVIOR_LINT;
                }
                'm' => {
                    harness::set_cgi_no_headers(true);
                    let rc = run_snippet(
                        &modules_snippet(),
                        ini,
                        &[],
                        "",
                    );
                    return Err(rc);
                }
                'q' => no_headers = true,
                'v' => {
                    harness::set_cgi_no_headers(true);
                    let rc = run_snippet("<?php ", ini, &[], "");
                    if rc == 0 {
                        print_version();
                    }
                    return Err(rc);
                }
                'w' => behavior = BEHAVIOR_STRIP,
                _ => {}
            }
        }
        optind = scan.optind as usize;
    }

    // Script resolution (cgi_main.c do_repeat).
    let env_path_translated: Option<String> = unsafe {
        let pt = (*sapi_globals.as_ptr()).request_info.path_translated;
        if pt.is_null() {
            None
        } else {
            Some(
                php_zend_helpers::c_cstr_from_ptr(pt)
                    .to_string_lossy()
                    .into_owned(),
            )
        }
    };
    let (script_path, req_argv): (Option<String>, Vec<String>) =
        if let Some(f) = &script_file {
            let mut a = vec![f.clone()];
            a.extend_from_slice(&argv[optind.min(argv.len())..]);
            (Some(f.clone()), a)
        } else if !cgi_env && optind < argv.len() {
            (Some(argv[optind].clone()), argv[optind..].to_vec())
        } else if let Some(pt) = &env_path_translated {
            (Some(pt.clone()), Vec::new())
        } else {
            (None, Vec::new())
        };
    if let Some(p) = &script_path {
        unsafe {
            (*sapi_globals.as_ptr()).request_info.path_translated =
                CString::new(p.as_str())
                    .unwrap_or_else(|_| CString::new("").unwrap())
                    .into_raw();
        }
    }

    // QUERY_STRING from leftover args (cgi_main.c do_repeat):
    // join argv[optind..] with arg_separator.input's first char.
    unsafe {
        if (*sapi_globals.as_ptr()).request_info.query_string.is_null()
            && optind < argv.len()
            && !cgi_env
        {
            let sep = ini
                .iter()
                .rev()
                .find(|(k, _)| k == "arg_separator.input")
                .and_then(|(_, v)| v.chars().next())
                .unwrap_or('&');
            let joined = argv[optind..].join(&sep.to_string());
            (*sapi_globals.as_ptr()).request_info.query_string =
                CString::new(joined)
                    .unwrap_or_else(|_| CString::new("").unwrap())
                    .into_raw();
        }
    }

    harness::set_cgi_no_headers(no_headers);

    // Lint with several files: each is its own request; a
    // missing file terminates immediately (012.phpt).
    if behavior == BEHAVIOR_LINT {
        let mut files: Vec<String> = Vec::new();
        if let Some(f) = &script_file {
            files.push(f.clone());
            files.extend_from_slice(&argv[optind.min(argv.len())..]);
        } else if !cgi_env && optind < argv.len() {
            files.extend_from_slice(&argv[optind..]);
        } else if let Some(p) = &script_path {
            files.push(p.clone());
        }
        if files.is_empty() {
            // Lint stdin.
            let mut bytes = Vec::new();
            let _ = std::io::stdin().read_to_end(&mut bytes);
            let sources = [LintSource::Source {
                code: &bytes,
                compile_filename: "Standard input code",
                display: "Standard input code",
            }];
            let refs = ini_refs(ini);
            let (_out, rc) =
                { harness::lint_sources(&sources, &refs, &req_argv) };
            return Ok(rc);
        }
        let mut lint_rc = 0;
        for file in &files {
            let bytes = match std::fs::read(file) {
                Ok(b) => b,
                Err(e) => {
                    return Err(open_failure(e, ini, &req_argv));
                }
            };
            let compile_name = std::fs::canonicalize(file)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| file.clone());
            let sources = [LintSource::Source {
                code: &bytes,
                compile_filename: &compile_name,
                display: file,
            }];
            let refs = ini_refs(ini);
            let (_out, rc) =
                { harness::lint_sources(&sources, &refs, &req_argv) };
            if rc != 0 {
                lint_rc = rc;
            }
        }
        return Ok(lint_rc);
    }

    // fopen primary script (cgi / -f / positional): failure is
    // 403 (EACCES) / 404 through the output layer, FAILURE now.
    let script_bytes: Option<Vec<u8>> = match &script_path {
        Some(p) => match std::fs::read(p) {
            Ok(b) => Some(b),
            Err(e) => return Err(open_failure(e, ini, &req_argv)),
        },
        None => None,
    };

    let rc = match behavior {
        BEHAVIOR_STRIP | BEHAVIOR_HIGHLIGHT => {
            let highlight = behavior == BEHAVIOR_HIGHLIGHT;
            match (&script_path, &script_bytes) {
                (Some(p), _) => {
                    let snippet = if highlight {
                        format!(
                            "<?php highlight_file({});",
                            php_single_quote(p)
                        )
                    } else {
                        format!(
                            "<?php echo php_strip_whitespace({});",
                            php_single_quote(p)
                        )
                    };
                    run_snippet(&snippet, ini, &req_argv, p)
                }
                (None, _) => {
                    // -s/-w on stdin via a temp file (byte-exact,
                    // like src/bin/php.rs run_sw_on_temp_bytes).
                    let mut bytes = Vec::new();
                    let _ = std::io::stdin().read_to_end(&mut bytes);
                    let tag = if highlight { "highlight" } else { "strip" };
                    let tmp = std::env::temp_dir().join(format!(
                        "php-c2rust-cgi-{tag}-{}.php",
                        std::process::id()
                    ));
                    if std::fs::write(&tmp, &bytes).is_err() {
                        return Err(255);
                    }
                    let path = tmp.to_string_lossy().into_owned();
                    let snippet = if highlight {
                        format!(
                            "<?php highlight_file({});",
                            php_single_quote(&path)
                        )
                    } else {
                        format!(
                            "<?php echo php_strip_whitespace({});",
                            php_single_quote(&path)
                        )
                    };
                    let rc = run_snippet(
                        &snippet,
                        ini,
                        &req_argv,
                        "Standard input code",
                    );
                    let _ = std::fs::remove_file(&tmp);
                    rc
                }
            }
        }
        _ => {
            // STANDARD execute.
            match (&script_path, &script_bytes) {
                (Some(p), Some(bytes)) => {
                    let refs = ini_refs(ini);
                    match std::str::from_utf8(bytes) {
                        Ok(code) => {
                            let (_out, rc) = unsafe {
                                harness::run_script_file(
                                    code,
                                    p,
                                    &refs,
                                    &req_argv,
                                    !no_chdir,
                                    None,
                                )
                            };
                            rc
                        }
                        Err(_) => {
                            // Non-UTF8 script: compile by name
                            // through the stream wrapper, chdir
                            // manually (run_script_file_by_name
                            // has no chdir arm).
                            let prev = std::env::current_dir().ok();
                            if !no_chdir {
                                if let Some(dir) =
                                    std::path::Path::new(p).parent()
                                {
                                    if !dir.as_os_str().is_empty() {
                                        let _ = std::env::set_current_dir(dir);
                                    }
                                }
                            }
                            let (_out, rc) = unsafe {
                                harness::run_script_file_by_name(
                                    p, &refs, &req_argv, None,
                                )
                            };
                            if let Some(prev) = prev {
                                let _ = std::env::set_current_dir(prev);
                            }
                            rc
                        }
                    }
                }
                _ => {
                    // Standard input code.
                    let mut bytes = Vec::new();
                    let _ = std::io::stdin().read_to_end(&mut bytes);
                    let refs = ini_refs(ini);
                    let (_out, rc) = {
                        harness::run_script_stdin(&bytes, &refs, &req_argv)
                    };
                    rc
                }
            }
        }
    };
    Ok(rc)
}

/// php_fopen_primary_script failure (cgi_main.c do_repeat):
/// EACCES -> 403 "Access denied.\n", else 404 "No input file
/// specified.\n", through the output layer (headers first
/// unless no_headers), exit FAILURE (255) immediately.
fn open_failure(
    e: std::io::Error,
    ini: &[(String, String)],
    req_argv: &[String],
) -> i32 {
    let (code, msg) = if e.kind() == std::io::ErrorKind::PermissionDenied {
        (403, "Access denied.\n")
    } else {
        (404, "No input file specified.\n")
    };
    {
        php_zend_helpers::ptr_mut(sapi_globals.as_ptr()).sapi_headers.http_response_code = code;
    }
    let snippet = format!("<?php echo {};", php_single_quote(msg));
    let _ = run_snippet(&snippet, ini, req_argv, "");
    255
}


/// C atoi(): leading whitespace/sign/digits, 0 when none.
fn atoi_c(s: &str) -> c_int {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
        i += 1;
    }
    let mut sign: i64 = 1;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        if bytes[i] == b'-' {
            sign = -1;
        }
        i += 1;
    }
    let mut val: i64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        val = val * 10 + (bytes[i] - b'0') as i64;
        i += 1;
    }
    (sign * val) as c_int
}

enum FcgiSetup {
    Serve {
        request: *mut php_c2rust::main_fastcgi::fcgi_request,
        max_requests: c_int,
    },
    /// The pre-fork parent finished (cgi_main.c parent_out).
    ParentExit(c_int),
    Fail,
}

// Pre-fork parent state (cgi_main.c:108-130): children count,
// parent flag, exit_signal, parent_waiting, process group and
// the saved signal actions fastcgi_cleanup / the children
// restore.
static FCGI_CHILDREN: php_zend_helpers::SyncCell<c_int> = php_zend_helpers::SyncCell::new(0);
static FCGI_PARENT_FLAG: php_zend_helpers::SyncCell<bool> = php_zend_helpers::SyncCell::new(true);
static FCGI_EXIT_SIGNAL: php_zend_helpers::SyncCell<bool> = php_zend_helpers::SyncCell::new(false);
static FCGI_PARENT_WAITING: php_zend_helpers::SyncCell<bool> = php_zend_helpers::SyncCell::new(false);
static FCGI_PGROUP: php_zend_helpers::SyncCell<libc::pid_t> = php_zend_helpers::SyncCell::new(0);
static FCGI_OLD_TERM: php_zend_helpers::SyncCell<Option<libc::sigaction>> = php_zend_helpers::SyncCell::new(None);
static FCGI_OLD_INT: php_zend_helpers::SyncCell<Option<libc::sigaction>> = php_zend_helpers::SyncCell::new(None);
static FCGI_OLD_QUIT: php_zend_helpers::SyncCell<Option<libc::sigaction>> = php_zend_helpers::SyncCell::new(None);

/// fastcgi_cleanup (cgi_main.c:1458-1474): kill the process
/// group; the waiting parent records the exit signal and
/// returns from wait(), everyone else _exit(0)s.
fn fastcgi_cleanup(_signal: c_int) {
    unsafe {
    if let Some(old) = FCGI_OLD_TERM.get() {
        libc::sigaction(libc::SIGTERM, &old, std::ptr::null_mut());
    }
    libc::kill(-FCGI_PGROUP.get(), libc::SIGTERM);
    if FCGI_PARENT_FLAG.get() && FCGI_PARENT_WAITING.get() {
        FCGI_EXIT_SIGNAL.set(true);
    } else {
        libc::_exit(0);
    }
    }
}

/// FastCGI setup (cgi_main.c:1958-2227, non-Windows): validate
/// PHP_FCGI_MAX_REQUESTS / PHP_FCGI_CHILDREN, init the request
/// struct, publish FCGI_MAX_CONNS/FCGI_MAX_REQS management
/// vars, and pre-fork PHP_FCGI_CHILDREN serving children under
/// a respawning parent. Without children this process serves
/// (parent = 0).
fn fcgi_setup(fcgi_fd: c_int) -> FcgiSetup {
    use php_c2rust::main_fastcgi as fcgi;
    let mut max_requests: c_int = 500;
    if let Ok(v) = std::env::var("PHP_FCGI_MAX_REQUESTS") {
        max_requests = atoi_c(&v);
        if max_requests < 0 {
            eprintln!("PHP_FCGI_MAX_REQUESTS is not valid");
            return FcgiSetup::Fail;
        }
    }
    let request = {
        fcgi::fcgi_init_request(
            fcgi_fd,
            None,
            None,
            None,
        )
    };
    let mut children: c_int = 0;
    if let Ok(children_str) = std::env::var("PHP_FCGI_CHILDREN") {
        children = atoi_c(&children_str);
        if children < 0 {
            eprintln!("PHP_FCGI_CHILDREN is not valid");
            return FcgiSetup::Fail;
        }
        unsafe {
            FCGI_CHILDREN.set(children);
            let cs = CString::new(children_str.as_str()).unwrap();
            fcgi::fcgi_set_mgmt_var(
                b"FCGI_MAX_CONNS\0".as_ptr() as *const c_char,
                14,
                cs.as_ptr(),
                children_str.len(),
            );
            fcgi::fcgi_set_mgmt_var(
                b"FCGI_MAX_REQS\0".as_ptr() as *const c_char,
                13,
                cs.as_ptr(),
                children_str.len(),
            );
        }
    } else {
        {
            fcgi::fcgi_set_mgmt_var(
                b"FCGI_MAX_CONNS\0".as_ptr() as *const c_char,
                14,
                b"1\0".as_ptr() as *const c_char,
                1,
            );
            fcgi::fcgi_set_mgmt_var(
                b"FCGI_MAX_REQS\0".as_ptr() as *const c_char,
                13,
                b"1\0".as_ptr() as *const c_char,
                1,
            );
        }
    }

    if children == 0 {
        {
            FCGI_PARENT_FLAG.set(false);
            php_c2rust::cgi::set_fcgi_parent(false);
            php_c2rust::zend_signal::zend_signal_init();
        }
        return FcgiSetup::Serve {
            request,
            max_requests,
        };
    }

    // Pre-fork (cgi_main.c:2004-2091).
    unsafe {
        libc::setsid();
        FCGI_PGROUP.set(libc::getpgrp());
        let mut act: libc::sigaction = std::mem::zeroed();
        act.sa_sigaction =
            fastcgi_cleanup as usize;
        libc::sigemptyset(&mut act.sa_mask);
        act.sa_flags = 0;
        let mut old_term: libc::sigaction = std::mem::zeroed();
        let mut old_int: libc::sigaction = std::mem::zeroed();
        let mut old_quit: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(libc::SIGTERM, &act, &mut old_term) != 0
            || libc::sigaction(libc::SIGINT, &act, &mut old_int) != 0
            || libc::sigaction(libc::SIGQUIT, &act, &mut old_quit) != 0
        {
            eprintln!(
                "Can't set signals: {}",
                std::io::Error::last_os_error()
            );
            std::process::exit(1);
        }
        FCGI_OLD_TERM.set(Some(old_term));
        FCGI_OLD_INT.set(Some(old_int));
        FCGI_OLD_QUIT.set(Some(old_quit));
        if fcgi::fcgi_in_shutdown() != 0 {
            return FcgiSetup::ParentExit(0);
        }
        let mut running: c_int = 0;
        while FCGI_PARENT_FLAG.get() {
            loop {
                let pid = libc::fork();
                match pid {
                    0 => {
                        // One of the children: serve, do not
                        // fork again, restore the signal
                        // handlers the parent replaced.
                        FCGI_PARENT_FLAG.set(false);
                        php_c2rust::cgi::set_fcgi_parent(false);
                        php_c2rust::main_main::php_child_init();
                        if let Some(old) = FCGI_OLD_TERM.get() {
                            libc::sigaction(
                                libc::SIGTERM,
                                &old,
                                std::ptr::null_mut(),
                            );
                        }
                        if let Some(old) = FCGI_OLD_QUIT.get() {
                            libc::sigaction(
                                libc::SIGQUIT,
                                &old,
                                std::ptr::null_mut(),
                            );
                        }
                        if let Some(old) = FCGI_OLD_INT.get() {
                            libc::sigaction(
                                libc::SIGINT,
                                &old,
                                std::ptr::null_mut(),
                            );
                        }
                        php_c2rust::zend_signal::zend_signal_init();
                        break;
                    }
                    -1 => {
                        eprintln!(
                            "php (pre-forking): {}",
                            std::io::Error::last_os_error()
                        );
                        std::process::exit(1);
                    }
                    _ => {
                        running += 1;
                    }
                }
                if !(FCGI_PARENT_FLAG.get() && running < children) {
                    break;
                }
            }
            if FCGI_PARENT_FLAG.get() {
                FCGI_PARENT_WAITING.set(true);
                loop {
                    let mut status: c_int = 0;
                    if libc::wait(&mut status) >= 0 {
                        running -= 1;
                        break;
                    } else if FCGI_EXIT_SIGNAL.get() {
                        break;
                    }
                }
                if FCGI_EXIT_SIGNAL.get() {
                    return FcgiSetup::ParentExit(0);
                }
            }
        }
    }
    FcgiSetup::Serve {
        request,
        max_requests,
    }
}

/// The FastCGI accept loop (cgi_main.c:2290-2631): accept a
/// request, init_request_info from its params, execute the
/// primary script, php_request_shutdown (the harness tail +
/// sapi_deactivate, whose deactivate arm finishes the FastCGI
/// request), repeat until accept fails or max_requests is
/// reached. A missing script is a 404 response and the loop
/// continues (cgi_main.c:2493-2495).
fn fcgi_accept_loop(
    request: *mut php_c2rust::main_fastcgi::fcgi_request,
    max_requests: c_int,
    behavior: u8,
    ini: &[(String, String)],
) -> i32 {
    use php_c2rust::main_fastcgi as fcgi;
    let mut requests: c_int = 0;
    let mut exit_status: i32 = 0;
    while { fcgi::fcgi_accept_request(request) } >= 0 {
        {
            php_zend_helpers::ptr_mut(sapi_globals.as_ptr()).server_context =
                request as *mut std::ffi::c_void;
            php_c2rust::cgi::set_fcgi_request(request);
            php_c2rust::cgi::init_request_info(request);
        }
        harness::set_cgi_no_headers(false);
        let rc = run_fcgi_once(behavior, ini);
        // php_request_shutdown's sapi_deactivate_module +
        // sapi_deactivate_destroy (main/main.c:2067-2070):
        // consume unread POST, destroy headers, and the
        // deactivate callback finishes the FastCGI request
        // (END_REQUEST, close unless keep-alive).
        {
            php_c2rust::main_sapi::sapi_deactivate();
            php_c2rust::cgi::set_fcgi_request(std::ptr::null_mut());
        }
        if exit_status == 0 {
            exit_status = rc;
        }
        requests += 1;
        if max_requests != 0 && requests == max_requests {
            {
                fcgi::fcgi_finish_request(request, 1);
            }
            if max_requests != 1 {
                // No need to return the last request's status.
                exit_status = 0;
            }
            break;
        }
    }
    {
        if !request.is_null() {
            fcgi::fcgi_destroy_request(request);
        }
        fcgi::fcgi_shutdown();
    }
    exit_status
}

/// One FastCGI request's execution (cgi_main.c do_repeat's
/// fastcgi arm): fopen the primary script (403/404 through
/// the output layer, loop continues), then the behavior
/// switch. Returns EG(exit_status) for the loop.
fn run_fcgi_once(behavior: u8, ini: &[(String, String)]) -> i32 {
    let script_path: Option<String> = unsafe {
        let pt = (*sapi_globals.as_ptr()).request_info.path_translated;
        if pt.is_null() {
            None
        } else {
            Some(
                php_zend_helpers::c_cstr_from_ptr(pt)
                    .to_string_lossy()
                    .into_owned(),
            )
        }
    };
    let Some(path) = script_path else {
        // No SCRIPT_FILENAME/PATH_TRANSLATED, or fix_pathinfo
        // found no base script (404 already recorded).
        return fcgi_open_failure(None, ini);
    };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => return fcgi_open_failure(Some(e), ini),
    };
    match behavior {
        BEHAVIOR_STRIP | BEHAVIOR_HIGHLIGHT => {
            let snippet = if behavior == BEHAVIOR_HIGHLIGHT {
                format!("<?php highlight_file({});", php_single_quote(&path))
            } else {
                format!(
                    "<?php echo php_strip_whitespace({});",
                    php_single_quote(&path)
                )
            };
            run_snippet(&snippet, ini, &[], &path)
        }
        _ => {
            let refs = ini_refs(ini);
            match std::str::from_utf8(&bytes) {
                Ok(code) => {
                    let (_out, rc) = {
                        harness::run_script_file(
                            code,
                            &path,
                            &refs,
                            &[],
                            true,
                            None,
                        )
                    };
                    rc
                }
                Err(_) => {
                    let prev = std::env::current_dir().ok();
                    if let Some(dir) =
                        std::path::Path::new(&path).parent()
                    {
                        if !dir.as_os_str().is_empty() {
                            let _ = std::env::set_current_dir(dir);
                        }
                    }
                    let (_out, rc) = {
                        harness::run_script_file_by_name(
                            &path, &refs, &[], None,
                        )
                    };
                    if let Some(prev) = prev {
                        let _ = std::env::set_current_dir(prev);
                    }
                    rc
                }
            }
        }
    }
}

/// php_fopen_primary_script failure under FastCGI
/// (cgi_main.c:2479-2495): 403/404 + message through the
/// output layer; EG(exit_status) stays 0 and the loop serves
/// the next request.
fn fcgi_open_failure(
    e: Option<std::io::Error>,
    ini: &[(String, String)],
) -> i32 {
    let (code, msg) = match &e {
        Some(e)
            if e.kind() == std::io::ErrorKind::PermissionDenied =>
        {
            (403, "Access denied.\n")
        }
        _ => (404, "No input file specified.\n"),
    };
    {
        php_zend_helpers::ptr_mut(sapi_globals.as_ptr()).sapi_headers.http_response_code = code;
    }
    let snippet = format!("<?php echo {};", php_single_quote(msg));
    let _ = run_snippet(&snippet, ini, &[], "");
    0
}
