#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_signal.c (round 8, module 9).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_signal/src/zend_signal.rs; this fixup
loads that path and writes src/zend_signal.rs.

1. Standard preamble drop. Nothing else: 0 failed functions, 0
extern types, 0 asm/f128/intrinsics/VaList/alloca sites, no
`zend_ce_closure` importer-quirk functions, no bitfields, no
`zend_call_stack_position`.

Note on linking: this TU calls the POSIX signal functions
(`sigemptyset`, `sigaddset`, `sigprocmask`, `sigaction`) — all
real libc symbols, added to gen-shim.py's LIBC set in this round
(verified with `nm -D`) so gen-shim never stubs them.

448-line TU; defines the signal-handling layer
(`zend_signal_startup`, `zend_signal_init`,
`zend_signal_activate` / `zend_signal_deactivate`,
`zend_signal`, `zend_sigaction`,
`zend_signal_handler_unblock`). The VM's timeout / SIGTERM
handling routes through here.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "zend_signal"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_signal/src/zend_signal.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble drop only (as expected)")

save(MODULE, text)
