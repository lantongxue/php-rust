// The Rust CLI driver (round 31 rewrite).
//
// Faithful re-implementation of the C CLI front-end (sapi/cli/php_cli.c
// do_cli + main()'s getopt loop, main/getopt.c) on top of the translated
// engine in `harness.rs`. Round 30 added `-v`/`--version`; round 31
// rewrites the whole option parser because the previous driver only
// accepted -d/-n/-f/-r/-i/-v/-S/-t and rejected everything else, while
// the oracle accepts the full OPTIONS table (a, B, C, c, d, E, e, F, f,
// h, i, l, m, n, q, R, H, r, s, S, t, w, ?, v and the long aliases).
//
// Structure (mirrors C):
//   scan A  = main()'s getopt loop: collects -c/-n/-d/-S/-t, handles
//             -h/-? (usage, rc 0), breaks on the first -i/-v/-m
//             (immediate: phpinfo / version / modules).
//   scan C  = do_cli's pass-2 loop: the modes (-r/-l/-s/-w/--rf/--rc/
//             --re/--rz/--ri/--ini), the conflict rules, the param
//             errors. -i/-v/-m never reach it (scan A already broke).
//   The server (-S) short-circuits the pass-2 modes: once the server
//   SAPI starts, -r/-l/--rf/... are ignored (probed on the oracle;
//   the round-19 "-S cannot be combined with -r/-i" error was wrong
//   and is gone: -S + -i/-v/-m run the immediate, -S + -r/-l/--rf
//   start the server).
//
// getopt emulation (main/getopt.c) reproduces the exact error texts,
// including the stale-optchr quirk: the char position in a
// "no argument for option -" error uses the `optchr` static left over
// from the previous short-option call (`-n --foo` -> char 2,
// `-nd x=1 --foo` -> "char 3: no argument for option f"), while a
// long option that MATCHES but misses its required argument resets
// optchr to 0 first (`-n --rf` -> char 1).
//
// Known gaps (documented in NOTES.md, round 31):
//   - C's `--repeat 0` / negative-count infinite loop is deliberately
//     NOT reproduced: atoi<=0 runs once (same precedent as the
//     `php -l -- <arg>` loop below).
//   - C's `php -l -- <arg>` infinite loop (linting stdin forever) is
//     deliberately NOT reproduced: the bin lints stdin once.
//   - execute-path parse errors print the as-given relative path
//     while the oracle prints the absolute path (pre-existing,
//     relative paths only; the .phpt runner always passes absolute
//     paths).
use php_c2rust::cli_server;
use php_c2rust::harness;
use php_c2rust::harness::LintSource;
use std::io::{Read, Write};
use std::process::ExitCode;

const PROG: &str = "php";

/// C's usage text (sapi/cli/php_cli.c php_cli_usage), 47 lines.
/// `{p}` is the program name: basename(argv[0]), "php" when argv[0]
/// has no `/`. It appears in the 7 `Usage:` lines.
const USAGE_TEMPLATE: &str = r#"Usage: {p} [options] [-f] <file> [--] [args...]
   {p} [options] -r <code> [--] [args...]
   {p} [options] [-B <begin_code>] -R <code> [-E <end_code>] [--] [args...]
   {p} [options] [-B <begin_code>] -F <file> [-E <end_code>] [--] [args...]
   {p} [options] -S <addr>:<port> [-t docroot] [router]
   {p} [options] -- [args...]
   {p} [options] -a

  -a               Run as interactive shell (requires readline extension)
  -c <path>|<file> Look for php.ini file in this directory
  -C               Do not chdir to the script's directory (no-op in CLI)
  -n               No configuration (ini) files will be used
  -d foo[=bar]     Define INI entry foo with value 'bar'
  -e               Generate extended information for debugger/profiler
  -f <file>        Parse and execute <file>.
  -h               This help
  -i               PHP information
  -l               Syntax check only (lint)
  -m               Show compiled in modules
  -q               Do not output HTTP headers (no-op in CLI)
  -r <code>        Run PHP <code> without using script tags <?..?>
  -B <begin_code>  Run PHP <begin_code> before processing input lines
  -R <code>        Run PHP <code> for every input line
  -F <file>        Parse and execute <file> for every input line
  -E <end_code>    Run PHP <end_code> after processing all input lines
  -H               Hide any passed arguments from external tools.
  -S <addr>:<port> Run with built-in web server.
  -t <docroot>     Specify document root <docroot> for built-in web server.
  -s               Output HTML syntax highlighted source.
  -v               Version number
  -w               Output source with stripped comments and whitespace.

  args...          Arguments passed to script. Use -- args when first argument
                   starts with - or script is read from stdin

  --ini            Show configuration file names
  --ini=diff       Show INI entries that differ from the built-in default

  --rf <name>      Show information about function <name>.
  --rc <name>      Show information about class <name>.
  --re <name>      Show information about extension <name>.
  --rz <name>      Show information about Zend extension <name>.
  --ri <name>      Show configuration for extension <name>.

  --repeat <count> Repeat script execution <count> times.
                   For internal purposes only.

"#;

/// C's param_error for -r/-f against an already-set mode
/// (php_cli.c:574).
const PARAM_MODE_CONFLICT: &str = "Either execute direct code, process stdin or use a file.\n";
/// C's param_error for -s/-w against a code/stdin mode
/// (php_cli.c:591-593).
const PARAM_HIGHLIGHT: &str = "Source highlighting only works for files.\n";
const PARAM_STRIP: &str = "Source stripping only works for files.\n";

fn usage(prog: &str) -> String {
    USAGE_TEMPLATE.replace("{p}", prog)
}

/// Basename of argv[0] (strrchr('/'); fallback "php" when there is no
/// slash — sapi/cli/php_cli.c php_cli_usage).
fn prog_name(argv0: &str) -> String {
    match argv0.rfind('/') {
        Some(i) => argv0[i + 1..].to_string(),
        None => PROG.to_string(),
    }
}

/// C's HARDCODED_INI (sapi/cli/php_cli.c:116), prepended to the -d
/// pairs in the ini-entries buffer (round 19).
const HARDCODED_INI: &str = "html_errors=0\nimplicit_flush=1\noutput_buffering=0\nmax_execution_time=0\nmax_input_time=-1\n";

fn c_str(bytes: &[::core::ffi::c_char]) -> &str {
    unsafe { std::ffi::CStr::from_ptr(bytes.as_ptr()) }
        .to_str()
        .unwrap_or("?")
}

/// C's atoi (stdlib.h) for --repeat's count: skip leading
/// whitespace, an optional sign, then digits, stopping at the
/// first non-digit; 0 when there are no digits. Overflow is
/// undefined in C; saturate here.
fn atoi(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t' || b[i] == b'\n' || b[i] == 0x0b || b[i] == 0x0c || b[i] == b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v.saturating_mul(10).saturating_add((b[i] - b'0') as i64);
        i += 1;
    }
    if neg { v = -v; }
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

fn print_version() {
    // C's php_get_version banner (main/main.c:126):
    //   PHP <version> (<sapi>) (built: <date>) (NTS)
    //   Copyright (c) The PHP Group
    //   Zend Engine v<version>, Copyright (c) Zend Technologies
    //       with Zend OPcache v<version>, Copyright (c), by Zend Technologies
    // The build date is this binary's own build time (round 29:
    // PHP_C2RUST_BUILD_DATE); the oracle's is its own build time, so
    // only the timestamp differs, by construction.
    use php_c2rust::main_main;
    use php_c2rust::zend_builtin_functions;
    let version = c_str(&main_main::PHP_VERSION);
    let zend_version = c_str(&zend_builtin_functions::ZEND_VERSION);
    let date = env!("PHP_C2RUST_BUILD_DATE");
    println!("PHP {version} (cli) (built: {date}) (NTS)");
    println!("Copyright (c) The PHP Group");
    println!("Zend Engine v{zend_version}, Copyright (c) Zend Technologies");
    println!("    with Zend OPcache v{version}, Copyright (c), by Zend Technologies");
}

/// Raw user code (-r/-B/-R/-E) for the AFTER_OPEN_TAG compile path
/// (see harness::run_script_named_raw): C feeds it to zend_eval_string,
/// which compiles with ZEND_COMPILE_POSITION_AFTER_OPEN_TAG
/// (Zend/zend_execute_API.c:1389) — no `<?php ` wrap (round 88:
/// the wrap shifted `__COMPILER_HALT_OFFSET__` by 6). A leading
/// `<?php` is a parse error there, as on the oracle (round 69).
/// Empty code becomes a single space: `compile_string` returns NULL
/// for an empty source (rc 255), while the oracle runs empty -r
/// code as a no-op (rc 0); a space compiles to an empty op_array.
fn raw_code(code: &str) -> &str {
    if code.is_empty() {
        " "
    } else {
        code
    }
}

/// Escape a string for embedding in a single-quoted PHP literal.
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

/// `-m` snippet (round 31): C's print_modules sorts module_registry.get()
/// with module_name_cmp = strcasecmp, print_extensions sorts the
/// zend_extensions.get() llist with strcmp (sapi/cli/php_cli.c:174). PHP's
/// sort(SORT_STRING|SORT_FLAG_CASE) is the case-insensitive one,
/// plain sort(SORT_STRING) the case-sensitive one. Verified against
/// the oracle's `-m` output byte-for-byte.
fn modules_snippet() -> String {
    r#"<?php
$m = get_loaded_extensions();
sort($m, SORT_STRING | SORT_FLAG_CASE);
echo "[PHP Modules]\n";
foreach ($m as $x) { echo $x, "\n"; }
echo "\n[Zend Modules]\n";
$z = get_loaded_extensions(true);
sort($z, SORT_STRING);
foreach ($z as $x) { echo $x, "\n"; }
echo "\n";
"#
    .to_string()
}

/// `--ini` snippet (round 31): the four lines from php_print_ini
/// (sapi/cli/php_cli.c:123). `no_ini` is the -n flag: with -n there
/// is no scan dir and no scanned files even when PHP_INI_SCAN_DIR
/// is set (C's php_init_config is skipped).
fn ini_config_snippet(no_ini: bool) -> String {
    let scan_line = if no_ini {
        r#"echo "Scan for additional .ini files in: (none)\n";"#
    } else {
        // Round 71: C's php_init_config ends with "Make sure an
        // empty php_ini_scanned_path.get() ends up as NULL"
        // (main/php_ini.c:720-721), so PHP_INI_SCAN_DIR="" prints
        // "(none)" in --ini, not "". The env var itself is
        // non-false (""), so the empty string needs the same
        // treatment as false here.
        r#"$s = getenv("PHP_INI_SCAN_DIR");
echo "Scan for additional .ini files in: ", ($s === false || $s === "") ? "(none)" : "\"$s\"", "\n";"#
    };
    let scanned_line = if no_ini {
        r#"echo "Additional .ini files parsed:      (none)\n";"#
    } else {
        r#"$sf = php_ini_scanned_files();
echo "Additional .ini files parsed:      ", $sf === false ? "(none)" : $sf, "\n";"#
    };
    format!(
        r#"<?php
$f = php_ini_loaded_file();
echo "Configuration File (php.ini) Path: \"", PHP_CONFIG_FILE_PATH, "\"\n";
echo "Loaded Configuration File:         ", $f === false ? "(none)" : "\"$f\"", "\n";
{scan_line}
{scanned_line}
"#
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ReflKind {
    Function,
    Class,
    Extension,
    ZendExtension,
    ExtInfo,
}

/// Reflection snippet for --rf/--rc/--re/--rz/--ri (round 31): C
/// builds the Reflection object via zend_call_known_function with
/// the class ctor and prints it, or on exception prints
/// `Exception: %s` (php_cli.c:1018-1050). `--rf` with "::" goes
/// through ReflectionMethod::createFromMethodName (the one-arg ctor
/// is deprecated for methods). The catch takes Throwable to match
/// C, which prints whatever EG(exception) holds.
fn reflection_snippet(kind: ReflKind, what: &str) -> String {
    let name = php_single_quote(what);
    if kind == ReflKind::ExtInfo {
        // --ri: print the module info; the "not present" message is
        // C's own (php_cli.c:1044-1048), not the ctor's
        // "Extension ... does not exist".
        return format!(
            r#"<?php
try {{
    $e = new ReflectionExtension({name});
    $e->info();
}} catch (Throwable $e) {{
    echo "Extension '{what}' not present.\n";
    exit(1);
}}
"#,
            what = what.replace('\\', "\\\\").replace('\'', "\\'"),
        );
    }
    let ctor = match kind {
        ReflKind::Function => {
            if what.contains("::") {
                format!("ReflectionMethod::createFromMethodName({name})")
            } else {
                format!("new ReflectionFunction({name})")
            }
        }
        ReflKind::Class => format!("new ReflectionClass({name})"),
        ReflKind::Extension => format!("new ReflectionExtension({name})"),
        ReflKind::ZendExtension => format!("new ReflectionZendExtension({name})"),
        ReflKind::ExtInfo => unreachable!(),
    };
    format!(
        r#"<?php
try {{
    $r = {ctor};
    echo $r, "\n";
}} catch (Throwable $e) {{
    echo "Exception: ", $e->getMessage(), "\n";
    exit(1);
}}
"#
    )
}

/// -s snippet (file form): highlight_file. The stdin form uses
/// highlight_string (probed byte-identical to the oracle's `-s`
/// on stdin; highlight_file("php://stdin") fails on both sides).
fn highlight_snippet(path: Option<&str>, code: Option<&str>) -> String {
    match (path, code) {
        (Some(p), _) => format!("<?php highlight_file({});", php_single_quote(p)),
        (_, Some(c)) => format!("<?php highlight_string({});", php_single_quote(c)),
        _ => unreachable!(),
    }
}

/// -w snippet (file form): php_strip_whitespace.
fn strip_snippet(path: &str) -> String {
    format!("<?php echo php_strip_whitespace({});", php_single_quote(path))
}

// ---------------------------------------------------------------------
// getopt emulation (main/getopt.c)
// ---------------------------------------------------------------------

/// An entry of C's OPTIONS table (sapi/cli/php_cli.c php_cli.c:1xx):
/// long name, short char (0 = long-only), need_param
/// (0 = none, 1 = required, 2 = optional, value only via `=`).
struct OptSpec {
    long: &'static str,
    short: u8,
    need_param: u8,
}

/// The option codes (sapi/cli/php_cli.c: php_cli_options / do_cli
/// switch): 1-8 are the short modes, 10-14 reflection, 15 --ini,
/// 16 --repeat, 17 --hide-args, 18 --version, 19 --usage, 20 --help.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OptCode {
    Short(u8),
    Reflection(ReflKind),
    Ini,
    Repeat,
    HideArgs,
    Version,
    Usage,
    Help,
    Invalid,
}

/// C's OPTIONS table, in order (the sentinel `{'-', 0, NULL}` is the
/// long-only '-' entry at the end; 'z' is NOT an option in this
/// build). Short chars: a,B,C,c,d,E,e,F,f,h,i,l,m,n,q,R,H,r,s,S,t,
/// w,?,v.
const OPTIONS: &[OptSpec] = &[
    OptSpec { long: "interactive", short: b'a', need_param: 0 },
    OptSpec { long: "process-begin", short: b'B', need_param: 1 },
    OptSpec { long: "no-chdir", short: b'C', need_param: 0 },
    OptSpec { long: "php-ini", short: b'c', need_param: 1 },
    OptSpec { long: "define", short: b'd', need_param: 1 },
    OptSpec { long: "process-end", short: b'E', need_param: 1 },
    OptSpec { long: "profile-info", short: b'e', need_param: 0 },
    OptSpec { long: "process-file", short: b'F', need_param: 1 },
    OptSpec { long: "file", short: b'f', need_param: 1 },
    OptSpec { long: "help", short: b'h', need_param: 0 },
    OptSpec { long: "info", short: b'i', need_param: 0 },
    OptSpec { long: "syntax-check", short: b'l', need_param: 0 },
    OptSpec { long: "modules", short: b'm', need_param: 0 },
    OptSpec { long: "no-php-ini", short: b'n', need_param: 0 },
    OptSpec { long: "no-header", short: b'q', need_param: 0 },
    OptSpec { long: "process-code", short: b'R', need_param: 1 },
    OptSpec { long: "hide-args", short: b'H', need_param: 0 },
    OptSpec { long: "run", short: b'r', need_param: 1 },
    OptSpec { long: "syntax-highlight", short: b's', need_param: 0 },
    OptSpec { long: "syntax-highlighting", short: b's', need_param: 0 },
    OptSpec { long: "server", short: b'S', need_param: 1 },
    OptSpec { long: "docroot", short: b't', need_param: 1 },
    OptSpec { long: "strip", short: b'w', need_param: 0 },
    OptSpec { long: "\u{1}?", short: b'?', need_param: 0 },
    OptSpec { long: "usage", short: 0, need_param: 0 },
    OptSpec { long: "version", short: b'v', need_param: 0 },
    OptSpec { long: "rfunction", short: 0, need_param: 1 },
    OptSpec { long: "rf", short: 0, need_param: 1 },
    OptSpec { long: "rclass", short: 0, need_param: 1 },
    OptSpec { long: "rc", short: 0, need_param: 1 },
    OptSpec { long: "rextension", short: 0, need_param: 1 },
    OptSpec { long: "re", short: 0, need_param: 1 },
    OptSpec { long: "rzendextension", short: 0, need_param: 1 },
    OptSpec { long: "rz", short: 0, need_param: 1 },
    OptSpec { long: "rextinfo", short: 0, need_param: 1 },
    OptSpec { long: "ri", short: 0, need_param: 1 },
    OptSpec { long: "ini", short: 0, need_param: 2 },
    OptSpec { long: "repeat", short: 0, need_param: 1 },
];

/// The error kinds (main/getopt.c): OPTERRARG = "no argument for
/// option %c", OPTERRNF = "option not found %c", OPTERRCOLON =
/// ": in flags". The C code prints them as
/// `Error in argument %d, char %d: %s\n` (main/getopt.c:
/// php_getopt_error) to stderr.
#[derive(Clone, Debug)]
struct GetoptError {
    /// 1-based argv index of the offending argument.
    arg: usize,
    /// 1-based char position within the argument.
    char_pos: usize,
    /// The full message after the colon.
    msg: String,
}

enum NextOpt {
    /// An option was parsed: (code, value). `value` is Some for
    /// need_param 1/2 options that got one.
    Opt(OptCode, Option<String>),
    /// No more options: the scan stopped at the first non-option
    /// argument, a lone `-`, the consumed `--`, or the end of argv.
    /// `positionals` is everything from the stop point on (for the
    /// `--` case the `--` itself is consumed and NOT in the list);
    /// `ended_by_dashdash` is true when the stop was a bare `--`.
    Eof { positionals: Vec<String>, ended_by_dashdash: bool },
    /// A getopt error (Invalid): the caller prints it and exits 1.
    Err(GetoptError),
}

/// php_getopt (main/getopt.c) with the exact statics: `optind`
/// (next arg index), `optchr` (char index inside the current arg),
/// `dash` (inside a short-option arg), `optarg`, `optopt`.
struct Getopt {
    optind: usize,
    optchr: usize,
    dash: bool,
    /// True once a bare `--` was consumed.
    ended_by_dashdash: bool,
}

impl Getopt {
    fn new() -> Self {
        Getopt { optind: 1, optchr: 0, dash: false, ended_by_dashdash: false }
    }

    /// Look up a long name: exact match only (C compares with
    /// strncmp against the full name and requires the lengths to
    /// match). The `?` entry has a sentinel long name that can
    /// never match (its long name is not a real option).
    fn find_long(name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        OPTIONS.iter().position(|s| s.long == name)
    }

    fn code_for(idx: usize) -> OptCode {
        let spec = &OPTIONS[idx];
        match spec.long {
            "rfunction" | "rf" => OptCode::Reflection(ReflKind::Function),
            "rclass" | "rc" => OptCode::Reflection(ReflKind::Class),
            "rextension" | "re" => OptCode::Reflection(ReflKind::Extension),
            "rzendextension" | "rz" => OptCode::Reflection(ReflKind::ZendExtension),
            "rextinfo" | "ri" => OptCode::Reflection(ReflKind::ExtInfo),
            "ini" => OptCode::Ini,
            "repeat" => OptCode::Repeat,
            "usage" => OptCode::Usage,
            "version" => OptCode::Version,
            "help" => OptCode::Help,
            _ => OptCode::Short(spec.short),
        }
    }

    /// One php_getopt call. `argv` is the full argv (argv[0] is the
    /// program name). Mirrors main/getopt.c line by line, including
    /// the optchr persistence across calls.
    fn next(&mut self, argv: &[String]) -> NextOpt {
        if self.dash {
            // Continue scanning a short-option argument.
            return self.next_short(argv);
        }
        if self.optind >= argv.len() {
            return NextOpt::Eof { positionals: vec![], ended_by_dashdash: false };
        }
        let arg = &argv[self.optind];
        let bytes = arg.as_bytes();
        if bytes.len() < 2 || bytes[0] != b'-' {
            // First non-option: getopt stops here (no permutation).
            return NextOpt::Eof {
                positionals: argv[self.optind..].to_vec(),
                ended_by_dashdash: false,
            };
        }
        if bytes[1] == b'-' {
            if bytes.len() == 2 {
                // Bare `--`: consumed, getopt returns EOF.
                self.optind += 1;
                self.ended_by_dashdash = true;
                return NextOpt::Eof {
                    positionals: argv[self.optind..].to_vec(),
                    ended_by_dashdash: true,
                };
            }
            return self.next_long(argv);
        }
        // Short option argument: dash=1, optchr=1, scan the chars.
        self.dash = true;
        self.optchr = 1;
        self.next_short(argv)
    }

    fn next_short(&mut self, argv: &[String]) -> NextOpt {
        let arg = &argv[self.optind];
        let bytes = arg.as_bytes();
        // optchr is the index of the option char (1-based in the
        // error text, since argv[i][0] is '-').
        if self.optchr >= bytes.len() {
            // Ran out of chars in this arg: move to the next.
            self.dash = false;
            self.optind += 1;
            return self.next(argv);
        }
        let optc = bytes[self.optchr];
        let arg_idx = self.optind;
        let char_pos = self.optchr + 1;
        if optc == b':' {
            // ':' -> OPTERRCOLON (": in flags").
            self.optchr += 1;
            return NextOpt::Err(GetoptError {
                arg: arg_idx,
                char_pos,
                msg: ": in flags".to_string(),
            });
        }
        // Look up the short char in the table.
        let found = OPTIONS.iter().position(|s| s.short != 0 && s.short == optc);
        let Some(idx) = found else {
            // OPTERRNF: "option not found %c" at (arg, optchr+1).
            self.optchr += 1;
            return NextOpt::Err(GetoptError {
                arg: arg_idx,
                char_pos,
                msg: format!("option not found {}", optc as char),
            });
        };
        let spec = &OPTIONS[idx];
        if spec.need_param == 1 {
            // Attached value? (rest of this arg, with an optional
            // '=' skipped) or the next argv element.
            let rest = &arg[self.optchr + 1..];
            let value = if !rest.is_empty() {
                let v = rest.strip_prefix('=').unwrap_or(rest);
                self.dash = false;
                self.optind += 1;
                v.to_string()
            } else if self.optind + 1 < argv.len() {
                let v = argv[self.optind + 1].clone();
                self.dash = false;
                self.optind += 2;
                v
            } else {
                // OPTERRARG: "no argument for option %c".
                self.dash = false;
                self.optind += 1;
                return NextOpt::Err(GetoptError {
                    arg: arg_idx,
                    char_pos,
                    msg: format!("no argument for option {}", optc as char),
                });
            };
            // optchr is left at the option char's index (C does not
            // advance it here) — this is what makes the stale-optchr
            // quirk work for a following long-option error.
            return NextOpt::Opt(Self::code_for(idx), Some(value));
        }
        // No-param option: advance to the next char, but only if
        // there is one. When the option char is the LAST char of
        // the arg, optchr stays at the option char's index (C's
        // getopt only advances it while scanning the same arg) —
        // this is what makes `-n --foo` report char 2 (optchr 1)
        // while `-nC --foo` reports char 3 (optchr 2) and
        // `-nCe --foo` char 4 (optchr 3, char 'o').
        if self.optchr + 1 < bytes.len() {
            self.optchr += 1;
        } else {
            self.dash = false;
            self.optind += 1;
        }
        NextOpt::Opt(Self::code_for(idx), None)
    }

    fn next_long(&mut self, argv: &[String]) -> NextOpt {
        let arg = &argv[self.optind];
        let body = &arg[2..];
        // Split name / =value.
        let (name, eq_value) = match body.find('=') {
            Some(i) => (&body[..i], Some(body[i + 1..].to_string())),
            None => (body, None),
        };
        let arg_idx = self.optind;
        // Match against the table (exact match).
        let Some(idx) = Self::find_long(name) else {
            // Unknown long option: returns Invalid with opt_char
            // == '-' and the STALE optchr (C's php_getopt_error
            // reads argv[optind][optchr]; optchr was NOT reset on
            // this path). char_pos is optchr+1, char is the byte
            // at that index (usually '-', but after `-nd x=1` it
            // is 'f' — probed on the oracle).
            let bytes = arg.as_bytes();
            let ch = if self.optchr < bytes.len() {
                bytes[self.optchr] as char
            } else {
                '-'
            };
            self.optind += 1;
            return NextOpt::Err(GetoptError {
                arg: arg_idx,
                char_pos: self.optchr + 1,
                msg: format!("no argument for option {ch}"),
            });
        };
        // Matched: optchr = 0 (C sets it right after the match
        // loop, before the need_param handling).
        self.optchr = 0;
        self.optind += 1;
        let spec = &OPTIONS[idx];
        let value = match spec.need_param {
            0 => {
                // No-param long options ignore a `=value` entirely
                // (probed: `--help=x` prints usage, `--version=x`
                // prints the version, `--modules=x` lists modules).
                None
            }
            1 => match eq_value {
                // An empty `=value` is OPTERRARG (probed:
                // `--rf=` -> "Error in argument 1, char 1: no
                // argument for option -").
                Some(v) if !v.is_empty() => Some(v),
                Some(_) => {
                    return NextOpt::Err(GetoptError {
                        arg: arg_idx,
                        char_pos: 1,
                        msg: "no argument for option -".to_string(),
                    });
                }
                None => {
                    // No `=value`: the next argv element is
                    // consumed as the value (this is how
                    // `--rf strlen` works); a missing value is
                    // OPTERRARG with optchr already reset to 0
                    // (char 1 — probed: `-n --rf` -> "Error in
                    // argument 2, char 1: no argument for
                    // option -").
                    if self.optind < argv.len() {
                        let v = argv[self.optind].clone();
                        self.optind += 1;
                        Some(v)
                    } else {
                        return NextOpt::Err(GetoptError {
                            arg: arg_idx,
                            char_pos: 1,
                            msg: "no argument for option -".to_string(),
                        });
                    }
                }
            },
            // need_param 2 (optional): value only via `=`; an empty
            // `=value` is OPTERRARG too (probed: `--ini=` errors
            // the same way as `--rf=`).
            _ => match eq_value {
                Some(v) if !v.is_empty() => Some(v),
                Some(_) => {
                    return NextOpt::Err(GetoptError {
                        arg: arg_idx,
                        char_pos: 1,
                        msg: "no argument for option -".to_string(),
                    });
                }
                None => None,
            },
        };
        NextOpt::Opt(Self::code_for(idx), value)
    }
}

fn print_getopt_error(e: &GetoptError) {
    eprintln!("Error in argument {}, char {}: {}", e.arg, e.char_pos, e.msg);
}

// ---------------------------------------------------------------------
// -d parsing (rounds 18/19, kept; round 31: no `=` means "1")
// ---------------------------------------------------------------------

/// Parse one `-d name=value` pair. Round 31: C's
/// php_ini_builder_define appends `name=1\n` when there is no `=`
/// (main/php_ini_builder.c:63-81) — `-d foo` sets foo to "1"
/// (get_cfg_var("foo") is string(1) "1" on the oracle).
fn parse_d(kv: &str) -> (String, String) {
    let Some((k, v)) = kv.split_once('=') else {
        return (kv.to_string(), "1".to_string());
    };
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

// ---------------------------------------------------------------------
// Execution helpers
// ---------------------------------------------------------------------

/// Read all of stdin as raw bytes (the script, for `-` / no-file /
/// lint-stdin). Bytes, not a String: stdin scripts can be any
/// encoding (EUC-JP, ISO-8859-1) or empty, and `read_to_string`
/// fails on non-UTF-8 input (the EUC-JP stdin script died with
/// rc 255 before round 40) while `from_utf8_lossy` would mangle
/// it. The harness compiles the bytes through (*zend_compile_file.as_ptr()).
fn read_stdin_bytes() -> Vec<u8> {
    let mut buf = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut buf);
    buf
}

/// Read a script file the way C's CLI does: `fopen(path, "rb")`
/// (cli_seek_file_begin, sapi/cli/php_cli.c:577) succeeds on a
/// directory — the read then yields EOF — so a directory is an
/// empty script, not "Could not open input file" (oracle: `php -f
/// /tmp` rc 0 silent, `php -l /tmp` "No syntax errors detected",
/// `-F /tmp` runs -B once with $argn undefined; all probed).
/// `std::fs::read` fails on directories (EISDIR), so check first.
/// Used by the -f, -l and -F paths.
fn read_script_file_bytes(path: &str) -> std::io::Result<Vec<u8>> {
    match std::fs::metadata(path) {
        Ok(md) if md.is_dir() => Ok(Vec::new()),
        _ => std::fs::read(path),
    }
}

/// Run -s (highlight) or -w (strip) on `bytes` via a pid-unique
/// temp file, reporting `display` as the filename. The -s/-w stdin
/// arms (round 40) write stdin to a temp file for the same reason —
/// no string form of highlight_string/php_strip_whitespace survives
/// non-UTF-8 bytes — and the directory arms (round 52) need it
/// because the PHP stream wrapper cannot open a directory at all,
/// while C's CLI opens the file with plain fopen and works on the
/// (empty) content. The temp file is removed afterwards.
fn run_sw_on_temp_bytes(
    bytes: &[u8],
    highlight: bool,
    ini: &[(String, String)],
    argv: &[String],
    display: &str,
) -> ExitCode {
    let tag = if highlight { "highlight" } else { "strip" };
    let tmp = std::env::temp_dir().join(format!(
        "php-c2rust-{tag}-{}.php",
        std::process::id()
    ));
    let path = tmp.to_string_lossy().into_owned();
    if std::fs::write(&tmp, bytes).is_err() {
        return open_failed(display);
    }
    let rc = if highlight {
        run_snippet(&highlight_snippet(Some(&path), None), ini, argv, display)
    } else {
        run_snippet(&strip_snippet(&path), ini, argv, display)
    };
    let _ = std::fs::remove_file(&tmp);
    rc
}

/// The two "open" failures C prints (php_cli.c: cli_seek_file_begin
/// / do_cli): just `Could not open input file: %s` to stderr, rc 1,
/// no usage, no `(os error)` suffix (round 31 fix — the old driver
/// appended the io error and printed the usage).
fn open_failed(file: &str) -> ExitCode {
    eprintln!("Could not open input file: {file}");
    ExitCode::from(1)
}

/// Round 72: run module startup before reporting a failure C
/// reports from do_cli — a missing input file, or a pass-2
/// parameter error. C's main() runs php_module_startup before
/// do_cli (sapi/cli/php_cli.c:1355-1385), and do_cli opens the
/// file (cli_seek_file_begin, php_cli.c:897) and prints param
/// errors (php_cli.c:854) only after that, so every PHP Startup
/// warning (-d extension=/zend_extension=, the mbstring encoding
/// warnings, -d memory_limit, the auto_detect deprecation, bad
/// date.timezone) precedes both messages — the bin used to check
/// the file / print the param error before any harness call, so
/// those warnings were silently dropped there (probed). An empty
/// snippet runs the whole startup sequence (INI_INIT, the -d loop,
/// the directive checks) and nothing else: it compiles to an
/// empty op_array, runs no user code, and -r-style snippets never
/// run auto_prepend/auto_append. Returns the snippet's exit code:
/// 1 only when startup itself bailed (a removed directive — C
/// exits in main before do_cli, so no further message follows);
/// 0 or 255 otherwise (a non-bailing startup fatal like
/// max_memory_limit=1 still lets do_cli report the open failure).
fn run_module_startup(ini: &[(String, String)], argv: &[String]) -> ExitCode {
    // The same empty body the -v arm uses (round 66): a bare ""
    // compiles to a NULL op_array (rc 255), "<?php " does not.
    run_snippet("<?php ", ini, argv, "Command line code")
}

/// Round 72: the open failure, after module startup (see
/// run_module_startup). `startup_done` is shared with main():
/// main pre-runs startup before the --repeat markers when it can
/// already see the file is missing (C prints the warnings before
/// "Executing for the first time..."), so a repeat run must not
/// re-run it; the per-arm call below is the safety net for a mode
/// the pre-check missed. A startup bailout (rc 1) returns at
/// once — C never reaches do_cli then.
fn startup_then_open_failed(
    ini: &[(String, String)],
    argv: &[String],
    file: &str,
    startup_done: &std::cell::Cell<bool>,
) -> ExitCode {
    if !startup_done.get() {
        startup_done.set(true);
        if run_module_startup(ini, argv) == ExitCode::from(1) {
            return ExitCode::from(1);
        }
    }
    open_failed(file)
}

/// Round 72: the file a pass-2 mode would fail to open (see
/// startup_then_open_failed), resolved the same way each mode
/// resolves it — so main() can run module startup before the
/// --repeat markers, like C. None when the mode opens no file,
/// or the file opens (directories open fine on both sides).
fn pending_missing_file(c: &ScanC) -> Option<String> {
    match &c.mode {
        Mode::Standard => {
            let (file, _) = mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            match file {
                Some(f) if read_script_file_bytes(&f).is_err() => Some(f),
                _ => None,
            }
        }
        // Round 77: -f opens first in do_repeat even when the mode
        // then evals -r code (a missing file fails before the -r
        // code runs, probed), so CliDirect checks script_file too.
        Mode::CliDirect => match &c.script_file {
            Some(f) if read_script_file_bytes(f).is_err() => Some(f.clone()),
            _ => None,
        },
        // Round 77: with no -F, a -f file IS the per-line file
        // (C's `exec_run || script_file` check, php_cli.c:997) —
        // a missing one fails before -B/-R/-E run (probed). -F
        // wins when both are set (C's -F case overwrites
        // script_file; -f-then--F was probed SAME).
        Mode::ProcessStdin => match c.process_file.as_ref().or(c.script_file.as_ref()) {
            Some(f) if read_script_file_bytes(f).is_err() => Some(f.clone()),
            _ => None,
        },
        Mode::Highlight
        | Mode::Strip
        | Mode::Reflection(_, _)
        | Mode::ShowIniConfig
        | Mode::ShowIniDiff => {
            let (file, _) = mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            match file {
                Some(f) if std::fs::File::open(&f).is_err() => Some(f),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Run a PHP snippet through the request harness (the -m/--ini/-s/
/// -w/--rf/... code paths, and -i). Returns the process exit code.
/// The harness streams the output live to stdout (cli_mode), so
/// the returned Vec<u8> is ignored — writing it again would
/// duplicate every byte.
fn run_snippet(code: &str, ini: &[(String, String)], argv: &[String], filename: &str) -> ExitCode {
    let ini_refs: Vec<(&str, &str)> =
        ini.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let (_out, rc) = unsafe { harness::run_script_named(code, filename, &ini_refs, argv) };
    ExitCode::from(rc as u8)
}

/// Like run_snippet, but the code is raw user code compiled
/// AFTER_OPEN_TAG (round 88) — the -r path.
fn run_snippet_raw(code: &str, ini: &[(String, String)], argv: &[String], filename: &str) -> ExitCode {
    let ini_refs: Vec<(&str, &str)> =
        ini.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let (_out, rc) = unsafe { harness::run_script_named_raw(code, filename, &ini_refs, argv) };
    ExitCode::from(rc as u8)
}

/// Like run_snippet, but the code was read from a real file (the
/// `-f` / positional path): the compile filename is the file's
/// real path (round 33 — C opens the file, so parse errors and
/// __FILE__ name the absolute path). Only the Standard file arm
/// uses this; the -s/-w/reflection/--ini snippet paths keep
/// run_snippet (their snippet's own filename is unobservable).
fn run_snippet_file(code: &str, ini: &[(String, String)], argv: &[String], filename: &str) -> ExitCode {
    let ini_refs: Vec<(&str, &str)> =
        ini.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let (_out, rc) = unsafe { harness::run_script_file(code, filename, &ini_refs, argv, false, None) };
    ExitCode::from(rc as u8)
}

/// The -d pairs as `&[(&str, &str)]` for the harness's lint /
/// ini-diff / ini-entries-main entry points.
fn ini_refs(ini: &[(String, String)]) -> Vec<(&str, &str)> {
    ini.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

/// The file a pass-2 mode operates on: -f wins, else the first
/// positional (unless the scan ended at `--`). Returns (file, argv)
/// where argv[0] is the file and argv[1..] the remaining positionals.
fn mode_file(
    script_file: &Option<String>,
    positionals: &[String],
    ended_by_dashdash: bool,
) -> (Option<String>, Vec<String>) {
    if let Some(f) = script_file {
        let mut argv = vec![f.clone()];
        argv.extend_from_slice(positionals);
        return (Some(f.clone()), argv);
    }
    if !ended_by_dashdash && !positionals.is_empty() {
        return (Some(positionals[0].clone()), positionals.to_vec());
    }
    (None, positionals.to_vec())
}

/// Build the lint sources for -l (round 31): the positionals up to
/// the first "--" are linted; with none (or after `--`) stdin is
/// linted once. The compile filename is the path AS GIVEN (probed:
/// the oracle's `-l bad.php` names "bad.php", `-l /abs/bad.php`
/// names the absolute path — the lint path does NOT resolve via
/// expand_filepath; only the execute path does, a pre-existing
/// divergence). A file that cannot be read becomes
/// LintSource::OpenFailed (rc 1, sticky).
///
/// `-H` (hide_argv) changes the picture (probed): C zeroes argv
/// after request startup but before the mode dispatch, so the
/// first source is the file already opened in do_cli's do_repeat
/// block (its compile filename is a copy and survives, but its
/// display — php_self, a pointer into argv — is ""), and every
/// remaining positional is attempted as an empty path that fails
/// to open (the "--" itself was zeroed, so it never stops the
/// loop: `-H -l t.php -- bad.php` reports two "Could not open
/// input file: " lines). With -H and no file the stdin source
/// keeps display "Standard input code" (a literal, not argv).
fn lint_sources(
    script_file: &Option<String>,
    positionals: &[String],
    ended_by_dashdash: bool,
    hide_argv: bool,
) -> Vec<LintSource<'static>> {
    let mut sources = Vec::new();
    // The first source: -f wins, else the first positional, else
    // stdin. (With -f the positionals are all "remaining".)
    let (first, rest): (Option<String>, &[String]) = if let Some(f) = script_file {
        (Some(f.clone()), positionals)
    } else if !ended_by_dashdash && !positionals.is_empty() {
        (Some(positionals[0].clone()), &positionals[1..])
    } else {
        (None, positionals)
    };
    match first {
        Some(p) => {
            // The open failure is reported by the do_repeat block
            // BEFORE the zeroing, so the name is the original path
            // even under -H.
            let display = if hide_argv { String::new() } else { p.clone() };
            match read_script_file_bytes(&p) {
                Ok(bytes) => {
                    // Round 40: raw bytes, not a lossy String —
                    // the harness compiles them through
                    // zend_compile_file.get() (multibyte + NUL safe).
                    sources.push(LintSource::Source {
                        code: Box::leak(bytes.into_boxed_slice()),
                        compile_filename: Box::leak(p.into_boxed_str()),
                        display: Box::leak(display.into_boxed_str()),
                    });
                }
                Err(_) => sources.push(LintSource::OpenFailed {
                    display: Box::leak(p.into_boxed_str()),
                }),
            }
        }
        None => {
            // No files (or the scan ended at `--`): lint stdin
            // once. C loops forever here (`php -l -- <arg>`
            // re-lints stdin thousands of times) — deliberately
            // NOT reproduced.
            let bytes = read_stdin_bytes();
            sources.push(LintSource::Source {
                code: Box::leak(bytes.into_boxed_slice()),
                compile_filename: "Standard input code",
                display: "Standard input code",
            });
        }
    }
    if hide_argv {
        // Every remaining positional is attempted as an empty path
        // (see the doc comment above).
        for _ in rest {
            sources.push(LintSource::OpenFailed { display: "" });
        }
    } else if !ended_by_dashdash {
        for p in rest {
            if p == "--" {
                break;
            }
            match read_script_file_bytes(p) {
                Ok(bytes) => {
                    // Round 40: raw bytes, not a lossy String —
                    // the harness compiles them through
                    // zend_compile_file.get() (multibyte + NUL safe).
                    sources.push(LintSource::Source {
                        code: Box::leak(bytes.into_boxed_slice()),
                        compile_filename: Box::leak(p.clone().into_boxed_str()),
                        display: Box::leak(p.clone().into_boxed_str()),
                    });
                }
                Err(_) => sources.push(LintSource::OpenFailed {
                    display: Box::leak(p.clone().into_boxed_str()),
                }),
            }
        }
    }
    sources
}

// ---------------------------------------------------------------------
// Scan A (main()'s getopt loop) and scan C (do_cli pass 2)
// ---------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Immediate {
    Info,
    Version,
    Modules,
}

struct ScanA {
    ini: Vec<(String, String)>,
    ini_raw: Vec<String>,
    ini_path: Option<String>,
    no_ini: bool,
    server_addr: Option<String>,
    doc_root: Option<String>,
    immediate: Option<Immediate>,
    positionals: Vec<String>,
    ended_by_dashdash: bool,
}

#[derive(Clone, PartialEq, Eq)]
enum Mode {
    Standard,
    Lint,
    Highlight,
    Strip,
    CliDirect,
    /// Round 32: -B/-R/-F/-E (PROCESS_STDIN, php_cli.c:997).
    ProcessStdin,
    Reflection(ReflKind, String),
    ShowIniConfig,
    ShowIniDiff,
}

struct ScanC {
    mode: Mode,
    script_file: Option<String>,
    exec_direct: Option<String>,
    param_error: Option<String>,
    /// Round 32: -B/-R/-F/-E (PROCESS_STDIN, php_cli.c:754-793).
    /// exec_run and process_file share the run slot (C's
    /// `exec_run || script_file` check); -B/-E each have their own.
    exec_begin: Option<String>,
    exec_run: Option<String>,
    exec_end: Option<String>,
    process_file: Option<String>,
    /// Round 32: --repeat count (php_cli.c:846-847, atoi). 1 by
    /// default; C repeats the whole dispatch num_repeats times.
    num_repeats: i32,
    positionals: Vec<String>,
    ended_by_dashdash: bool,
    /// -H: C zeroes argv after request startup but before the mode
    /// dispatch (php_cli.c:945), so the -r code and the reflection
    /// name are empty strings at dispatch time, and the lint loop
    /// reads empty paths. The file paths, -S addr, -d pairs and
    /// -c path survive (opened/applied before the zeroing).
    hide_argv: bool,
    /// Round 542: -a interactive shell (php_cli.c:681-694):
    /// readline is landed, so -a sets this instead of the old
    /// param_error; a second -a is a no-op, -a after a non-
    /// STANDARD mode conflicts, and -r/-B/-E after -a conflict
    /// (php_cli.c:746/774/788) while -R/-F/-f/-l/-s/-w do not
    /// check it (bug-compatible: the mode then wins and only
    /// the banner prints).
    interactive: bool,
}

fn scan_a(argv: &[String], prog: &str) -> Result<ScanA, ExitCode> {
    let mut g = Getopt::new();
    let mut out = ScanA {
        ini: vec![],
        ini_raw: vec![],
        ini_path: None,
        no_ini: false,
        server_addr: None,
        doc_root: None,
        immediate: None,
        positionals: vec![],
        ended_by_dashdash: false,
    };
    loop {
        match g.next(argv) {
            NextOpt::Opt(OptCode::Short(b'c'), Some(v)) => out.ini_path = Some(v),
            NextOpt::Opt(OptCode::Short(b'n'), _) => out.no_ini = true,
            NextOpt::Opt(OptCode::Short(b'd'), Some(v)) => {
                out.ini.push(parse_d(&v));
                out.ini_raw.push(v);
            }
            NextOpt::Opt(OptCode::Short(b'S'), Some(v)) => out.server_addr = Some(v),
            NextOpt::Opt(OptCode::Short(b't'), Some(v)) => out.doc_root = Some(v),
            NextOpt::Opt(OptCode::Short(b'h'), _)
            | NextOpt::Opt(OptCode::Short(b'?'), _)
            | NextOpt::Opt(OptCode::Help, _)
            | NextOpt::Opt(OptCode::Usage, _) => {
                // -h / -? / --help / --usage print the usage and
                // exit 0 (probed: `--help=x` prints usage too —
                // a no-param long option ignores its `=value`).
                print!("{usage}", usage = usage(prog));
                return Err(ExitCode::SUCCESS);
            }
            NextOpt::Opt(OptCode::Short(b'i'), _) => {
                out.immediate = Some(Immediate::Info);
                break;
            }
            NextOpt::Opt(OptCode::Short(b'v'), _) | NextOpt::Opt(OptCode::Version, _) => {
                out.immediate = Some(Immediate::Version);
                break;
            }
            NextOpt::Opt(OptCode::Short(b'm'), _) => {
                out.immediate = Some(Immediate::Modules);
                break;
            }
            NextOpt::Opt(_, _) => {
                // Every other option is consumed and ignored by
                // main's loop (it only handles c/n/d/S/h/?/i/v/m;
                // the rest are do_cli's business).
            }
            NextOpt::Eof { positionals, ended_by_dashdash } => {
                out.positionals = positionals;
                out.ended_by_dashdash = ended_by_dashdash;
                break;
            }
            NextOpt::Err(e) => {
                print_getopt_error(&e);
                print!("{usage}", usage = usage(prog));
                return Err(ExitCode::from(1));
            }
        }
    }
    Ok(out)
}

fn scan_c(argv: &[String]) -> Result<ScanC, ExitCode> {
    let mut g = Getopt::new();
    let mut out = ScanC {
        mode: Mode::Standard,
        script_file: None,
        exec_direct: None,
        param_error: None,
        exec_begin: None,
        exec_run: None,
        exec_end: None,
        process_file: None,
        num_repeats: 1,
        positionals: vec![],
        ended_by_dashdash: false,
        hide_argv: false,
        interactive: false,
    };
    // Round 32: -B/-R/-F/-E set the PROCESS_STDIN mode in C
    // (php_cli.c:754-793), with the exact conflict rules: -B/-E
    // each may appear once (else "You can use -B/-E only once."),
    // -R/-F share the run slot (else "You can use -R or -F only
    // once."), and any of them against another non-STANDARD mode
    // is the mode conflict. -H zeroes these argv strings before
    // the dispatch (like -r), handled at the dispatch site.
    loop {
        match g.next(argv) {
            NextOpt::Opt(OptCode::Short(b'a'), _) => {
                // Round 542: readline landed (php_cli.c:681-694).
                // The loop CONTINUES after a param_error — a
                // later error overwrites it (probed: `-a -r x
                // -r y` -> conflict, `-r x -a` -> conflict).
                if !out.interactive {
                    if out.mode != Mode::Standard {
                        out.param_error = Some(PARAM_MODE_CONFLICT.to_string());
                    } else {
                        out.interactive = true;
                    }
                }
            }
            NextOpt::Opt(OptCode::Short(b'C'), _)
            | NextOpt::Opt(OptCode::Short(b'q'), _)
            | NextOpt::Opt(OptCode::Short(b'e'), _) => {
                // Accepted no-ops (probed: `-q -r`, `-e -r`
                // all rc 0, output unchanged). -H is tracked
                // separately (see the hide_argv handling).
            }
            NextOpt::Opt(OptCode::Short(b'H'), _) => {
                // Hide argv from external tools: C zeroes the argv
                // strings before the mode dispatch (see ScanC).
                out.hide_argv = true;
            }
            NextOpt::Opt(OptCode::Short(b'B'), Some(v)) => {
                if out.mode == Mode::ProcessStdin {
                    if out.exec_begin.is_some() {
                        out.param_error =
                            Some("You can use -B only once.\n".to_string());
                    } else {
                        out.exec_begin = Some(v);
                    }
                } else if out.mode != Mode::Standard || out.interactive {
                    out.param_error = Some(PARAM_MODE_CONFLICT.to_string());
                } else {
                    out.mode = Mode::ProcessStdin;
                    out.exec_begin = Some(v);
                }
            }
            NextOpt::Opt(OptCode::Short(b'R'), Some(v)) => {
                if out.mode == Mode::ProcessStdin {
                    if out.exec_run.is_some() || out.process_file.is_some() {
                        out.param_error =
                            Some("You can use -R or -F only once.\n".to_string());
                    } else {
                        out.exec_run = Some(v);
                    }
                } else if out.mode != Mode::Standard {
                    out.param_error = Some(PARAM_MODE_CONFLICT.to_string());
                } else {
                    out.mode = Mode::ProcessStdin;
                    out.exec_run = Some(v);
                }
            }
            NextOpt::Opt(OptCode::Short(b'F'), Some(v)) => {
                if out.mode == Mode::ProcessStdin {
                    if out.exec_run.is_some() || out.process_file.is_some() {
                        out.param_error =
                            Some("You can use -R or -F only once.\n".to_string());
                    } else {
                        out.process_file = Some(v);
                    }
                } else if out.mode != Mode::Standard {
                    out.param_error = Some(PARAM_MODE_CONFLICT.to_string());
                } else {
                    out.mode = Mode::ProcessStdin;
                    out.process_file = Some(v);
                }
            }
            NextOpt::Opt(OptCode::Short(b'E'), Some(v)) => {
                if out.mode == Mode::ProcessStdin {
                    if out.exec_end.is_some() {
                        out.param_error =
                            Some("You can use -E only once.\n".to_string());
                    } else {
                        out.exec_end = Some(v);
                    }
                } else if out.mode != Mode::Standard || out.interactive {
                    out.param_error = Some(PARAM_MODE_CONFLICT.to_string());
                } else {
                    out.mode = Mode::ProcessStdin;
                    out.exec_end = Some(v);
                }
            }
            NextOpt::Opt(OptCode::Repeat, Some(v)) => {
                // C's `case 16: num_repeats = atoi(php_optarg)`
                // (php_cli.c:846-847): no conflict check, last
                // one wins.
                out.num_repeats = atoi(&v);
            }
            NextOpt::Opt(OptCode::Short(b'f'), Some(v)) => {
                if out.mode == Mode::CliDirect || out.mode == Mode::ProcessStdin {
                    out.param_error = Some(PARAM_MODE_CONFLICT.to_string());
                } else if out.script_file.is_some() {
                    out.param_error = Some("You can use -f only once.\n".to_string());
                } else {
                    out.script_file = Some(v);
                }
            }
            NextOpt::Opt(OptCode::Short(b'r'), Some(v)) => {
                if out.mode == Mode::CliDirect {
                    out.param_error = Some("You can use -r only once.\n".to_string());
                } else if out.mode != Mode::Standard || out.interactive {
                    out.param_error = Some(PARAM_MODE_CONFLICT.to_string());
                } else {
                    out.mode = Mode::CliDirect;
                    out.exec_direct = Some(v);
                }
            }
            NextOpt::Opt(OptCode::Short(b'l'), _) => {
                // Lint is ignored unless the mode is still
                // STANDARD (php_cli.c:581-583): `-s -l` highlights,
                // `-r code --rf` reflects, `-l -r` conflicts.
                if out.mode == Mode::Standard {
                    out.mode = Mode::Lint;
                }
            }
            NextOpt::Opt(OptCode::Short(b's'), _) => {
                if out.mode == Mode::CliDirect || out.mode == Mode::ProcessStdin {
                    out.param_error = Some(PARAM_HIGHLIGHT.to_string());
                } else {
                    out.mode = Mode::Highlight;
                }
            }
            NextOpt::Opt(OptCode::Short(b'w'), _) => {
                if out.mode == Mode::CliDirect || out.mode == Mode::ProcessStdin {
                    out.param_error = Some(PARAM_STRIP.to_string());
                } else {
                    out.mode = Mode::Strip;
                }
            }
            NextOpt::Opt(OptCode::Reflection(kind), Some(v)) => {
                // Last reflection option wins, no conflict check
                // (probed: `-r code --rf strlen` reflects,
                // `--rf strlen -r code` conflicts).
                out.mode = Mode::Reflection(kind, v);
            }
            NextOpt::Opt(OptCode::Ini, v) => match v.as_deref() {
                Some("diff") => out.mode = Mode::ShowIniDiff,
                Some(_) => {
                    out.param_error = Some("Unknown argument for --ini\n".to_string());
                }
                None => out.mode = Mode::ShowIniConfig,
            },
            NextOpt::Opt(_, _) => {
                // -c/-n/-d/-S/-t/-i/-v/-m/-h/-?/--version/--help/
                // --usage are consumed in scan A (or are immediates
                // that never reach scan C); here they are no-ops.
            }
            NextOpt::Eof { positionals, ended_by_dashdash } => {
                out.positionals = positionals;
                out.ended_by_dashdash = ended_by_dashdash;
                break;
            }
            NextOpt::Err(e) => {
                // do_cli's pass uses show_err=0 (the errors were
                // already caught in main's loop), so scan C should
                // never see one. Fail closed if it does.
                print_getopt_error(&e);
                return Err(ExitCode::from(1));
            }
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    let rc = main_inner();
    // Round 549: shared-module MSHUTDOWN at process exit
    // (C php_module_shutdown), after output printing.
    unsafe { harness::shared_module_shutdown() };
    rc
}

fn main_inner() -> ExitCode {
    // Round 36: `save_ps_args` FIRST, before any arg parsing — C's
    // main (sapi/cli/php_cli.c:1239) does the same. The original argv
    // memory becomes the process-title buffer, and std::env::args()
    // reads that memory live, so the bin must parse the returned
    // copies (never std::env::args() again).
    let argv: Vec<String> = php_c2rust::ps_title::save_ps_args();
    let argv0 = argv.first().cloned().unwrap_or_else(|| PROG.to_string());
    let prog = prog_name(&argv0);

    // --- scan A (main's loop) ---
    let a = match scan_a(&argv, &prog) {
        Ok(a) => a,
        Err(rc) => return rc,
    };

    // -v/--version wins over everything — but it does NOT skip the
    // engine (round 66 corrects round 30): C's main() runs
    // php_module_startup before do_cli handles -v
    // (sapi/cli/php_cli.c:1355-1385), so startup output (extension
    // warnings, the auto_detect deprecation, charset warnings) precedes
    // the banner, and a startup fatal (removed directive) prints
    // instead of the banner with rc 1. The Version arm below runs
    // after the ini setup (php_init_config reads
    // (*sapi_module.as_ptr()).ini_entries), via an empty snippet — run_script_named
    // runs request_startup + the -d loop + the directive checks under
    // the bailout catch, like -i/-m — and the banner prints only when
    // it succeeds. -i/-v/-m never touch the file.

    // ini_entries / executable location: the -d pairs and the -c/-n
    // flags apply to every mode that starts the engine (including
    // -i/-m/--ini/--rf/-l). The HARDCODED_INI five are applied by
    // the harness (rounds 25-28). The entries buffer is built from
    // the RAW -d args (ini_raw), not the parse_d pairs — C's
    // php_ini_builder_define works on the raw `name=value` (round
    // 19).
    let ini = a.ini.clone();
    let ini_raw = a.ini_raw.clone();
    // Round 34: C prepends HARDCODED_INI only for the plain CLI
    // SAPI (sapi/cli/php_cli.c:1344-1346: `if (sapi_module_ptr ==
    // &cli_sapi_module)`); under -S the SAPI is the cli-server one
    // and the core defaults stand (html_errors=1, implicit_flush=0,
    // max_execution_time=30 — probed oracle -S ini_get). An
    // immediate (-i/-v/-m) always wins over -S and runs as the plain
    // CLI (C's getopt loop exits on -i/-v/-m, resetting the SAPI
    // pointer), so the list still applies then.
    let ini_entries = {
        let refs: Vec<&str> = ini_raw.iter().map(|s| s.as_str()).collect();
        let hardcoded = if a.server_addr.is_some() && a.immediate.is_none() {
            ""
        } else {
            HARDCODED_INI
        };
        format!("{hardcoded}{}", harness::build_ini_entries(&refs))
    };
    unsafe {
        harness::set_ini_entries(&ini_entries);
        harness::set_executable_location(&argv0);
        if let Some(p) = &a.ini_path {
            harness::set_ini_file(p);
        }
        if a.no_ini {
            harness::set_no_ini();
        }
    }

    // Round 66: -v runs module startup first (see the comment above
    // the ini setup). An empty snippet runs the whole startup
    // sequence; the banner prints only on success (a startup fatal
    // already printed, rc 1). The code is "<?php " — the same empty
    // body -r '' compiles to (a bare "" compiles to a NULL op_array,
    // rc 255); the filename/argv are the -r ones, unobservable with
    // no user code running.
    if let Some(Immediate::Version) = a.immediate {
        let rc = run_snippet("<?php ", &ini, &["Standard input code".to_string()], "Command line code");
        if rc == ExitCode::SUCCESS {
            print_version();
        }
        return rc;
    }

    match a.immediate {
        Some(Immediate::Info) => {
            // Round 33: C's -i (php_cli.c:639) calls
            // php_print_info(PHP_INFO_ALL & ~PHP_INFO_CREDITS)
            // after request startup but BEFORE pass 2 sets argv /
            // php_self — so no credits section, empty PHP_SELF /
            // SCRIPT_NAME / SCRIPT_FILENAME / PATH_TRANSLATED and
            // no $argv/$argc. Run phpinfo() with the same flags
            // (INFO_* are userland constants on both sides) and
            // pass an empty argv + empty filename so the harness
            // leaves argc 0 and php_self/script_filename empty.
            return run_snippet(
                "<?php phpinfo(INFO_ALL & ~INFO_CREDITS);",
                &ini,
                &[],
                "",
            );
        }
        Some(Immediate::Modules) => {
            return run_snippet(
                &modules_snippet(),
                &ini,
                &["Standard input code".to_string()],
                "Standard input code",
            );
        }
        _ => {}
    }

    // --- scan C (do_cli pass 2) ---
    let c = match scan_c(&argv) {
        Ok(c) => c,
        Err(rc) => return rc,
    };

    // -S short-circuits every pass-2 mode: the server starts and
    // the -r/-l/--rf/... is ignored (probed on the oracle). The
    // positional (or -f) arg is the router.
    if let Some(addr) = &a.server_addr {
        let router = c
            .script_file
            .clone()
            .or_else(|| {
                if !c.ended_by_dashdash && !c.positionals.is_empty() {
                    Some(c.positionals[0].clone())
                } else {
                    None
                }
            });
        let root = a.doc_root.clone().unwrap_or_else(|| {
            std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| ".".to_string())
        });
        let rc = cli_server::run_server(cli_server::ServerConfig {
            doc_root: root,
            bind_addr: addr.clone(),
            router,
            ini,
        });
        return ExitCode::from(rc as u8);
    }

    // Round 72: param_error (C's PUTS + exit 1) is do_cli's, not
    // main's — C's getopt loop that sets it runs inside do_cli,
    // after php_module_startup in main (sapi/cli/php_cli.c:854),
    // so the startup warnings precede the message, and under -S
    // it never prints at all (do_cli_server runs instead — the
    // old check sat before the -S branch, so `-S ... -r x -r y`
    // errored instead of serving, probed). Run the startup
    // sequence first; a startup bailout (rc 1, e.g. a removed
    // directive) returns at once with no param message, like C
    // (module startup fails before do_cli runs). The loop below
    // CONTINUES after a param_error — a later error overwrites it
    // (probed: `-a -r x -r y` -> "You can use -r only once.",
    // `-r x -r y -a` -> the -a message).
    // Round 77: the param_error does NOT return — C's `goto err`
    // (php_cli.c:854-857) falls to `out:`, where the --num_repeats
    // check (1193-1196) fires: with --repeat N the dispatch
    // re-runs N-1 more times with the leftover getopt state (mode
    // LINT lints stdin, -r/-f/-B re-run, -s highlights stdin),
    // and the exit status stays 1 unless a repeat iteration sets
    // a different non-zero code (a lint failure -> 255). No
    // "Executing for the first time..." marker — the first
    // "iteration" never dispatched, so the marker that C prints
    // at do_cli entry (before the param check) never fires either;
    // "Finished execution, repeating..." prints before each
    // repeat iteration. startup_done is set here so the repeat
    // iterations' open-failed arms don't re-run startup.
    // Round 72: shared with the open-failed arms below (see
    // startup_then_open_failed) and the pre-check before the
    // --repeat markers.
    let startup_done = std::cell::Cell::new(false);
    let mut param_failed = false;
    let mut rc = ExitCode::SUCCESS;
    if let Some(msg) = &c.param_error {
        if run_module_startup(&ini, &["Standard input code".to_string()]) == ExitCode::from(1)
        {
            return ExitCode::from(1);
        }
        startup_done.set(true);
        print!("{msg}");
        let _ = std::io::stdout().flush();
        rc = ExitCode::from(1);
        param_failed = true;
    }

    // --- pass-2 mode dispatch ---
    // Round 32: --repeat re-runs the whole dispatch with a fresh
    // request per iteration (C's do_repeat, php_cli.c:884/1193):
    // "Executing for the first time...\n" once before the first
    // run (num_repeats > 1), "Finished execution, repeating...\n"
    // before each later run. The immediates (-i/-v/-m) and -S
    // already returned above, so they never repeat — like C, where
    // main's pass-1 handles -i/-v/-m before do_cli and the server
    // blocks. atoi<=0 runs once: C loops forever there (num_repeats
    // goes negative and never hits 0), deliberately not reproduced
    // (same precedent as `php -l -- <arg>`).
    // Round 72: shared with the open-failed arms below (see
    // startup_then_open_failed) and the pre-check before the
    // --repeat markers.
    let run_once = || -> ExitCode {
        // Round 542: C prints the interactive banner whenever
        // -a was accepted, even when a later -l/-s/--rf/-R mode
        // wins the dispatch (php_cli.c:874-877, probed). The
        // Standard+interactive arm prints it inside the harness
        // request (after startup warnings); here it precedes the
        // mode dispatch.
        if c.interactive && c.mode != Mode::Standard {
            print!("Interactive shell\n\n");
            let _ = std::io::stdout().flush();
        }
        match c.mode.clone() {
        Mode::CliDirect => {
            // -H zeroes the -r code (a pointer into argv) before
            // the dispatch: the code runs empty (no output, rc 0).
            let code = if c.hide_argv {
                String::new()
            } else {
                c.exec_direct.clone().unwrap_or_default()
            };
            // Round 77: -f opens FIRST in do_repeat (php_cli.c:884),
            // before the mode switch — a missing file fails before
            // the -r code runs, and an existing file supplies
            // php_self/argv[0] (and SCRIPT_FILENAME, via the
            // harness's argv[0] fallback) while the -r code still
            // runs (probed: `-f file.php -r '...'` runs the -r
            // code with $argv[0]/PHP_SELF/SCRIPT_FILENAME all the
            // file path, __FILE__ still "Command line code").
            // Under -H the file path is a pointer into argv, so it
            // is zeroed like the -r code (same idiom as the -F
            // arm below).
            let mut argv = vec![match &c.script_file {
                Some(f) if !c.hide_argv => f.clone(),
                Some(_) => String::new(),
                None => "Standard input code".to_string(),
            }];
            argv.extend_from_slice(&c.positionals);
            if let Some(f) = &c.script_file {
                if read_script_file_bytes(f).is_err() {
                    return startup_then_open_failed(&ini, &argv, f, &startup_done);
                }
            }
            // Round 88: no `<?php ` wrap — the raw code compiles
            // AFTER_OPEN_TAG (see raw_code), so a leading `<?php`
            // is a parse error here as on the oracle (round 69),
            // and `__COMPILER_HALT_OFFSET__` is no longer shifted
            // by the 6-byte wrap.
            let raw = raw_code(&code);
            // Round 33: the -r compile filename is "Command line
            // code" (C's zend_eval_string call, php_cli.c) while
            // php_self/argv[0] stay "Standard input code" (probed:
            // oracle -r __FILE__ is "Command line code", parse
            // errors name it, but $argv[0]/PHP_SELF are "Standard
            // input code"). The filename arg only drives the
            // compile filename (and the magic-literal
            // SCRIPT_FILENAME rule, which maps it to "").
            run_snippet_raw(raw, &ini, &argv, "Command line code")
        }
        Mode::ProcessStdin => {
            // Round 32: -B/-R/-F/-E. -H zeroes the -B/-R/-E code
            // strings (pointers into argv) before the dispatch, so
            // they run empty — like -r (php_cli.c:945). The -F file
            // is NOT zeroed (opened before the zeroing); C opens it
            // at startup (cli_seek_file_begin, php_cli.c:897), so a
            // missing file is "Could not open input file" even with
            // empty stdin, while a parse error only surfaces per
            // line (both probed). The harness reads stdin line by
            // line inside one request. The -B/-R/-E code is raw
            // (round 88: compiled AFTER_OPEN_TAG like -r, no
            // `<?php ` wrap); the -F file is not (C executes it as
            // a file, so a file without `<?php` is inline HTML
            // there too).
            let begin = c
                .exec_begin
                .as_deref()
                .map(|s| raw_code(if c.hide_argv { "" } else { s }));
            let run = c
                .exec_run
                .as_deref()
                .map(|s| raw_code(if c.hide_argv { "" } else { s }));
            let end = c
                .exec_end
                .as_deref()
                .map(|s| raw_code(if c.hide_argv { "" } else { s }));
            // Round 77: with no -F, a -f file IS the per-line file
            // (C's `exec_run || script_file` check, php_cli.c:997 —
            // probed: `-f file -B code` runs the file once per
            // stdin line, `-f file -E code` the same, while `-R`
            // ignores it because exec_run is set). -F wins when
            // both are set (C's -F case overwrites script_file).
            let eff_file = c.process_file.as_ref().or(c.script_file.as_ref());
            let file_code = match eff_file {
                Some(f) => match read_script_file_bytes(f) {
                    Ok(bytes) => Some((f.clone(), String::from_utf8_lossy(&bytes).into_owned())),
                    Err(_) => {
                        return startup_then_open_failed(&ini, &[f.clone()], f, &startup_done)
                    }
                },
                None => None,
            };
            // Round 33: C's php_self/script_filename for -F is the
            // -F file (do_cli opens it via cli_seek_file_begin);
            // without -F, php_self is the "Standard input code"
            // literal. Under -H the file path is a pointer into
            // argv, so it is zeroed like -r code (round 31); the
            // literal survives.
            let mut argv = vec![match eff_file {
                Some(f) if !c.hide_argv => f.clone(),
                Some(_) => String::new(),
                None => "Standard input code".to_string(),
            }];
            argv.extend_from_slice(&c.positionals);
            let (_out, rc) = unsafe {
                harness::process_stdin(
                    begin.as_deref(),
                    run.as_deref(),
                    file_code.as_ref().map(|(p, s)| (p.as_str(), s.as_str())),
                    end.as_deref(),
                    &ini_refs(&ini),
                    &argv,
                )
            };
            ExitCode::from(rc as u8)
        }
        Mode::Lint => {
            let sources = lint_sources(
                &c.script_file,
                &c.positionals,
                c.ended_by_dashdash,
                c.hide_argv,
            );
            let mut argv = vec![];
            if !c.ended_by_dashdash && !c.positionals.is_empty() {
                argv = c.positionals.clone();
            } else {
                argv.push("Standard input code".to_string());
                argv.extend_from_slice(&c.positionals);
            }
            let (_out, rc) =
                unsafe { harness::lint_sources(&sources, &ini_refs(&ini), &argv) };
            ExitCode::from(rc as u8)
        }
        Mode::Highlight => {
            let (file, argv) =
                mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            match file {
                Some(f) => {
                    if std::fs::File::open(&f).is_err() {
                        return startup_then_open_failed(&ini, &argv, &f, &startup_done);
                    }
                    if std::fs::metadata(&f).map(|m| m.is_dir()).unwrap_or(false) {
                        // Round 52: a directory is an empty script
                        // for C's -s (cli_seek_file_begin fopen +
                        // open_file_for_scanning reads 0 bytes, so
                        // the oracle prints the empty highlight).
                        // The translated highlight_file() goes
                        // through the PHP stream wrapper, whose open
                        // fails on a directory — highlight an empty
                        // temp file instead (same idiom as the stdin
                        // arm below). The display filename stays the
                        // directory path.
                        return run_sw_on_temp_bytes(&[], true, &ini, &argv, &f);
                    }
                    run_snippet(&highlight_snippet(Some(&f), None), &ini, &argv, &f)
                }
                None => {
                    // Round 40: no string form of highlight_string
                    // survives non-UTF-8 bytes (read_to_string
                    // truncates, from_utf8_lossy mangles) — write
                    // stdin to a temp file and highlight that,
                    // the same idiom as the Strip arm below. The
                    // oracle's -s output is identical for stdin
                    // and file with the same bytes (probed).
                    let bytes = read_stdin_bytes();
                    let tmp = std::env::temp_dir().join(format!(
                        "php-c2rust-highlight-{}.php",
                        std::process::id()
                    ));
                    let path = tmp.to_string_lossy().into_owned();
                    if std::fs::write(&tmp, &bytes).is_err() {
                        return open_failed("Standard input code");
                    }
                    let mut argv = vec!["Standard input code".to_string()];
                    argv.extend_from_slice(&c.positionals);
                    let rc = run_snippet(
                        &highlight_snippet(Some(&path), None),
                        &ini,
                        &argv,
                        "Standard input code",
                    );
                    let _ = std::fs::remove_file(&tmp);
                    rc
                }
            }
        }
        Mode::Strip => {
            let (file, argv) =
                mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            match file {
                Some(f) => {
                    if std::fs::File::open(&f).is_err() {
                        return startup_then_open_failed(&ini, &argv, &f, &startup_done);
                    }
                    if std::fs::metadata(&f).map(|m| m.is_dir()).unwrap_or(false) {
                        // Round 52: a directory is an empty script
                        // for C's -w (fopen + open_file_for_scanning
                        // reads 0 bytes, so the oracle prints
                        // nothing). The translated
                        // php_strip_whitespace() goes through the PHP
                        // stream wrapper, whose open fails on a
                        // directory — strip an empty temp file
                        // instead (same idiom as the stdin arm
                        // below). The display filename stays the
                        // directory path.
                        return run_sw_on_temp_bytes(&[], false, &ini, &argv, &f);
                    }
                    run_snippet(&strip_snippet(&f), &ini, &argv, &f)
                }
                None => {
                    // No string form of php_strip_whitespace:
                    // write stdin to a temp file and strip that.
                    // Round 40: raw bytes — the old read_to_string
                    // truncated non-UTF-8 stdin at the first bad
                    // byte (an EUC-JP stdin script stripped to
                    // nothing).
                    let bytes = read_stdin_bytes();
                    let tmp = std::env::temp_dir()
                        .join(format!("php-c2rust-strip-{}.php", std::process::id()));
                    let path = tmp.to_string_lossy().into_owned();
                    if std::fs::write(&tmp, &bytes).is_err() {
                        return open_failed("Standard input code");
                    }
                    let mut argv = vec!["Standard input code".to_string()];
                    argv.extend_from_slice(&c.positionals);
                    let rc = run_snippet(&strip_snippet(&path), &ini, &argv, "Standard input code");
                    let _ = std::fs::remove_file(&tmp);
                    rc
                }
            }
        }
        Mode::Reflection(kind, what) => {
            // Round 41: C's do_cli never calls
            // cli_register_file_handles() in the reflection arms
            // (php_cli.c:1041-1130), so --re Core must not list
            // STDIN/STDOUT/STDERR. Set before the --ri main early
            // return too: it also runs request_startup (via
            // print_ini_entries_main), and the flag is read there.
            { harness::set_reflection_mode(true) };
            // -H zeroes the reflection name (a pointer into argv)
            // before the dispatch: `--rf` becomes "Function ()
            // does not exist", `--ri` becomes "Extension ''
            // not present." (the "main" branch does not fire for
            // the empty name).
            let what = if c.hide_argv { String::new() } else { what };
            let (file, argv) =
                mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            if let Some(f) = &file {
                // C opens the positional file first (do_cli
                // cli_seek_file_begin) and the mode never runs if
                // it cannot be opened.
                if std::fs::File::open(f).is_err() {
                    return startup_then_open_failed(&ini, &argv, f, &startup_done);
                }
            }
            let filename = file.clone().unwrap_or_else(|| "Standard input code".to_string());
            // --ri main (exactly, case-sensitive) prints the
            // module-0 ini table, not an extension (php_cli.c:
            // the display_ini_entries(NULL) branch).
            if kind == ReflKind::ExtInfo && what == "main" {
                let (_out, rc) =
                    unsafe { harness::print_ini_entries_main(&ini_refs(&ini), &argv) };
                return ExitCode::from(rc as u8);
            }
            run_snippet(&reflection_snippet(kind, &what), &ini, &argv, &filename)
        }
        Mode::ShowIniConfig => {
            let (file, argv) =
                mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            if let Some(f) = &file {
                if std::fs::File::open(f).is_err() {
                    return startup_then_open_failed(&ini, &argv, f, &startup_done);
                }
            }
            let filename = file.clone().unwrap_or_else(|| "Standard input code".to_string());
            run_snippet(&ini_config_snippet(a.no_ini), &ini, &argv, &filename)
        }
        Mode::ShowIniDiff => {
            let (file, argv) =
                mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            if let Some(f) = &file {
                if std::fs::File::open(f).is_err() {
                    return startup_then_open_failed(&ini, &argv, f, &startup_done);
                }
            }
            let (_out, rc) = unsafe { harness::print_ini_diff(&ini_refs(&ini), &argv) };
            ExitCode::from(rc as u8)
        }
        Mode::Standard => {
            let (file, argv) =
                mode_file(&c.script_file, &c.positionals, c.ended_by_dashdash);
            if c.interactive {
                // Round 542: -a shell (php_cli.c:959-960). A file
                // is opened (missing -> banner, then Could not
                // open, rc 1, probed) but never executed; php_self
                // is the file, else "Standard input code".
                if let Some(f) = &file {
                    if read_script_file_bytes(f).is_err() {
                        if !startup_done.get() {
                            startup_done.set(true);
                            if run_module_startup(&ini, &argv) == ExitCode::from(1) {
                                return ExitCode::from(1);
                            }
                        }
                        print!("Interactive shell\n\n");
                        let _ = std::io::stdout().flush();
                        return open_failed(f);
                    }
                }
                let filename = file
                    .clone()
                    .unwrap_or_else(|| "Standard input code".to_string());
                let argv = if file.is_some() {
                    argv
                } else {
                    let mut argv = vec!["Standard input code".to_string()];
                    argv.extend_from_slice(&c.positionals);
                    argv
                };
                let (_out, rc) = unsafe {
                    harness::run_interactive_shell(&filename, &ini_refs(&ini), &argv)
                };
                return ExitCode::from(rc as u8);
            }
            match file {
                Some(f) => {
                    let code = match read_script_file_bytes(&f) {
                        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
                        Err(_) => {
                            return startup_then_open_failed(&ini, &argv, &f, &startup_done)
                        }
                    };
                    run_snippet_file(&code, &ini, &argv, &f)
                }
                None => {
                    // Round 40: stdin scripts compile through
                    // zend_compile_file.get() on the raw bytes (see
                    // harness::run_script_stdin), the path C's
                    // do_cli takes — not compile_string.
                    let bytes = read_stdin_bytes();
                    let mut argv = vec!["Standard input code".to_string()];
                    argv.extend_from_slice(&c.positionals);
                    let (_out, rc) = unsafe {
                        harness::run_script_stdin(&bytes, &ini_refs(&ini), &argv)
                    };
                    ExitCode::from(rc as u8)
                }
            }
        }
        }
    };
    let repeats = c.num_repeats.max(1);
    // Round 72: when the input file is already known missing,
    // run module startup HERE, before the --repeat markers — C
    // prints the startup warnings before "Executing for the first
    // time..." (module startup is in main, the markers in do_cli).
    // A startup bailout (rc 1) returns at once with no open
    // failure, like C; anything else continues to the loop, which
    // reports the open failure once per iteration. Skipped on the
    // param_error path (round 77): startup already ran in the
    // param block, and the repeat iterations report the open
    // failure themselves.
    if !param_failed {
        if let Some(f) = pending_missing_file(&c) {
            startup_done.set(true);
            if run_module_startup(&ini, &[f]) == ExitCode::from(1) {
                return ExitCode::from(1);
            }
        }
    }
    if repeats > 1 && !param_failed {
        print!("Executing for the first time...\n");
        let _ = std::io::stdout().flush();
    }
    // Round 77: the exit status is STICKY across repeats, like
    // C's EG(exit_status) (never reset by a later success): the
    // final rc is the last non-zero iteration rc, or the param
    // error's 1 when every repeat iteration succeeds. The plain
    // `rc = run_once()` overwrite lost a failure whenever a later
    // iteration succeeded — visible only when the input is stdin
    // (consumed in iteration 1, empty in iteration 2): `-l
    // --repeat 2` with bad piped code is 255 on the oracle, was
    // 0 here. On the param_error path the loop runs repeats-1
    // iterations (the first "iteration" never dispatched) with
    // "Finished execution, repeating..." before each.
    let iters = if param_failed {
        repeats.saturating_sub(1)
    } else {
        repeats
    };
    for i in 0..iters {
        if i > 0 || param_failed {
            print!("Finished execution, repeating...\n");
            let _ = std::io::stdout().flush();
        }
        let iter_rc = run_once();
        if iter_rc != ExitCode::SUCCESS {
            rc = iter_rc;
        }
    }
    rc
}