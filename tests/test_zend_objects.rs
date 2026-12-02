//! Tests for the translated `Zend/zend_objects.c` and
//! `Zend/zend_objects_API.c` (modules `zend_objects`,
//! `zend_objects_API`).
//!
//! The object store is the executor-global store (`EG(objects_store)`),
//! initialized here the way `zend_startup` does. Objects are created
//! from a hand-built minimal class entry: `zend_standard_class_def`
//! is still NULL (stdClass is registered by `zend_API.c`, not
//! translated yet), so the fixture sets only what `zend_objects_new`
//! reads — `default_object_handlers` (`std_object_handlers`) and a
//! zeroed remainder (`default_properties_count` 0, no guards, no
//! destructor). The two tests share the process-wide EG store state
//! only through the MM lock; each test initializes and destroys the
//! store it uses.

use php_c2rust::zend_execute_API as api;
use php_c2rust::zend_object_handlers as oh;
use php_c2rust::zend_objects as o;
use php_c2rust::zend_objects_API as store;

/// The executor-global object store (`EG(objects_store)`).
unsafe fn eg_store() -> *mut store::zend_objects_store {
    &raw mut api::executor_globals.objects_store as *mut store::zend_objects_store
}

/// A minimal class entry: only `default_object_handlers` is set, the
/// rest is zeroed (no properties, no destructor, no guards).
unsafe fn fake_class_entry() -> o::zend_class_entry {
    let mut ce: o::zend_class_entry = std::mem::zeroed();
    ce.default_object_handlers =
        &raw mut oh::std_object_handlers as *mut _;
    ce
}

#[test]
fn store_init_destroy_local() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut st: store::zend_objects_store = std::mem::zeroed();
        store::zend_objects_store_init(&mut st, 1024);
        assert_eq!(st.top, 1);
        assert_eq!(st.size, 1024);
        assert_eq!(st.free_list_head, -1);
        assert!(!st.object_buckets.is_null());
        store::zend_objects_store_destroy(&mut st);
        assert!(st.object_buckets.is_null());
    }
}

#[test]
fn object_lifecycle() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        store::zend_objects_store_init(eg_store(), 1024);

        let mut ce = fake_class_entry();
        let obj = o::zend_objects_new(&mut ce);
        assert!(!obj.is_null(), "zend_objects_new must return an object");
        // Handle 1: the store starts at top == 1 (handle 0 is reserved).
        assert_eq!((*obj).handle, 1);
        assert_eq!((*obj).ce, &mut ce as *mut _);
        assert!(!(*obj).handlers.is_null());
        assert_eq!((*obj).gc.refcount, 1);

        o::zend_objects_destroy_object(obj);

        store::zend_objects_store_destroy(eg_store());
    }
}
