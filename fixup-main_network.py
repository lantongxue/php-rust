#!/usr/bin/env python3
"""Fix up c2rust output for main/network.c (round 8, module 19).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_network/src/network.rs; this fixup
loads that path and writes src/main_network.rs.

1. Standard preamble drop + extern-type replacement (14 types: the
   5 standard ones plus 9 sockaddr_* variants, all pointer-only uses).
2. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes. No accessor is called in this TU, so no
   accessor is hand-written and the `[u8; 2]` storage field stays as-is.

Note on linking: this TU calls the rest of the socket family
(getsockname/connect/getpeername/getsockopt/setsockopt/accept/
getaddrinfo/freeaddrinfo/gai_strerror/gethostbyname — all real libc,
@@GLIBC_2.2.5, in gen-shim.py's LIBC set; inet_pton/inet_ntop were
already there) plus socket/bind/poll/fcntl (also in the LIBC set).

1429-line TU; defines the network layer: `php_network_getaddresses`,
`php_network_connect_socket` / `php_network_connect_socket_to_host`,
`php_network_bind_socket_to_local_addr`, `php_network_accept_incoming`,
`php_network_get_sock_name` / `php_network_get_peer_name`,
`php_network_populate_name_from_sockaddr`,
`php_network_gethostbyname`. This is what makes xp_socket.c's
`php_stream_generic_socket_factory` actually connect.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_network"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_network/src/network.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "sockaddr_x25",
    "sockaddr_ns",
    "sockaddr_iso",
    "sockaddr_ipx",
    "sockaddr_inarp",
    "sockaddr_eon",
    "sockaddr_dl",
    "sockaddr_ax25",
    "sockaddr_at",
])

# 2. _php_stream bitfields: drop derive + attributes; no accessors used.
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
assert text.count(old_derive) == 1
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
    1,
)
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 8, f"expected 8 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes (no accessors used)")

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("clean transpile: preamble + opaque types + bitfields (as expected)")

save(MODULE, text)
