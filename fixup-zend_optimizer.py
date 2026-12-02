#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/zend_optimizer.c (round 9,
follow-up 3).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_optimizer/src/zend_optimizer.rs; this fixup
loads that path and writes src/zend_optimizer.rs.

1. Standard preamble drop + extern-type replacement (6 types).
2. `c2rust-bitfields` fix, two SSA structs (`_zend_ssa_var_info`,
   `_zend_ssa_var`, Zend/Optimizer/zend_ssa.h): drop the derive +
   the attributes. This TU calls NONE of their accessors (the
   structs are only passed around as pointers), so no hand-written
   accessors are needed — the same treatment as `_php_stream` in
   fixup-main_output.py.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca sites, no `zend_ce_closure` importer-quirk
functions, no VaList sites.

1,791-line TU; the optimizer entry point: `zend_optimize_script`
(ZEND_API, already pub) and the pass-1/compact helpers. NOTE: this
lands the entry TU only. The passes it calls live in the other 21
files of Zend/Optimizer/ (pass1.c, dce.c, the DFA/SSA passes, ...),
which are NOT translated yet, so those symbols are still gen-shim
abort stubs and `zend_optimize_script` cannot run end-to-end yet;
the harness also never invokes the optimizer (the `zend_optimizer`
function pointer is unset, so compilation skips it). Landing this TU
is still progress: its 26 pub functions are real and the stub count
drops. The next round should take the Optimizer directory as a unit.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_optimizer"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_optimizer/src/zend_optimizer.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber",
    "_zend_fiber_context",
]


def strip_bitfield_attrs(text, struct_name, expected):
    """Remove the #[bitfield(...)] attribute lines inside one struct's
    definition only (from its `pub struct <name> {` line to the
    closing `}`), and return the new text."""
    start = text.index(f"pub struct {struct_name} {{")
    end = text.index("\n}\n", start) + 3
    span = text[start:end]
    new_span, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", span)
    assert n == expected, f"{struct_name}: expected {expected} bitfield attributes, removed {n}"
    return text[:start] + new_span + text[end:]


with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/VaList sites (as expected)")

# 2. SSA bitfield structs: drop the derives + the attributes.
# Zero accessor call sites in this TU, so no impl blocks.
for struct_name, expected in (("_zend_ssa_var_info", 9), ("_zend_ssa_var", 5)):
    old_derive = (
        "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\n"
        f"pub struct {struct_name} {{"
    )
    assert text.count(old_derive) == 1, struct_name
    text = text.replace(
        old_derive,
        "#[derive(Copy, Clone)]\n#[repr(C)]\n" f"pub struct {struct_name} {{",
        1,
    )
    text = strip_bitfield_attrs(text, struct_name, expected)
    print(f"dropped {struct_name} bitfield derive + attributes (0 accessor call sites)")
assert "BitfieldStruct" not in text and "#[bitfield" not in text

save(MODULE, text)
