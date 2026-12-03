#!/usr/bin/env python3
"""Fix up c2rust output for main/main.c (round 8, module 14).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_main/src/main.rs; this fixup
loads that path and writes src/main_main.rs.

1. Standard preamble drop + extern-type replacement (8 types, same
   set as zend.rs).
2. `::f128::f128` in max_align_t -> u128 (no f128 crate; same as
   rounds 2/3).
3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes and hand-write the one accessor this TU
   calls (`set___exposed`, 1 site) — same as round 8's
   fixup-ext_standard_dir.py (bit layout mirrors php_streams.h:
   `__exposed` is bit 4 of the little-endian u16 in the [u8; 2]
   storage field).
4. `_realpath_cache_bucket` bitfield: drop the BitfieldStruct derive
   + the 2 `#[bitfield]` attributes (`is_dir`, padding). No accessor
   is called in this TU, so the `[u8; 1]` storage field stays as-is
   and no accessor is hand-written.
5. alloca: c2rust translates the C `alloca()` branch to a Vec<u8>
   whose `as_mut_ptr()` is `*mut u8`, while the heap branch returns
   `_emalloc(...)` (`*mut c_void`) — E0308. Cast the stack branch to
   `*mut c_void`, exactly as rounds 1 (zend_hash.rs), 3
   (zend_object_handlers.rs) and 4 (zend_API.rs) did.
6. php_printf / php_printf_unchecked are DELETED from this module:
   their c2rust bodies call `php_output_write` (main/output.c, not
   translated), which would write to the process's real stdout/stderr
   instead of the harness's capturing `zend_write`. The hand-written
   src/main_printf.rs provides both (via `zend_vspprintf` +
   `zend_write`), so the symbols stay defined exactly once. When
   output.c is translated AND wired so its direct-write path reaches
   `zend_write`, delete main_printf.rs and restore these two
   functions here.
8. Round 12: the core `ini_entries` table (86 entries, main/main.c)
   is made `pub` so the harness can register it via
   `zend_register_ini_entries_ex` (mirroring php_module_startup,
   which the harness does not call — it would run php_init_config /
   zend_parse_ini_file, a gen-shim abort stub).
9. Round 16: `php_harness_module_startup_done()` flips the module
   startup flags (module_initialized = true, module_startup =
   false), mirroring the end of php_module_startup, which the
   harness never calls — without it `php_verror` attributes every
   runtime error to "PHP Startup" instead of the active function
   name (e.g. "ArrayObject::__construct()").
10. Round 16: `register_main_symbols` is made `pub` so the harness
   can register the 73 main constants (PHP_VERSION / PHP_EOL /
   PHP_INT_MAX / PHP_OS / PHP_OUTPUT_HANDLER_* / UPLOAD_ERR_* ...)
   per request — the constants table is rebuilt per request.
11. Round 16: `php_fopen_wrapper_for_zend` is made `pub` so the
   harness can wire it into `zend_fopen` (Zend/zend.c's stream
   opener, set by php_module_startup, which the harness never
   calls) — without it the first include/require panics on the
   None expect in zend_stream_open.
12. Round 16: `php_resolve_path_for_zend` is made `pub` so the
   harness can wire it into `zend_resolve_path` (set by
   zend_startup from the utility functions, main/main.c:2285;
   the harness never calls zend_startup) — without it the first
   include/require panics on the None expect in
   _php_stream_open_wrapper_ex (USE_PATH branch).
13. Round 29: `php_build_date` is `__DATE__ " " __TIME__` in C
   (main/main.c:105), but the transpile freezes the transpile-time
   date, so phpinfo() and the PHP_BUILD_DATE constant reported a
   stale date. Replace the frozen literal with a `build_date_bytes()`
   const fn reading the build.rs-emitted PHP_C2RUST_BUILD_DATE env
   (exactly the __DATE__/__TIME__ shape, 20 chars), so the binary
   reports its own build time like the oracle does.

2880-line TU; defines the SAPI/core layer: `php_error_docref` /
`php_verror` (the warning/error path — landing this fixes the
php_error_docref abort landmine: any warning raised through it no
longer aborts the binary), `php_write`, `php_stream_open_for_zend_ex`,
`php_request_startup` / `php_request_shutdown`,
`php_module_startup` / `php_module_shutdown`, `php_execute_script*`,
`php_lint_script`, `php_version*`. The harness does NOT call
php_module_startup / php_request_startup (it runs its own minimal
slice); these land as linkable definitions for later rounds.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_main"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_main/src/main.rs"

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
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber_stack",
])

# 2. f128 -> u128 in max_align_t.
old = "    pub __clang_max_align_nonce2: ::f128::f128,"
assert text.count(old) == 1
text = text.replace(
    old,
    "    pub __clang_max_align_nonce2: u128, // was the 128-bit float type (no f128 crate)",
)
print("replaced f128 with u128 in max_align_t")

# 3 + 4. BitfieldStruct derives.
for struct in ("_php_stream", "_realpath_cache_bucket"):
    old_derive = (
        "#[derive(Copy, Clone, BitfieldStruct)]\n"
        "#[repr(C)]\n"
        f"pub struct {struct} {{"
    )
    assert text.count(old_derive) == 1, f"derive not found: {struct}"
    text = text.replace(
        old_derive,
        "#[derive(Copy, Clone)]\n#[repr(C)]\n" f"pub struct {struct} {{",
        1,
    )
# 8 _php_stream attrs (one spans 4 lines) + 2 _realpath_cache_bucket
# attrs (is_dir, padding).
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 10, f"expected 10 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("dropped BitfieldStruct derives + 10 bitfield attributes")

# 3 (cont). Hand-write the one _php_stream accessor this TU calls.
STREAM_FLAGS = "is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error"
assert text.count(STREAM_FLAGS) == 1
assert text.count(".set___exposed(") == 1, (
    f"expected 1 set___exposed site, found {text.count('.set___exposed(')}"
)
impl_block = f'''
// Hand-written bitfield accessor (round 8): the c2rust-bitfields
// derive was dropped (the crate is not a dependency); this is the
// only accessor this TU calls. Bit layout mirrors
// main/php_streams.h: `__exposed` is bit 4 of the little-endian u16
// in the [u8; 2] storage field.
impl _php_stream {{
    pub fn set___exposed(&mut self, value: u16) {{
        let mut bits = u16::from_le_bytes(self.{STREAM_FLAGS});
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.{STREAM_FLAGS} = bits.to_le_bytes();
    }}
}}
'''
marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote _php_stream set___exposed() accessor")

# 5. alloca branch -> *mut c_void (2 sites).
old = "alloca_allocations.last_mut().unwrap().as_mut_ptr()"
assert text.count(old) == 2
text = text.replace(
    old,
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 2 alloca branches to *mut c_void")

# 6. Delete php_printf / php_printf_unchecked (see module docstring).
printf_block = '''#[no_mangle]
pub unsafe extern "C" fn php_printf(
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {
    let mut args_0: ::core::ffi::VaListImpl;
    let mut ret: size_t = 0;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut size: size_t = 0;
    args_0 = args.clone();
    size = zend_vspprintf(&raw mut buffer, 0 as size_t, format, args_0.as_va_list());
    ret = php_output_write(buffer, size);
    _efree(buffer as *mut ::core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_printf_unchecked(
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {
    let mut args_0: ::core::ffi::VaListImpl;
    let mut ret: size_t = 0;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut size: size_t = 0;
    args_0 = args.clone();
    size = zend_vspprintf(&raw mut buffer, 0 as size_t, format, args_0.as_va_list());
    ret = php_output_write(buffer, size);
    _efree(buffer as *mut ::core::ffi::c_void);
    return ret;
}
'''
assert text.count(printf_block) == 1
text = text.replace(
    printf_block,
    "// php_printf / php_printf_unchecked are NOT defined here (round 8):\n"
    "// their c2rust bodies call php_output_write (main/output.c, not\n"
    "// translated), which would write to the process's real stdout/stderr\n"
    "// instead of the harness's capturing zend_write. The hand-written\n"
    "// src/main_printf.rs provides both (via zend_vspprintf + zend_write).\n",
    1,
)
print("deleted php_printf / php_printf_unchecked (kept in main_printf.rs)")

# 6b. This TU itself calls php_printf / php_printf_unchecked (the
# HTML error path in php_error_docref and friends), so declare them
# extern — the definitions live in the hand-written main_printf.rs.
anchor = "    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;\n"
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    anchor
    + "    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;\n"
    + "    fn php_printf_unchecked(format: *const ::core::ffi::c_char, ...) -> size_t;\n",
    1,
)
print("added extern decls for php_printf / php_printf_unchecked (defined in main_printf.rs)")

# 7. VaListImpl import, before the first extern block.
anchor = 'extern "C" {'
assert text.count(anchor) >= 1
text = text.replace(
    anchor,
    "// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)\n"
    "// instead of a local copy; stable Rust has no VaListImpl and\n"
    "// no VaList::arg / VaList::as_va_list (E0599).\n"
    "use crate::zend_API::VaListImpl;\n\n" + anchor,
    1,
)

# 7a. VaListImpl type name (4 sites left after the printf deletion:
# the php_error_docref family).
assert text.count("::core::ffi::VaListImpl") == 4
text = text.replace("::core::ffi::VaListImpl", "VaListImpl")

# 7b. `x = args.clone();` -> from_va_list (4 sites).
assert text.count("args_0 = args.clone();") == 4
text = text.replace(
    "args_0 = args.clone();",
    "args_0 = VaListImpl::from_va_list(args.clone());",
)

# 7c. php_verror receives a VaList and passes args.as_va_list() to
# zend_vstrpprintf — convert at entry.
old = (
    "pub unsafe extern \"C\" fn php_verror(\n"
    "    mut docref: *const ::core::ffi::c_char,\n"
    "    mut params: *const ::core::ffi::c_char,\n"
    "    mut type_0: ::core::ffi::c_int,\n"
    "    mut format: *const ::core::ffi::c_char,\n"
    "    mut args: ::core::ffi::VaList,\n"
    ") {\n"
    "    let mut replace_origin: *mut zend_string = ::core::ptr::null_mut::<zend_string>();"
)
assert text.count(old) == 1
text = text.replace(
    old,
    old[: old.index(") {") + 3]
    + "\n    let mut args = VaListImpl::from_va_list(args);"
    + old[old.index(") {") + 3:],
    1,
)
print("converted php_verror VaList at entry")

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "zend_call_stack_position" not in text
assert text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void") == 2
print("clean transpile: preamble + opaque types + f128 + bitfields + alloca + VaList (as expected)")

# 8. Round 12: make the core `ini_entries` table pub (see docstring).
old = "static mut ini_entries: [zend_ini_entry_def; 86] = [_zend_ini_entry_def {"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made core ini_entries table pub (round 12)")

# 9. Round 16: harness helper to flip the module-startup flags (see
# docstring). Anchored on the transpile text of
# php_get_module_initialized.
old = """pub unsafe extern "C" fn php_get_module_initialized() -> bool {
    return module_initialized;
}"""
assert text.count(old) == 1
text = text.replace(
    old,
    old + """

/// Round 16 (harness): mirror the end of php_module_startup, which the
/// harness never calls — flip the startup flags so php_verror reports
/// runtime errors under the active function name instead of
/// "PHP Startup".
#[no_mangle]
pub unsafe extern "C" fn php_harness_module_startup_done() {
    module_initialized = true;
    module_startup = false;
}""",
    1,
)
print("added php_harness_module_startup_done() (round 16)")

# 10. Round 16: make `register_main_symbols` pub (see docstring).
old = "unsafe extern \"C\" fn register_main_symbols(mut module_number: ::core::ffi::c_int) {"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made register_main_symbols pub (round 16)")

# 11. Round 16: make `php_fopen_wrapper_for_zend` pub (see docstring).
old = "unsafe extern \"C\" fn php_fopen_wrapper_for_zend("
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made php_fopen_wrapper_for_zend pub (round 16)")

# 12. Round 16: make `php_resolve_path_for_zend` pub (see docstring).
old = "unsafe extern \"C\" fn php_resolve_path_for_zend(mut filename: *mut zend_string) -> *mut zend_string {"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made php_resolve_path_for_zend pub (round 16)")

# 13. Round 29: `php_build_date` from the build time, not the
# transpile-time frozen literal (see docstring). The transpiled
# initializer is `transmute(...(*b"<frozen date>\0"))` — match it
# with a regex since the frozen date varies by transpile.
pattern = re.compile(
    r"pub static mut php_build_date: \[::core::ffi::c_char; 21\] = unsafe \{\s*"
    r"::core::mem::transmute::<\[u8; 21\], \[::core::ffi::c_char; 21\]>\(\*b\"[^\"]*\"\)\s*\};"
)
new = """pub static mut php_build_date: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(build_date_bytes())
};

/// Round 29: C's `php_build_date` is `__DATE__ " " __TIME__` — the
/// date/time main.c was compiled (main/main.c:105). The c2rust
/// transpile froze the transpile-time date, so phpinfo() and the
/// PHP_BUILD_DATE constant reported a stale date. build.rs emits the
/// current build time as PHP_C2RUST_BUILD_DATE in exactly the
/// __DATE__/__TIME__ shape ("Mmm dd yyyy HH:MM:SS", always 20 chars,
/// day space-padded), so this binary reports its own build time like
/// the oracle does.
const fn build_date_bytes() -> [u8; 21] {
    let s = env!("PHP_C2RUST_BUILD_DATE").as_bytes();
    let mut out = [0u8; 21];
    let mut i = 0;
    while i < 20 {
        out[i] = s[i];
        i += 1;
    }
    out
}"""
assert len(pattern.findall(text)) == 1, "php_build_date initializer not found (exactly 1 expected)"
text = pattern.sub(new, text, count=1)
print("php_build_date now from PHP_C2RUST_BUILD_DATE (round 29)")

save(MODULE, text)
