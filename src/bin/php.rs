//! The Rust CLI for php-c2rust: run one .php file through the same
//! request harness the e2e tests use (`php_c2rust::harness`), so the
//! .phpt runner (tools/run-phpt.py --rust-cmd) can compare the Rust
//! side against the C oracle.
//!
//! Usage: `php [-d name=value]... <file.php>`
//!
//! The script's output goes to stdout; engine errors (warnings,
//! notices, parse/fatal errors) go to stderr, like the CLI SAPI.
//! Exit code is 0 on success, 255 on a parse failure or an uncaught
//! exception, 1 on a CLI usage error. `$argv`/`$_SERVER` are not
//! populated yet (round-16 gap, see NOTES.md).

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut ini: Vec<(String, String)> = Vec::new();
    let mut file: Option<String> = None;
    let mut args = std::env::args().skip(1).peekable();
    while let Some(arg) = args.next() {
        if arg == "--" {
            file = args.next();
            break;
        }
        if arg == "-d" {
            match args.next() {
                Some(kv) => match kv.split_once('=') {
                    Some((k, v)) => ini.push((k.to_string(), v.to_string())),
                    None => {
                        eprintln!("php: -d expects name=value, got '{kv}'");
                        return ExitCode::from(1);
                    }
                },
                None => {
                    eprintln!("php: -d expects an argument");
                    return ExitCode::from(1);
                }
            }
        } else if let Some(kv) = arg.strip_prefix("-d") {
            match kv.split_once('=') {
                Some((k, v)) => ini.push((k.to_string(), v.to_string())),
                None => {
                    eprintln!("php: -d expects name=value, got '{kv}'");
                    return ExitCode::from(1);
                }
            }
        } else if arg.starts_with('-') {
            eprintln!("php: unknown option '{arg}'");
            return ExitCode::from(1);
        } else {
            file = Some(arg);
            break;
        }
    }
    let file = match file {
        Some(f) => f,
        None => {
            eprintln!("Usage: php [-d name=value]... <file.php>");
            return ExitCode::from(1);
        }
    };
    let code = match std::fs::read(&file) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) => {
            eprintln!("Could not open input file: {file} ({e})");
            return ExitCode::from(1);
        }
    };
    let ini_refs: Vec<(&str, &str)> =
        ini.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let (out, exit_code) = unsafe { php_c2rust::harness::run_script_named(&code, &file, &ini_refs) };
    if !out.is_empty() {
        let mut stdout = std::io::stdout().lock();
        let _ = stdout.write_all(&out);
        let _ = stdout.flush();
    }
    ExitCode::from(exit_code as u8)
}
