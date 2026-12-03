#!/usr/bin/env python3
"""Round 21: fixups for ext/pdo_sqlite (4 TUs, ~1,930 C lines).

Transpiles were clean: 0 failed functions in any log, 0 asm/f128,
0 "unimplemented" markers in the emitted Rust.

Steps (all modules):
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Extern types -> empty repr(C) structs (opcache/pdo precedent).
     This covers the opaque sqlite3 types (sqlite3, sqlite3_stmt,
     sqlite3_blob, sqlite3_context, sqlite3_value, ...) declared in
     /usr/include/sqlite3.h — pointer-only uses in this translation.
  3. Bitfields: same as fixup-ext_pdo.py — accessors ARE called
     (is_persistent()/in_txn()/... on _pdo_dbh_t/_pdo_stmt_t, and
     pre_fetched()/done()/stepping() on pdo_sqlite_stmt), so strip
     the derive/attrs and generate hand-written get/set accessors
     (fix_bitfields, shared from fixup-ext_pdo.py). This covers
     _php_stream, _pdo_dbh_t, _pdo_stmt_t and pdo_sqlite_stmt
     (c_uint fields, [u8; 1] storage, plus a padding field).
  4. `::libc::intptr_t` -> `isize`: the ext crate has zero
     dependencies (round-20 split decision), so `::libc::` does
     not resolve there. All 6 hits are c2rust's rendering of
     SQLITE_TRANSIENT ((void(*)(void*))-1) in sqlite3_result_text /
     sqlite3_bind_text calls; libc::intptr_t is isize on every
     Rust target, so the transmute is type-identical.

No per-module extras, unlike pdo/pdo_mysql:
  - No ini entries (pdo_sqlite has no PHP_INI_BEGIN block), so no
    ini_entries to publish and no REGISTER_INI_ENTRIES to strip.
  - No function table (module entry has functions: NULL), so no
    ext_functions to publish.
  - `pdo_sqlite_module_entry`, `zm_startup_pdo_sqlite` (MINIT),
    `zm_shutdown_pdo_sqlite` (MSHUTDOWN) and `zm_info_pdo_sqlite`
    (MINFO) are already pub in the c2rust output, as are
    `pdo_sqlite_driver` (sqlite_driver.c) and
    `sqlite_stmt_methods` (sqlite_statement.c).
  - `pdosqlite_ce` stays file-private: it is a C-static in
    pdo_sqlite.c and MINIT registers the Pdo\\Sqlite class
    internally; the harness does not need it.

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

# module -> transpile source file name (c2rust names output after the C file)
MODULES = {
    "ext_pdo_sqlite_pdo_sqlite": "pdo_sqlite.rs",
    "ext_pdo_sqlite_sqlite_driver": "sqlite_driver.rs",
    "ext_pdo_sqlite_sqlite_statement": "sqlite_statement.rs",
    "ext_pdo_sqlite_sqlite_sql_parser": "sqlite_sql_parser.rs",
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
    if module == "ext_pdo_sqlite_pdo_sqlite":
        assert "pub static mut pdo_sqlite_module_entry:" in text
        assert "pub unsafe extern \"C\" fn zm_startup_pdo_sqlite(" in text
        assert "pub unsafe extern \"C\" fn zm_shutdown_pdo_sqlite(" in text
        assert "pub unsafe extern \"C\" fn zm_info_pdo_sqlite(" in text
        assert "ini_entries" not in text, "unexpected ini entries in pdo_sqlite"
        print("  module entry + MINIT/MSHUTDOWN/MINFO already pub; no ini entries")
    if module == "ext_pdo_sqlite_sqlite_driver":
        assert "pub static mut pdo_sqlite_driver:" in text
        print("  pdo_sqlite_driver already pub")
    if module == "ext_pdo_sqlite_sqlite_statement":
        assert "pub static mut sqlite_stmt_methods:" in text
        print("  sqlite_stmt_methods already pub")
    if module == "ext_pdo_sqlite_sqlite_sql_parser":
        assert "pdo_sqlite_scanner" in text
        print("  pdo_sqlite_scanner present")
    dst = os.path.join(ROOT, "crates", "ext", "src", module + ".rs")
    with open(dst, "w") as f:
        f.write(text)
    print(f"  -> crates/ext/src/{module}.rs ({len(text.splitlines())} lines)")
print("done")
