extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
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
pub struct hash_si_pair {
    pub key_zstr: *mut zend_string,
    pub key_hash: uint32_t,
    pub value: uint32_t,
}
pub type hash_si_code = ::core::ffi::c_uint;
pub const hash_si_code_exception: hash_si_code = 2;
pub const hash_si_code_exists: hash_si_code = 1;
pub const hash_si_code_inserted: hash_si_code = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si_result {
    pub code: hash_si_code,
    pub value: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si {
    pub mask: size_t,
    pub used: size_t,
    pub data: *mut hash_si_pair,
}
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[no_mangle]
pub unsafe extern "C" fn hash_si_init(
    mut h: *mut hash_si,
    mut size: uint32_t,
) -> ::core::ffi::c_int {
    (*h).mask = size.wrapping_sub(1 as uint32_t) as size_t;
    (*h).used = 0 as size_t;
    (*h).data = _ecalloc(
        size as size_t,
        ::core::mem::size_of::<hash_si_pair>() as size_t,
    ) as *mut hash_si_pair;
    if (*h).data.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn hash_si_deinit(mut h: *mut hash_si) {
    let data: *mut hash_si_pair = (*h).data;
    if (*h).used > 0 as size_t {
        let mut i: size_t = 0;
        let mask: size_t = (*h).mask;
        i = 0 as size_t;
        while i <= mask {
            if !(*data.offset(i as isize)).key_zstr.is_null() {
                zend_string_release(
                    (*data.offset(i as isize)).key_zstr as *mut zend_string,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    _efree(data as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn get_key_hash(mut key_zstr: *mut zend_string) -> uint32_t {
    let mut key_hash: uint32_t = zend_string_hash_val(key_zstr as *mut zend_string)
        as uint32_t;
    if (key_hash == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 1 as uint32_t;
    }
    return key_hash;
}
#[inline(always)]
unsafe extern "C" fn hash_si_rehash(mut h: *mut hash_si) {
    let mut i: size_t = 0;
    let mut old_size: size_t = 0;
    let mut new_size: size_t = 0;
    let mut new_mask: size_t = 0;
    let mut old_data: *mut hash_si_pair = ::core::ptr::null_mut::<hash_si_pair>();
    let mut new_data: *mut hash_si_pair = ::core::ptr::null_mut::<hash_si_pair>();
    old_size = (*h).mask.wrapping_add(1 as size_t);
    new_size = old_size.wrapping_mul(2 as size_t);
    new_mask = new_size.wrapping_sub(1 as size_t);
    old_data = (*h).data;
    new_data = _ecalloc(new_size, ::core::mem::size_of::<hash_si_pair>() as size_t)
        as *mut hash_si_pair;
    (*h).data = new_data;
    (*h).mask = new_mask;
    i = 0 as size_t;
    while i < old_size {
        let mut old_pair: *const hash_si_pair = old_data.offset(i as isize)
            as *mut hash_si_pair;
        if !(*old_pair).key_zstr.is_null() {
            let mut hv: uint32_t = ((*old_pair).key_hash as size_t & new_mask)
                as uint32_t;
            while (*new_data.offset(hv as isize)).key_hash != 0 as uint32_t {
                hv = (hv.wrapping_add(1 as uint32_t) as size_t & new_mask) as uint32_t;
            }
            *new_data.offset(hv as isize) = *old_data.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    _efree(old_data as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn hash_si_find_or_insert(
    mut h: *mut hash_si,
    mut key_zstr: *mut zend_string,
    mut value: uint32_t,
) -> hash_si_result {
    let mut result: hash_si_result = hash_si_result {
        code: hash_si_code_inserted,
        value: 0,
    };
    let mut pair: *mut hash_si_pair = ::core::ptr::null_mut::<hash_si_pair>();
    let mut data: *mut hash_si_pair = ::core::ptr::null_mut::<hash_si_pair>();
    let mut key_hash: uint32_t = get_key_hash(key_zstr);
    let mut mask: size_t = 0;
    let mut hv: uint32_t = 0;
    mask = (*h).mask;
    hv = (key_hash as size_t & mask) as uint32_t;
    data = (*h).data;
    loop {
        pair = data.offset(hv as isize) as *mut hash_si_pair;
        if (*pair).key_hash == 0 as uint32_t {
            (*pair).key_zstr = key_zstr as *mut zend_string;
            (*pair).key_hash = key_hash;
            (*pair).value = value;
            (*h).used = (*h).used.wrapping_add(1);
            if ((*h).mask.wrapping_mul(3 as size_t).wrapping_div(4 as size_t)
                < (*h).used) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                hash_si_rehash(h);
            }
            result.code = hash_si_code_inserted;
            zend_string_addref(key_zstr as *mut zend_string);
            return result;
        } else if (*pair).key_hash == key_hash
            && zend_string_equals((*pair).key_zstr, key_zstr) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
        {
            result.code = hash_si_code_exists;
            result.value = (*pair).value;
            return result;
        }
        hv = (hv.wrapping_add(1 as uint32_t) as size_t & mask) as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if (*s).h != 0 { (*s).h } else { zend_string_hash_func(s) };
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && zend_string_equal_val(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || zend_string_equal_content(s1, s2) as ::core::ffi::c_int != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
