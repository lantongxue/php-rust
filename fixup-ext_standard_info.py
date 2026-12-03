#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/info.c (round 12).

phpinfo()/phpversion()/php_sapi_name()/php_uname() and the
php_info_print_* HTML helpers. No MINIT (the standard extension's
MINIT does not register anything for info.c).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_info/src/info.rs (not
ext_standard_info.rs); this fixup loads that path and writes
src/ext_standard_info.rs.

1. Standard preamble drop.
2. 6 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_fiber,
   _zend_fiber_context.
   (No _IO_* here.)
3. VaList (same fix as round 8's fixup-main_snprintf.py):
   stable Rust 1.99 has no `VaList::arg` / `VaList::as_va_list`
   (E0599) and no `VaListImpl` (E0425). c2rust emits 4
   `::core::ffi::VaListImpl` locals in variadic functions
   (php_info_printf's `argv`, three table-row helpers'
   `row_elements`) with `x = args.clone();` initializers and
   `.arg::<T>()` / `.as_va_list()` uses. Fix: import round 4's
   hand-written SysV `VaListImpl` (`use crate::zend_API::VaListImpl;`),
   rename the type (4 sites), and convert each clone
   (`x = VaListImpl::from_va_list(args.clone());`, 4 sites: 1x
   `argv`, 3x `row_elements`). The `zend_vspprintf` extern decl
   keeps its `ap: ::core::ffi::VaList` parameter type (the
   `VaList` type itself is stable; only the methods are not).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca sites, no `zend_ce_closure` importer-quirk
functions, no `zend_call_stack_position`, no bitfields.

1,359-line TU; defines php_info_print_module, php_info_print_style,
php_get_uname (uname(2)), php_print_info, the php_info_print_table_*
helpers, zif_phpinfo, zif_phpversion, zif_php_sapi_name,
zif_php_uname.

4. (Round 33) CONFIGURE_COMMAND is frozen at the pre-reconfigure
   value (main/build-defs.h at transpile time: only
   '--disable-all --enable-cli --without-pear --enable-ctype').
   The oracle was reconfigured in rounds 20/21 (mysqli/pdo/
   pdo_sqlite), so its Configure Command row is longer. Replace
   the 81-char array with the current oracle value (167 incl.
   NUL). This drifts again on the next php-src reconfigure —
   update the literal then, like the build-date fixup item.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_info"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_info/src/info.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber",
    "_zend_fiber_context",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/bitfield sites (as expected)")

# 3. VaList -> hand-written VaListImpl (zend_API.rs).
assert text.count("::core::ffi::VaListImpl") == 4
text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
assert text.count("argv = args.clone();") == 1
text = text.replace(
    "argv = args.clone();",
    "argv = VaListImpl::from_va_list(args.clone());",
)
assert text.count("row_elements = args.clone();") == 3
text = text.replace(
    "row_elements = args.clone();",
    "row_elements = VaListImpl::from_va_list(args.clone());",
)
# The zend_vspprintf extern decl keeps ::core::ffi::VaList (stable type).
assert text.count("ap: ::core::ffi::VaList,") == 1
# 3a. `php_info_print_table_row_internal` RECEIVES a VaList parameter
# (not a local): convert it to VaListImpl at function entry so the
# `.arg::<*mut c_char>()` read below resolves (same as round 8's
# fixup-main_snprintf.py step 2c).
anchor = (
    'unsafe extern "C" fn php_info_print_table_row_internal(\n'
    "    mut num_cols: ::core::ffi::c_int,\n"
    "    mut value_class: *const ::core::ffi::c_char,\n"
    "    mut row_elements: ::core::ffi::VaList,\n"
    ") {\n"
    "    let mut i: ::core::ffi::c_int = 0;"
)
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    anchor
    + "\n    let mut row_elements = VaListImpl::from_va_list(row_elements);",
    1,
)
print("converted received VaList param in php_info_print_table_row_internal")
text = (
    "// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)\n"
    "// instead of a local copy; stable Rust has no VaListImpl and\n"
    "// no VaList::arg / VaList::as_va_list (E0599).\n"
    "use crate::zend_API::VaListImpl;\n"
    + text
)
print("VaListImpl import + 4 type renames + 4 from_va_list conversions")

# 4. CONFIGURE_COMMAND: the oracle's current value (rounds 20/21
# reconfigure flags included, plus rounds 36's --with-sqlite3
# --enable-mbstring). The transpile-time build-defs.h predates the
# reconfigure, so the literal is stale. The value is 203 chars + NUL
# = 204 (verified byte-for-byte against the rebuilt oracle's phpinfo
# output, round 36); the round-33 value was 166 + NUL = 167. This
# drifts again on the next php-src reconfigure — update the literal
# (and the array size) then.
old_configure = (
    "pub const CONFIGURE_COMMAND: [::core::ffi::c_char; 81] = unsafe {\n"
    "    ::core::mem::transmute::<[u8; 81], [::core::ffi::c_char; 81]>(\n"
    "        *b\" './configure'  '--disable-all' '--enable-cli' '--without-pear' '--enable-ctype'\\0\",\n"
    "    )\n"
    "};"
)
new_configure = (
    "pub const CONFIGURE_COMMAND: [::core::ffi::c_char; 204] = unsafe {\n"
    "    ::core::mem::transmute::<[u8; 204], [::core::ffi::c_char; 204]>(\n"
    "        *b\" './configure'  '--disable-all' '--enable-cli' '--without-pear' '--enable-ctype' '--with-mysqli=mysqlnd' '--enable-pdo' '--with-pdo-mysql=mysqlnd' '--with-pdo-sqlite' '--with-sqlite3' '--enable-mbstring'\\0\",\n"
    "    )\n"
    "};"
)
assert text.count(old_configure) == 1, "CONFIGURE_COMMAND literal not found"
text = text.replace(old_configure, new_configure)
print("CONFIGURE_COMMAND updated to the reconfigured value (81 -> 204)")

save(MODULE, text)
