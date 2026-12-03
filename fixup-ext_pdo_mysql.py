#!/usr/bin/env python3
"""Round 20: fixups for ext/pdo_mysql (4 TUs, ~2,570 C lines).

Transpiles were clean: 0 failed functions in any log, 0 asm/f128.

Steps (all modules):
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Extern types -> empty repr(C) structs (opcache precedent).
  3. Bitfields: same as fixup-ext_pdo.py — accessors ARE called
     (emulate_prepare()/buffered()/done()/...), so strip the
     derive/attrs and generate hand-written get/set accessors
     (fix_bitfields, shared from fixup-ext_pdo.py). This covers
     _php_stream, _pdo_dbh_t, _pdo_stmt_t, pdo_mysql_db_handle
     (c_uint fields) and pdo_mysql_stmt (c_uint fields).
  4. pdo_mysql only: make `ini_entries` pub (the harness
     registers the ini table directly, opcache/date precedent)
     and strip the REGISTER_INI_ENTRIES call out of
     zm_startup_pdo_mysql (harness registers the ini table Once
     in INI_INIT). `pdo_mysql_module_entry` is already pub; the
     module has no function table (functions: null).

Re-runnable: every step asserts its preconditions.
"""
import os
import re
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
    "ext_pdo_mysql_mysql_driver": "mysql_driver.rs",
    "ext_pdo_mysql_mysql_sql_parser": "mysql_sql_parser.rs",
    "ext_pdo_mysql_mysql_statement": "mysql_statement.rs",
    "ext_pdo_mysql_pdo_mysql": "pdo_mysql.rs",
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
    if module == "ext_pdo_mysql_pdo_mysql":
        assert "static mut ini_entries:" in text
        text = text.replace("static mut ini_entries:", "pub static mut ini_entries:", 1)
        # Strip REGISTER_INI_ENTRIES() from zm_startup_pdo_mysql.
        old = (
            "    zend_register_ini_entries_ex(\n"
            "        &raw const ini_entries as *const zend_ini_entry_def,\n"
            "        module_number,\n"
            "        type_0,\n"
            "    );\n"
        )
        assert old in text, "ini registration call not found in zm_startup_pdo_mysql"
        text = text.replace(old, "", 1)
        # The MINIT is C static; the harness calls it per request.
        old = "unsafe extern \"C\" fn zm_startup_pdo_mysql("
        assert old in text, "zm_startup_pdo_mysql not found"
        text = text.replace(old, "pub " + old, 1)
        print("  made ini_entries pub; stripped ini registration from MINIT; made MINIT pub")
    dst = os.path.join(ROOT, "crates", "ext", "src", module + ".rs")
    with open(dst, "w") as f:
        f.write(text)
    print(f"  -> crates/ext/src/{module}.rs ({len(text.splitlines())} lines)")
print("done")
