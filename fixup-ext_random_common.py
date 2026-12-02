#!/usr/bin/env python3
"""Fixups for the ext/random modules (round 14).

1. Extern types -> zero-sized structs. c2rust emitted the opaque
   C types (`_zend_unserialize_data`, `_zend_serialize_data`,
   `_zend_strtod_bigint`, `_zend_fiber`, `_zend_fiber_context`)
   as `pub type X;` inside the extern block, which needs nightly
   `extern_types` (E0658). Every one is only ever used behind a
   pointer via a `pub type A = B;` alias (verified per module:
   each name occurs only in its decl + its alias), so empty
   structs are exactly equivalent. Same fix as fixup-ext_pcre.py
   step 4b. Applied generically to every ext_random_*.rs module
   that has such decls.
2. Cross-module `PHPAPI inline` helpers need #[no_mangle] + pub
   (gen-shim only counts #[no_mangle] fns as "defined").
3. `max_align_t.__clang_max_align_nonce2: ::f128::f128` in
   ext_random_zend_utils.rs -> `u128` (the `f128` crate does not
   exist). Same fix as zend.rs / zend_alloc.rs / main_main.rs
   ("was the 128-bit float type (no f128 crate)"): __float128 is
   16 bytes / 16-byte aligned, same as u128, and the struct is
   only used for alignment (a field of a union).

Re-runnable: every step asserts its preconditions.
"""
import re

MODULES = [
    "ext_random_engine_mt19937",
    "ext_random_engine_pcgoneseq128xslrr64",
    "ext_random_engine_secure",
    "ext_random_engine_user",
    "ext_random_engine_xoshiro256starstar",
    "ext_random_gammasection",
    "ext_random_random",
    "ext_random_randomizer",
    "ext_random_zend_utils",
]

for mod in MODULES:
    path = f"/home/hatch/workspace/php-c2rust/src/{mod}.rs"
    text = open(path).read()
    decls = re.findall(r"    pub type (\w+);\n", text)
    if not decls:
        print(f"{mod}: no extern-type decls, skipping")
        continue
    # Each decl name must occur only in its decl + its alias
    # (word-boundary count == 2).
    for name in decls:
        n = len(re.findall(rf"\b{name}\b", text))
        assert n == 2, f"{mod}: {name} occurs {n} times, not just decl+alias"
    for name in decls:
        old = f"    pub type {name};\n"
        assert text.count(old) == 1, f"{mod}: {name}"
        text = text.replace(old, "", 1)
    structs = (
        "// Opaque C types (round 14): c2rust emitted these as extern\n"
        "// types, which need nightly `extern_types`. They are only ever\n"
        "// used behind pointers (via the `pub type X = ...` aliases\n"
        "// below), so zero-sized structs are exactly equivalent.\n"
        + "".join(
            f"pub struct {name} {{ _private: [u8; 0] }}\n"
            for name in decls
        )
        + "\n"
    )
    anchor = 'extern "C" {'
    assert text.count(anchor) == 1, mod
    text = text.replace(anchor, structs + anchor, 1)
    open(path, "w").write(text)
    print(f"{mod}: replaced {len(decls)} extern types with zero-sized structs")

# 2. Cross-module `PHPAPI inline` helpers need #[no_mangle] + pub
#    (gen-shim only counts #[no_mangle] fns as "defined" — the
#    round-14 hash lesson). Without it the shim keeps an abort-stub
#    that shadows the real definition, and the first mt_srand() call
#    aborts the test binary on php_random_mt19937_seed32.
#    - php_random_mt19937_seed32 (engine_mt19937.c:128), called from
#      random.c (mt_srand / php_random_default_status seeding).
#    - php_random_xoshiro256starstar_seed256
#      (engine_xoshiro256starstar.c), called from zend_utils.c.
for mod, fn in [
    ("ext_random_engine_mt19937", "php_random_mt19937_seed32"),
    ("ext_random_engine_xoshiro256starstar", "php_random_xoshiro256starstar_seed256"),
]:
    path = f"/home/hatch/workspace/php-c2rust/src/{mod}.rs"
    text = open(path).read()
    old = f'unsafe extern "C" fn {fn}('
    assert text.count(old) == 1, f"{mod}: {fn}"
    assert f"#[no_mangle]\npub unsafe extern \"C\" fn {fn}(" not in text
    text = text.replace(old, f'#[no_mangle]\npub unsafe extern "C" fn {fn}(', 1)
    open(path, "w").write(text)
    print(f"{mod}: made {fn} #[no_mangle] pub")

# 3. f128 in zend_utils.
path = "/home/hatch/workspace/php-c2rust/src/ext_random_zend_utils.rs"
text = open(path).read()
old = "pub __clang_max_align_nonce2: ::f128::f128,"
assert text.count(old) == 1
text = text.replace(
    old,
    "pub __clang_max_align_nonce2: u128, // was the 128-bit float type (no f128 crate)",
    1,
)
assert "::f128" not in text
open(path, "w").write(text)
print("ext_random_zend_utils: max_align_t nonce2 ::f128::f128 -> u128")
