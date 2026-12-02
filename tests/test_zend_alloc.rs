//! Tests for the translated `Zend/zend_alloc.c` (module `zend_alloc`).
//!
//! These exercise the real Zend memory manager: small allocations from the
//! arena bins, the sized `_emalloc_N`/`_efree_N` variants, safe (checked)
//! allocation, realloc, string duplication, calloc, large/huge allocations
//! past the 2 MiB chunk size, heap switching, and the usage/peak counters.
//! Behavior is taken from Zend/zend_alloc.c and Zend/zend_alloc.h.
//!
//! The MM is process-global single-threaded state (NTS build), so every
//! test takes the serializing guard from `php_c2rust::init_mm_for_tests()`.
//! The overflow path of `_safe_emalloc` is deliberately NOT tested: it
//! ends in `zend_mm_panic` (process abort) when the heap is not fallible.

use php_c2rust::zend_alloc::*;
use std::ffi::{c_void, CString};

fn write_pattern(ptr: *mut c_void, len: usize, seed: u8) {
    unsafe {
        let b = ptr as *mut u8;
        for i in 0..len {
            *b.add(i) = seed.wrapping_add(i as u8);
        }
    }
}

fn check_pattern(ptr: *mut c_void, len: usize, seed: u8) {
    unsafe {
        let b = ptr as *const u8;
        for i in 0..len {
            assert_eq!(*b.add(i), seed.wrapping_add(i as u8), "byte {i} of {len}");
        }
    }
}

#[test]
fn emalloc_efree_roundtrip() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let p = _emalloc(100);
        assert!(!p.is_null(), "emalloc(100) must return a pointer");
        write_pattern(p, 100, 0x41);
        check_pattern(p, 100, 0x41);
        _efree(p);

        // Minimum allocation still returns a usable pointer.
        let p = _emalloc(1);
        assert!(!p.is_null());
        *(p as *mut u8) = 0x7f;
        assert_eq!(*(p as *mut u8), 0x7f);
        _efree(p);
    }
}

#[test]
fn sized_variants() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        for (alloc, free, size) in [
            (
                _emalloc_64 as unsafe extern "C" fn() -> *mut c_void,
                _efree_64 as unsafe extern "C" fn(*mut c_void),
                64usize,
            ),
            (
                _emalloc_3072 as unsafe extern "C" fn() -> *mut c_void,
                _efree_3072 as unsafe extern "C" fn(*mut c_void),
                3072usize,
            ),
        ] {
            let p = alloc();
            assert!(!p.is_null(), "sized alloc {size} must succeed");
            write_pattern(p, size, 0x22);
            check_pattern(p, size, 0x22);
            free(p);
        }
    }
}

#[test]
fn safe_emalloc_arithmetic() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // 10 * 20 + 5 = 205 usable bytes (C: _safe_emalloc checks the
        // multiplication for overflow first; see zend_safe_address).
        let p = _safe_emalloc(10, 20, 5);
        assert!(!p.is_null());
        write_pattern(p, 205, 0x11);
        check_pattern(p, 205, 0x11);
        _efree(p);
    }
}

#[test]
fn erealloc_preserves_content() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let p = _emalloc(16);
        let hello = b"hello\0";
        std::ptr::copy_nonoverlapping(hello.as_ptr(), p as *mut u8, hello.len());

        let p = _erealloc(p, 64);
        assert!(!p.is_null());
        assert_eq!(std::slice::from_raw_parts(p as *const u8, 5), b"hello");

        // Grow again, then shrink: the surviving prefix must stay intact.
        write_pattern(p, 64, 0x55);
        let p = _erealloc(p, 8);
        assert!(!p.is_null());
        check_pattern(p, 8, 0x55);
        _efree(p);
    }
}

#[test]
fn estrdup_variants() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let src = CString::new("hello").unwrap();
        let d = _estrdup(src.as_ptr());
        assert!(!d.is_null());
        assert_ne!(d as *const c_void, src.as_ptr() as *const c_void);
        // Borrow, don't take ownership: the buffer came from the MM and
        // must be freed with _efree, never with libc free (CString's Drop
        // would do the latter and abort).
        let s = std::ffi::CStr::from_ptr(d).to_str().unwrap();
        assert_eq!(s, "hello");
        _efree(d as *mut c_void);

        let src = CString::new("hello world").unwrap();
        let d = _estrndup(src.as_ptr(), 5);
        assert!(!d.is_null());
        let s = std::ffi::CStr::from_ptr(d).to_str().unwrap();
        assert_eq!(s, "hello");
        _efree(d as *mut c_void);
    }
}

#[test]
fn ecalloc_zeroed() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let p = _ecalloc(10, 8);
        assert!(!p.is_null());
        for i in 0..80 {
            assert_eq!(*(p as *const u8).add(i), 0, "calloc byte {i} must be zero");
        }
        _efree(p);
    }
}

#[test]
fn large_and_huge_allocations() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // Large path: past ZEND_MM_MAX_SMALL_SIZE (3072) but within a chunk.
        let p = _emalloc_large(100_000);
        assert!(!p.is_null());
        write_pattern(p, 100_000, 0x77);
        check_pattern(p, 100_000, 0x77);
        _efree_large(p, 100_000);

        // Huge path: past the 2 MiB chunk size.
        let p = _emalloc_huge(3_000_000);
        assert!(!p.is_null());
        write_pattern(p, 3_000_000, 0x99);
        check_pattern(p, 3_000_000, 0x99);
        _efree_huge(p, 3_000_000);

        // The same sizes through the generic _emalloc entry point.
        let p = _emalloc(100_000);
        assert!(!p.is_null());
        _efree(p);
        let p = _emalloc(3_000_000);
        assert!(!p.is_null());
        _efree(p);
    }
}

#[test]
fn heap_switch_and_usage() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert!(is_zend_mm(), "the default heap is the Zend MM");

        let before = zend_memory_usage(false);
        let p = _emalloc(4096);
        assert!(!p.is_null());
        assert!(
            zend_memory_usage(false) > before,
            "usage must grow after an allocation"
        );
        assert!(
            zend_memory_peak_usage(false) >= zend_memory_usage(false),
            "peak must be at least current usage"
        );
        assert!(is_zend_ptr(p), "an emalloc'd pointer belongs to the MM");
        let stack_var = 0u8;
        assert!(
            !is_zend_ptr(&stack_var as *const u8 as *const c_void),
            "a stack pointer is not from the MM"
        );
        _efree(p);

        // A second heap: switch to it, allocate there, switch back, shut
        // it down. (C: zend_mm_startup / zend_mm_set_heap / zend_mm_shutdown.)
        let heap2 = zend_mm_startup();
        assert!(!heap2.is_null());
        let old = zend_mm_set_heap(heap2);
        assert_eq!(zend_mm_get_heap(), heap2);
        let p2 = _emalloc(128);
        assert!(!p2.is_null());
        assert!(is_zend_ptr(p2));
        _efree(p2);
        let back = zend_mm_set_heap(old);
        assert_eq!(back, heap2);
        assert_eq!(zend_mm_get_heap(), old);
        zend_mm_shutdown(heap2, true, true);

        // zend_mm_gc() runs the chunk cache collector; it must not crash
        // and returns the number of bytes freed (0 is fine here).
        let _freed = zend_mm_gc(zend_mm_get_heap());
    }
}
