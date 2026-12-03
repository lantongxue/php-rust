#!/usr/bin/env python3
"""Round 36: fixups for ext/sqlite3 (1 TU, 2,677 C lines).

Transpile was clean: 0 failed functions, 0 asm/f128, 0 "unimplemented"
markers in the emitted Rust.

Steps:
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Extern types -> empty repr(C) structs (pdo precedent). This covers
     the opaque sqlite3 types (sqlite3, sqlite3_stmt, sqlite3_blob,
     sqlite3_context, sqlite3_value, ...) declared in
     /usr/include/sqlite3.h — pointer-only uses in this translation.
  3. Bitfields: same as fixup-ext_pdo.py — accessors ARE called, so
     strip the derive/attrs and generate hand-written get/set accessors
     (fix_bitfields, shared from fixup-ext_pdo.py).
  4. `::libc::intptr_t` -> `isize`: the ext crate has zero dependencies,
     so `::libc::` does not resolve there. All 6 hits are c2rust's
     rendering of SQLITE_TRANSIENT ((void(*)(void*))-1); libc::intptr_t
     is isize on every Rust target, so the transmute is type-identical.

No per-module extras:
  - Module entry has functions: NULL (SQLite3* methods are class
    methods registered by the generated register_class_* fns in MINIT),
    so no ext_functions to publish.
  - `sqlite3_module_entry`, `zm_startup_sqlite3` (MINIT),
    `zm_shutdown_sqlite3` (MSHUTDOWN) and `zm_info_sqlite3` (MINFO)
    are already pub in the c2rust output. The class entries
    (php_sqlite3_sc_entry / _stmt_entry / _result_entry /
    php_sqlite3_exception_ce) stay file-private: they are C-statics
    and MINIT registers the classes internally; the harness does not
    need them.
  - Has a PHP_INI_BEGIN block (sqlite3.defensive etc.), so ini entries
    ARE registered by MINIT via zend_register_ini_entries_ex — unlike
    pdo_sqlite, the ini_entries statics stay as transpiled.

Re-runnable: every step asserts its preconditions.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble

# fixup-ext_pdo.py has a hyphenated filename, so it cannot be
# imported by name; load it by path.
import importlib.util

_spec = importlib.util.spec_from_file_location(
    "fixup_ext_pdo", os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixup-ext_pdo.py")
)
_fixup_pdo = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_fixup_pdo)
fix_bitfields = _fixup_pdo.fix_bitfields
fix_extern_types = _fixup_pdo.fix_extern_types

ROOT = "/home/hatch/workspace/php-c2rust"

MODULES = {
    "ext_sqlite3_sqlite3": "sqlite3.rs",
}

for module, srcfile in MODULES.items():
    src = os.path.join(ROOT, "transpile", module, "src", srcfile)
    with open(src) as f:
        text = f.read()
    print(f"{module}: {len(text.splitlines())} lines in")
    text = drop_preamble(text)
    text, n_ext = fix_extern_types(text)
    if n_ext:
        print(f"  fixed {n_ext} extern types -> empty repr(C) structs")
    text, n_bf = fix_bitfields(text)
    if n_bf:
        print(f"  fixed {n_bf} bitfield structs with hand-written accessors")
    # SQLITE_TRANSIENT: ::libc::intptr_t -> isize (ext crate is
    # zero-dependency; libc::intptr_t is isize on every target).
    n_libc = text.count("::libc::intptr_t")
    if n_libc:
        text = text.replace("::libc::intptr_t", "isize")
        print(f"  replaced {n_libc} ::libc::intptr_t -> isize (SQLITE_TRANSIENT)")
    assert "::libc::" not in text, f"{module}: ::libc:: reference left"
    assert "pub static mut sqlite3_module_entry:" in text
    assert 'pub unsafe extern "C" fn zm_startup_sqlite3(' in text
    assert 'pub unsafe extern "C" fn zm_shutdown_sqlite3(' in text
    assert 'pub unsafe extern "C" fn zm_info_sqlite3(' in text
    print("  module entry + MINIT/MSHUTDOWN/MINFO already pub")
    # Strip REGISTER_INI_ENTRIES() from zm_startup_sqlite3 (round-20
    # pattern): the harness registers the ini table Once in INI_INIT
    # (with the GINIT first, round-33 pattern); a per-request MINIT
    # must not re-register it.
    old = (
        "    zend_register_ini_entries_ex(\n"
        "        &raw const ini_entries as *const zend_ini_entry_def,\n"
        "        module_number,\n"
        "        type_0,\n"
        "    );\n"
    )
    assert old in text, "ini registration call not found in zm_startup_sqlite3"
    text = text.replace(old, "", 1)
    # The ini table + GINIT must be pub for the harness's INI_INIT Once.
    old_ini = "static mut ini_entries: [zend_ini_entry_def; 3]"
    assert text.count(old_ini) == 1
    text = text.replace(old_ini, "pub " + old_ini, 1)
    old_ginit = 'unsafe extern "C" fn zm_globals_ctor_sqlite3('
    assert old_ginit in text
    text = text.replace(old_ginit, "pub " + old_ginit, 1)
    print("  stripped ini registration from MINIT; made ini_entries + zm_globals_ctor_sqlite3 pub")
    # Round 36: php_sqlite3_error takes C variadic args and formats
    # them via zend_vspprintf; c2rust emitted std VaListImpl +
    # args.clone() — route through the ext crate's hand-written
    # VaListImpl (fixup-ext_mysqli.py pattern, round 20).
    assert "::core::ffi::VaListImpl" in text
    text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
    old = "    arg = args.clone();"
    assert text.count(old) == 1
    text = text.replace(old, "    arg = VaListImpl::from_va_list(args.clone());")
    marker = "use crate::valist::VaListImpl;\n"
    if marker not in text:
        lines = text.split("\n")
        idx = 0
        while idx < len(lines) and lines[idx].strip() == "":
            idx += 1
        lines.insert(idx, marker.rstrip("\n"))
        text = "\n".join(lines)
    assert "use crate::valist::VaListImpl;" in text
    assert "::core::ffi::VaListImpl" not in text
    print("  fixed sqlite3 VaList via crate VaListImpl")
    dst = os.path.join(ROOT, "crates", "ext", "src", module + ".rs")
    with open(dst, "w") as f:
        f.write(text)
    print(f"  -> crates/ext/src/{module}.rs ({len(text.splitlines())} lines)")
print("done")
