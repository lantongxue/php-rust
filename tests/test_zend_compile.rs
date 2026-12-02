//! Tests for the translated `Zend/zend_compile.c` (module `zend_compile`).
//!
//! This TU is mostly the compiler front-end (AST → op_array), which cannot
//! be exercised end-to-end until the parser (`zend_language_parser.c`) is
//! translated — `zend_compile_string` / `zend_compile_file` would call
//! into the (still stubbed) parser. What IS testable now:
//!
//! - The two globals this TU defines. `executor_globals` is a tentative
//!   (zero-initialized) definition in C (zend_compile.c:92) that c2rust
//!   could not emit (its two `_Atomic` fields); the fixup provides a
//!   hand-written zeroed struct literal. `compiler_globals` DID
//!   translate. Both replace the byte-array storage that used to live
//!   in the hand-written shim.
//! - The compile-state helpers (`zend_is_compiling`,
//!   `zend_get_compiled_filename`, `zend_get_compiled_lineno`), whose
//!   faithful shims were deleted when this module landed.
//! - `zend_alloc_ce_cache` (defined in `zend.rs`, previously untestable:
//!   it dereferences `zend_known_strings`, which is real now — it lives
//!   in `zend_string.rs` and is initialized by `init_mm_for_tests` — and
//!   it reads `compiler_globals.interned_strings` via
//!   `zend_string_init_interned_request`).
//! - `zend_create_member_string`, the real translation (the faithful
//!   copy that used to live in `zend_API.rs` was deleted when this
//!   module landed).
//!
//! Limits: no compilation tests yet — the parser is the next module.

use php_c2rust::zend::{
    zend_alloc_ce_cache, zend_string as zend_str, GC_FLAGS_SHIFT,
    IS_STR_CLASS_NAME_MAP_PTR,
};
use php_c2rust::zend_compile as c;
use php_c2rust::zend_string::{
    zend_interned_strings_activate, zend_string as zstring, zend_string_init,
    zend_string_init_interned_request, zend_string_release,
};
use std::ffi::CStr;
use std::sync::Once;

// Request-time step (zend_interned_strings_activate): initializes
// CG(interned_strings). `init_mm_for_tests` only runs the startup-time
// `zend_interned_strings_init`, so without this,
// `zend_string_init_interned_request` segfaults adding a NEW string to
// the never-initialized table — "self" never reaches that path, it is
// found in the permanent table first, which is why the skips_self test
// passed without activation.
static ACTIVATE_INTERNED: Once = Once::new();
fn activate_interned_strings() {
    ACTIVATE_INTERNED.call_once(|| unsafe { zend_interned_strings_activate(); });
}

fn has_ce_cache(s: *mut zstring) -> bool {
    unsafe {
        (*s).gc.u.type_info
            & ((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as u32)
            != 0
    }
}

#[test]
fn globals_are_real_and_zeroed() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // executor_globals: tentative definition, all zeros until a
        // request starts (zend_startup normally sets precision = 14;
        // no test calls it).
        assert!(c::executor_globals.exception.is_null());
        assert!(c::executor_globals.current_execute_data.is_null());
        assert_eq!(c::executor_globals.precision, 0);
        // compiler_globals: no compilation in progress.
        assert!(!c::compiler_globals.in_compilation);
        assert!(c::compiler_globals.compiled_filename.is_null());
        assert_eq!(c::compiler_globals.zend_lineno, 0);
        // The two modules' copies of the structs agree on size (the
        // operators tests read the same symbols through zend_hash's
        // copy; a mismatch would shift every field offset).
        assert_eq!(
            std::mem::size_of::<c::zend_executor_globals>(),
            std::mem::size_of::<php_c2rust::zend_hash::zend_executor_globals>()
        );
    }
}

#[test]
fn compile_state_helpers() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert!(!c::zend_is_compiling());
        assert!(c::zend_get_compiled_filename().is_null());
        assert_eq!(c::zend_get_compiled_lineno(), 0);
    }
}

#[test]
fn zend_alloc_ce_cache_assigns_map_ptr() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        // Interned request string (not permanent, not self/parent):
        // ce_cache must allocate a map_ptr and set the flag.
        let s = zend_string_init_interned_request(
            c"SomeClassName".as_ptr(),
            13,
            false,
        );
        assert!(!s.is_null());
        assert!(!has_ce_cache(s));
        zend_alloc_ce_cache(s as *mut zend_str);
        assert!(has_ce_cache(s));
        // The refcount field now holds the map_ptr (> 2 by
        // construction in zend_alloc_ce_cache).
        assert!((*s).gc.refcount > 2);
        // Second call is a no-op (already has a cache).
        zend_alloc_ce_cache(s as *mut zend_str);
        assert!(has_ce_cache(s));
        // Interned strings are process-lifetime; do not release.
    }
}

#[test]
fn zend_alloc_ce_cache_skips_self() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // "self" (case-insensitive match against the known string)
        // must NOT get a ce cache.
        let s =
            zend_string_init_interned_request(c"self".as_ptr(), 4, false);
        assert!(!s.is_null());
        zend_alloc_ce_cache(s as *mut zend_str);
        assert!(!has_ce_cache(s));
    }
}

#[test]
fn zend_create_member_string_real() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let class = zend_string_init(c"Foo".as_ptr(), 3, false);
        let member = zend_string_init(c"bar".as_ptr(), 3, false);
        let joined = c::zend_create_member_string(
            class as *mut c::_zend_string,
            member as *mut c::_zend_string,
        );
        assert!(!joined.is_null());
        assert_eq!(
            CStr::from_ptr((*joined).val.as_ptr()).to_str().unwrap(),
            "Foo::bar"
        );
        // Inputs are not released by the call (concat3 semantics).
        zend_string_release(class);
        zend_string_release(member);
        zend_string_release(joined as *mut zstring);
    }
}
