//! Tests for the translated `Zend/zend_API.c` (module `zend_API`).
//!
//! This module is the first one whose core function
//! (`zend_parse_parameters`) READS variadic arguments. Stable Rust has no
//! `VaListImpl` / `VaList::arg`, so the fixup provides a hand-written
//! SysV AMD64 `VaListImpl` (see `fixup-zend_API.py`); these tests prove
//! it actually works by calling the real variadic entry points from
//! Rust and checking the out-parameters.
//!
//! The tests also cover the real `object_init_ex`, the real type-name
//! helpers (previously faithful shims — the object case now returns the
//! class name, not "object"), and the hand-written
//! `zend_get_callable_name_ex`.
//!
//! Limits: exception class entries (`zend_ce_*`) are still NULL — they
//! are registered by `zend_startup`, which no test calls — so only the
//! `ZEND_PARSE_PARAMS_QUIET` failure paths are tested; a non-quiet
//! failure would throw through a NULL class entry. Likewise the
//! `ZSTR_KNOWN(ZEND_STR_ARRAY_CAPITALIZED)` path of
//! `zend_get_callable_name_ex` needs `zend_known_strings` from
//! `zend_compile.c` (not translated yet), so malformed array callables
//! are not tested.

use php_c2rust::zend_API as api;
use php_c2rust::zend_alloc::{_efree, _emalloc};
use php_c2rust::zend_execute_API as eapi;
use php_c2rust::zend_hash::{_zend_new_array, zend_hash_index_add_new};
use php_c2rust::zend_object_handlers as oh;
use php_c2rust::zend_objects as o;
use php_c2rust::zend_objects_API as store;
use php_c2rust::zend_string::{zend_string as zstring, zend_string_init, zend_string_release};
use php_c2rust::zend_variables::{zval_ptr_dtor, zval_ptr_safe_dtor};
use std::ffi::CString;

const IS_NULL: u32 = 1;
const IS_FALSE: u32 = 2;
const IS_TRUE: u32 = 3;
const IS_LONG: u32 = 4;
const IS_STRING: u32 = 6;
const IS_ARRAY: u32 = 7;
const IS_OBJECT: u32 = 8;
const IS_REFERENCE: u32 = 10;
const IS_STRING_EX: u32 = IS_STRING | (1 << 8); // IS_TYPE_REFCOUNTED
const IS_ARRAY_EX: u32 = IS_ARRAY | (1 << 8) | (2 << 8); // + IS_TYPE_COLLECTABLE
const IS_OBJECT_EX: u32 = IS_OBJECT | (1 << 8) | (2 << 8); // ZVAL_OBJ sets refcounted + collectable

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// Read a `zend_API::zend_string`'s bytes (same layout as the
/// `zend_string` module's type, so this casts across modules).
unsafe fn str_text(s: *const api::zend_string) -> String {
    let s2 = s as *const zstring;
    let len = (*s2).len;
    let bytes = std::slice::from_raw_parts((*s2).val.as_ptr() as *const u8, len);
    String::from_utf8(bytes.to_vec()).unwrap()
}

unsafe fn release_str(s: *mut api::zend_string) {
    zend_string_release(s as *mut zstring);
}

unsafe fn make_string_zval(s: &str) -> (api::zval, *mut zstring) {
    let c = cstr(s);
    let str_ptr = zend_string_init(c.as_ptr(), s.len(), false);
    assert!(!str_ptr.is_null());
    let mut zv: api::zval = std::mem::zeroed();
    zv.value.str_0 = str_ptr as *mut _;
    zv.u1.type_info = IS_STRING_EX;
    (zv, str_ptr)
}

unsafe fn make_long_zval(l: i64) -> api::zval {
    let mut zv: api::zval = std::mem::zeroed();
    zv.value.lval = l;
    zv.u1.type_info = IS_LONG;
    zv
}

/// The executor-global object store (`EG(objects_store)`).
unsafe fn eg_store() -> *mut store::zend_objects_store {
    &raw mut eapi::executor_globals.objects_store as *mut store::zend_objects_store
}

/// A minimal class entry: only `default_object_handlers` is set, the
/// rest is zeroed (no properties, no destructor, no guards).
unsafe fn fake_class_entry() -> o::zend_class_entry {
    let mut ce: o::zend_class_entry = std::mem::zeroed();
    ce.default_object_handlers = &raw mut oh::std_object_handlers as *mut _;
    ce
}

/// A heap-allocated class entry with a name (the object stores a
/// pointer to the entry, so it must outlive the object).
unsafe fn named_class_entry(name: &str) -> (Box<o::zend_class_entry>, *mut zstring) {
    let c = cstr(name);
    let name_ptr = zend_string_init(c.as_ptr(), name.len(), false);
    assert!(!name_ptr.is_null());
    let mut ce = Box::new(fake_class_entry());
    ce.name = name_ptr as *mut _;
    (ce, name_ptr)
}

unsafe fn init_store() {
    store::zend_objects_store_init(eg_store(), 1024);
}

unsafe fn destroy_store() {
    store::zend_objects_store_destroy(eg_store());
}

/// A fake call frame for `zend_parse_parameters`: a zeroed buffer of
/// `ZEND_CALL_FRAME_SLOT + n` zvals. The first slots hold a
/// `zend_execute_data`; the argument zvals follow at
/// `ZEND_CALL_FRAME_SLOT + i`. Installing sets
/// `EG(current_execute_data)`; dropping restores it to NULL (a stale
/// pointer to this stack buffer must never outlive the test).
struct FakeFrame {
    buf: Vec<api::zval>,
}

impl FakeFrame {
    unsafe fn new(args: &[api::zval]) -> Self {
        let nslots = api::ZEND_CALL_FRAME_SLOT as usize + args.len();
        let mut buf: Vec<api::zval> = vec![std::mem::zeroed(); nslots];
        for (i, a) in args.iter().enumerate() {
            buf[api::ZEND_CALL_FRAME_SLOT as usize + i] = *a;
        }
        let ed = buf.as_mut_ptr() as *mut api::zend_execute_data;
        (*ed).This.u2.num_args = args.len() as u32;
        let mut frame = FakeFrame { buf };
        frame.install();
        frame
    }

    unsafe fn install(&mut self) {
        eapi::executor_globals.current_execute_data =
            self.buf.as_mut_ptr() as *mut _;
    }

    /// Address of argument slot `i` (for varargs assertions).
    unsafe fn arg_slot(&mut self, i: usize) -> *mut api::zval {
        self.buf
            .as_mut_ptr()
            .add(api::ZEND_CALL_FRAME_SLOT as usize + i)
    }
}

impl Drop for FakeFrame {
    fn drop(&mut self) {
        unsafe {
            eapi::executor_globals.current_execute_data = std::ptr::null_mut();
        }
    }
}

#[test]
fn object_init_ex_with_minimal_class() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        init_store();
        let mut ce = fake_class_entry();
        let mut zv: api::zval = std::mem::zeroed();
        assert_eq!(api::object_init_ex(&mut zv, &raw mut ce as *mut api::zend_class_entry), api::SUCCESS);
        assert_eq!(zv.u1.type_info, IS_OBJECT_EX);
        let obj = zv.value.obj;
        assert!(!obj.is_null());
        assert_eq!((*obj).ce, &raw mut ce as *mut api::zend_class_entry);
        assert_eq!((*obj).gc.refcount, 1);
        // The real dtor path: the object leaves the store. (Plain
        // zval_ptr_dtor does not zero the zval — only the _safe_
        // variant does — so use that for the null check.)
        zval_ptr_safe_dtor(&mut zv as *mut _ as *mut php_c2rust::zend_variables::zval);
        assert_eq!(zv.u1.type_info, IS_NULL);
        destroy_store();
    }
}

#[test]
fn type_name_helpers() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // The C strings are static literals; read them with CStr (never
        // CString::from_raw, which would free them).
        assert_eq!(
            std::ffi::CStr::from_ptr(api::zend_get_type_by_const(IS_LONG as i32))
                .to_str()
                .unwrap(),
            "int"
        );
        assert_eq!(
            std::ffi::CStr::from_ptr(api::zend_get_type_by_const(IS_STRING as i32))
                .to_str()
                .unwrap(),
            "string"
        );
        let long_zv = make_long_zval(42);
        assert_eq!(
            std::ffi::CStr::from_ptr(api::zend_zval_type_name(
                &long_zv as *const _ as *const _
            ))
            .to_str()
            .unwrap(),
            "int"
        );
        let mut false_zv: api::zval = std::mem::zeroed();
        false_zv.u1.type_info = IS_FALSE;
        assert_eq!(
            std::ffi::CStr::from_ptr(api::zend_zval_type_name(
                &false_zv as *const _ as *const _
            ))
            .to_str()
            .unwrap(),
            "bool"
        );
        assert_eq!(
            std::ffi::CStr::from_ptr(api::zend_zval_value_name(
                &false_zv as *const _ as *const _
            ))
            .to_str()
            .unwrap(),
            "false"
        );
        let mut true_zv: api::zval = std::mem::zeroed();
        true_zv.u1.type_info = IS_TRUE;
        assert_eq!(
            std::ffi::CStr::from_ptr(api::zend_zval_value_name(
                &true_zv as *const _ as *const _
            ))
            .to_str()
            .unwrap(),
            "true"
        );
        // The real implementation returns the class name for objects
        // (the old shim returned "object").
        init_store();
        let (mut ce, name_ptr) = named_class_entry("Foo");
        let mut zv: api::zval = std::mem::zeroed();
        assert_eq!(
            api::object_init_ex(&mut zv, &raw mut *ce as *mut api::zend_class_entry),
            api::SUCCESS
        );
        assert_eq!(
            std::ffi::CStr::from_ptr(api::zend_zval_type_name(
                &zv as *const _ as *const _
            ))
            .to_str()
            .unwrap(),
            "Foo"
        );
        zval_ptr_dtor(&mut zv as *mut _ as *mut php_c2rust::zend_variables::zval);
        zend_string_release(name_ptr);
        destroy_store();
    }
}

#[test]
fn callable_name_string() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (mut zv, s) = make_string_zval("strlen");
        let name = api::zend_get_callable_name_ex(&mut zv, std::ptr::null_mut());
        assert!(!name.is_null());
        assert_eq!(str_text(name), "strlen");
        // zend_string_copy shares the string: the returned pointer is the
        // same one with one extra ref.
        assert_eq!(name, s as *mut api::zend_string);
        assert_eq!((*s).gc.refcount, 2);
        release_str(name);
        assert_eq!((*s).gc.refcount, 1);
        zend_string_release(s);
        let _ = zv;
    }
}

#[test]
fn callable_name_array_pair() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let ht = _zend_new_array(4);
        assert!(!ht.is_null());
        // The hash takes over the caller's reference to each element
        // (ZVAL_COPY_VALUE, no addref), so the strings are freed with
        // the array — do not release them separately.
        for (i, text) in ["MyClass", "myMethod"].iter().enumerate() {
            let c = cstr(text);
            let sp = zend_string_init(c.as_ptr(), text.len(), false);
            let mut elem: php_c2rust::zend_hash::zval = std::mem::zeroed();
            elem.value.str_0 = sp as *mut _;
            elem.u1.type_info = IS_STRING_EX;
            assert!(!zend_hash_index_add_new(ht, i as u64, &mut elem).is_null());
        }
        let mut zv: api::zval = std::mem::zeroed();
        zv.value.arr = ht as *mut _;
        zv.u1.type_info = IS_ARRAY_EX;
        let name = api::zend_get_callable_name_ex(&mut zv, std::ptr::null_mut());
        assert!(!name.is_null());
        assert_eq!(str_text(name), "MyClass::myMethod");
        release_str(name);
        zval_ptr_dtor(&mut zv as *mut _ as *mut php_c2rust::zend_variables::zval);
    }
}

#[test]
fn callable_name_object() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        init_store();
        let (mut ce, name_ptr) = named_class_entry("Foo");
        let mut zv: api::zval = std::mem::zeroed();
        assert_eq!(
            api::object_init_ex(&mut zv, &raw mut *ce as *mut api::zend_class_entry),
            api::SUCCESS
        );
        let name = api::zend_get_callable_name_ex(&mut zv, std::ptr::null_mut());
        assert!(!name.is_null());
        assert_eq!(str_text(name), "Foo::__invoke");
        release_str(name);
        zval_ptr_dtor(&mut zv as *mut _ as *mut php_c2rust::zend_variables::zval);
        zend_string_release(name_ptr);
        destroy_store();
    }
}

#[test]
fn callable_name_reference() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (inner, s) = make_string_zval("strlen");
        let r = _emalloc(std::mem::size_of::<api::zend_reference>())
            as *mut api::zend_reference;
        (*r).gc.refcount = 1;
        (*r).gc.u.type_info = IS_REFERENCE;
        (*r).val = inner;
        let mut zv: api::zval = std::mem::zeroed();
        zv.value.ref_0 = r;
        zv.u1.type_info = IS_REFERENCE;
        let name = api::zend_get_callable_name_ex(&mut zv, std::ptr::null_mut());
        assert!(!name.is_null());
        assert_eq!(str_text(name), "strlen");
        release_str(name);
        // The reference itself was never refcounted by the call.
        assert_eq!((*r).gc.refcount, 1);
        zend_string_release(s);
        _efree(r as *mut _);
    }
}

#[test]
fn callable_name_long() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut zv = make_long_zval(42);
        let name = api::zend_get_callable_name_ex(&mut zv, std::ptr::null_mut());
        assert!(!name.is_null());
        assert_eq!(str_text(name), "42");
        release_str(name);
    }
}

#[test]
fn parse_parameters_long_string() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (arg0, s0) = make_string_zval("hi");
        let args = [make_long_zval(7), arg0];
        let mut frame = FakeFrame::new(&args);
        let mut out_long: i64 = 0;
        let mut out_str: *mut std::ffi::c_char = std::ptr::null_mut();
        let mut out_len: usize = 0;
        let ret = api::zend_parse_parameters(
            2,
            cstr("ls").as_ptr(),
            &mut out_long as *mut _,
            &mut out_str as *mut _,
            &mut out_len as *mut _,
        );
        assert_eq!(ret, api::SUCCESS);
        assert_eq!(out_long, 7);
        assert_eq!(out_len, 2);
        assert_eq!(
            std::slice::from_raw_parts(out_str as *const u8, out_len),
            b"hi"
        );
        drop(frame);
        zend_string_release(s0);
    }
}

#[test]
fn parse_parameters_optional_missing() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let args = [make_long_zval(7)];
        let mut frame = FakeFrame::new(&args);
        let mut out_long: i64 = 0;
        let mut out_str: *mut std::ffi::c_char = 0x1234 as *mut _;
        let mut out_len: usize = 0xdead;
        let ret = api::zend_parse_parameters(
            1,
            cstr("l|s").as_ptr(),
            &mut out_long as *mut _,
            &mut out_str as *mut _,
            &mut out_len as *mut _,
        );
        assert_eq!(ret, api::SUCCESS);
        assert_eq!(out_long, 7);
        // The optional argument was never touched.
        assert_eq!(out_str, 0x1234 as *mut _);
        assert_eq!(out_len, 0xdead);
        drop(frame);
    }
}

#[test]
fn parse_parameters_wrong_count_quiet() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let args = [make_long_zval(7)];
        let mut frame = FakeFrame::new(&args);
        let mut out_a: i64 = 0;
        let mut out_b: i64 = 0;
        let ret = api::zend_parse_parameters_ex(
            api::ZEND_PARSE_PARAMS_QUIET,
            1,
            cstr("ll").as_ptr(),
            &mut out_a as *mut _,
            &mut out_b as *mut _,
        );
        assert_eq!(ret, api::FAILURE);
        drop(frame);
    }
}

#[test]
fn parse_parameters_type_mismatch_quiet() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (arg0, s0) = make_string_zval("abc");
        let args = [arg0];
        let mut frame = FakeFrame::new(&args);
        let mut out_long: i64 = 0;
        let ret = api::zend_parse_parameters_ex(
            api::ZEND_PARSE_PARAMS_QUIET,
            1,
            cstr("l").as_ptr(),
            &mut out_long as *mut _,
        );
        assert_eq!(ret, api::FAILURE);
        drop(frame);
        zend_string_release(s0);
    }
}

#[test]
fn parse_parameters_varargs() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let args = [make_long_zval(1), make_long_zval(2), make_long_zval(3)];
        let mut frame = FakeFrame::new(&args);
        let mut first: i64 = 0;
        let mut varargs: *mut api::zval = std::ptr::null_mut();
        let mut n_varargs: u32 = 0;
        let ret = api::zend_parse_parameters(
            3,
            cstr("l*").as_ptr(),
            &mut first as *mut _,
            &mut varargs as *mut _,
            &mut n_varargs as *mut _,
        );
        assert_eq!(ret, api::SUCCESS);
        assert_eq!(first, 1);
        assert_eq!(n_varargs, 2);
        assert_eq!(varargs, frame.arg_slot(1));
        assert_eq!((*varargs).value.lval, 2);
        assert_eq!((*varargs.offset(1)).value.lval, 3);
        drop(frame);
    }
}

#[test]
fn parse_parameters_double_bool() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut d_arg: api::zval = std::mem::zeroed();
        d_arg.value.dval = 2.5;
        d_arg.u1.type_info = 5; // IS_DOUBLE
        let mut b_arg: api::zval = std::mem::zeroed();
        b_arg.u1.type_info = IS_TRUE;
        let args = [d_arg, b_arg];
        let mut frame = FakeFrame::new(&args);
        let mut out_d: f64 = 0.0;
        let mut out_b: bool = false;
        let ret = api::zend_parse_parameters(
            2,
            cstr("db").as_ptr(),
            &mut out_d as *mut _,
            &mut out_b as *mut _,
        );
        assert_eq!(ret, api::SUCCESS);
        assert_eq!(out_d, 2.5);
        assert!(out_b);
        drop(frame);
    }
}

#[test]
fn parse_parameters_null_allowed() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut null_arg: api::zval = std::mem::zeroed();
        null_arg.u1.type_info = IS_NULL;
        let args = [null_arg];
        let mut frame = FakeFrame::new(&args);
        let mut out_long: i64 = 0xdead;
        let mut is_null: bool = false;
        let ret = api::zend_parse_parameters(
            1,
            cstr("l!").as_ptr(),
            &mut out_long as *mut _,
            &mut is_null as *mut _,
        );
        assert_eq!(ret, api::SUCCESS);
        assert!(is_null);
        drop(frame);
    }
}
