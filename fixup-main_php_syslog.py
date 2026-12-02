#!/usr/bin/env python3
"""Fix up c2rust output for main/php_syslog.c (round 13).

php_openlog/php_closelog/php_syslog_str/php_syslog — the syslog(3)
wrappers ext/standard/syslog.c calls. Needed because the syslog
e2e test hits the gen-shim abort-stub for php_openlog otherwise.

1. Standard preamble drop.
2. 2 extern types -> opaque structs (fixup_common.opaque_types):
   "_zend_unserialize_data", "_zend_serialize_data".
3. VaList: the variadic `php_syslog(priority, format, ...)` uses
   c2rust's `::core::ffi::VaListImpl` (does not exist on stable
   Rust) — reuse round 4's hand-written `VaListImpl`
   (zend_API.rs) exactly like main_main.rs does:
   `args_0 = VaListImpl::from_va_list(args.clone());`.
   The `zend_vstrpprintf` extern decl keeps `::core::ffi::VaList`
   (the type exists; `VaListImpl::as_va_list()` returns one).

Clean transpile otherwise: 0 asm/f128/intrinsics/alloca/
bitfield sites, no `zend_ce_closure` importer-quirk functions.

129-line TU; defines php_syslog_str, php_openlog, php_closelog,
php_syslog.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_php_syslog"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_php_syslog/src/php_syslog.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/bitfield sites (as expected)")

# 3. VaListImpl: import the hand-written one, convert the received
#    variadic args at the php_syslog entry.
assert text.count("::core::ffi::VaListImpl") == 1
text = text.replace(
    "    let mut args_0: ::core::ffi::VaListImpl;",
    "    let mut args_0: VaListImpl;",
    1,
)
old = "    args_0 = args.clone();\n"
assert text.count(old) == 1
text = text.replace(
    old,
    "    args_0 = VaListImpl::from_va_list(args.clone());\n",
    1,
)
anchor = "#[no_mangle]\npub unsafe extern \"C\" fn php_syslog_str("
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    "// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)\n"
    "// instead of a local copy; stable Rust has no VaListImpl and\n"
    "// no VaList::arg / VaList::as_va_list (E0599).\n"
    "use crate::zend_API::VaListImpl;\n\n"
    + anchor,
    1,
)
assert "::core::ffi::VaListImpl" not in text
assert "VaList" in text
print("VaListImpl wired (php_syslog)")

save(MODULE, text)
