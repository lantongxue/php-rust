#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/libavifinfo/avifinfo.c (round 13).

The vendored libavifinfo AVIF parser (928 lines) that
ext/standard/image.c's getimagesize path calls via
AvifInfoIdentifyStream / AvifInfoGetFeaturesStream. It is NOT in
php-src's 327-entry compile_commands.json (bear missed it), so it
was transpiled with the augmented 330-entry DB kept at
~/workspace/php-c2rust/compile_commands.json (entry cloned from
image.c's flags — same dir, same flags; avifinfo.c only includes
its own header + libc). If the DB is ever regenerated, re-add the
entry or this transpile cannot be reproduced (same caveat as the
round-11 blowfish/freesec entries).

1. Standard preamble drop.
2. No opaque extern types in this TU (only libc fns).

Clean transpile otherwise: 0 asm/f128/intrinsics/VaList/
alloca/bitfield sites, no `zend_ce_closure` importer-quirk
functions.

928-line TU; defines AvifInfoIdentify, AvifInfoIdentifyStream,
AvifInfoGetFeaturesStream (all pub, used by image.c).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_standard_libavifinfo_avifinfo"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_libavifinfo_avifinfo/src/avifinfo.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk/bitfield sites (as expected)")

save(MODULE, text)
