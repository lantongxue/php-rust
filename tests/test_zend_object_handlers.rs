//! Tests for the translated `Zend/zend_object_handlers.c` (module
//! `zend_object_handlers`).
//!
//! A stdClass-like object is built from the same hand-built minimal
//! class entry as `test_zend_objects.rs` (see there for why): the
//! fixture has no declared properties, so dynamic properties exercise
//! the rebuild-properties path. The test writes a dynamic property,
//! reads it back, and checks the property tables at each step.

use php_c2rust::zend_execute_API as api;
use php_c2rust::zend_object_handlers as oh;
use php_c2rust::zend_objects as o;
use php_c2rust::zend_objects_API as store;
use php_c2rust::zend_string as s;
use std::ffi::{c_void, CString};

unsafe fn eg_store() -> *mut store::zend_objects_store {
    &raw mut api::executor_globals.objects_store as *mut store::zend_objects_store
}

/// Build a fresh object from a minimal class entry. The entry is
/// heap-allocated and returned alongside the object: the object stores
/// a pointer to the entry, so the entry must not move after
/// `zend_objects_new` (returning it by value would leave the object
/// pointing at the dead helper frame).
unsafe fn make_object() -> (*mut o::zend_object, Box<o::zend_class_entry>) {
    store::zend_objects_store_init(eg_store(), 1024);
    let mut ce = Box::new(std::mem::zeroed::<o::zend_class_entry>());
    ce.default_object_handlers = &raw mut oh::std_object_handlers as *mut _;
    let obj = o::zend_objects_new(&mut *ce);
    assert!(!obj.is_null());
    (obj, ce)
}

fn as_handlers_obj(obj: *mut o::zend_object) -> *mut oh::zend_object {
    obj as *mut _
}

fn as_handlers_str(
    s: *mut s::zend_string,
) -> *mut oh::zend_string {
    s as *mut _
}

#[test]
fn dynamic_property_roundtrip() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (obj, kept_ce) = make_object();
        let hobj = as_handlers_obj(obj);

        // Fresh object: no properties.
        let props = oh::zend_std_get_properties(hobj);
        assert!(!props.is_null());
        assert_eq!((*props).nNumOfElements, 0);

        // Write a dynamic property foo = 42.
        let c = CString::new("foo").unwrap();
        let name = s::zend_string_init(c.as_ptr(), 3, false);
        let mut val: oh::zval = std::mem::zeroed();
        val.value.lval = 42;
        val.u1.type_info = oh::IS_LONG as u32;
        // cache_slot is a 3-element property-cache array (void*[3]),
        // not a single pointer: zend_get_property_offset() writes
        // cache_slot[0..2]. Passing &mut one pointer would clobber the
        // adjacent stack slot (here: val.value.lval).
        let mut cache: [*mut c_void; 3] = [std::ptr::null_mut(); 3];
        let written = oh::zend_std_write_property(
            hobj,
            as_handlers_str(name),
            &mut val,
            cache.as_mut_ptr(),
        );
        assert!(!written.is_null(), "write must return the value slot");
        assert_eq!((*written).value.lval, 42);

        // The property table now has one entry.
        let props = oh::zend_std_get_properties(hobj);
        assert_eq!((*props).nNumOfElements, 1);

        // Read it back.
        let mut rv: oh::zval = std::mem::zeroed();
        let mut cache2: [*mut c_void; 3] = [std::ptr::null_mut(); 3];
        let got = oh::zend_std_read_property(
            hobj,
            as_handlers_str(name),
            oh::BP_VAR_R,
            cache2.as_mut_ptr(),
            &mut rv,
        );
        assert!(!got.is_null(), "read must find the property");
        assert_eq!((*got).value.lval, 42);

        // get_properties_for (debug purpose, as var_dump uses it) sees
        // the same single property.
        let mut obj_zv: oh::zval = std::mem::zeroed();
        obj_zv.value.obj = hobj as *mut _;
        obj_zv.u1.type_info = oh::IS_OBJECT as u32;
        let dbg = oh::zend_get_properties_for(
            &mut obj_zv,
            oh::ZEND_PROP_PURPOSE_DEBUG,
        );
        assert!(!dbg.is_null());
        assert_eq!((*dbg).nNumOfElements, 1);

        s::zend_string_release(name);
        o::zend_objects_destroy_object(obj);
        store::zend_objects_store_destroy(eg_store());
    }
}
