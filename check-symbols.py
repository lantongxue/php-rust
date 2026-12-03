#!/usr/bin/env python3
"""Symbol inventory for php-c2rust (round 3+).

For every module in src/*.rs, collect:
- DEFINED: #[no_mangle] pub fns / statics (the symbols this crate exports).
- NEEDED: extern "C" block fn/static decls (the symbols it references).
Then report NEEDED - DEFINED, resolved against the C build's .o files
(nm --defined-only) to find which TU defines each missing symbol, so the
shim can stub exactly the symbols whose TU is not translated yet.

Usage: python3 check-symbols.py
"""
import os
import re
import subprocess
import sys

ROOT = "/home/hatch/workspace/php-c2rust"
SRC = "/home/hatch/workspace/php-src"

# ---------------------------------------------------------------------------
# Rust side
# ---------------------------------------------------------------------------

def rust_defined(path):
    """#[no_mangle] pub fns and statics in a Rust module file."""
    text = open(path).read()
    defined = set()
    for m in re.finditer(
        r"#\[no_mangle\]\s*\n(?:#\[[^\]]*\]\s*\n)*(?:pub\s+)?(?:unsafe\s+)?extern \"C\" fn (\w+)\s*\(",
        text,
    ):
        defined.add(m.group(1))
    for m in re.finditer(
        r"#\[no_mangle\]\s*\n(?:#\[[^\]]*\]\s*\n)*pub static mut (\w+)\s*[:=]", text
    ):
        defined.add(m.group(1))
    return defined


def rust_needed(path):
    """extern-block fn/static decls in a Rust module file."""
    text = open(path).read()
    needed_fns, needed_statics = set(), set()
    # extern blocks: 'extern "C" {' ... '}' at column 0
    for m in re.finditer(r'extern "C" \{(.*?)\n\}', text, re.S):
        block = m.group(1)
        needed_fns |= set(re.findall(r"fn (\w+)\s*\(", block))
        needed_statics |= set(re.findall(r"static mut (\w+)\s*:", block))
    return needed_fns, needed_statics


modules = {}
# Round 20: the extension modules live in crates/ext (see
# crates/ext/src/lib.rs); scan both src dirs.
for srcdir in (os.path.join(ROOT, "src"), os.path.join(ROOT, "crates", "ext", "src")):
    for name in sorted(os.listdir(srcdir)):
        if name.endswith(".rs"):
            modules[name[:-3]] = os.path.join(srcdir, name)

defined_all = set()
needed_by_mod = {}
for mod, path in modules.items():
    defined_all |= rust_defined(path)
    needed_by_mod[mod] = rust_needed(path)

needed_all = set()
for fns, statics in needed_by_mod.values():
    needed_all |= fns | statics

missing = needed_all - defined_all

# ---------------------------------------------------------------------------
# C side: symbol -> defining .o (from the C build)
# ---------------------------------------------------------------------------
def c_symbol_map():
    sym2obj = {}
    for objdir in ["Zend", "main", "ext/standard", "sapi/cli"]:
        d = os.path.join(SRC, objdir)
        if not os.path.isdir(d):
            continue
        for name in os.listdir(d):
            if not name.endswith(".o"):
                continue
            obj = os.path.join(d, name)
            out = subprocess.run(
                ["nm", "--defined-only", obj],
                capture_output=True, text=True,
            ).stdout
            for line in out.splitlines():
                parts = line.split()
                if len(parts) >= 3 and parts[1] in ("T", "D", "B", "C", "R", "W"):
                    sym2obj.setdefault(parts[2], objdir + "/" + name[:-2] + ".c")
    return sym2obj


sym2c = c_symbol_map()

# ---------------------------------------------------------------------------
# Report
# ---------------------------------------------------------------------------
TRANSLATED = {
    "Zend/zend_string.c", "Zend/zend_hash.c", "Zend/zend_alloc.c",
    "Zend/zend_variables.c", "Zend/zend_operators.c", "Zend/zend_strtod.c",
    "Zend/zend_execute_API.c", "Zend/zend_gc.c", "Zend/zend.c",
    "Zend/zend_exceptions.c", "Zend/zend_objects.c",
    "Zend/zend_object_handlers.c",
}

print(f"modules: {len(modules)}  defined: {len(defined_all)}  "
      f"needed: {len(needed_all)}  missing: {len(missing)}")
print()
by_tu = {}
unknown = []
for sym in sorted(missing):
    tu = sym2c.get(sym)
    if tu is None:
        unknown.append(sym)
    else:
        by_tu.setdefault(tu, []).append(sym)

for tu in sorted(by_tu):
    syms = by_tu[tu]
    tag = "TRANSLATED" if tu in TRANSLATED else "NOT YET"
    print(f"[{tag}] {tu} ({len(syms)}):")
    for s in syms:
        users = [m for m, (f, st) in needed_by_mod.items() if s in f or s in st]
        print(f"    {s}  (needed by: {', '.join(sorted(users))})")
print()
print(f"unknown (not in any C .o — libc or C-macro/inline artifact): {len(unknown)}")
for s in unknown:
    users = [m for m, (f, st) in needed_by_mod.items() if s in f or s in st]
    print(f"    {s}  (needed by: {', '.join(sorted(users))})")
