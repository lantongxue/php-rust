#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_variables.c (round 2, module 2).

Same pattern as fixup-zend_alloc.py:
1. Drop the `#![allow(...)]` / `#![feature(...)]` preamble (the crate root
   already allows the lints; stable Rust has no `extern_types` feature).
2. Replace the 3 `pub type X;` extern-type decls with opaque `#[repr(C)]`
   structs (pointer-only uses).
No inline asm, no VaList, no f128 in this TU.
"""
import sys

SRC = "/home/hatch/workspace/php-c2rust/transpile/zend_variables/src/zend_variables.rs"
DST = "/home/hatch/workspace/php-c2rust/src/zend_variables.rs"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

with open(SRC) as f:
    text = f.read()

# 1. Drop #![...] preamble lines.
lines = text.split("\n")
kept = []
i = 0
skipped_attrs = 0
while i < len(lines):
    line = lines[i]
    if line.startswith("#!["):
        skipped_attrs += 1
        while not lines[i].rstrip().endswith(")]"):
            i += 1
        i += 1
        continue
    kept.append(line)
    i += 1
text = "\n".join(kept)
print(f"dropped preamble attributes: {skipped_attrs}")
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "VaListImpl" not in text and "f128" not in text

# 2. Replace extern types with opaque structs.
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

with open(DST, "w") as f:
    f.write(text)
print(f"wrote {DST} ({len(text.splitlines())} lines)")
