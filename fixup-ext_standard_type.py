#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/type.c (round 11, module 20).

Pulled in as a dependency of the uniqid/microtime e2e test:
`is_numeric()` calls `zflf_is_numeric_1` here. type.c is 467 C
lines: gettype/get_debug_type/settype/intval/floatval/boolval/
strval/is_null/is_resource/is_bool/is_int/is_float/is_string/
is_array/array_is_list/is_object/is_numeric/is_scalar/
is_callable/is_iterable — a whole family of builtins at once.

1. Standard preamble drop.
2. Extern types -> opaque structs: _zend_serialize_data,
   _zend_unserialize_data. No bitfields, no alloca, no asm,
   0 failed functions.
"""
from fixup_common import drop_preamble, opaque_types, save
import os

ROOT = "/home/hatch/workspace/php-c2rust"

with open(os.path.join(ROOT, "transpile", "ext_standard_type", "src", "type.rs")) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, ["_zend_serialize_data", "_zend_unserialize_data"])
save("ext_standard_type", text)
print("ext_standard_type: saved src/ext_standard_type.rs")
