#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_objects.c (round 3, module 5).

Clean transpile: no asm, no intrinsics, no VaList, no f128. Only the
standard preamble drop + extern-type replacement.

NOT deleted here (handled at integration time):
- `zend_objects_new` / `zend_objects_destroy_object` are now real
  definitions here; the shim's abort-stubs for them must be deleted when
  this module is wired in. (`zend_objects_store_del` is NOT here — it
  lives in Zend/zend_objects_API.c, not yet translated — so the shim's
  `zend_objects_store_del` stub stays.)
- `zend_objects_store_init` / `zend_objects_store_destroy` /
  `zend_objects_store_call_destructors` /
  `zend_objects_store_free_object_storage` /
  `zend_objects_store_mark_destructed` are extern decls here and are
  defined by Zend/zend_objects_API.c (not translated yet) — the shim
  gains abort-stubs for them.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_objects"
EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
assert "core::intrinsics" not in text and "f128" not in text
save(MODULE, text)
