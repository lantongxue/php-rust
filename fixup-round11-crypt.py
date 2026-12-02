#!/usr/bin/env python3
"""Fix up c2rust output for the crypt family (round 11, step 4,
modules 21-26): ext/standard/crypt.c, crypt_sha256.c,
crypt_sha512.c, php_crypt_r.c, crypt_blowfish.c, crypt_freesec.c.

NOTE: c2rust names its output after the C file, so each transpile
lives at transpile/<module>/src/{crypt,crypt_sha256,crypt_sha512,
php_crypt_r,crypt_blowfish,crypt_freesec}.rs; this fixup loads those
paths and writes src/<module>.rs.

- crypt_blowfish.c / crypt_freesec.c are NOT in php-src's
  327-entry compile_commands.json (bear missed them, although the
  C build compiles them — crypt_blowfish.o / crypt_freesec.o
  exist). They were transpiled with the augmented 329-entry DB
  kept at ~/workspace/php-c2rust/compile_commands.json (the two
  entries cloned from crypt.c's flags); php-src itself was not
  touched.
- 0 failed functions in all six. The "alloca" hits in the sha256/
  sha512 outputs are c2rust's `alloca_allocations: Vec<Vec<u8>>`
  VLA emulation, not real alloca calls — fine.
- Only crypt.c and php_crypt_r.c have extern types to opaque-ify
  (_zend_serialize_data, _zend_unserialize_data). No bitfields,
  no asm in any of the six.
- The sha256/sha512 outputs need a `*mut c_void` cast on the
  `alloca_allocations...as_mut_ptr()` else-branch of each of the 4
  VLA sites per file: c2rust's VLA emulation leaves the branches
  as `*mut c_void` vs `*mut u8` (E0308); block_pass.rs got the
  cast from c2rust, these two did not.
- No MINIT wiring needed: `zm_startup_crypt` only calls
  `php_init_crypt_r`, which is an empty function in C; DES table
  init is lazy via `_crypt_extended_init_r`'s own guard, called
  from the php_crypt paths.
"""
import os

from fixup_common import drop_preamble, opaque_types, save

ROOT = "/home/hatch/workspace/php-c2rust"

MODULES = [
    ("ext_standard_crypt", "crypt",
     ["_zend_serialize_data", "_zend_unserialize_data"]),
    ("ext_standard_crypt_sha256", "crypt_sha256", []),
    ("ext_standard_crypt_sha512", "crypt_sha512", []),
    ("ext_standard_php_crypt_r", "php_crypt_r",
     ["_zend_serialize_data", "_zend_unserialize_data"]),
    ("ext_standard_crypt_blowfish", "crypt_blowfish", []),
    ("ext_standard_crypt_freesec", "crypt_freesec", []),
]


def load(module, cfile):
    with open(os.path.join(ROOT, "transpile", module, "src", cfile + ".rs")) as f:
        return f.read()


for module, cfile, opaque in MODULES:
    text = load(module, cfile)
    text = drop_preamble(text)
    if opaque:
        text = opaque_types(text, opaque)
    if module in ("ext_standard_crypt_sha256", "ext_standard_crypt_sha512"):
        # c2rust's VLA emulation: `tmp_key`/`tmp_salt`/`p_bytes`/
        # `s_bytes` are stack VLAs in C; c2rust emits
        # `if use_heap { _emalloc*() /* *mut c_void */ } else {
        # alloca_allocations...as_mut_ptr() /* *mut u8 */ }`.
        # The branches must have the same type before the outer
        # `as *mut c_char` cast, but c2rust forgot the
        # `as *mut c_void` on the else branch here (block_pass.rs
        # got it). Add it to all 4 sites per file (8 total).
        needle = "alloca_allocations.last_mut().unwrap().as_mut_ptr()"
        n = text.count(needle)
        assert n == 4, f"{module}: expected 4 VLA sites, found {n}"
        text = text.replace(
            needle, needle + " as *mut ::core::ffi::c_void"
        )
        print(f"{module}: added *mut c_void cast to 4 VLA else-branches")
    save(module, text)
    print(f"{module}: saved src/{module}.rs")
