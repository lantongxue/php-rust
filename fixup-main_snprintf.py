#!/usr/bin/env python3
"""Fix up c2rust output for main/snprintf.c (round 8, module 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_snprintf/src/snprintf.rs; this fixup
loads that path and writes src/main_snprintf.rs.

1. Standard preamble drop.
2. VaList: stable Rust 1.99 has no `VaList::arg` / `VaList::as_va_list`
   (E0599) and no `VaListImpl` (E0425). c2rust emits both here:
   `format_converter` reads 159 args via `ap.arg::<T>()`, and
   `strx_printv` / `ap_php_vslprintf` / `ap_php_vsnprintf` /
   `ap_php_vasprintf` pass `ap.as_va_list()` on; the three variadic
   wrappers (`ap_php_slprintf`, `ap_php_snprintf`, `ap_php_asprintf`)
   take a `VaListImpl` local from `args.clone()`. Same fix as round 7's
   fixup-main_streams.py: reuse round 4's hand-written `VaListImpl`
   (zend_API.rs, Copy+Clone since round 8) via
   `use crate::zend_API::VaListImpl;`, convert each received `VaList`
   to `VaListImpl` at function entry (the reads and pass-throughs then
   resolve to `VaListImpl::arg` / `VaListImpl::as_va_list`), and
   `x = args.clone();` -> `x = VaListImpl::from_va_list(args.clone());`.
   `ap_php_vasprintf` va_copies the list (`ap2 = ap.clone()`) — that
   is why VaListImpl needed Copy+Clone.
3. Extern types `_zend_unserialize_data` / `_zend_serialize_data` are
   opaque forward declarations only (used as pointers); replaced with
   empty repr(C) structs via fixup_common.opaque_types.

Note on linking: this TU calls `vasprintf` and `strlcpy` — both real
libc symbols on this target (glibc 2.39: vasprintf @@GLIBC_2.2.5,
strlcpy @@GLIBC_2.38, verified with `nm -D`); both are in
gen-shim.py's LIBC set so gen-shim never stubs them.

1154-line TU; defines the printf engine (`ap_php_snprintf` /
`ap_php_vsnprintf` / `ap_php_slprintf` / `ap_php_vslprintf` /
`ap_php_asprintf` / `ap_php_vasprintf`, plus the `php_conv_fp` /
`ap_php_conv_10` / `ap_php_conv_p2` number formatters). The %H
(zend_gcvt float) and %Z extensions live here — this is what makes
`zend_strpprintf("%.*F", ...)` (number_format) and the var_dump
`%.*H` floats actually format instead of returning the raw format
string.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_snprintf"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_snprintf/src/snprintf.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 3. Opaque extern types.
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

# 2a. VaListImpl type name (4 sites: slprintf, snprintf, vasprintf ap2,
# asprintf locals).
assert text.count("::core::ffi::VaListImpl") == 4
text = text.replace("::core::ffi::VaListImpl", "VaListImpl")

# 2b. `x = args.clone();` -> from_va_list (3 sites: the variadic
# wrappers ap_php_slprintf, ap_php_snprintf, ap_php_asprintf).
assert text.count("ap = args.clone();") == 3
text = text.replace(
    "ap = args.clone();",
    "ap = VaListImpl::from_va_list(args.clone());",
)

# 2c. Convert each received VaList to VaListImpl at function entry, so
# the ap.arg::<T>() reads (format_converter, 159 sites) and the
# ap.as_va_list() pass-throughs resolve to the hand-written impl.
SHADOW = "    let mut ap = VaListImpl::from_va_list(ap);\n"
conversions = [
    (
        "unsafe extern \"C\" fn format_converter(\n"
        "    mut odp: *mut buffy,\n"
        "    mut fmt: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") -> size_t {\n"
        "    let mut current_block: u64;",
        SHADOW,
    ),
    (
        "unsafe extern \"C\" fn strx_printv(\n"
        "    mut buf: *mut ::core::ffi::c_char,\n"
        "    mut len: size_t,\n"
        "    mut format: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") -> size_t {\n"
        "    let mut od: buffy = buf_area {",
        SHADOW,
    ),
    (
        "pub unsafe extern \"C\" fn ap_php_vslprintf(\n"
        "    mut buf: *mut ::core::ffi::c_char,\n"
        "    mut len: size_t,\n"
        "    mut format: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") -> ::core::ffi::c_int {\n"
        "    let mut cc: size_t = strx_printv(buf, len, format, ap.as_va_list());",
        SHADOW,
    ),
    (
        "pub unsafe extern \"C\" fn ap_php_vsnprintf(\n"
        "    mut buf: *mut ::core::ffi::c_char,\n"
        "    mut len: size_t,\n"
        "    mut format: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") -> ::core::ffi::c_int {\n"
        "    let mut cc: size_t = strx_printv(buf, len, format, ap.as_va_list());",
        SHADOW,
    ),
    (
        "pub unsafe extern \"C\" fn ap_php_vasprintf(\n"
        "    mut buf: *mut *mut ::core::ffi::c_char,\n"
        "    mut format: *const ::core::ffi::c_char,\n"
        "    mut ap: ::core::ffi::VaList,\n"
        ") -> ::core::ffi::c_int {\n"
        "    let mut ap2: VaListImpl;",
        SHADOW,
    ),
]
for old, shadow in conversions:
    assert text.count(old) == 1, f"anchor not found: {old[:60]!r}"
    # Insert the shadow line right after the opening brace of the fn.
    brace = old.index(") -> ")
    brace = old.index("{", brace)
    text = text.replace(old, old[: brace + 1] + "\n" + shadow + old[brace + 1:], 1)

# 2d. %Lf (long double): c2rust emits `ap.arg::<::f128::f128>()`,
# but there is no f128 crate and arg<T> asserts size <= 8. The C
# code casts straight to double, so read it with the hand-written
# VaListImpl::arg_long_double (x87 80-bit -> f64, round 8).
assert text.count("ap.arg::<::f128::f128>().to_f64().unwrap()") == 4
text = text.replace(
    "ap.arg::<::f128::f128>().to_f64().unwrap()",
    "ap.arg_long_double()",
)

assert text.count("let mut ap = VaListImpl::from_va_list(ap);") == 5
assert text.count("ap.arg::") == 155  # 159 total va_arg reads minus 4 %Lf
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
