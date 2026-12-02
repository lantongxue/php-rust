#!/usr/bin/env python3
"""Fix up c2rust output for ext/hash/hash.c (round 14).

hash()/hash_hmac()/hash_init()/hash_update()/hash_final()/hash_file()/
hash_algos()/hash_hkdf()/hash_pbkdf2()/hash_equals() + the HashContext
class (register_class_HashContext) and the algo registry
(php_hash_register_algo / php_hash_fetch_ops / php_hash_hashtable).
The algo ops tables themselves live in the hash_*.c TUs (round 14).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_hash_hash/src/hash.rs (not ext_hash_hash.rs);
this fixup loads that path and writes src/ext_hash_hash.rs.

1. Standard preamble drop.
2. 9 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_fiber,
   _zend_fiber_context.
3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
   dependency). NO accessor is called in this TU (verified by grep:
   no set___exposed/is_persistent/set_eof/set_in_free calls), so
   none is hand-written — same as round 12's fixup-ext_standard_html.py.
4. `_php_hash_ops` bitfield: the struct has one bitfield,
   `unsigned int is_crypto:1` (bit 0 of a [u8; 1]). Drop the
   BitfieldStruct derive + the is_crypto/padding attributes, keep
   the byte fields, and hand-write the `is_crypto()` reader
   (called 5x in this TU: hash(), hash_hmac(), hash_init() paths).
   No setter is used anywhere in this TU.
5. Make the `ext_functions` table pub so the test harness can
   register it (same as fixup-ext_json.py).
6. Make `register_hash_symbols` pub and remove its call from
   `zm_startup_hash` (same split as the round-12 password fixup):
   the harness's constants table is rebuilt on every request, but
   the harness calls `zm_startup_hash` only Once (re-registering
   the algos would fail the duplicate hash add) — so the HASH_HMAC
   constant it registered would vanish after the first request.
   The harness now owns the constants (per-request call) and the
   MINIT keeps only the hashtable init + algo registration +
   HashContext class registration. NOTE: register_hash_symbols
   also adds SensitiveParameter attributes to hash_hmac /
   hash_hmac_file / hash_init / hash_pbkdf2 / hash_equals — it
   must run AFTER the hash ext_functions table is registered in
   the (fresh, per-request) function table, which the harness
   guarantees by calling it right after the table registration.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.
No mhash (PHP_MHASH_BC is off in this C build).

1733-line TU; defines php_hash_fetch_ops, php_hash_register_algo,
zm_startup_hash / zm_shutdown_hash / zm_info_hash, the zif_hash_*
family, php_hashcontext_create/free/clone, register_class_HashContext.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_hash_hash"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_hash_hash/src/hash.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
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
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

# 4. _php_hash_ops bitfield: drop the derive + the two bitfield
#    attributes, keep the byte fields, hand-write is_crypto().
#    (Runs BEFORE step 3 so the step-3 regex counts only the
#    _php_stream attributes.)
old_ops = """#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct _php_hash_ops {"""
assert text.count(old_ops) == 1
text = text.replace(
    old_ops,
    """#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hash_ops {""",
    1,
)
old_tail = """    #[bitfield(name = "is_crypto", ty = "::core::ffi::c_uint", bits = "0..=0")]
    pub is_crypto: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 7],
    pub context_align: size_t,
}"""
assert text.count(old_tail) == 1
text = text.replace(
    old_tail,
    """    pub is_crypto: [u8; 1],
    pub c2rust_padding: [u8; 7],
    pub context_align: size_t,
}

impl _php_hash_ops {
    /// Bitfield reader (c2rust-bitfields is not a dependency):
    /// the C field is `unsigned int is_crypto:1`, bit 0 of this byte.
    pub fn is_crypto(&self) -> ::core::ffi::c_uint {
        (self.is_crypto[0] & 1) as ::core::ffi::c_uint
    }
}""",
    1,
)
assert text.count(".is_crypto()") == 5
print("dropped _php_hash_ops BitfieldStruct; hand-wrote is_crypto() reader")

# 3. _php_stream bitfields: drop the derive + attributes; no
#    accessor is called in this TU, so none is hand-written.
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
assert text.count(old_derive) == 1
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
    1,
)
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 8, f"expected 8 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
assert ".set___exposed(" not in text and ".is_persistent(" not in text
assert ".set_is_persistent(" not in text and ".set_eof(" not in text
assert ".set_in_free(" not in text
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes (no accessors called)")


# 5. Make the `ext_functions` table pub for harness registration.
old = "static mut ext_functions: [zend_function_entry; 16]"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made ext_functions table pub")

# 6. Publish register_hash_symbols; drop its call from
#    zm_startup_hash (harness owns the constants per request).
old_syms = 'unsafe extern "C" fn register_hash_symbols(mut module_number: ::core::ffi::c_int) {'
assert text.count(old_syms) == 1
text = text.replace(
    old_syms,
    'pub unsafe extern "C" fn register_hash_symbols(mut module_number: ::core::ffi::c_int) {',
    1,
)
print("made register_hash_symbols pub")
old_call = "    register_hash_symbols(module_number);\n"
assert text.count(old_call) == 1
text = text.replace(
    old_call,
    "    // NOTE (round 14): register_hash_symbols() is NOT called\n"
    "    // here — the harness calls it per request (same split as\n"
    "    // the round-12 password fixup: the constants table is\n"
    "    // rebuilt per request, but zm_startup_hash runs Once).\n",
    1,
)
print("removed register_hash_symbols call from zm_startup_hash")

# 7. Split the HashContext class registration out of
#    zm_startup_hash into a per-request `hash_register_classes()`
#    (same split as the date module's `date_register_classes`):
#    the harness rebuilds the class table on every request, so a
#    Once-registered class would vanish after the first request,
#    while the hashtable init + algo registration must run exactly
#    Once (re-init would leak the buckets; re-adding the algos
#    would fail the duplicate hash add). After the split,
#    zm_startup_hash is hashtable + algos only.
marker = "    php_hashcontext_ce = register_class_HashContext();\n"
assert text.count(marker) == 1
start = text.index(marker)
end_marker = "    return SUCCESS;\n}\n"
end = text.index(end_marker, start)
body = text[start:end]
assert "register_class_HashContext" in body and "php_hashcontext_handlers" in body
new_fn = (
    "/// Per-request HashContext class registration (round 14):\n"
    "/// extracted from zm_startup_hash — the harness rebuilds the\n"
    "/// class table every request, so the class must be re-registered\n"
    "/// each time, while the hashtable + algo registration in\n"
    "/// zm_startup_hash runs Once.\n"
    "pub unsafe extern \"C\" fn hash_register_classes() {\n"
    + body
    + "}\n\n"
)
text = text[:start] + "    hash_register_classes();\n" + text[end:]
pos = text.index(end_marker, start)
insert_at = pos + len(end_marker)
text = text[:insert_at] + "\n" + new_fn + text[insert_at:]
assert text.count("pub unsafe extern \"C\" fn hash_register_classes() {") == 1
print("split HashContext class registration into per-request hash_register_classes()")

save(MODULE, text)
