#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_gc.c (round 3, module 2).

Clean transpile: no asm, no intrinsics, no VaList, no f128. Only the
standard preamble drop + extern-type replacement.

NOT deleted here (handled at integration time):
- `gc_possible_root` / `gc_remove_from_buffer` are now real definitions
  here; the shim's no-op stubs must be deleted when this module is wired in.
- `zend_fiber_resume/start/suspend`, `zend_weakmap_get_*`,
  `object_init_ex` are extern decls here and are NOT translated yet —
  the shim gains abort-stubs for them.
- `zend_ce_fiber` (zend_fibers.c) and `zend_string_init_interned`
  (zend_string.c — check whether the translated zend_string.rs defines
  it; if not, the shim gains a null fn-pointer static) are extern
  statics here.
- `zend_error` / `zend_error_noreturn` resolve to Zend/zend.c (round 3);
  `zend_exception_set_previous`, `zend_objects_destroy_object`,
  `zend_objects_store_del` resolve to zend_exceptions.c / zend_objects.c
  (round 3).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_gc"
EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_fiber_stack",
    "_zend_strtod_bigint",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
assert "core::intrinsics" not in text and "f128" not in text
save(MODULE, text)
