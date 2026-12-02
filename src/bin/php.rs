//! The Rust CLI for php-c2rust: run one .php file through the same
//! request harness the e2e tests use (`php_c2rust::harness`), so the
//! .phpt runner (tools/run-phpt.py --rust-cmd) can compare the Rust
//! side against the C oracle.
//!
//! Usage: `php [-d name=value]... [-n] [-f <file>] [-r <code>] [-i] <file.php> [args...]`
//!   -d name=value  set an ini entry (may repeat; `-dname=value` too)
//!   -n             no php.ini (no-op: the harness never reads one)
//!   -f <file>      parse and execute a file (same as a positional file)
//!   -r <code>      run code (like the C CLI's zend_eval_string:
//!                   bare code without `<?php` executes, so the code
//!                   is prefixed with `<?php ` unless it already
//!                   starts with `<?`)
//!   -i             print phpinfo() and exit
//!   --             end of options; the next arg is the file
//!
//! Combined short flags are supported (e.g. `-nf <file>`, as the
//! .phpt suites use). Trailing args after the file become
//! $argv[1..] (and $_SERVER['argv']/$_SERVER['argc']); for -r they
//! follow the code. The script's output goes to stdout; engine
//! errors go to stderr, like the CLI SAPI. Exit code is 0 on
//! success, the exit()/die() status when one is called, 255 on a
//! parse failure or an uncaught exception, 1 on a CLI usage error.

use std::io::Write;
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
        let v = v
            .strip_prefix('\'')
            .and_then(|v| v.strip_suffix('\''))
            .unwrap_or(v);
        (k.to_string(), v.to_string())
    })
}

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    eprintln!("Usage: php [-d name=value]... [-n] [-f <file>] [-r <code>] [-i] <file.php> [args...]");
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let argv0 = std::env::args().next().unwrap_or_else(|| "php".to_string());
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut ini: Vec<(String, String)> = Vec::new();
    let mut file: Option<String> = None;
    let mut code: Option<String> = None;
    let mut info = false;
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
                Some(pair) => ini.push(pair),
                None => {
                    return usage_error(&format!("php: -d expects name=value, got '{kv}'"))
                }
            }
            i += 2;
            continue;
        }
        if let Some(kv) = arg.strip_prefix("-d") {
            match parse_d(kv) {
                Some(pair) => ini.push(pair),
                None => {
                    return usage_error(&format!("php: -d expects name=value, got '{kv}'"))
                }
            }
            i += 1;
            continue;
        }
        if arg == "-n" {
            // No php.ini: the harness never reads one, so this is a no-op.
            i += 1;
            continue;
        }
        if arg == "-c" {
            // php.ini path (C: do_cli sets it for php_init_config).
            // The harness never reads a php.ini yet (round 19:
            // php_init_config wiring), so this is accepted and
            // ignored for now — but the option must exist: tests
            // spawn the CLI with -c (php_ini_scanned_files) and
            // "unknown option" fails them before the script starts.
            if raw.get(i + 1).is_none() {
                return usage_error("php: -c expects an argument");
            }
            i += 2;
            continue;
        }
        if arg.strip_prefix("-c").is_some() {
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
        if arg.starts_with('-') && arg.len() > 2 && !arg.starts_with("--") {
            // Combined short flags, e.g. `-nf <file>` (seen in the
            // .phpt suites): walk the chars; f/r/d take the rest of
            // this arg as their value, or the next arg.
            let bytes = arg.as_bytes();
            let mut j = 1;
            let mut bad: Option<String> = None;
            while j < bytes.len() {
                match bytes[j] {
                    b'n' => j += 1,
                    b'i' => {
                        info = true;
                        j += 1;
                    }
                    b'f' | b'r' | b'd' | b'c' => {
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
                            // -c: php.ini path, accepted and ignored
                            // (see the -c branch above).
                            b'c' => {}
                            _ => match parse_d(&v) {
                                Some(pair) => ini.push(pair),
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

    // Round 17: PHP_BINARY from argv[0] (sapi_module.executable_location).
    unsafe { php_c2rust::harness::set_executable_location(&argv0) };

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
                return usage_error("php: no input file given");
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
    let (out, exit_code) = unsafe {
        php_c2rust::harness::run_script_named(&code, &filename, &ini_refs, &argv)
    };
    if !out.is_empty() {
        let mut stdout = std::io::stdout().lock();
        let _ = stdout.write_all(&out);
        let _ = stdout.flush();
    }
    ExitCode::from(exit_code as u8)
}
