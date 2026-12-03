#!/usr/bin/env python3
"""Fixups for src/ext_pcre.rs (ext/pcre/php_pcre.c, round 14).

1. Link against PCRE2 10.44 from ~/.local/pcre2 (round 22; built
   from the official pcre2-10.44 tarball — the system libpcre2-8 is
   10.42 and Ubuntu noble has no newer apt version, while the oracle
   links the bundled pcre2lib 10.44 and the caseless-restrict test
   needs the PCRE2_EXTRA_CASELESS_RESTRICT option added in 10.43):
   php-src's bundled pcre2lib compiles with renamed symbols
   (php_pcre2_compile, php_pcre2_match, ... — see pcre2lib/pcre2.h
   PCRE2_SUFFIX renames and the `T php_pcre2_match` symbols in the
   C build's .o files). The transpile therefore declares extern fns
   named php_pcre2_*. Every one of them exists in the 10.44
   libpcre2-8.so.0.13.0 as pcre2_*_8 (verified with nm -D), so each
   extern decl gets #[link_name = "pcre2_*_8"]. The link itself
   comes from build.rs (cargo:rustc-link-lib=pcre2-8 plus the
   ~/.local/pcre2/lib link-search path and rpath). This is the
   same configuration PHP's own configure offers (--with-pcre-regex
   for system PCRE2).
   NOTE: ~/.local/pcre2 is in the persistent home dir (survives
   restarts); rebuild from ~/.local/src/pcre2-10.44 if it is deleted.
2. Make the harness entry points pub: zm_startup_pcre,
   zm_activate_pcre, zm_globals_ctor_pcre, register_php_pcre_symbols,
   ext_functions.
3. Split register_php_pcre_symbols() out of zm_startup_pcre (same
   split as the round-12 password / round-14 hash fixups): the
   constants table is rebuilt per request, so the PREG_* constants
   must be registered per request, while the MINIT (ini entries +
   php_pcre_version) runs Once.

Re-runnable: every step asserts its preconditions.
"""
import re

PATH = "/home/hatch/workspace/php-c2rust/src/ext_pcre.rs"
text = open(PATH).read()
orig = text

# 1. #[link_name] on every php_pcre2_* extern fn decl.
def add_link_name(m):
    name = m.group(1)
    sysname = name[4:] + "_8"  # strip "php_" prefix, add 8-bit suffix
    return (
        f'    #[link_name = "{sysname}"]\n'
        f"    fn {name}("
    )

text, n = re.subn(
    r"    fn (php_pcre2_\w+)\(", add_link_name, text
)
assert n == 27, f"expected 27 php_pcre2 extern fns, got {n}"
# Every mapped name must exist in the 10.44 library (checked at
# fixup time in the round-14 notes; re-verify here cheaply).
import os, subprocess
out = subprocess.run(
    ["nm", "-D", "--defined-only",
     os.path.expanduser("~/.local/pcre2/lib/libpcre2-8.so.0")],
    capture_output=True, text=True,
).stdout
have = set()
for line in out.splitlines():
    p = line.split()
    if len(p) >= 3 and p[1] == "T":
        have.add(p[2].split("@")[0])
for m in re.finditer(r'#\[link_name = "(pcre2_\w+_8)"\]', text):
    assert m.group(1) in have, f"{m.group(1)} not in system libpcre2-8"
print(f"added #[link_name] to {n} php_pcre2 extern fns (all present in libpcre2-8)")

# 2. Pub visibility for the harness entry points.
for fn in ("zm_startup_pcre", "zm_activate_pcre", "zm_deactivate_pcre",
           "zm_globals_ctor_pcre"):
    old = f"unsafe extern \"C\" fn {fn}("
    assert text.count(old) == 1, fn
    text = text.replace(old, f"pub unsafe extern \"C\" fn {fn}(", 1)
print("made zm_startup_pcre / zm_activate_pcre / zm_deactivate_pcre / zm_globals_ctor_pcre pub")

# register_php_pcre_symbols: pub + split out of the MINIT.
old = "unsafe extern \"C\" fn register_php_pcre_symbols("
assert text.count(old) == 1
text = text.replace(
    old, "pub unsafe extern \"C\" fn register_php_pcre_symbols(", 1
)
old = "    register_php_pcre_symbols(module_number);\n"
assert text.count(old) == 1
text = text.replace(
    old,
    "    // NOTE (round 14): register_php_pcre_symbols() is NOT called\n"
    "    // here — the harness calls it per request (same split as the\n"
    "    // round-12 password / round-14 hash fixups: the constants\n"
    "    // table is rebuilt per request, but zm_startup_pcre runs Once).\n",
    1,
)
print("made register_php_pcre_symbols pub and split it out of zm_startup_pcre")

# ext_functions table: pub.
old = "static mut ext_functions: [zend_function_entry; 12]"
assert text.count(old) == 1
text = text.replace(old, "pub static mut ext_functions: [zend_function_entry; 12]", 1)
print("made ext_functions pub")

assert text != orig
open(PATH, "w").write(text)
print(f"rewrote {PATH} ({text.count(chr(10))} lines)")

# 4. Replace the broken c2rust asm! translation of `zend_safe_address`
#    (Zend/zend_multiply.h, inlined static) with checked arithmetic,
#    and drop the `c2rust_asm_casts` import + the nightly-only extern
#    types. Applied as a second pass on the already-fixed-up file:
#    re-read it first.
text = open(PATH).read()
assert "c2rust_asm_casts" in text
assert text.count("asm!(") == 3, text.count("asm!(")

# 4a. Drop the feature gate + asm imports (no asm! left after 4c).
text = text.replace(
    "#![feature(asm, extern_types, raw_ref_op)]\n", "", 1
)
assert text.count("use ::c2rust_asm_casts::AsmCastTrait;") == 1
text = text.replace("use ::c2rust_asm_casts::AsmCastTrait;\n", "", 1)
assert text.count("use ::core::arch::asm;") == 1
text = text.replace("use ::core::arch::asm;\n", "", 1)

# 4b. Extern types -> zero-sized structs. c2rust emitted 13 opaque
#     C types as `pub type X;` inside the extern block, which needs
#     nightly `extern_types` (E0658 x10). Every one is only ever used
#     behind a pointer via a `pub type A = B;` alias (verified: each
#     name occurs only in its decl + its alias), so empty structs are
#     exactly equivalent.
extern_types = [
    "_zend_unserialize_data", "_zend_serialize_data",
    "_zend_strtod_bigint", "_zend_fiber", "_zend_fiber_context",
    "pcre2_real_general_context_8", "pcre2_real_compile_context_8",
    "pcre2_real_match_context_8", "pcre2_real_code_8",
    "pcre2_real_match_data_8", "pcre2_real_jit_stack_8",
    "php_unserialize_data", "php_serialize_data",
]
for name in extern_types:
    old = f"    pub type {name};\n"
    assert text.count(old) == 1, name
    text = text.replace(old, "", 1)
structs = (
    "// Opaque C types (round 14): c2rust emitted these as extern\n"
    "// types, which need nightly `extern_types`. They are only ever\n"
    "// used behind pointers (via the `pub type X = ...` aliases\n"
    "// below), so zero-sized structs are exactly equivalent.\n"
    + "".join(
        f"pub struct {name} {{ _private: [u8; 0] }}\n"
        for name in extern_types
    )
    + "\n"
)
anchor = 'extern "C" {'
assert text.count(anchor) == 1
text = text.replace(anchor, structs + anchor, 1)
print(f"replaced {len(extern_types)} extern types with zero-sized structs")

# 4c. Faithful hand-written zend_safe_address: the C version
#     (zend_multiply.h, x86_64 branch) computes
#     res = nmemb * size + offset with overflow detected via
#     mulq/adc asm. The three C branches are one computation split
#     for the asm (offset==0 -> nmemb*size, nmemb==1 -> size+offset,
#     else nmemb*size+offset); checked arithmetic is exactly
#     equivalent.
start_marker = 'unsafe extern "C" fn zend_safe_address(\n'
start = text.index(start_marker)
start = text.rfind("#[inline(always)]\n", 0, start)
end_marker = (
    '#[inline(always)]\n'
    'unsafe extern "C" fn zend_safe_address_guarded('
)
end = text.index(end_marker, start)
new_fn = (
    "#[inline(always)]\n"
    "unsafe extern \"C\" fn zend_safe_address(\n"
    "    mut nmemb: size_t,\n"
    "    mut size: size_t,\n"
    "    mut offset: size_t,\n"
    "    mut overflow: *mut bool,\n"
    ") -> size_t {\n"
    "    // Hand-written (round 14): see fixup-ext_pcre.py step 4c.\n"
    "    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {\n"
    "        Some(res) => {\n"
    "            *overflow = false;\n"
    "            res\n"
    "        }\n"
    "        None => {\n"
    "            *overflow = true;\n"
    "            0 as size_t\n"
    "        }\n"
    "    }\n"
    "}\n"
)
text = text[:start] + new_fn + text[end:]
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert text.count("unsafe extern \"C\" fn zend_safe_address(") == 1
print("replaced zend_safe_address asm! with checked arithmetic")

open(PATH, "w").write(text)
print(f"rewrote {PATH} ({text.count(chr(10))} lines)")
