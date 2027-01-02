
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed = php_zend_layout::GcHeaderU;
pub type _xdebug_brk_info = php_zend_layout::XdebugBrkInfo<zend_string>;
pub type xdebug_brk_info = _xdebug_brk_info;
pub type _xdebug_eval_info = php_zend_layout::XdebugEvalInfo<zend_string>;
pub type xdebug_eval_info = _xdebug_eval_info;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
use php_zend_helpers::zval_gc_flags;
use php_zend_helpers::sys::{free, malloc};

pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
use php_zend_helpers::zend_gc_delref;

use php_zend_helpers::zend_string_release;

pub const XDEBUG_BRK_UNRESOLVED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_HIT_DISABLED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub fn xdebug_brk_info_ctor() -> *mut xdebug_brk_info {
    unsafe {
    let mut tmp: *mut xdebug_brk_info = malloc(
        ::core::mem::size_of::<xdebug_brk_info>() as size_t,
    ) as *mut xdebug_brk_info;
    (*tmp).id = -(1 as ::core::ffi::c_int);
    (*tmp).brk_type = -(1 as ::core::ffi::c_int);
    (*tmp).resolved = XDEBUG_BRK_UNRESOLVED;
    (*tmp).filename = ::core::ptr::null_mut::<zend_string>();
    (*tmp).original_lineno = 0 as ::core::ffi::c_int;
    (*tmp).resolved_lineno = 0 as ::core::ffi::c_int;
    (*tmp).classname = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*tmp).functionname = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*tmp).function_break_type = 0 as ::core::ffi::c_int;
    (*tmp).exceptionname = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*tmp).condition = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*tmp).disabled = 0 as ::core::ffi::c_int;
    (*tmp).temporary = 0 as ::core::ffi::c_int;
    (*tmp).hit_count = 0 as ::core::ffi::c_int;
    (*tmp).hit_value = 0 as ::core::ffi::c_int;
    (*tmp).hit_condition = XDEBUG_HIT_DISABLED;
    return tmp;
    }
}
pub fn xdebug_brk_info_dtor(mut brk_info: *mut xdebug_brk_info) {
    {
    if !php_zend_helpers::ptr_mut_c(brk_info).classname.is_null() {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(brk_info).classname as *mut ::core::ffi::c_void);
    }
    if !php_zend_helpers::ptr_mut_c(brk_info).functionname.is_null() {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(brk_info).functionname as *mut ::core::ffi::c_void);
    }
    if !php_zend_helpers::ptr_mut_c(brk_info).filename.is_null() {
        zend_string_release(php_zend_helpers::ptr_mut_c(brk_info).filename as *mut zend_string);
    }
    if !php_zend_helpers::ptr_mut_c(brk_info).exceptionname.is_null() {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(brk_info).exceptionname as *mut ::core::ffi::c_void);
    }
    if !php_zend_helpers::ptr_mut_c(brk_info).condition.is_null() {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(brk_info).condition as *mut ::core::ffi::c_void);
    }
    php_zend_helpers::c_free(brk_info as *mut ::core::ffi::c_void);
    }
}
pub fn xdebug_hash_brk_dtor(mut brk_info: *mut xdebug_brk_info) {
    xdebug_brk_info_dtor(brk_info);
    }
pub fn xdebug_llist_brk_dtor(
    mut dummy: *mut ::core::ffi::c_void,
    mut brk_info: *mut xdebug_brk_info,
) {
    xdebug_brk_info_dtor(brk_info);
    }
pub fn xdebug_hash_eval_info_dtor(mut ei: *mut xdebug_eval_info) {
    {
    php_zend_helpers::ptr_mut_c(ei).refcount -= 1;
    if php_zend_helpers::ptr_mut_c(ei).refcount == 0 as ::core::ffi::c_int {
        zend_string_release(php_zend_helpers::ptr_mut_c(ei).contents as *mut zend_string);
        php_zend_helpers::c_free(ei as *mut ::core::ffi::c_void);
    }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
