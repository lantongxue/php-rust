#!/usr/bin/env python3
"""Minimal .phpt runner for php-c2rust (round 15 scaffolding).

Runs .phpt files against the C oracle (~/workspace/php-src/sapi/cli/php)
and, when --rust-cmd is given, against a Rust CLI binary built from the
harness (round-16 job: extract request_startup/run_script from
tests/test_zend_language_scanner.rs into src/harness.rs + src/bin/php.rs;
this runner already speaks the interface: `rust-cmd <file.php>` must
print the script's output on stdout and exit 0).

Supported sections: --TEST--, --SKIPIF--, --FILE--, --EXPECT--,
--EXPECTF--, --EXPECTREGEX--, --INI--, --EXTENSIONS--, --ENV--.
Unsupported sections cause a skip with a reason (recorded, not hidden).

Usage:
  python3 tools/run-phpt.py [--limit N] [--ext hash,pcre,...]
      [--oracle PATH] [--rust-cmd CMD] [--verbose]

Exit code 0 means the runner itself ran; per-test results are in the
report (and --json-out when given).
"""

import argparse
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PHP_SRC = os.path.join(os.path.dirname(ROOT), "php-src")
DEFAULT_ORACLE = os.path.join(PHP_SRC, "sapi", "cli", "php")

# extension -> directory holding its .phpt files (recursive)
EXT_DIRS = {
    "hash": "ext/hash/tests",
    "pcre": "ext/pcre/tests",
    "random": "ext/random/tests",
    "spl": "ext/spl/tests",
    "reflection": "ext/reflection/tests",
    "standard": "ext/standard/tests",
    "date": "ext/date/tests",
    "json": "ext/json/tests",
    # Round 20: mysqli/pdo_mysql (the oracle build has both; most of
    # their tests need a live MySQL server and skip via --SKIPIF--).
    "mysqli": "ext/mysqli/tests",
    "pdo_mysql": "ext/pdo_mysql/tests",
    # Round 21: pdo_sqlite (oracle rebuilt with --with-pdo-sqlite;
    # sqlite3 3.45.1 system lib; most tests run against :memory:).
    "pdo_sqlite": "ext/pdo_sqlite/tests",
    # Round 36: sqlite3 + mbstring (oracle rebuilt with
    # --with-sqlite3 --enable-mbstring; oniguruma 6.9.9 system lib).
    "sqlite3": "ext/sqlite3/tests",
    "mbstring": "ext/mbstring/tests",
}


def parse_phpt(path):
    """Split a .phpt file into {section: body} (bodies keep raw text).
    Round 26: newline='' — the default universal-newlines mode turns
    lone CR bytes into LF, which corrupts sections that embed real
    CRs: auto_detect_line_endings_1's --EXPECT-- has a real CR after
    fooBar1 (var_dump prints the raw string bytes), and its --STDIN--
    feeds real CRs. splitlines(keepends=True) + join below is still
    byte-faithful for \\r / \\n / \\r\\n mixes, and match_expect
    normalizes \\r\\n on both sides."""
    with open(path, encoding="utf-8", errors="replace", newline="") as f:
        text = f.read()
    sections = {}
    current = None
    buf = []
    for line in text.splitlines(keepends=True):
        m = re.match(r"^--([A-Z_]+)--\s*$", line.strip())
        if m:
            if current is not None:
                sections[current] = "".join(buf)
            current = m.group(1)
            buf = []
        else:
            buf.append(line)
    if current is not None:
        sections[current] = "".join(buf)
    return sections


def expectf_to_regex(expectf):
    """Convert an --EXPECTF-- body to a regex (run-tests.php rules)."""
    out = []
    i = 0
    n = len(expectf)
    while i < n:
        c = expectf[i]
        if c == "%" and i + 1 < n:
            spec = expectf[i + 1]
            if spec == "e":
                out.append(re.escape(os.sep))
            elif spec == "s":
                out.append(r"[^\r\n]+")
            elif spec == "S":
                out.append(r"[^\r\n]*")
            elif spec == "a":
                out.append(r".+")
            elif spec == "A":
                out.append(r".*")
            elif spec == "w":
                out.append(r"\s*")
            elif spec == "i":
                out.append(r"[+-]?\d+")
            elif spec == "d":
                out.append(r"\d+")
            elif spec == "x":
                out.append(r"[0-9a-fA-F]+")
            elif spec == "f":
                out.append(r"[+-]?(\d+(\.\d*)?|\.\d+)([eE][+-]?\d+)?")
            elif spec == "c":
                out.append(r".")
            elif spec == "0":
                # Round 26: run-tests.php maps %0 to a NUL byte
                # (run-tests.php:2909: '%0' => '\x00'); the 27 gh22905
                # tests use it for NUL bytes in Reflection error
                # messages. The old fall-through escaped it as the
                # literal "%0", which can never match.
                out.append(r"\x00")
            elif spec == "%":
                out.append(r"%")
            elif spec == "r":
                j = expectf.find("%r", i + 2)
                if j == -1:
                    out.append(re.escape("%r"))
                    i += 2
                    continue
                out.append(expectf[i + 2 : j])
                i = j + 2
                continue
            else:
                out.append(re.escape("%" + spec))
            i += 2
        else:
            out.append(re.escape(c))
            i += 1
    return "".join(out)


def match_expect(sections, output):
    """Compare output against the expectation section, mirroring
    run-tests.php: CRLF -> LF, trim both sides, EXPECTF converted
    to a regex anchored ^...$ with DOTALL."""
    out = output.replace("\r\n", "\n").strip()
    if "EXPECT" in sections:
        want = sections["EXPECT"].replace("\r\n", "\n").strip()
        return (out == want, "EXPECT")
    if "EXPECTF" in sections:
        want = sections["EXPECTF"].replace("\r\n", "\n").strip()
        rx = expectf_to_regex(want)
        return (re.match(rx + r"\Z", out, re.DOTALL) is not None, "EXPECTF")
    if "EXPECTREGEX" in sections:
        want = sections["EXPECTREGEX"].strip()
        try:
            return (re.search(want, out, re.DOTALL) is not None, "EXPECTREGEX")
        except re.error:
            return (False, "EXPECTREGEX(bad-regex)")
    return (False, "NO-EXPECT")


def extract_stdin_raw(path):
    """Raw bytes of the --STDIN-- section, if any (run-tests.php feeds
    it to the test process verbatim). parse_phpt reads the file in
    text mode with universal newlines, which would turn the section's
    real CR bytes into LF (auto_detect_line_endings_1 feeds
    fooBar1\\rfooBar2\\rfooBar3 and expects fgets to return the \\r
    lines) — so re-read the file as bytes and slice the section out.
    Returns None when the test has no --STDIN-- section."""
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError:
        return None
    m = re.search(rb"(?ms)^--STDIN--\r?\n(.*?)^--[A-Z_]+--", data)
    if m:
        return m.group(1)
    m = re.search(rb"(?ms)^--STDIN--\r?\n(.*)\Z", data)
    return m.group(1) if m else None


def extract_file_raw(path):
    """Raw bytes of the --FILE-- section, if any. parse_phpt reads the
    file as UTF-8 with errors="replace", so non-UTF-8 bytes in
    --FILE-- (mbstring zend_multibyte-01/-04/-08, bug26639,
    casefold, mb_ereg*, mb_output_handler_*, mb_send_mail*,
    simpletest) become U+FFFD before either binary sees them — the
    oracle itself then fails zend_multibyte-04 under the runner
    (its EXPECT is the CP932 conversion of the raw bytes). Re-read
    the file as bytes and slice the section out, like
    extract_stdin_raw does for --STDIN--. Returns None when the test
    has no --FILE-- section."""
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError:
        return None
    m = re.search(rb"(?ms)^--FILE--\r?\n(.*?)^--[A-Z_]+--", data)
    if m:
        return m.group(1)
    m = re.search(rb"(?ms)^--FILE--\r?\n(.*)\Z", data)
    return m.group(1) if m else None


def run_php(cmd, code_path, ini, env_extra, stdin_data=None):
    """Run one PHP file; returns (exit_code, merged stdout+stderr).

    A timeout kills the child and returns (-1, partial output +
    a marker) instead of raising: a hanging test must not kill
    the whole run (round 17: the oracle itself hung 60s on
    streams/proc_open_bug60120, which crashed the first full run
    and lost all progress). TEST_PHP_EXECUTABLE(_ESCAPED) is set
    per side, like run-tests.php does: 36 tests in these suites
    spawn the executable under test (proc_open etc.), and without
    it they build an empty command and hang.
    """
    args = cmd + ["-d", "display_errors=1", "-d", "error_reporting=E_ALL",
                  "-d", "log_errors=0"]
    for k, v in ini.items():
        args += ["-d", f"{k}={v}"]
    args.append(code_path)
    env = dict(os.environ)
    env.update(env_extra)
    env["TEST_PHP_EXECUTABLE"] = cmd[0]
    env["TEST_PHP_EXECUTABLE_ESCAPED"] = shlex.quote(cmd[0])
    # Round 27: drop empty-valued env vars, mirroring run-tests.php.
    # Every test runs through proc_open there, and PHP's
    # php_array_to_envp (ext/standard/proc_open.c:188-194) SKIPS
    # environment entries whose value is an empty string
    # (run-tests.php:2761: "proc_open does not pass empty env
    # vars"), so a --ENV-- line like `emptyval=` never reaches
    # the child. subprocess.run passes empty values through, so
    # parse_ini_basic saw emptyval="" (set-but-empty) and
    # `${emptyval:-foo}` resolved to "" instead of the fallback
    # "foo" — the only difference between the two binaries' output
    # and EXPECT. Only one test in the 11 extensions assigns an
    # empty --ENV-- value, so the blast radius is exactly it.
    env = {k: v for k, v in env.items() if v != ""}
    try:
        # Round 26: feed the test's --STDIN-- section verbatim
        # (run-tests.php:2471,2720-2722). subprocess.run(input=...)
        # auto-pipes stdin, and passing stdin=PIPE alongside input
        # raises ValueError — so stdin is only set explicitly for
        # the empty-pipe case. Round 19: a pipe stdin, not the
        # inherited one: a backgrounded runner hands the child
        # /dev/null (seekable), which makes
        # file_get_contents_error001 fail on BOTH sides; a pipe
        # matches a foreground run.
        kwargs = dict(stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                      env=env, timeout=60)
        if stdin_data is None:
            kwargs["stdin"] = subprocess.PIPE
        else:
            kwargs["input"] = stdin_data
        p = subprocess.run(args, **kwargs)
        return p.returncode, p.stdout.decode("utf-8", errors="replace")
    except subprocess.TimeoutExpired as e:
        out = (e.output or b"").decode("utf-8", errors="replace")
        return -1, out + "\n[TIMEOUT after 60s]"


def parse_ini(body):
    ini = {}
    for line in body.splitlines():
        line = line.strip()
        if not line or line.startswith(";") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        ini[k.strip()] = v.strip()
    return ini


def parse_env(body):
    env = {}
    for line in body.splitlines():
        line = line.strip()
        if not line or "=" not in line:
            continue
        k, v = line.split("=", 1)
        env[k.strip()] = v.strip()
    return env


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--limit", type=int, default=20,
                    help="max .phpt files per extension (default 20)")
    ap.add_argument("--offset", type=int, default=0,
                    help="skip this many .phpt files per extension "
                         "(with --limit, runs a slice: chunking a big "
                         "suite across parallel runner processes)")
    ap.add_argument("--ext", default=",".join(EXT_DIRS),
                    help="comma-separated extensions to trial")
    ap.add_argument("--oracle", default=DEFAULT_ORACLE)
    ap.add_argument("--rust-cmd", default=None,
                    help="Rust CLI to compare against, e.g. "
                         "'/path/to/php-rs-cli'; invoked as CMD <file.php>")
    ap.add_argument("--json-out", default=None)
    ap.add_argument("--verbose", action="store_true")
    args = ap.parse_args()

    if not os.path.exists(args.oracle):
        print(f"oracle not found: {args.oracle}", file=sys.stderr)
        return 2
    # Round 19: resolve both executables to absolute paths. A relative
    # --rust-cmd leaks into TEST_PHP_EXECUTABLE(_ESCAPED) and PHP_BINARY,
    # and tests that spawn the executable from another directory
    # (bug46024: proc_open from the test dir; php_cli_server.inc from
    # its docroot) fail with "not found" / posix_spawn ENOENT — the
    # oracle side is always absolute, so the Rust side must be too.
    args.oracle = os.path.abspath(args.oracle)
    if args.rust_cmd:
        parts = args.rust_cmd.split()
        parts[0] = os.path.abspath(parts[0])
        args.rust_cmd = " ".join(shlex.quote(p) for p in parts)

    # Which extensions are available in the oracle (for --EXTENSIONS--).
    p = subprocess.run([args.oracle, "-m"], capture_output=True, text=True)
    loaded = {l.strip().lower() for l in p.stdout.splitlines()}

    report = {}
    grand = {"total": 0, "oracle_pass": 0, "oracle_fail": 0, "skip": 0,
             "rust_pass": 0, "rust_fail": 0, "rust_notrun": 0}
    failures = []

    for ext in [e.strip() for e in args.ext.split(",") if e.strip()]:
        if ext not in EXT_DIRS:
            print(f"unknown extension: {ext}", file=sys.stderr)
            continue
        d = os.path.join(PHP_SRC, EXT_DIRS[ext])
        files = sorted(
            os.path.join(dp, f)
            for dp, _, fs in os.walk(d)
            for f in fs
            if f.endswith(".phpt")
        )[args.offset: args.offset + args.limit]
        stats = {"total": 0, "oracle_pass": 0, "oracle_fail": 0, "skip": 0,
                 "rust_pass": 0, "rust_fail": 0, "rust_notrun": 0}
        for path in files:
            stats["total"] += 1
            grand["total"] += 1
            rel = os.path.relpath(path, PHP_SRC)
            try:
                sections = parse_phpt(path)
            except OSError as e:
                stats["skip"] += 1
                grand["skip"] += 1
                failures.append((rel, "parse-error", str(e)))
                continue
            if "FILE" not in sections:
                stats["skip"] += 1
                grand["skip"] += 1
                failures.append((rel, "skip", "no --FILE--"))
                continue
            # --EXTENSIONS--: skip when the oracle lacks it.
            if "EXTENSIONS" in sections:
                need = {w.strip().lower()
                        for w in sections["EXTENSIONS"].replace(",", " ").split()}
                if not need <= loaded:
                    stats["skip"] += 1
                    grand["skip"] += 1
                    if args.verbose:
                        print(f"SKIP {rel} (needs {sorted(need - loaded)})")
                    continue
            # Round 26: run-tests.php replaces {PWD} with the test
            # file's directory in --INI-- and --ENV--
            # (run-tests.php:2015,2091). Without it the oracle fails
            # the 9 get_browser tests with "Cannot open
            # {PWD}/browscap.ini" and the mysqli local-infile tests
            # point at a literal {PWD} dir. {MAIL:...} is NOT expanded
            # here — that is run-tests.php's mail-capture machinery
            # (line 2094), out of scope; gh7875 passes either way.
            ini = parse_ini(sections.get("INI", "").replace(
                "{PWD}", os.path.dirname(path)))
            env_extra = parse_env(sections.get("ENV", "").replace(
                "{PWD}", os.path.dirname(path)))
            # Round 26: feed the test's --STDIN-- section verbatim
            # (see extract_stdin_raw); None keeps the empty pipe.
            stdin_data = extract_stdin_raw(path) \
                if "STDIN" in sections else None
            # run-tests.php runs the test in place (as <stem>.php next
            # to the .phpt): expectations embed the stem ("%s002.php"),
            # reflection prints it in @@ lines, and relative requires
            # (sort/data.inc, ../engines.inc) only resolve from the
            # test's own directory. Mirror that: a transient file in
            # the .phpt's directory, deleted right after the run
            # (finally block); the name carries the pid so concurrent
            # runs cannot collide. No tracked php-src file is touched.
            stem = os.path.splitext(os.path.basename(path))[0]
            test_dir = os.path.dirname(path)
            code_path = os.path.join(
                test_dir, f".run-phpt-{os.getpid()}-{stem}.php")
            skip_path = os.path.join(
                test_dir, f".run-phpt-{os.getpid()}-{stem}.skip.php")
            # Round 37: write the test file as raw bytes (see
            # extract_file_raw) — the text-mode write would mangle
            # non-UTF-8 --FILE-- bytes into U+FFFD.
            file_bytes = extract_file_raw(path)
            if file_bytes is None:
                file_bytes = sections["FILE"].encode("utf-8")
            with open(code_path, "wb") as tf:
                tf.write(file_bytes)
            # Round 17: snapshot the test dir so test-created files
            # (e.g. a mkdir'd directory) can be removed before the
            # Rust run and after it — otherwise the oracle run leaves
            # them behind and the Rust run warns "File exists" (8x in
            # the round-17 baseline: spl DirectoryIterator tests and
            # standard file tests). run-tests.php runs each test in a
            # fresh copy; in-place execution has to clean up itself.
            try:
                dir_before = set(os.listdir(test_dir))
            except OSError:
                dir_before = set()

            def clean_created():
                try:
                    for name in os.listdir(test_dir):
                        if name in dir_before:
                            continue
                        if name in (os.path.basename(code_path),
                                    os.path.basename(skip_path)):
                            continue
                        target = os.path.join(test_dir, name)
                        if os.path.isdir(target) and not os.path.islink(target):
                            shutil.rmtree(target, ignore_errors=True)
                        else:
                            try:
                                os.unlink(target)
                            except OSError:
                                pass
                except OSError:
                    pass

            clean_path = os.path.join(
                test_dir, f".run-phpt-{os.getpid()}-{stem}.clean.php")

            def run_clean(cmd):
                # Round 21: run the test's --CLEAN-- section, like
                # run-tests.php does. Without it the oracle run's
                # mkdir'd dirs survive and the Rust run warns
                # "File exists" (9 rust-only failures in the
                # round-21 baseline: standard file tests + spl
                # DirectoryIterator/bug51068). Output is discarded;
                # a failing CLEAN must not fail the run.
                if "CLEAN" not in sections:
                    return
                try:
                    with open(clean_path, "w") as cf:
                        cf.write(sections["CLEAN"])
                    run_php(cmd, clean_path, ini, env_extra)
                except OSError:
                    pass

            # Round 21: the test runs with the runner's CWD, so
            # relative-path files (mkdir, fopen) land there, not in
            # test_dir — clean_created() never sees them. Snapshot
            # the CWD too and clean what the test created there.
            try:
                cwd_before = set(os.listdir(os.getcwd()))
            except OSError:
                cwd_before = set()

            def clean_cwd():
                try:
                    for name in os.listdir(os.getcwd()):
                        if name in cwd_before:
                            continue
                        target = os.path.join(os.getcwd(), name)
                        if os.path.isdir(target) and not os.path.islink(target):
                            shutil.rmtree(target, ignore_errors=True)
                        else:
                            try:
                                os.unlink(target)
                            except OSError:
                                pass
                except OSError:
                    pass

            try:
                # --SKIPIF--: run through the oracle; "skip ..." skips.
                if "SKIPIF" in sections:
                    with open(skip_path, "w") as sf:
                        sf.write(sections["SKIPIF"])
                    rc, out = run_php([args.oracle], skip_path, ini, env_extra)
                    if out.lstrip().lower().startswith("skip"):
                        stats["skip"] += 1
                        grand["skip"] += 1
                        if args.verbose:
                            print(f"SKIP {rel} ({out.strip().splitlines()[0][:80]})")
                        continue
                # Round 21: pre-clean too. Stale artifacts from
                # earlier rounds survive in test_dir forever because
                # clean_created() snapshots them into dir_before
                # (immortal junk): the oracle run then trips over
                # them ("File exists" on its first fopen/mkdir) while
                # the Rust run passes only because the post-oracle
                # CLEAN removed them (43 oracle-only failures in the
                # first b2 run). Running CLEAN before the oracle run
                # restores run-tests.php's invariant that every test
                # starts clean.
                run_clean([args.oracle])
                rc, out = run_php([args.oracle], code_path, ini, env_extra,
                                  stdin_data)
                if rc == -1:
                    stats["oracle_fail"] += 1
                    grand["oracle_fail"] += 1
                    failures.append((rel, "oracle-timeout",
                                     out[:300].replace("\n", "\\n")))
                    if args.verbose:
                        print(f"ORACLE-TIMEOUT {rel}")
                else:
                    ok, kind = match_expect(sections, out)
                    if ok:
                        stats["oracle_pass"] += 1
                        grand["oracle_pass"] += 1
                    else:
                        stats["oracle_fail"] += 1
                        grand["oracle_fail"] += 1
                        failures.append((rel, f"oracle-{kind}",
                                         out[:300].replace("\n", "\\n")))
                        if args.verbose:
                            print(f"ORACLE-FAIL {rel} ({kind})")
                # Round 17: clean what the oracle run created before
                # the Rust run, so the two runs see the same dir.
                # Round 21: run --CLEAN-- first (it removes the
                # mkdir'd dirs in the CWD), then sweep both dirs.
                run_clean([args.oracle])
                clean_created()
                clean_cwd()
                # Rust side (when a CLI exists).
                if args.rust_cmd:
                    rrc, rout = run_php(args.rust_cmd.split(), code_path,
                                        ini, env_extra, stdin_data)
                    if rrc == -1:
                        stats["rust_fail"] += 1
                        grand["rust_fail"] += 1
                        failures.append((rel, "rust-timeout",
                                         rout[:300].replace("\n", "\\n")))
                    else:
                        rok, _ = match_expect(sections, rout)
                        if rok:
                            stats["rust_pass"] += 1
                            grand["rust_pass"] += 1
                        else:
                            stats["rust_fail"] += 1
                            grand["rust_fail"] += 1
                            failures.append((rel, "rust",
                                             rout[:300].replace("\n", "\\n")))
                else:
                    stats["rust_notrun"] += 1
                    grand["rust_notrun"] += 1
            finally:
                # Round 17: also remove what the Rust run created
                # (same reason as the clean before it).
                # Round 21: run --CLEAN-- for the Rust side too,
                # then sweep both dirs.
                if args.rust_cmd:
                    run_clean(args.rust_cmd.split())
                clean_created()
                clean_cwd()
                # Remove the transient files AND anything the test
                # itself created under the same stem (e.g. a test
                # writing <stem>.io.php or <stem>.php.hard via
                # __FILE__): without this the php-src tree
                # accumulates junk, and a crashed run leaves it
                # behind (round 17: 10 stray files from the first
                # full run).
                prefix = f".run-phpt-{os.getpid()}-{stem}"
                for p in (code_path, skip_path):
                    try:
                        os.unlink(p)
                    except OSError:
                        pass
                try:
                    for name in os.listdir(test_dir):
                        if name.startswith(prefix) and name not in (
                                os.path.basename(code_path),
                                os.path.basename(skip_path)):
                            target = os.path.join(test_dir, name)
                            if os.path.isdir(target) and not os.path.islink(target):
                                shutil.rmtree(target, ignore_errors=True)
                            else:
                                try:
                                    os.unlink(target)
                                except OSError:
                                    pass
                except OSError:
                    pass
        report[ext] = stats
        print(f"{ext}: total={stats['total']} oracle_pass={stats['oracle_pass']} "
              f"oracle_fail={stats['oracle_fail']} skip={stats['skip']} "
              f"rust_pass={stats['rust_pass']} rust_fail={stats['rust_fail']} "
              f"rust_notrun={stats['rust_notrun']}", flush=True)
        # Dump partial results after each extension, so a crash or
        # timeout later in the run does not lose earlier extensions
        # (round 17: the first full run died in standard with no
        # JSON at all).
        if args.json_out:
            with open(args.json_out, "w") as f:
                json.dump({"per_ext": report, "total": grand,
                           "failures": failures}, f, indent=2)

    print(f"TOTAL: {grand}")
    if failures:
        print("--- failures / skips with reason ---")
        for rel, kind, detail in failures:
            print(f"  {rel} [{kind}] {detail[:160]}")
    if args.json_out:
        with open(args.json_out, "w") as f:
            json.dump({"per_ext": report, "total": grand,
                       "failures": failures}, f, indent=2)
    return 0


if __name__ == "__main__":
    sys.exit(main())
