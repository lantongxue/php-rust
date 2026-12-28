//! Canonical Zend inline helpers, defined once.
//!
//! Every translated TU used to carry its own private copy of
//! these `static inline` helpers from zend_types.h /
//! zend_string.h / zend_hash.h (measured round 111:
//! zval_get_type 346 copies, zend_gc_delref 311,
//! zend_string_falloc 308, 9,678 duplicated private helper
//! definitions with 3+ copies in total). TUs now `use` the
//! single definition here instead.
//!
//! This is an FFI quarantine crate, not a forbid(unsafe_code)
//! core: the bodies dereference raw pointers exactly like the
//! TU copies did. Pure judgment logic stays in
//! php-zend-type-core; layout types come from php-zend-layout.
//! Semantics are the majority TU body verbatim, with dead
//! `else if false` allocator-size branches dropped in
//! zend_string_falloc (unreachable by construction).

#![allow(non_camel_case_types, dead_code)]

use php_zend_layout::{NominalArray, NominalZval, ZendRefcountedH, ZendString};

pub type zval = NominalZval;
pub type zend_string = ZendString;
pub type zend_refcounted_h = ZendRefcountedH;
pub type HashTable = NominalArray;

const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0;
const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0;
const GC_IMMUTABLE: ::core::ffi::c_int = 1 << 6;
const GC_PERSISTENT: ::core::ffi::c_int = 1 << 7;
const GC_NOT_COLLECTABLE: ::core::ffi::c_int = 1 << 4;
const IS_STRING: ::core::ffi::c_int = 6;
const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;

extern "C" {
    fn __zend_malloc(len: usize) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: usize) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: usize) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn free(ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        dest: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        n: usize,
    ) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: usize,
    ) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
}

#[inline(always)]
pub unsafe extern "C" fn zval_get_type(pz: *const zval) -> u8 {
    (*pz).u1.v.type_0
}

#[inline(always)]
pub unsafe extern "C" fn zval_gc_flags(gc_type_info: u32) -> u32 {
    gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as u32
}

#[inline(always)]
pub unsafe extern "C" fn zend_gc_set_refcount(p: *mut zend_refcounted_h, rc: u32) -> u32 {
    (*p).refcount = rc;
    (*p).refcount
}

#[inline(always)]
pub unsafe extern "C" fn zend_gc_delref(p: *mut zend_refcounted_h) -> u32 {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    (*p).refcount
}

#[inline(always)]
pub unsafe extern "C" fn zend_gc_addref(p: *mut zend_refcounted_h) -> u32 {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    (*p).refcount
}

#[inline(always)]
pub unsafe extern "C" fn zend_gc_refcount(p: *const zend_refcounted_h) -> u32 {
    (*p).refcount
}

#[inline(always)]
pub unsafe extern "C" fn zend_gc_try_delref(p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as u32) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}

#[inline(always)]
pub unsafe extern "C" fn zend_hash_num_elements(ht: *const HashTable) -> u32 {
    (*ht).nNumOfElements
}

#[inline(always)]
pub unsafe extern "C" fn zval_addref_p(pz: *mut zval) -> u32 {
    zend_gc_addref(&raw mut (*(*pz).value.counted).gc)
}

#[inline(always)]
pub unsafe extern "C" fn zval_delref_p(pz: *mut zval) -> u32 {
    zend_gc_delref(&raw mut (*(*pz).value.counted).gc)
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_falloc(
    len: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    let size = (24 as usize)
        .wrapping_add(len)
        .wrapping_add(1 as usize)
        .wrapping_add(8 as ::core::ffi::c_int as usize)
        .wrapping_sub(1 as usize)
        & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize);
    let ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(size)
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(size)
    } else {
        _emalloc(size)
    }) as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as u32);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as u32;
    (*ret).h = 0 as u64;
    (*ret).len = len;
    ret
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_alloc(len: usize, persistent: bool) -> *mut zend_string {
    zend_string_falloc(len, persistent, false)
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_init(
    str: *const ::core::ffi::c_char,
    len: usize,
    persistent: bool,
) -> *mut zend_string {
    let ret = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    ret
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_release_ex(s: *mut zend_string, persistent: bool) {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_delref(&raw mut (*s).gc) == 0 as u32
    {
        if persistent {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        }
    }
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_release(s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_delref(&raw mut (*s).gc) == 0 as u32
    {
        if zval_gc_flags((*s).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as u32
            != 0
        {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        }
    }
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_copy(s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    s
}

#[inline(always)]
pub unsafe extern "C" fn zend_hash_str_find_ptr(
    ht: *const HashTable,
    str: *const ::core::ffi::c_char,
    len: usize,
) -> *mut ::core::ffi::c_void {
    let zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
}

#[inline(always)]
pub unsafe extern "C" fn zend_hash_find_ptr(
    ht: *const HashTable,
    key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
}
