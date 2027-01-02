
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si_ptr_pair {
    pub key: uintptr_t,
    pub value: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si_ptr {
    pub size: size_t,
    pub used: size_t,
    pub data: *mut hash_si_ptr_pair,
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
use php_zend_core::zend_alloc::_efree;
use php_zend_core::zend_alloc::_ecalloc;
use php_zend_helpers::__bswap_64;


pub const HASH_PTR_KEY_INVALID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
fn inline_hash_of_address(mut ptr: uintptr_t) -> uint32_t {
    let mut hash: uint64_t = ptr as uint64_t;
    hash = hash.wrapping_mul(0x5e2d58d8b3bce8d9 as uint64_t);
    hash = __bswap_64(hash as __uint64_t) as uint64_t;
    return hash as uint32_t;
}
#[inline]
fn nextpow2(mut n: uint32_t) -> uint32_t {
    let mut m: uint32_t = 1 as uint32_t;
    while m < n {
        m = m << 1 as ::core::ffi::c_int;
    }
    return m;
}
#[no_mangle]
pub extern "C" fn hash_si_ptr_init(
    mut h: *mut hash_si_ptr,
    mut size: size_t,
) -> ::core::ffi::c_int {
    {
    size = nextpow2(size as uint32_t) as size_t;
    php_zend_helpers::ptr_mut_c(h).size = size;
    php_zend_helpers::ptr_mut_c(h).used = 0 as size_t;
    php_zend_helpers::ptr_mut_c(h).data = _ecalloc(size, ::core::mem::size_of::<hash_si_ptr_pair>() as size_t)
        as *mut hash_si_ptr_pair;
    if php_zend_helpers::ptr_mut_c(h).data.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub extern "C" fn hash_si_ptr_deinit(mut h: *mut hash_si_ptr) {
    {
    _efree(php_zend_helpers::ptr_mut_c(h).data as *mut ::core::ffi::c_void);
    }
}
#[inline]
fn hash_si_ptr_rehash(mut h: *mut hash_si_ptr) {
    unsafe {
    let mut i: size_t = 0;
    let mut old_size: size_t = 0;
    let mut size: size_t = 0;
    let mut mask: size_t = 0;
    let mut old_data: *mut hash_si_ptr_pair = ::core::ptr::null_mut::<
        hash_si_ptr_pair,
    >();
    let mut new_data: *mut hash_si_ptr_pair = ::core::ptr::null_mut::<
        hash_si_ptr_pair,
    >();
    old_size = (*h).size;
    size = old_size.wrapping_mul(2 as size_t);
    mask = size.wrapping_sub(1 as size_t);
    old_data = (*h).data;
    new_data = _ecalloc(size, ::core::mem::size_of::<hash_si_ptr_pair>() as size_t)
        as *mut hash_si_ptr_pair;
    (*h).size = size;
    (*h).data = new_data;
    i = 0 as size_t;
    while i < old_size {
        if (*old_data.offset(i as isize)).key != HASH_PTR_KEY_INVALID as uintptr_t {
            let mut hv: uint32_t = (inline_hash_of_address(
                (*old_data.offset(i as isize)).key,
            ) as size_t & mask) as uint32_t;
            while (*new_data.offset(hv as isize)).key
                != HASH_PTR_KEY_INVALID as uintptr_t
            {
                hv = (hv.wrapping_add(1 as uint32_t) as size_t & mask) as uint32_t;
            }
            *new_data.offset(hv as isize) = *old_data.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    _efree(old_data as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub extern "C" fn hash_si_ptr_find_or_insert(
    mut h: *mut hash_si_ptr,
    key: uintptr_t,
    mut value: uint32_t,
) -> size_t {
    let mut size: size_t = 0;
    let mut mask: size_t = 0;
    let mut hv: uint32_t = 0;
    size = php_zend_helpers::ptr_mut(h).size;
    mask = size.wrapping_sub(1 as size_t);
    hv = (inline_hash_of_address(key) as size_t & mask) as uint32_t;
    loop {
        if php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(h).data.wrapping_offset(hv as isize)).key == HASH_PTR_KEY_INVALID as uintptr_t {
            php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(h).data.wrapping_offset(hv as isize)).key = key;
            php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(h).data.wrapping_offset(hv as isize)).value = value;
            php_zend_helpers::ptr_mut(h).used = php_zend_helpers::ptr_mut(h).used.wrapping_add(1);
            if ((php_zend_helpers::ptr_mut(h).size >> 1 as ::core::ffi::c_int) < php_zend_helpers::ptr_mut(h).used) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                hash_si_ptr_rehash(h);
            }
            return SIZE_MAX as size_t;
        } else if php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(h).data.wrapping_offset(hv as isize)).key == key {
            return php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(h).data.wrapping_offset(hv as isize)).value as size_t
        }
        hv = (hv.wrapping_add(1 as uint32_t) as size_t & mask) as uint32_t;
    };
    }
#[no_mangle]
pub extern "C" fn hash_si_ptr_find(
    mut h: *const hash_si_ptr,
    key: uintptr_t,
) -> size_t {
    unsafe {
    let mut mask: size_t = (*h).size.wrapping_sub(1 as size_t);
    let mut hv: uint32_t = (inline_hash_of_address(key) as size_t & mask) as uint32_t;
    while (*(*h).data.offset(hv as isize)).key != HASH_PTR_KEY_INVALID as uintptr_t {
        if (*(*h).data.offset(hv as isize)).key == key {
            return (*(*h).data.offset(hv as isize)).value as size_t;
        }
        hv = (hv.wrapping_add(1 as uint32_t) as size_t & mask) as uint32_t;
    }
    return SIZE_MAX as size_t;
    }
}
#[no_mangle]
pub extern "C" fn hash_si_ptr_set(
    mut h: *mut hash_si_ptr,
    key: uintptr_t,
    mut value: uint32_t,
) {
    let mut mask: size_t = php_zend_helpers::ptr_mut(h).size.wrapping_sub(1 as size_t);
    let mut hv: uint32_t = (inline_hash_of_address(key) as size_t & mask) as uint32_t;
    while php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(h).data.wrapping_offset(hv as isize)).key != key {
        hv = (hv.wrapping_add(1 as uint32_t) as size_t & mask) as uint32_t;
    }
    php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(h).data.wrapping_offset(hv as isize)).value = value;
    }
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
