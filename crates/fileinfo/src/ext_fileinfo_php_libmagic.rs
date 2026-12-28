extern "C" {
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
}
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
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
use php_zend_helpers::zend_gc_set_refcount;

use php_zend_helpers::zend_string_falloc;

use php_zend_helpers::zend_string_alloc;

pub const PCRE2_CASELESS: ::core::ffi::c_uint = 0x8 as ::core::ffi::c_uint;
pub const PCRE2_MULTILINE: ::core::ffi::c_uint = 0x400 as ::core::ffi::c_uint;
#[no_mangle]
pub unsafe extern "C" fn convert_libmagic_pattern(
    mut val: *const ::core::ffi::c_char,
    mut len: size_t,
    mut options: uint32_t,
) -> *mut zend_string {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut t: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    j = 0 as size_t;
    i = j;
    while i < len {
        match *val.offset(i as isize) as ::core::ffi::c_int {
            126 => {
                j = j.wrapping_add(2 as size_t);
            }
            0 => {
                j = j.wrapping_add(4 as size_t);
            }
            _ => {
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    t = zend_string_alloc(j.wrapping_add(4 as size_t), false)
        as *mut zend_string;
    j = 0 as size_t;
    let fresh0 = j;
    j = j.wrapping_add(1);
    *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(fresh0 as isize) = '~' as i32
        as ::core::ffi::c_char;
    i = 0 as size_t;
    while i < len {
        match *val.offset(i as isize) as ::core::ffi::c_int {
            126 => {
                let fresh1 = j;
                j = j.wrapping_add(1);
                *(&raw mut (*t).val as *mut ::core::ffi::c_char)
                    .offset(fresh1 as isize) = '\\' as i32 as ::core::ffi::c_char;
                *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(j as isize) = '~'
                    as i32 as ::core::ffi::c_char;
            }
            0 => {
                let fresh2 = j;
                j = j.wrapping_add(1);
                *(&raw mut (*t).val as *mut ::core::ffi::c_char)
                    .offset(fresh2 as isize) = '\\' as i32 as ::core::ffi::c_char;
                let fresh3 = j;
                j = j.wrapping_add(1);
                *(&raw mut (*t).val as *mut ::core::ffi::c_char)
                    .offset(fresh3 as isize) = 'x' as i32 as ::core::ffi::c_char;
                let fresh4 = j;
                j = j.wrapping_add(1);
                *(&raw mut (*t).val as *mut ::core::ffi::c_char)
                    .offset(fresh4 as isize) = '0' as i32 as ::core::ffi::c_char;
                *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(j as isize) = '0'
                    as i32 as ::core::ffi::c_char;
            }
            _ => {
                *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(j as isize) = *val
                    .offset(i as isize);
            }
        }
        i = i.wrapping_add(1);
        j = j.wrapping_add(1);
    }
    let fresh5 = j;
    j = j.wrapping_add(1);
    *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(fresh5 as isize) = '~' as i32
        as ::core::ffi::c_char;
    if php_zend_type_core::flags_any_set(options, PCRE2_CASELESS as uint32_t) {
        let fresh6 = j;
        j = j.wrapping_add(1);
        *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(fresh6 as isize) = 'i'
            as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(options, PCRE2_MULTILINE as uint32_t) {
        let fresh7 = j;
        j = j.wrapping_add(1);
        *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(fresh7 as isize) = 'm'
            as i32 as ::core::ffi::c_char;
    }
    *(&raw mut (*t).val as *mut ::core::ffi::c_char).offset(j as isize) = '\0' as i32
        as ::core::ffi::c_char;
    (*t).len = j;
    return t;
}
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
