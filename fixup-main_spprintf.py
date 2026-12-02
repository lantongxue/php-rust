#!/usr/bin/env python3
"""Fix up c2rust output for main/spprintf.c (round 8, module 11).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_spprintf/src/spprintf.rs; this fixup
loads that path and writes src/main_spprintf.rs.

1. Standard preamble drop.
2. VaList: same as fixup-main_snprintf.py (round 8) — stable Rust has
   no `VaList::arg` / `VaList::as_va_list` (E0599). `xbuf_format_converter`
   reads 160 args via `ap.arg::<T>()`; the two exported
   `php_printf_to_smart_str(ing)` wrappers pass `ap.as_va_list()` on.
   Reuse round 4's hand-written `VaListImpl` (zend_API.rs, Copy+Clone
   since round 8) and convert each received `VaList` to `VaListImpl`
   at function entry.
3. %Lf (long double): 4 sites emit `ap.arg::<::f128::f128>()` — no
   f128 crate and arg<T> asserts size <= 8. The C code casts straight
   to double, so read with `VaListImpl::arg_long_double` (round 8).
4. Extern types `_zend_unserialize_data` / `_zend_serialize_data` are
   opaque forward declarations only; replaced with empty repr(C)
   structs via fixup_common.opaque_types.

Note on linking: this TU calls `strnlen` (libc IFUNC, @@GLIBC_2.2.5
— in gen-shim.py's LIBC set) and the translated `smart_str_appendc` /
`smart_str_appendl` (zend_smart_str.rs, round 8) and `zend_gcvt`
(Zend/zend_operators.c). It does NOT call ap_php_snprintf: the %-
formatting is done inline by xbuf_format_converter.

758-line TU; defines the smart_str printf engine
(`php_printf_to_smart_str`, `php_printf_to_smart_string`) — the
function pointers `zend_printf_to_smart_str` /
`zend_printf_to_smart_string` that `zend_vstrpprintf` /
`zend_vspprintf` (Zend/zend.c) call. Wiring them in the test harness
is what makes `zend_strpprintf` (number_format's "%.*F") and the
var_dump `%.*H` floats actually format.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_spprintf"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_spprintf/src/spprintf.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 4. Opaque extern types.
text = opaque_types(text, ["_zend_unserialize_data", "_zend_serialize_data"])

# 2. VaListImpl import. c2rust also emits `use ::num_traits::ToPrimitive;`
# but num_traits is not a dependency of this crate and nothing in the
# file uses the trait (its only `.to_f64()` calls were the %Lf sites,
# now arg_long_double), so the line is dropped and replaced.
anchor = "use ::num_traits::ToPrimitive;\n"
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    "// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)\n"
    "// instead of a local copy; stable Rust has no VaListImpl and\n"
    "// no VaList::arg / VaList::as_va_list (E0599).\n"
    "use crate::zend_API::VaListImpl;\n",
    1,
)

# 3. %Lf (long double) -> arg_long_double (4 sites).
assert text.count("ap.arg::<::f128::f128>().to_f64().unwrap()") == 4
text = text.replace(
    "ap.arg::<::f128::f128>().to_f64().unwrap()",
    "ap.arg_long_double()",
)

# 2. Convert each received VaList to VaListImpl at function entry.
SHADOW = "    let mut ap = VaListImpl::from_va_list(ap);\n"
conversions = [
    (
        "unsafe extern \"C\" fn xbuf_format_converter(\n"
        "    mut xbuf: *mut ::core::ffi::c_void,\n"
        "    mut is_char: bool,\n"
        "    mut fmt: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") {\n"
        "    let mut current_block: u64;",
        SHADOW,
    ),
    (
        "pub unsafe extern \"C\" fn php_printf_to_smart_string(\n"
        "    mut buf: *mut smart_string,\n"
        "    mut format: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") {\n"
        "    xbuf_format_converter(",
        SHADOW,
    ),
    (
        "pub unsafe extern \"C\" fn php_printf_to_smart_str(\n"
        "    mut buf: *mut smart_str,\n"
        "    mut format: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") {\n"
        "    xbuf_format_converter(",
        SHADOW,
    ),
]
for old, shadow in conversions:
    assert text.count(old) == 1, f"anchor not found: {old[:60]!r}"
    # Insert the shadow line right after the opening brace.
    brace = old.index(") {")
    text = text.replace(old, old[: brace + 3] + "\n" + shadow + old[brace + 3:], 1)

assert text.count("let mut ap = VaListImpl::from_va_list(ap);") == 3
assert text.count("ap.arg::") == 156  # 160 total va_arg reads minus 4 %Lf
assert text.count("ap.arg_long_double()") == 4
assert "::f128::f128" not in text
assert "core::ffi::VaListImpl" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble + opaque types + VaList + long double (as expected)")

save(MODULE, text)
