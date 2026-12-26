extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn _efree(ptr: *mut ::core::ffi::c_void);
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_brk_info {
    pub id: ::core::ffi::c_int,
    pub brk_type: ::core::ffi::c_int,
    pub resolved: ::core::ffi::c_int,
    pub classname: *mut ::core::ffi::c_char,
    pub functionname: *mut ::core::ffi::c_char,
    pub exceptionname: *mut ::core::ffi::c_char,
    pub function_break_type: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub original_lineno: ::core::ffi::c_int,
    pub resolved_lineno: ::core::ffi::c_int,
    pub condition: *mut ::core::ffi::c_char,
    pub disabled: ::core::ffi::c_int,
    pub temporary: ::core::ffi::c_int,
    pub hit_count: ::core::ffi::c_int,
    pub hit_value: ::core::ffi::c_int,
    pub hit_condition: ::core::ffi::c_int,
}
pub type xdebug_brk_info = _xdebug_brk_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_eval_info {
    pub id: ::core::ffi::c_int,
    pub refcount: ::core::ffi::c_int,
    pub contents: *mut zend_string,
}
pub type xdebug_eval_info = _xdebug_eval_info;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
pub const XDEBUG_BRK_UNRESOLVED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_HIT_DISABLED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_brk_info_ctor() -> *mut xdebug_brk_info {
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
#[no_mangle]
pub unsafe extern "C" fn xdebug_brk_info_dtor(mut brk_info: *mut xdebug_brk_info) {
    if !(*brk_info).classname.is_null() {
        free((*brk_info).classname as *mut ::core::ffi::c_void);
    }
    if !(*brk_info).functionname.is_null() {
        free((*brk_info).functionname as *mut ::core::ffi::c_void);
    }
    if !(*brk_info).filename.is_null() {
        zend_string_release((*brk_info).filename as *mut zend_string);
    }
    if !(*brk_info).exceptionname.is_null() {
        free((*brk_info).exceptionname as *mut ::core::ffi::c_void);
    }
    if !(*brk_info).condition.is_null() {
        free((*brk_info).condition as *mut ::core::ffi::c_void);
    }
    free(brk_info as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_brk_dtor(mut brk_info: *mut xdebug_brk_info) {
    xdebug_brk_info_dtor(brk_info);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_brk_dtor(
    mut dummy: *mut ::core::ffi::c_void,
    mut brk_info: *mut xdebug_brk_info,
) {
    xdebug_brk_info_dtor(brk_info);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_eval_info_dtor(mut ei: *mut xdebug_eval_info) {
    (*ei).refcount -= 1;
    if (*ei).refcount == 0 as ::core::ffi::c_int {
        zend_string_release((*ei).contents as *mut zend_string);
        free(ei as *mut ::core::ffi::c_void);
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
