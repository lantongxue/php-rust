#!/usr/bin/env python3
"""Fix up c2rust output for ext/uri/*.c (round 11, modules 7-11).

NOTE: c2rust names its output after the C file, so each transpile
lives at transpile/<module>/src/<cfile>.rs; this fixup loads those
paths and writes src/<module>.rs.

1. Standard preamble drop.
2. Extern types -> opaque structs (fixup_common.opaque_types).
   php_uri_common / uri_parser_rfc3986 / uri_parser_whatwg /
   php_uri share 5: _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_fiber, _zend_fiber_context.
   uri_parser_php_parse_url has only the first 2.
3. php_uri.c only: make `zm_startup_uri` (the MINIT) pub so the
   harness can call it directly — same pattern as round 9's
   `zm_startup_json`. It registers the Uri classes and the three
   URI parsers (rfc3986, whatwg, php_parse_url) into the
   `uri_parsers` hash, which is what `php_stream_get_uri_parser`
   (main/streams.c) reads when the http/ftp wrappers open a URL.
   The whatwg RINIT (`zm_activate_uri_parser_whatwg`) is NOT
   wired: it only initialises per-request whatwg state, and the
   stream stack uses the php_parse_url parser.

Clean transpiles otherwise: 0 failed functions, 0 f128/intrinsics/
VaList/alloca/asm sites, no bitfields, no zend_ce_closure
importer-quirk functions.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

EXTERN_TYPES_5 = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]
EXTERN_TYPES_2 = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

MODULES = {
    "ext_uri_php_uri_common": ("php_uri_common", EXTERN_TYPES_5),
    "ext_uri_uri_parser_php_parse_url": ("uri_parser_php_parse_url", EXTERN_TYPES_2),
    "ext_uri_uri_parser_rfc3986": ("uri_parser_rfc3986", EXTERN_TYPES_5),
    "ext_uri_uri_parser_whatwg": ("uri_parser_whatwg", EXTERN_TYPES_5),
    "ext_uri_php_uri": ("php_uri", EXTERN_TYPES_5),
}

for module, (cfile, extern_types) in MODULES.items():
    src_path = f"/home/hatch/workspace/php-c2rust/transpile/{module}/src/{cfile}.rs"
    with open(src_path) as f:
        text = f.read()

    text = drop_preamble(text)
    text = opaque_types(text, extern_types)

    assert "asm!" not in text and "c2rust_asm_casts" not in text
    assert "::f128::f128" not in text
    assert "core::intrinsics" not in text
    assert "zend_ce_closure" not in text
    assert "alloca(" not in text and "do_alloca" not in text
    assert "::core::ffi::VaListImpl" not in text
    assert "BitfieldStruct" not in text and "#[bitfield" not in text
    print(f"{module}: no asm/f128/intrinsics/alloca/VaList/bitfield/closure-quirk sites")

    if module == "ext_uri_php_uri":
        old = 'unsafe extern "C" fn zm_startup_uri('
        assert text.count(old) == 1, "zm_startup_uri not found"
        text = text.replace(old, "pub " + old, 1)
        print("ext_uri_php_uri: made zm_startup_uri pub for harness registration")

    save(module, text)
    print(f"{module}: saved src/{module}.rs")
