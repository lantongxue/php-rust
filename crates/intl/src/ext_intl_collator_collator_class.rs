// Round 518 stage 1: hand translation (ext/intl C++ has no c2rust
// path; user decision: translate C/C++ to Rust, bind ICU via its
// C API, never compile/link ext/intl C++ as-is).
// Upstream: ext/intl/collator/collator_class.c
// collator_register_Collator_symbols() + collator_arginfo.h
// register_collator_symbols() (ULOC_ACTUAL_LOCALE /
// ULOC_VALID_LOCALE). ABSENT in stage 1: Collator class itself
// (registrar, create_object, handlers) — later stage.

#[repr(C)]
pub struct zend_string { _private: [u8; 0] }
#[repr(C)]
pub struct HashTable { _private: [u8; 0] }
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_value {
    pub lval: i64,
    pub str_0: *mut zend_string,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zval {
    pub value: zend_value,
    pub u1: u32,
    pub u2: u32,
}
#[repr(C)]
pub struct zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
#[repr(C)]
pub struct zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: u32,
    pub lineno: u32,
    pub offset: u32,
    pub argc: u32,
    pub args: [zend_attribute_arg; 1],
}
extern "C" {
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: usize,
        lval: i64,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: u32,
        flags: u32,
        offset: u32,
        lineno: u32,
    ) -> *mut zend_attribute;
    fn zend_string_init(
        str_0: *const ::core::ffi::c_char,
        len: usize,
        persistent: bool,
    ) -> *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
}
const CONST_PERSISTENT: ::core::ffi::c_int = 1 << 0;
const CONST_DEPRECATED: ::core::ffi::c_int = 1 << 2;
const IS_INTERNED_STRING_EX: u32 = 6; // IS_STRING
unsafe fn register_long(
    name: &'static [u8],
    value: i64,
    flags: ::core::ffi::c_int,
    module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    zend_register_long_constant(
        name.as_ptr() as *const ::core::ffi::c_char,
        name.len() - 1,
        value,
        flags,
        module_number,
    )
}

#[no_mangle]
pub unsafe extern "C" fn collator_register_Collator_symbols(module_number: ::core::ffi::c_int) {
    register_long(b"ULOC_ACTUAL_LOCALE\0", 0, CONST_PERSISTENT, module_number);
    register_long(b"ULOC_VALID_LOCALE\0", 1, CONST_PERSISTENT, module_number);
    // ABSENT stage 1: Collator class registration.
}
