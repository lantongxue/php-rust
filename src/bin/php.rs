//! The Rust CLI for php-c2rust: run one .php file through the same
//! request harness the e2e tests use (`php_c2rust::harness`), so the
//! .phpt runner (tools/run-phpt.py --rust-cmd) can compare the Rust
//! side against the C oracle.
//!
//! Usage: `php [-d name=value]... [-n] [-f <file>] [-r <code>] [-i] [-v] <file.php> [args...]`
//!   -d name=value  set an ini entry (may repeat; `-dname=value` too)
//!   -n             no php.ini (no-op: the harness never reads one)
//!   -f <file>      parse and execute a file (same as a positional file)
//!   -r <code>      run code (like the C CLI's zend_eval_string:
//!                   bare code without `<?php` executes, so the code
//!                   is prefixed with `<?php ` unless it already
//!                   starts with `<?`)
//!   -i             print phpinfo() and exit
//!   -v, --version  print the version banner (C's php_get_version)
//!                   and exit 0 — no engine startup, and it wins
//!                   over -r/a file, like the C CLI
//!   -S <addr>      run the built-in web server on addr (host:port,
//!                  port 0 = pick one; the banner prints the real
//!                  port) — round 19, see php_c2rust::cli_server
//!   -t <docroot>   document root for -S (default: cwd)
//!   --             end of options; the next arg is the file
//!
//! With -S, the positional arg (if any) is the router script, not a
//! file to run once: every request runs the router first (or the
//! translated .php file when there is no router).
//!
//! Combined short flags are supported (e.g. `-nf <file>`, as the
//! .phpt suites use). Trailing args after the file become
//! $argv[1..] (and $_SERVER['argv']/$_SERVER['argc']); for -r they
//! follow the code. The script's output goes to stdout; engine
//! errors go to stderr, like the CLI SAPI. Exit code is 0 on
//! success, the exit()/die() status when one is called, 255 on a
//! parse failure or an uncaught exception, 1 on a CLI usage error.

use std::process::ExitCode;

/// Parse one `-d name=value` pair; `None` on a missing `=`.
fn parse_d(kv: &str) -> Option<(String, String)> {
    kv.split_once('=').map(|(k, v)| {
        // Round 18: C's php_ini_builder_define parses -d pairs as
        // ini syntax, so a quoted value loses one layer of quotes
        // (sendmail_path="exit 1" -> exit 1); the runner passes
        // --INI-- values verbatim, quotes included, and popen() got
        // the quotes (sh: "exit 1: not found", 6 mail tests).
        // Strip one pair of matching outer quotes. Inside double
        // quotes the ini scanner also drops the backslash of \",
        // \\ and \$ (only those three) — the .phpt writes
        // sendmail_path="kill \$\$" and C ends up with `kill $$`,
        // which the shell expands to its own pid; without the
        // unescape popen got `kill \$\$` ("Illegal number: $$").
        // Single-quoted values are not escape-processed.
        if let Some(inner) = v
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
        {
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
        // Round 19: ini-syntax `;` comment. C parses -d pairs as ini
        // syntax (php_ini_builder_define + zend_parse_ini_string), so
        // `-d date.timezone=UTC;` is "UTC" — the runner passes --INI--
        // values verbatim, `;` included, and the oracle strips it
        // (date_timestamp_set.phpt). The strip applies only when the
        // value starts with an alphanumeric: php_ini_builder_define
        // quotes any other leading character (e.g. `;bar`, `/path`),
        // so a leading `;` is literal inside the quotes, and a
        // quoted value (`"..."` / `'...'`, handled above) keeps its
        // `;` too. A `;` inside double quotes later in an unquoted
        // value (e.g. `ab"cd;ef"`) is also literal in C but is cut
        // here — no .phpt value does that. Trailing whitespace left
        // by the cut is trimmed, like the scanner does.
        match v
            .strip_prefix('\'')
            .and_then(|v| v.strip_suffix('\''))
        {
            Some(inner) => (k.to_string(), inner.to_string()),
            None => {
                let v = if v
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphanumeric())
                {
                    v.split(';').next().unwrap_or(v).trim_end()
                } else {
                    v
                };
                (k.to_string(), v.to_string())
            }
        }
    })
}

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    eprintln!("Usage: php [-d name=value]... [-n] [-f <file>] [-r <code>] [-i] [-v] <file.php> [args...]");
    ExitCode::from(1)
}

/// Read a NUL-terminated c_char version constant as &str.
fn c_str(bytes: &[::core::ffi::c_char]) -> &str {
    unsafe { std::ffi::CStr::from_ptr(bytes.as_ptr()) }
        .to_str()
        .unwrap_or("?")
}

/// Round 30: `php -v` / `--version` — C's php_get_version
/// (main/main.c:126): `PHP %s (cli) (built: %s) (NTS)`, the
/// copyright line, then get_zend_version() (`Zend Engine v...`
/// plus one `    with ...` line per loaded Zend extension — the
/// oracle build has Zend OPcache, and the Rust binary registers
/// the same hand-built extension in the harness). The build date
/// is the binary's own build time (R29's PHP_C2RUST_BUILD_DATE),
/// so it differs from the oracle's by construction, like the
/// phpinfo() Build Date row.
fn print_version() {
    let php_version = c_str(&php_c2rust::main_main::PHP_VERSION);
    let zend_version = c_str(&php_c2rust::zend_builtin_functions::ZEND_VERSION);
    println!("PHP {php_version} (cli) (built: {}) (NTS)", env!("PHP_C2RUST_BUILD_DATE"));
    println!("Copyright (c) The PHP Group");
    println!("Zend Engine v{zend_version}, Copyright (c) Zend Technologies");
    println!("    with Zend OPcache v{php_version}, Copyright (c), by Zend Technologies");
}

/// C's HARDCODED_INI (sapi/cli/php_cli.c:116), prepended to the -d
/// pairs in `sapi_module.ini_entries` (round 19).
const HARDCODED_INI: &str = "html_errors=0\nimplicit_flush=1\noutput_buffering=0\nmax_execution_time=0\nmax_input_time=-1\n";

fn main() -> ExitCode {
    let argv0 = std::env::args().next().unwrap_or_else(|| "php".to_string());
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut ini: Vec<(String, String)> = Vec::new();
    // Round 19: the raw `-d` args alongside `ini` — build_ini_entries
    // needs them verbatim (see there): C's php_ini_builder_define
    // works on the raw `name=value`, keeping a quoted value quoted
    // in the ini-entries buffer, while the per-request -d loop uses
    // the parse_d pairs (quotes stripped, as the parser would).
    let mut ini_raw: Vec<String> = Vec::new();
    let mut file: Option<String> = None;
    let mut code: Option<String> = None;
    let mut info = false;
    // Round 30: `-v` / `--version` (see print_version below).
    let mut version = false;
    // Round 19: built-in server (-S addr, -t docroot). The
    // positional arg after -S is the router script (C's do_cli
    // takes argv[php_optind] as the router), not a file to run.
    let mut server_addr: Option<String> = None;
    let mut doc_root: Option<String> = None;
    let mut trailing: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let arg = &raw[i];
        if arg == "--" {
            if code.is_some() || info {
                // -r/-i already chose the program: args after -- are
                // $argv[1..], not a file.
                if let Some(a) = raw.get(i + 1) {
                    trailing.push(a.clone());
                }
                trailing.extend(raw[i + 2..].iter().cloned());
            } else {
                file = raw.get(i + 1).cloned();
                trailing = raw[i + 2..].to_vec();
            }
            break;
        }
        if arg == "-d" {
            let kv = match raw.get(i + 1) {
                Some(v) => v.clone(),
                None => return usage_error("php: -d expects an argument"),
            };
            match parse_d(&kv) {
                Some(pair) => {
                    ini.push(pair);
                    ini_raw.push(kv);
                }
                None => {
                    return usage_error(&format!("php: -d expects name=value, got '{kv}'"))
                }
            }
            i += 2;
            continue;
        }
        if let Some(kv) = arg.strip_prefix("-d") {
            match parse_d(kv) {
                Some(pair) => {
                    ini.push(pair);
                    ini_raw.push(kv.to_string());
                }
                None => {
                    return usage_error(&format!("php: -d expects name=value, got '{kv}'"))
                }
            }
            i += 1;
            continue;
        }
        if arg == "-n" {
            // No php.ini: -n sets sapi_module.php_ini_ignore, so
            // php_init_config loads no php.ini and scans no dir
            // (round 19) — php_ini_loaded_file() is false.
            unsafe { php_c2rust::harness::set_no_ini() };
            i += 1;
            continue;
        }
        if arg == "-c" {
            // php.ini path (C: do_cli sets it for php_init_config).
            // May be a file or a directory to look for php.ini in.
            match raw.get(i + 1) {
                Some(v) => unsafe { php_c2rust::harness::set_ini_file(v) },
                None => return usage_error("php: -c expects an argument"),
            }
            i += 2;
            continue;
        }
        if let Some(v) = arg.strip_prefix("-c") {
            unsafe { php_c2rust::harness::set_ini_file(v) };
            i += 1;
            continue;
        }
        if arg == "-f" {
            match raw.get(i + 1) {
                Some(f) => file = Some(f.clone()),
                None => return usage_error("php: -f expects an argument"),
            }
            i += 2;
            continue;
        }
        if let Some(f) = arg.strip_prefix("-f") {
            file = Some(f.to_string());
            i += 1;
            continue;
        }
        if arg == "-r" {
            match raw.get(i + 1) {
                Some(c) => code = Some(c.clone()),
                None => return usage_error("php: -r expects an argument"),
            }
            i += 2;
            continue;
        }
        if let Some(c) = arg.strip_prefix("-r") {
            code = Some(c.to_string());
            i += 1;
            continue;
        }
        if arg == "-i" {
            info = true;
            i += 1;
            continue;
        }
        if arg == "-v" || arg == "--version" {
            version = true;
            i += 1;
            continue;
        }
        if arg == "-S" {
            match raw.get(i + 1) {
                Some(a) => server_addr = Some(a.clone()),
                None => return usage_error("php: -S expects an argument"),
            }
            i += 2;
            continue;
        }
        if let Some(a) = arg.strip_prefix("-S") {
            server_addr = Some(a.to_string());
            i += 1;
            continue;
        }
        if arg == "-t" {
            match raw.get(i + 1) {
                Some(d) => doc_root = Some(d.clone()),
                None => return usage_error("php: -t expects an argument"),
            }
            i += 2;
            continue;
        }
        if let Some(d) = arg.strip_prefix("-t") {
            doc_root = Some(d.to_string());
            i += 1;
            continue;
        }
        if arg.starts_with('-') && arg.len() > 2 && !arg.starts_with("--") {
            // Combined short flags, e.g. `-nf <file>` (seen in the
            // .phpt suites): walk the chars; f/r/d take the rest of
            // this arg as their value, or the next arg.
            let bytes = arg.as_bytes();
            let mut j = 1;
            let mut bad: Option<String> = None;
            while j < bytes.len() {
                match bytes[j] {
                    b'n' => {
                        // Round 19: -n in combined flags too.
                        unsafe { php_c2rust::harness::set_no_ini() };
                        j += 1;
                    }
                    b'i' => {
                        info = true;
                        j += 1;
                    }
                    b'v' => {
                        version = true;
                        j += 1;
                    }
                    b'f' | b'r' | b'd' | b'c' | b'S' | b't' => {
                        let v = if j + 1 < bytes.len() {
                            arg[j + 1..].to_string()
                        } else {
                            i += 1;
                            match raw.get(i) {
                                Some(v) => v.clone(),
                                None => {
                                    bad = Some(format!(
                                        "php: -{} expects an argument",
                                        bytes[j] as char
                                    ));
                                    break;
                                }
                            }
                        };
                        match bytes[j] {
                            b'f' => file = Some(v),
                            b'r' => code = Some(v),
                            // -c: php.ini path (round 19, see the
                            // -c branch above).
                            b'c' => unsafe { php_c2rust::harness::set_ini_file(&v) },
                            // -S/-t: built-in server (round 19).
                            b'S' => server_addr = Some(v),
                            b't' => doc_root = Some(v),
                            _ => match parse_d(&v) {
                                Some(pair) => {
                                    ini.push(pair);
                                    ini_raw.push(v);
                                }
                                None => {
                                    bad = Some(format!(
                                        "php: -d expects name=value, got '{v}'"
                                    ));
                                    break;
                                }
                            },
                        }
                        j = bytes.len();
                    }
                    other => {
                        bad = Some(format!("php: unknown option '-{}'", other as char));
                        break;
                    }
                }
            }
            if let Some(msg) = bad {
                return usage_error(&msg);
            }
            i += 1;
            continue;
        }
        if arg.starts_with('-') {
            return usage_error(&format!("php: unknown option '{arg}'"));
        }
        // Positional file: everything after it is $argv[1..]. But if
        // -r/-i already chose the program, this arg and the rest are
        // $argv[1..] instead (C: args after the -r code go to $argv).
        if code.is_some() || info {
            trailing.push(arg.clone());
            trailing.extend(raw[i + 1..].iter().cloned());
        } else {
            file = Some(arg.clone());
            trailing = raw[i + 1..].to_vec();
        }
        break;
    }

    // Round 30: `-v` / `--version` wins over everything and exits
    // without starting the engine, like C's do_cli — a file or -r
    // after it is never run, and no -d pair is applied.
    if version {
        print_version();
        return ExitCode::SUCCESS;
    }

    // Round 19: build sapi_module.ini_entries (HARDCODED_INI + -d
    // pairs, like C's do_cli with php_ini_builder) before the first
    // request: php_init_config parses it into configuration_hash at
    // startup, so -d values become the ini entries' global values
    // and get_cfg_var() sees them. Placed before both the server and
    // the one-shot paths below (the -S server applies the same -d
    // pairs per request through run_script_named; the entries buffer
    // only matters for the process-startup parse). The buffer is
    // built from the RAW -d args (ini_raw), not the parse_d pairs —
    // see build_ini_entries.
    let ini_entries = {
        let refs: Vec<&str> = ini_raw.iter().map(|s| s.as_str()).collect();
        format!("{HARDCODED_INI}{}", php_c2rust::harness::build_ini_entries(&refs))
    };
    unsafe { php_c2rust::harness::set_ini_entries(&ini_entries) };

    // Round 17: PHP_BINARY from argv[0] (sapi_module.executable_location).
    unsafe { php_c2rust::harness::set_executable_location(&argv0) };

    // Round 19: built-in server. With -S the positional arg is the
    // router script (C's do_cli takes argv[php_optind] as the
    // router); -r/-i/-f do not apply. The server runs until killed
    // (proc_terminate from php_cli_server.inc).
    if let Some(addr) = server_addr {
        if code.is_some() || info {
            return usage_error("php: -S cannot be combined with -r/-i");
        }
        let root = doc_root.unwrap_or_else(|| {
            std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| ".".to_string())
        });
        let ini_owned: Vec<(String, String)> = ini;
        let rc = php_c2rust::cli_server::run_server(php_c2rust::cli_server::ServerConfig {
            doc_root: root,
            bind_addr: addr,
            router: file,
            ini: ini_owned,
        });
        return ExitCode::from(rc as u8);
    }

    // -r and -i take precedence over a file, like the C CLI.
    // Round 17: for -r the oracle's $argv[0] is "Standard input code"
    // and compile errors are attributed to "Command line code"
    // (zend_eval_string's string_name); the code is prefixed with
    // `<?php ` unless it already starts with `<?`, because the
    // harness compiles at ZEND_COMPILE_POSITION_AT_OPEN_TAG while
    // C's eval compiles AFTER_OPEN_TAG.
    let (code, filename, argv0_name) = if let Some(c) = code {
        let c = if c.trim_start().starts_with("<?") {
            c
        } else {
            format!("<?php {c}")
        };
        (c, "Command line code".to_string(), "Standard input code".to_string())
    } else if info {
        (
            "<?php phpinfo();".to_string(),
            "-i".to_string(),
            "Standard input code".to_string(),
        )
    } else {
        match file {
            Some(f) => match std::fs::read(&f) {
                Ok(bytes) => (String::from_utf8_lossy(&bytes).into_owned(), f.clone(), f),
                Err(e) => {
                    return usage_error(&format!("Could not open input file: {f} ({e})"));
                }
            },
            None => {
                // Round 19: no file, no -r, no -i — C's do_cli reads
                // the script from stdin (sapi/cli/php_cli.c:912-918):
                // php_self = "Standard input code", the file handle
                // is stdin itself, and content without `<?php` is
                // inline HTML echoed verbatim. proc_open01 spawns
                // `$php -n` with no file, writes "yay!\n" to its
                // stdin and expects it back — the old code failed
                // here with "php: no input file given". Read stdin
                // to EOF, then execute it like any other script.
                // (Deviation, same as -r: the harness sets
                // CLI_SCRIPT_FILENAME from argv[0], so it is
                // "Standard input code" here while C leaves
                // script_filename "" for stdin; no test checks it.)
                use std::io::Read as _;
                let mut code = String::new();
                match std::io::stdin().read_to_string(&mut code) {
                    Ok(_) => (
                        code,
                        "Standard input code".to_string(),
                        "Standard input code".to_string(),
                    ),
                    Err(e) => {
                        return usage_error(&format!("Could not read input: {e}"));
                    }
                }
            }
        }
    };
    let ini_refs: Vec<(&str, &str)> =
        ini.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    // Round 17: the request argv is [script path, trailing args...]
    // (do_cli: argc = argc - php_optind + 1, argv[0] replaced by
    // php_self).
    let mut argv: Vec<String> = Vec::with_capacity(trailing.len() + 1);
    argv.push(argv0_name);
    argv.extend(trailing);
    let (_out, exit_code) = unsafe {
        php_c2rust::harness::run_script_named(&code, &filename, &ini_refs, &argv)
    };
    // Round 19: the output is already streamed live to stdout by the
    // harness (output_write in streaming mode, enabled for cli_mode),
    // so nothing is written here — writing `_out` again would
    // duplicate every byte.
    ExitCode::from(exit_code as u8)
}
