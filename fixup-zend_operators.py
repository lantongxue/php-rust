#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_operators.c (round 2, module 3).

1. Drop the `#![allow(...)]` / `#![feature(...)]` preamble (stable Rust;
   the SSE2 intrinsics used by zend_str_tolower_impl are stable on x86_64).
2. Replace the 8 `pub type X;` extern-type decls with opaque `#[repr(C)]`
   structs (pointer-only uses).
3. `__m128i_u` (the unaligned 128-bit vector type from emmintrin.h,
   `typedef __m128i __m128i_u`): c2rust skipped the typedef as an
   unsupported vector type but still uses it in __loadu_si128 /
   __storeu_si128 and in _mm_storeu_si128 calls. Alias it to __m128i,
   as was done for zend_hash.rs in round 1.
4. Make the `executor_globals` / `compiler_globals` extern statics `pub`,
   so tests can set EG(precision) (PHP's default is 14; the zeroed globals
   give 0, which would format floats with 1 significant digit).
No inline asm in this TU: it was transpiled with -fsanitize=memory, which
makes __has_feature(memory_sanitizer) true and selects the portable C
fallback of the fast_long_* asm-goto blocks in Zend/zend_operators.h
(c2rust 0.22.1 has no asm-goto support). No VaList, no f128.
"""
SRC = "/home/hatch/workspace/php-c2rust/transpile/zend_operators/src/zend_operators.rs"
DST = "/home/hatch/workspace/php-c2rust/src/zend_operators.rs"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_encoding",
    "_zend_ini_parser_param",
]

with open(SRC) as f:
    text = f.read()

lines = text.split("\n")
kept = []
i = 0
skipped = 0
while i < len(lines):
    line = lines[i]
    if line.startswith("#!["):
        skipped += 1
        while not lines[i].rstrip().endswith(")]"):
            i += 1
        i += 1
        continue
    kept.append(line)
    i += 1
text = "\n".join(kept)
print(f"dropped preamble attributes: {skipped}")
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "VaListImpl" not in text and "f128" not in text

opaque = []
for name in EXTERN_TYPES:
    decl = f"    pub type {name};\n"
    assert decl in text, f"extern type decl not found: {name}"
    text = text.replace(decl, "", 1)
    opaque.append(
        f"// Opaque forward declaration (c2rust emitted this as an extern type,\n"
        f"// which is unstable on stable Rust; an empty repr(C) struct is equivalent\n"
        f"// for the pointer-only uses in this translation).\n"
        f"#[repr(C)]\npub struct {name} {{\n    _private: [u8; 0],\n}}\n"
    )
marker = 'extern "C" {'
idx = text.index(marker)
text = text[:idx] + "\n".join(opaque) + "\n" + text[idx:]
print(f"replaced {len(EXTERN_TYPES)} extern types with opaque structs")

# __m128i_u alias (after the cfg'd __m128i imports, before the extern block).
alias = (
    "// __m128i_u is the unaligned 128-bit vector type from emmintrin.h\n"
    "// (typedef __m128i __m128i_u); c2rust skipped the typedef as an\n"
    "// unsupported vector type but still uses it. Same fix as zend_hash.rs.\n"
    "#[cfg(any(target_arch = \"x86\", target_arch = \"x86_64\"))]\n"
    "pub type __m128i_u = __m128i;\n"
)
assert "__m128i_u" in text
text = text.replace(marker, alias + "\n" + marker, 1)
print("added __m128i_u alias")

# Make the globals extern statics pub so tests can set EG(precision).
for name, ty in [
    ("compiler_globals", "_zend_compiler_globals"),
    ("executor_globals", "zend_executor_globals"),
]:
    decl = f"    static mut {name}: {ty};"
    assert decl in text, f"globals decl not found: {decl}"
    text = text.replace(decl, f"    pub static mut {name}: {ty};", 1)
print("made executor_globals/compiler_globals extern statics pub")

with open(DST, "w") as f:
    f.write(text)
print(f"wrote {DST} ({len(text.splitlines())} lines)")
