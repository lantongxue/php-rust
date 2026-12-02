//! Tests for the translated `Zend/zend_gc.c` (module `zend_gc`).
//!
//! A single test drives the whole collector lifecycle because the GC
//! globals are process-wide state: construct, enable (which allocates
//! the root buffer), collect with no roots, then build a self-referencing
//! array, register it as a possible root, drop the outside reference and
//! collect the cycle. The array is created through the translated
//! `zend_hash` API; the two modules each define their own copy of
//! `HashTable`/`zval` (same #[repr(C)] layout, different Rust paths), so
//! the casts below are layout casts.

use php_c2rust::zend_gc::*;
use php_c2rust::zend_hash as h;

#[test]
fn gc_cycle_collection() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();

        // Startup sequence (mirrors what zend_startup does via
        // gc_globals_ctor + gc_enable).
        gc_globals_ctor();
        assert!(!gc_enabled());
        assert!(!gc_enable(true));
        assert!(gc_enabled());

        // No roots: nothing to collect.
        assert_eq!(zend_gc_collect_cycles(), 0);

        // Build a self-referencing array: A[0] = A.
        let ht = h::_zend_new_array(4);
        assert!(!ht.is_null());
        let mut outer: h::zval = std::mem::zeroed();
        outer.value.arr = ht as *mut _;
        outer.u1.type_info = h::IS_ARRAY_EX as u32;
        let mut self_zv = outer;
        let slot = h::zend_hash_index_add(ht, 0, &mut self_zv);
        assert!(!slot.is_null(), "self-insert must succeed");

        // NOTE: zend_hash_index_add uses ZVAL_COPY_VALUE (no addref):
        // the bucket takes over the array's only reference, so the
        // refcount stays 1 and `outer`/`self_zv` are now dangling
        // handles to that same reference — they must NOT be destroyed
        // (zval_ptr_dtor on them would free the array outright).
        assert_eq!((*ht).gc.refcount, 1);

        // Register the array as a possible root and collect.
        gc_possible_root(ht as *mut zend_refcounted);
        let collected = zend_gc_collect_cycles();
        assert!(
            collected >= 1,
            "self-referencing array must be collected, got {collected}"
        );

        let mut status: zend_gc_status = std::mem::zeroed();
        zend_gc_get_status(&mut status);
        assert!(status.collected >= 1, "status must record the collection");
        assert!(status.runs >= 1);

        // Clean shutdown of the collector state for this process.
        gc_enable(false);
        gc_globals_dtor();
    }
}
