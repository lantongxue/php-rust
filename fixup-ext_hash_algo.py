#!/usr/bin/env python3
"""Fix up c2rust output for one ext/hash algo TU (round 14).

Usage: python3 fixup-ext_hash_algo.py <suffix>
  e.g. python3 fixup-ext_hash_algo.py md
  -> transpile/ext_hash_md/src/hash_md.rs -> src/ext_hash_md.rs

Shared shape of every algo TU (verified by survey):
1. Standard preamble drop.
2. 2 extern types -> opaque structs: _zend_unserialize_data,
   _zend_serialize_data.
3. `_php_hash_ops` bitfield: one bitfield, `unsigned int
   is_crypto:1` (bit 0 of a [u8; 1]). Drop the BitfieldStruct
   derive + the is_crypto/padding attributes, keep the byte
   fields, and hand-write is_crypto() / set_is_crypto(). The
   reader is unused in most algo TUs, but the setter IS used:
   c2rust builds the ops tables in `run_static_initializers`
   (.init_array) and calls `init.set_is_crypto(...)` there.

Special cases:
- tiger: PHP_TIGER_CTX has a second bitfield, `unsigned int
  passes:1`, read 4x and written 1x (`.set_passes(1)`). Drop its
  derive + attrs too and hand-write passes() / set_passes().
- sha_ni / sha_sse2: NOT handled here (separate fixups —
  dropped intrinsic functions, see fixup-ext_hash_sha_ni.py /
  fixup-ext_hash_sha_sse2.py).
- xxhash: one `asm!` site — the empty compiler-barrier asm from
  XXH3_initCustomSecret_withSeed (stable asm!, but Rust 1.99
  rejects an asm! whose argument is never used, so the fixup
  replaces it with `black_box`, the standard barrier). It also
  needs the __m128i_u alias (see fixup-ext_hash_sha_sse2.py note).

Clean transpile otherwise: 0 failed functions, 0 f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

SUFFIX = sys.argv[1]
assert SUFFIX not in ("sha_ni", "sha_sse2"), "use the dedicated fixup for SIMD TUs"
MODULE = "ext_hash_" + SUFFIX
SRC_PATH = f"/home/hatch/workspace/php-c2rust/transpile/{MODULE}/src/hash_{SUFFIX}.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "zend_call_stack_position" not in text
assert "c2rust_asm_casts" not in text
n_asm = text.count("asm!")
if SUFFIX == "xxhash":
    assert n_asm == 1, f"expected exactly the 1 barrier asm! site, found {n_asm}"
else:
    assert n_asm == 0, f"unexpected asm! sites: {n_asm}"
print(f"[{SUFFIX}] no f128/intrinsics/VaList/alloca/closure-quirk sites"
      + (" (1 known barrier asm! kept)" if SUFFIX == "xxhash" else ""))

# 3. _php_hash_ops bitfield: drop the derive + the two bitfield
#    attributes, keep the byte fields. No accessor: nothing in an
#    algo TU reads is_crypto().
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
    /// Bitfield accessors (c2rust-bitfields is not a dependency):
    /// the C field is `unsigned int is_crypto:1`, bit 0 of this byte.
    /// The reader is unused in most algo TUs, but the setter IS used:
    /// c2rust builds the ops tables in `run_static_initializers`
    /// (.init_array) and calls `init.set_is_crypto(...)` there.
    pub fn is_crypto(&self) -> ::core::ffi::c_uint {
        (self.is_crypto[0] & 1) as ::core::ffi::c_uint
    }
    pub fn set_is_crypto(&mut self, v: ::core::ffi::c_uint) {
        self.is_crypto[0] = (self.is_crypto[0] & !1) | (v as u8 & 1);
    }
}""",
    1,
)
assert text.count(".set_is_crypto(") >= 1, "expected run_static_initializers to call set_is_crypto"
print(f"[{SUFFIX}] dropped _php_hash_ops BitfieldStruct; hand-wrote is_crypto()/set_is_crypto()")

# Tiger extra: PHP_TIGER_CTX.passes bitfield, read 4x + written 1x.
if SUFFIX == "tiger":
    old_ctx = """#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct PHP_TIGER_CTX {"""
    assert text.count(old_ctx) == 1
    text = text.replace(
        old_ctx,
        """#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_TIGER_CTX {""",
        1,
    )
    old_ptail = """    #[bitfield(name = "passes", ty = "::core::ffi::c_uint", bits = "0..=0")]
    pub passes: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 3],
}"""
    assert text.count(old_ptail) == 1
    text = text.replace(
        old_ptail,
        """    pub passes: [u8; 1],
    pub c2rust_padding: [u8; 3],
}

impl PHP_TIGER_CTX {
    /// Bitfield accessors (c2rust-bitfields is not a dependency):
    /// the C field is `unsigned int passes:1`, bit 0 of this byte.
    pub fn passes(&self) -> ::core::ffi::c_uint {
        (self.passes[0] & 1) as ::core::ffi::c_uint
    }
    pub fn set_passes(&mut self, v: ::core::ffi::c_uint) {
        self.passes[0] = (self.passes[0] & !1) | (v as u8 & 1);
    }
}""",
        1,
    )
    assert text.count(".passes()") == 4 and text.count(".set_passes(") == 1
    print("[tiger] dropped PHP_TIGER_CTX BitfieldStruct; hand-wrote passes()/set_passes()")

assert "BitfieldStruct" not in text and "#[bitfield" not in text

# xxhash + the SIMD TUs use __m128i_u (an unaligned __m128i in C)
# for _mm_loadu_si128/_mm_storeu_si128 arguments. c2rust skips the
# typedef (unsupported vector type) and Rust 1.99 does not export
# __m128i_u from core::arch::x86_64, so alias it: Rust's loadu/
# storeu intrinsics take *const/*mut __m128i and perform unaligned
# accesses, which is exactly the C semantics.
if SUFFIX == "xxhash":
    assert "__m128i_u" in text
    anchor = 'pub use ::core::arch::x86_64::{'
    assert anchor in text
    text = text.replace(
        anchor,
        "pub type __m128i_u = __m128i;\n" + anchor,
        1,
    )
    print("[xxhash] aliased __m128i_u = __m128i for loadu/storeu casts")
    # The one asm! site is the empty compiler-barrier asm from
    # XXH3_initCustomSecret_withSeed (`__asm__("" : "+r"(dst16))`).
    # Rust 1.99 rejects an asm! whose argument is never used, so
    # replace it with the standard barrier, black_box, which has
    # the same "compiler must assume the value is live" semantics.
    old_asm = '    asm!("\\n", inlateout(reg) dst16, options(preserves_flags, att_syntax));'
    assert text.count(old_asm) == 1
    text = text.replace(
        old_asm,
        "    dst16 = ::core::hint::black_box(dst16);",
        1,
    )
    print("[xxhash] replaced empty barrier asm! with black_box")

save(MODULE, text)
