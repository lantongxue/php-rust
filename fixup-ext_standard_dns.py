#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/dns.c (round 12).

gethostname/gethostbyname/gethostbynamel/dns_check_record/
dns_get_record/dns_get_mx. No MINIT (the standard extension's MINIT
does not register anything for dns.c).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_dns/src/dns.rs (not
ext_standard_dns.rs); this fixup loads that path and writes
src/ext_standard_dns.rs.

1. Standard preamble drop.
2. 2 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data.
   (No _IO_* / _zend_strtod_bigint / _zend_encoding / _zend_fiber
   here; `__res_state` and `HEADER` are defined in this TU.)
3. Bitfields (the c2rust-bitfields crate is not a dependency):
   - `HEADER` (arpa/nameser.h DNS header, 12 bytes = 3 x u32):
     drop the derive + the 15 `#[bitfield]` attributes and
     hand-write all 15 setters (called at 3 init sites) + the 4
     getters this TU reads (qdcount x2, ancount x3, nscount x1,
     arcount x1). Storage is read/written as a little-endian
     u128 (12 bytes, zero-padded); bit offsets are the ones in
     the attributes (id 0..=15, rd 16, tc 17, aa 18, opcode
     19..=22, qr 23, rcode 24..=27, cd 28, ad 29, unused 30,
     ra 31, qdcount 32..=47, ancount 48..=63, nscount 64..=79,
     arcount 80..=95). This matches the C little-endian layout
     (the callers byte-swap the 16-bit counts with __bswap_16,
     as the C does — the raw memory layout is network order).
   - `__res_state` (glibc resolver state, 4 bitfield attributes):
     drop the derive + attributes; NO accessor is called in
     this TU, so none is hand-written.

The TU calls the glibc resolver directly: `__res_ninit`,
`res_nsearch`, `__res_nclose`, plus dn_skipname/dn_expand/
inet_ntop. Those are libc symbols — the stub-vs-`nm -D` audit
after landing must confirm none of them is stubbed (note:
`__res_ninit`/`__res_nclose` are GLIBC_PRIVATE-versioned;
`nm -D` still lists them, so the audit sees them).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

1,152-line TU; defines zif_gethostname, zif_gethostbyaddr,
zif_gethostbyname, zif_gethostbynamel, zif_dns_check_record,
zif_dns_get_record, zif_dns_get_mx.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_dns"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_dns/src/dns.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

# HEADER fields: (name, lo_bit, width). Offsets from the
# #[bitfield] attributes in the c2rust output.
HEADER_FIELDS = [
    ("id", 0, 16),
    ("rd", 16, 1),
    ("tc", 17, 1),
    ("aa", 18, 1),
    ("opcode", 19, 4),
    ("qr", 23, 1),
    ("rcode", 24, 4),
    ("cd", 28, 1),
    ("ad", 29, 1),
    ("unused", 30, 1),
    ("ra", 31, 1),
    ("qdcount", 32, 16),
    ("ancount", 48, 16),
    ("nscount", 64, 16),
    ("arcount", 80, 16),
]
# Getters this TU actually reads (verified by grep):
# qdcount x2, ancount x3, nscount x1, arcount x1.
HEADER_GETTERS = ["qdcount", "ancount", "nscount", "arcount"]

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

# 3. Drop both BitfieldStruct derives + all 19 #[bitfield] attributes.
for struct_name in ("HEADER", "__res_state"):
    old = (
        f"#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct {struct_name} {{"
    )
    assert text.count(old) == 1, struct_name
    text = text.replace(
        old,
        f"#[derive(Copy, Clone)]\n#[repr(C)]\npub struct {struct_name} {{",
        1,
    )
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 19, f"expected 19 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("dropped HEADER + __res_state BitfieldStruct derives + 19 bitfield attributes")

# 3b. Hand-write the HEADER accessors this TU calls.
HEADER_STORAGE = "id_rd_tc_aa_opcode_qr_rcode_cd_ad_unused_ra_qdcount_ancount_nscount_arcount"
# 1 struct-field decl + 3 struct-literal inits (one per init site).
assert text.count(HEADER_STORAGE) == 4, text.count(HEADER_STORAGE)
for name, _, _ in HEADER_FIELDS:
    assert text.count(f".set_{name}(") == 3, name
for name in HEADER_GETTERS:
    assert text.count(f".{name}()") >= 1, name
assert text.count(".id()") == 0 and text.count(".rd()") == 0

lines = [
    "",
    "// Hand-written bitfield accessors (round 12): the c2rust-bitfields",
    "// derive was dropped (the crate is not a dependency). The 12-byte",
    "// storage is read/written as a little-endian u128 (zero-padded);",
    "// bit offsets mirror arpa/nameser.h's HEADER bitfield order.",
    "impl HEADER {",
    "    fn bits(&self) -> u128 {",
    "        let mut b = [0u8; 16];",
    f"        b[..12].copy_from_slice(&self.{HEADER_STORAGE});",
    "        u128::from_le_bytes(b)",
    "    }",
    "    fn set_bits(&mut self, bits: u128) {",
    "        let b = bits.to_le_bytes();",
    f"        self.{HEADER_STORAGE}.copy_from_slice(&b[..12]);",
    "    }",
]
for name, lo, width in HEADER_FIELDS:
    mask = (1 << width) - 1
    lines.append(f"    pub fn set_{name}(&mut self, value: u32) {{")
    lines.append(f"        let bits = (self.bits() & !({mask}u128 << {lo})) | (((value as u128) & {mask}) << {lo});")
    lines.append("        self.set_bits(bits);")
    lines.append("    }")
for name in HEADER_GETTERS:
    lo = dict((n, (l, w)) for n, l, w in HEADER_FIELDS)[name][0]
    width = dict((n, (l, w)) for n, l, w in HEADER_FIELDS)[name][1]
    mask = (1 << width) - 1
    lines.append(f"    pub fn {name}(&self) -> u32 {{")
    lines.append(f"        ((self.bits() >> {lo}) & {mask}u128) as u32")
    lines.append("    }")
lines.append("}")
impl_block = "\n".join(lines) + "\n"

marker = "pub type res_state = *mut __res_state;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote HEADER setters (15) + getters (qdcount/ancount/nscount/arcount)")

save(MODULE, text)
