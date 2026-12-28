extern "C" {
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn bc_copy_and_toggle_bcd(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        source_end: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn bc_is_zero_for_scale(num: bc_num, scale: size_t) -> bool;
}
pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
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

#[no_mangle]
pub unsafe extern "C" fn bc_num2str_ex(
    mut num: bc_num,
    mut scale: size_t,
) -> *mut zend_string {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut sptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut index: size_t = 0;
    let mut signch: bool = false;
    let mut min_scale: size_t = if (*num).n_scale > scale {
        scale
    } else {
        (*num).n_scale
    };
    signch = (*num).n_sign as ::core::ffi::c_uint
        != PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
        && !bc_is_zero_for_scale(num, min_scale);
    if php_zend_type_core::value_is_positive(scale) {
        str = zend_string_alloc(
            (*num)
                .n_len
                .wrapping_add(scale)
                .wrapping_add(signch as size_t)
                .wrapping_add(1 as size_t),
            false,
        ) as *mut zend_string;
    } else {
        str = zend_string_alloc(
            (*num).n_len.wrapping_add(signch as size_t),
            false,
        ) as *mut zend_string;
    }
    sptr = &raw mut (*str).val as *mut ::core::ffi::c_char;
    if signch {
        let fresh0 = sptr;
        sptr = sptr.offset(1);
        *fresh0 = '-' as i32 as ::core::ffi::c_char;
    }
    let mut nptr: *const ::core::ffi::c_char = (*num).n_value;
    sptr = bc_copy_and_toggle_bcd(sptr, nptr, nptr.offset((*num).n_len as isize));
    nptr = nptr.offset((*num).n_len as isize);
    if php_zend_type_core::value_is_positive(scale) {
        let fresh1 = sptr;
        sptr = sptr.offset(1);
        *fresh1 = '.' as i32 as ::core::ffi::c_char;
        sptr = bc_copy_and_toggle_bcd(sptr, nptr, nptr.offset(min_scale as isize));
        index = (*num).n_scale;
        while index < scale {
            let fresh2 = sptr;
            sptr = sptr.offset(1);
            *fresh2 = (0 as ::core::ffi::c_int + '0' as i32) as ::core::ffi::c_char;
            index = index.wrapping_add(1);
        }
    }
    *sptr = '\0' as i32 as ::core::ffi::c_char;
    (*str).len = sptr.offset_from(&raw mut (*str).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as size_t;
    return str;
}
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
