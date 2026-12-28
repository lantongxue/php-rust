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

// --- round 111 b3: parse-arg + string misc helpers ---

pub type zend_long = i64;
pub type zend_object = php_zend_layout::NominalObject;
const IS_NULL: ::core::ffi::c_int = 1;

extern "C" {
    fn memcmp(
        s1: *const ::core::ffi::c_void,
        s2: *const ::core::ffi::c_void,
        n: usize,
    ) -> ::core::ffi::c_int;
    fn strlen(s: *const ::core::ffi::c_char) -> usize;
    fn zend_parse_arg_str_slow(arg: *mut zval, dest: *mut *mut zend_string, arg_num: u32) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: u32,
    ) -> bool;
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: u32) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: u32,
    ) -> bool;
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: u32) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: u32) -> bool;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _safe_malloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
}

#[inline(always)]
pub unsafe extern "C" fn zend_str_has_nul_byte(str: *const zend_string) -> bool {
    (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char)
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_str_ex(
    arg: *mut zval,
    dest: *mut *mut zend_string,
    check_null: bool,
    arg_num: u32,
    frameless: bool,
) -> bool {
    if zval_get_type(arg) as ::core::ffi::c_int == 6 {
        *dest = (*arg).value.str_0;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest = ::core::ptr::null_mut();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    true
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_str(
    arg: *mut zval,
    dest: *mut *mut zend_string,
    check_null: bool,
    arg_num: u32,
) -> bool {
    zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false)
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_long_ex(
    arg: *mut zval,
    dest: *mut zend_long,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
    frameless: bool,
) -> bool {
    if check_null {
        *is_null = false;
    }
    if zval_get_type(arg) as ::core::ffi::c_int == 4 {
        *dest = (*arg).value.lval;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *is_null = true;
        *dest = 0;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    true
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_long(
    arg: *mut zval,
    dest: *mut zend_long,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
) -> bool {
    zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false)
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_zval_deref(
    arg: *mut zval,
    dest: *mut *mut zval,
    check_null: bool,
) {
    *dest = if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        ::core::ptr::null_mut()
    } else {
        arg
    };
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_string(
    arg: *mut zval,
    dest: *mut *mut ::core::ffi::c_char,
    dest_len: *mut usize,
    check_null: bool,
    arg_num: u32,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return false;
    }
    if check_null && str.is_null() {
        *dest = ::core::ptr::null_mut();
        *dest_len = 0;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    true
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_bool_ex(
    arg: *const zval,
    dest: *mut bool,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
    frameless: bool,
) -> bool {
    if check_null {
        *is_null = false;
    }
    if zval_get_type(arg) as ::core::ffi::c_int == 3 {
        *dest = true;
    } else if zval_get_type(arg) as ::core::ffi::c_int == 2 {
        *dest = false;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *is_null = true;
        *dest = false;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
    }
    true
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_bool(
    arg: *const zval,
    dest: *mut bool,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
) -> bool {
    zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, false)
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_path_str(
    arg: *mut zval,
    dest: *mut *mut zend_string,
    check_null: bool,
    arg_num: u32,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || (!(*dest).is_null() && zend_str_has_nul_byte(*dest))
    {
        return false;
    }
    true
}

#[inline(always)]
pub unsafe extern "C" fn zend_parse_arg_array_ht(
    arg: *const zval,
    dest: *mut *mut HashTable,
    check_null: bool,
    or_object: bool,
    separate: bool,
) -> bool {
    if zval_get_type(arg) as ::core::ffi::c_int == 7 {
        *dest = (*arg).value.arr;
    } else if or_object && zval_get_type(arg) as ::core::ffi::c_int == 8 {
        let zobj: *mut zend_object = (*arg).value.obj;
        if separate
            && !(*zobj).properties.is_null()
            && zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1
        {
            if zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6) as u32
                == 0
            {
                zend_gc_delref(&raw mut (*(*zobj).properties).gc);
            }
            (*zobj).properties = zend_array_dup((*zobj).properties);
        }
        *dest = (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest = ::core::ptr::null_mut();
    } else {
        return false;
    }
    true
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_equals_cstr(
    s1: *const zend_string,
    s2: *const ::core::ffi::c_char,
    s2_length: usize,
) -> bool {
    (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_forget_hash_val(s: *mut zend_string) {
    (*s).h = 0;
    (*s).gc.u.type_info =
        php_zend_type_core::TypeInfo::new((*s).gc.u.type_info).with_gc_flags_cleared(1 << 9).bits();
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_addref(s: *mut zend_string) -> u32 {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    1
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_equal_content(
    s1: *const zend_string,
    s2: *const zend_string,
) -> bool {
    (*s1).len == (*s2).len && zend_string_equal_val(s1, s2)
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_equals(
    s1: *const zend_string,
    s2: *const zend_string,
) -> bool {
    s1 == s2 || zend_string_equal_content(s1, s2)
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_efree(s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
}

#[inline(always)]
pub unsafe extern "C" fn zend_tmp_string_release(tmp: *mut zend_string) {
    if !tmp.is_null() {
        zend_string_release_ex(tmp, false);
    }
}

fn zend_string_alloc_size(l: usize) -> usize {
    (24 as usize)
        .wrapping_add(l)
        .wrapping_add(1)
        .wrapping_add(8)
        .wrapping_sub(1)
        & !7usize
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_safe_falloc(
    n: usize,
    m: usize,
    l: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    let ret = (if persistent {
        _safe_malloc(n, m, zend_string_alloc_size(l))
    } else if fallible {
        _safe_femalloc(n, m, zend_string_alloc_size(l))
    } else {
        _safe_emalloc(n, m, zend_string_alloc_size(l))
    }) as *mut zend_string;
    if ret.is_null() {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent { IS_STR_PERSISTENT } else { 0 }) << GC_FLAGS_SHIFT)
        as u32;
    (*ret).h = 0;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    ret
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_frealloc(
    s: *mut zend_string,
    len: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_refcount(&raw mut (*s).gc) == 1
    {
        let ret = (if persistent {
            _safe_realloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else if fallible {
            _safe_ferealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else {
            _safe_erealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        }) as *mut zend_string;
        if ret.is_null() {
            return ::core::ptr::null_mut();
        }
        (*ret).len = len;
        zend_string_forget_hash_val(ret);
        return ret;
    }
    let ret = zend_string_falloc(len, persistent, fallible);
    if ret.is_null() {
        return ::core::ptr::null_mut();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1),
    );
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    ret
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_realloc(
    s: *mut zend_string,
    len: usize,
    persistent: bool,
) -> *mut zend_string {
    zend_string_frealloc(s, len, persistent, false)
}

#[inline(always)]
pub unsafe extern "C" fn zval_get_long(op: *const zval) -> zend_long {
    if zval_get_type(op) as ::core::ffi::c_int == 4 {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false)
    }
}
