#!/usr/bin/env python3
"""Fix up the c2rust output for Zend/zend_objects_API.c (round 3).

The transpile is clean: 0 failed functions, no extern types, no asm,
no VaList, no intrinsics, no f128. Only the preamble attributes need
dropping. See fixup_common.py for the shared helpers.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_objects_API"

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(
    text,
    [
        "_zend_ini_entry",
        "_zend_unserialize_data",
        "_zend_serialize_data",
        "_zend_strtod_bigint",
        "_zend_fiber_stack",
    ],
)

save(MODULE, text)
