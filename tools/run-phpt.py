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
}


def parse_phpt(path):
    """Split a .phpt file into {section: body} (bodies keep raw text)."""
    with open(path, encoding="utf-8", errors="replace") as f:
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


def run_php(cmd, code_path, ini, env_extra):
    """Run one PHP file; returns (exit_code, merged stdout+stderr)."""
    args = cmd + ["-d", "display_errors=1", "-d", "error_reporting=E_ALL",
                  "-d", "log_errors=0"]
    for k, v in ini.items():
        args += ["-d", f"{k}={v}"]
    args.append(code_path)
    env = dict(os.environ)
    env.update(env_extra)
    p = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       env=env, timeout=60)
    return p.returncode, p.stdout.decode("utf-8", errors="replace")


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
        )[: args.limit]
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
            ini = parse_ini(sections.get("INI", ""))
            env_extra = parse_env(sections.get("ENV", ""))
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
            with open(code_path, "w") as tf:
                tf.write(sections["FILE"])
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
                rc, out = run_php([args.oracle], code_path, ini, env_extra)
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
                # Rust side (when a CLI exists).
                if args.rust_cmd:
                    rrc, rout = run_php(args.rust_cmd.split(), code_path,
                                        ini, env_extra)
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
                for p in (code_path, skip_path):
                    try:
                        os.unlink(p)
                    except OSError:
                        pass
        report[ext] = stats
        print(f"{ext}: total={stats['total']} oracle_pass={stats['oracle_pass']} "
              f"oracle_fail={stats['oracle_fail']} skip={stats['skip']} "
              f"rust_pass={stats['rust_pass']} rust_fail={stats['rust_fail']} "
              f"rust_notrun={stats['rust_notrun']}")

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
