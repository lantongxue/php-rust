#!/usr/bin/env python3
"""Fixups for src/ext_spl_php_spl.rs (ext/spl/php_spl.c, round 14).

1. Make `ext_functions` pub (harness registers the 15-function
   table: spl_autoload_call/spl_autoload_extensions/
   spl_autoload_functions/spl_autoload_register/spl_autoload_
   unregister/spl_autoload/class_implements/class_parents/
   class_uses/iterator_to_array/iterator_count/iterator_apply/
   spl_object_hash/spl_object_id).

No other fixups were needed for SPL: all 8 sub-MINITs
(zm_startup_spl_exceptions/iterators/array/directory/dllist/heap/
fixedarray/observer) are pure class registrations + idempotent
handler setup, and c2rust already emitted them #[no_mangle] pub,
so the harness calls them per request directly (same pattern as
round 13's zm_startup_user_filters). The top-level zm_startup_spl
only delegates to them + sets zend_autoload; the harness does not
call it (zend_autoload is the autoload dispatch pointer — the
harness has no autoloader; spl_autoload_register works without
it).

Re-runnable: every step asserts its preconditions.
"""

PATH = "/home/hatch/workspace/php-c2rust/src/ext_spl_php_spl.rs"
text = open(PATH).read()
orig = text

old = "static mut ext_functions: [zend_function_entry; 16]"
assert text.count(old) == 1
text = text.replace(old, "pub static mut ext_functions: [zend_function_entry; 16]", 1)
print("made ext_functions pub")

assert text != orig
open(PATH, "w").write(text)
print(f"rewrote {PATH} ({text.count(chr(10))} lines)")


# 2. Extern types -> zero-sized structs, generically across all
#    SPL modules (same fix as fixup-ext_pcre.py step 4b /
#    fixup-ext_random_common.py step 1: c2rust emitted the opaque
#    C types as `pub type X;` inside the extern block, which needs
#    nightly `extern_types` — 58 E0658 errors across the 10 TUs).
import re as _re

for _mod in [
    "ext_spl_php_spl", "ext_spl_array", "ext_spl_directory",
    "ext_spl_dllist", "ext_spl_exceptions", "ext_spl_fixedarray",
    "ext_spl_functions", "ext_spl_heap", "ext_spl_iterators",
    "ext_spl_observer",
]:
    _path = f"/home/hatch/workspace/php-c2rust/src/{_mod}.rs"
    _text = open(_path).read()
    _decls = _re.findall(r"    pub type (\w+);\n", _text)
    if not _decls:
        print(f"{_mod}: no extern-type decls, skipping")
        continue
    for _name in _decls:
        # Every use must be pointer-only: the decl itself, a `*mut` /
        # `*const` pointer, a null_mut/null::<T>() type argument, or
        # the `pub type X_t = *mut NAME;` alias line. A bare value
        # use (struct field / by-value param / return) would break
        # the zero-sized-struct replacement (wrong layout).
        for _m in _re.finditer(rf"\b{_name}\b", _text):
            _line = _text[_text.rfind("\n", 0, _m.start()) + 1:_text.find("\n", _m.end())]
            _ok = (
                f"pub type {_name};" in _line
                or f"*mut {_name}" in _line
                or f"*const {_name}" in _line
                or f"null_mut::<{_name}>" in _line
                or f"null::<{_name}>" in _line
                or _re.search(rf"pub type \w+ = {_name};", _line) is not None
            )
            assert _ok, f"{_mod}: {_name} used by value: {_line.strip()}"
    for _name in _decls:
        _old = f"    pub type {_name};\n"
        assert _text.count(_old) == 1, f"{_mod}: {_name}"
        _text = _text.replace(_old, "", 1)
    _structs = (
        "// Opaque C types (round 14): c2rust emitted these as extern\n"
        "// types, which need nightly `extern_types`. They are only ever\n"
        "// used behind pointers (via the `pub type X = ...` aliases\n"
        "// below), so zero-sized structs are exactly equivalent.\n"
        + "".join(
            f"pub struct {_name} {{ _private: [u8; 0] }}\n"
            for _name in _decls
        )
        + "\n"
    )
    _anchor = 'extern "C" {'
    assert _text.count(_anchor) == 1, _mod
    _text = _text.replace(_anchor, _structs + _anchor, 1)
    open(_path, "w").write(_text)
    print(f"{_mod}: replaced {len(_decls)} extern types with zero-sized structs")

# 3. `_php_stream` bitfield in ext_spl_directory.rs: c2rust emitted
#    the c2rust-bitfields derive (crate not a dependency — 8
#    "cannot find attribute `bitfield`" + 1 missing-derive errors).
#    Replace with the hand-written accessor pattern from
#    main_streams.rs (round 7).
_path = "/home/hatch/workspace/php-c2rust/src/ext_spl_directory.rs"
_text = open(_path).read()
_old = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
assert _text.count(_old) == 1
_text = _text.replace(
    _old, "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {", 1
)
_new_bitfields, _n = _re.subn(
    r" *#\[bitfield\(.*?\)\]\n", "", _text, flags=_re.S
)
assert _n == 8, f"expected 8 #[bitfield] attrs, got {_n}"
_text = _new_bitfields
assert "BitfieldStruct" not in _text and "#[bitfield" not in _text
_tail = "    pub enclosing_stream: *mut _php_stream,\n}\n"
assert _text.count(_tail) == 1
_impl = '// Hand-written bitfield accessors (round 14, copied from\n// main_streams.rs round 7): the c2rust-bitfields derive was\n// dropped (the crate is not a dependency). Bit layout mirrors\n// main/php_streams.h; the storage field holds the u16\n// little-endian. Only is_persistent() is called from this TU\n// (spl_filesystem_object_destroy_object), the rest are kept\n// for fidelity with the main_streams copy.\nimpl _php_stream {\n    pub fn is_persistent(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1\n    }\n    pub fn set_is_persistent(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(1 << 0)) | ((value & 1) << 0);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n    pub fn in_free(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3\n    }\n    pub fn set_in_free(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(3 << 1)) | ((value & 3) << 1);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n    pub fn eof(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1\n    }\n    pub fn set_eof(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(1 << 3)) | ((value & 1) << 3);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n    pub fn __exposed(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1\n    }\n    pub fn set___exposed(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(1 << 4)) | ((value & 1) << 4);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n    pub fn fclose_stdiocast(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3\n    }\n    pub fn set_fclose_stdiocast(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(3 << 5)) | ((value & 3) << 5);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n    pub fn has_buffered_data(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1\n    }\n    pub fn set_has_buffered_data(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(1 << 7)) | ((value & 1) << 7);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1\n    }\n    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(1 << 8)) | ((value & 1) << 8);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n    pub fn fatal_error(&self) -> u16 {\n        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1\n    }\n    pub fn set_fatal_error(&mut self, value: u16) {\n        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);\n        bits = (bits & !(1 << 9)) | ((value & 1) << 9);\n        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();\n    }\n}\n'
_text = _text.replace(_tail, _tail + _impl, 1)
assert _text.count("impl _php_stream {") == 1
open(_path, "w").write(_text)
print("ext_spl_directory: replaced _php_stream bitfield derive with hand-written accessors")

# 4. `zend_atomic_load_acquire_32` in ext_spl_php_spl.rs: c2rust
#    emitted `::core::intrinsics::atomic_load_acquire` (nightly-only
#    intrinsic). Same stable replacement as zend.rs / var_unserializer.rs:
#    `AtomicU32::from_ptr(...).load(Ordering::Acquire)`
#    (stable since 1.83).
_path = "/home/hatch/workspace/php-c2rust/src/ext_spl_php_spl.rs"
_text = open(_path).read()
_old = (
    "unsafe extern \"C\" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {\n"
    "    return ::core::intrinsics::atomic_load_acquire(ptr);\n"
    "}"
)
assert _text.count(_old) == 1
_text = _text.replace(
    _old,
    "unsafe extern \"C\" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {\n"
    "    // Stable equivalent of the atomic_load_acquire intrinsic\n"
    "    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.\n"
    "    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
    "        .load(::core::sync::atomic::Ordering::Acquire);\n"
    "}",
    1,
)
assert "core::intrinsics::atomic_load_acquire" not in _text
open(_path, "w").write(_text)
print("ext_spl_php_spl: replaced atomic_load_acquire intrinsic with AtomicU32::from_ptr")

# 5. `php_pcre2_match` in ext_spl_iterators.rs (RegexIterator::accept
#    calls pcre2_match directly): the extern decl needs the same
#    #[link_name = "pcre2_match_8"] mapping as fixup-ext_pcre.py
#    step 1 — without it the linker looks for the plain
#    `php_pcre2_match` symbol, which only exists in the bundled
#    pcre2lib, not in system libpcre2-8. (gen-shim never stubs it
#    — it is in the PCRE2 exclusion set — so the gap only shows up
#    at link time.)
_path = "/home/hatch/workspace/php-c2rust/src/ext_spl_iterators.rs"
_text = open(_path).read()
_old = "    fn php_pcre2_match(\n"
assert _text.count(_old) == 1
_text = _text.replace(
    _old, '    #[link_name = "pcre2_match_8"]\n' + _old, 1
)
open(_path, "w").write(_text)
print("ext_spl_iterators: added #[link_name] to php_pcre2_match")

# 6. Make `spl_perform_autoload` pub: the harness wires it into
#    `executor_globals.zend_autoload` (zend_execute_API.rs) so
#    `new UndefinedClass` actually dispatches to the SPL
#    autoloader (the C MINIT does `zend_autoload =
#    spl_perform_autoload;` — the harness never calls the full
#    zm_startup_spl, so this assignment is the harness's job).
_path = "/home/hatch/workspace/php-c2rust/src/ext_spl_php_spl.rs"
_text = open(_path).read()
_old = "unsafe extern \"C\" fn spl_perform_autoload("
assert _text.count(_old) == 1
_text = _text.replace(
    _old, "pub unsafe extern \"C\" fn spl_perform_autoload(", 1
)
open(_path, "w").write(_text)
print("ext_spl_php_spl: made spl_perform_autoload pub")
