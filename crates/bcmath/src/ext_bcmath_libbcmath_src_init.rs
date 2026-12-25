extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    static mut bcmath_globals: zend_bcmath_globals;
}
pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bc_struct {
    pub n_len: size_t,
    pub n_scale: size_t,
    pub n_value: *mut ::core::ffi::c_char,
    pub n_refs: ::core::ffi::c_uint,
    pub n_sign: sign,
}
pub type bc_num = *mut bc_struct;
pub type __uint64_t = u64;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_bcmath_globals {
    pub _zero_: bc_num,
    pub _one_: bc_num,
    pub _two_: bc_num,
    pub bc_precision: ::core::ffi::c_int,
    pub arena: *mut ::core::ffi::c_char,
    pub arena_offset: size_t,
}
pub type zend_bcmath_globals = _zend_bcmath_globals;
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Hand-written (round 529): c2rust emitted x86 mulq/adc inline
    // asm via c2rust_asm_casts (not a dependency); checked
    // arithmetic is the same computation (after ext_pcre).
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0 as size_t
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_safe_address_guarded(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> size_t {
    let mut overflow: bool = false;
    let mut ret: size_t = zend_safe_address(nmemb, size, offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            nmemb,
            size,
            offset,
        );
    }
    return ret;
}
pub const BC_ARENA_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
unsafe extern "C" fn _bc_new_num_nonzeroed_ex_internal(
    mut length: size_t,
    mut scale: size_t,
    mut persistent: bool,
) -> bc_num {
    let mut required_size: size_t = zend_safe_address_guarded(
        1 as size_t,
        (::core::mem::size_of::<bc_struct>() as size_t)
            .wrapping_add(ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t))
            .wrapping_add(length),
        scale,
    );
    required_size &= ZEND_MM_ALIGNMENT.wrapping_neg();
    let mut temp: bc_num = ::core::ptr::null_mut::<bc_struct>();
    if !persistent && php_zend_type_core::ptr_is_present(bcmath_globals.arena.is_null())
        && required_size
            <= (BC_ARENA_SIZE as size_t).wrapping_sub(bcmath_globals.arena_offset)
    {
        temp = bcmath_globals.arena.offset(bcmath_globals.arena_offset as isize)
            as bc_num;
        bcmath_globals.arena_offset = bcmath_globals
            .arena_offset
            .wrapping_add(required_size);
        (*temp).n_refs = 2 as ::core::ffi::c_uint;
    } else {
        temp = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            __zend_malloc(required_size)
        } else if 0 != 0 {
            if required_size <= 8 as size_t {
                _emalloc_8()
            } else if required_size <= 16 as size_t {
                _emalloc_16()
            } else if required_size <= 24 as size_t {
                _emalloc_24()
            } else if required_size <= 32 as size_t {
                _emalloc_32()
            } else if required_size <= 40 as size_t {
                _emalloc_40()
            } else if required_size <= 48 as size_t {
                _emalloc_48()
            } else if required_size <= 56 as size_t {
                _emalloc_56()
            } else if required_size <= 64 as size_t {
                _emalloc_64()
            } else if required_size <= 80 as size_t {
                _emalloc_80()
            } else if required_size <= 96 as size_t {
                _emalloc_96()
            } else if required_size <= 112 as size_t {
                _emalloc_112()
            } else if required_size <= 128 as size_t {
                _emalloc_128()
            } else if required_size <= 160 as size_t {
                _emalloc_160()
            } else if required_size <= 192 as size_t {
                _emalloc_192()
            } else if required_size <= 224 as size_t {
                _emalloc_224()
            } else if required_size <= 256 as size_t {
                _emalloc_256()
            } else if required_size <= 320 as size_t {
                _emalloc_320()
            } else if required_size <= 384 as size_t {
                _emalloc_384()
            } else if required_size <= 448 as size_t {
                _emalloc_448()
            } else if required_size <= 512 as size_t {
                _emalloc_512()
            } else if required_size <= 640 as size_t {
                _emalloc_640()
            } else if required_size <= 768 as size_t {
                _emalloc_768()
            } else if required_size <= 896 as size_t {
                _emalloc_896()
            } else if required_size <= 1024 as size_t {
                _emalloc_1024()
            } else if required_size <= 1280 as size_t {
                _emalloc_1280()
            } else if required_size <= 1536 as size_t {
                _emalloc_1536()
            } else if required_size <= 1792 as size_t {
                _emalloc_1792()
            } else if required_size <= 2048 as size_t {
                _emalloc_2048()
            } else if required_size <= 2560 as size_t {
                _emalloc_2560()
            } else if required_size <= 3072 as size_t {
                _emalloc_3072()
            } else if required_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(required_size)
            } else {
                _emalloc_huge(required_size)
            }
        } else {
            _emalloc(required_size)
        }) as bc_num;
        (*temp).n_refs = 1 as ::core::ffi::c_uint;
    }
    (*temp).n_sign = PLUS;
    (*temp).n_len = length;
    (*temp).n_scale = scale;
    (*temp).n_value = (temp as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<bc_struct>() as usize as isize);
    return temp;
}
#[no_mangle]
pub unsafe extern "C" fn _bc_new_num_ex(
    mut length: size_t,
    mut scale: size_t,
    mut persistent: bool,
) -> bc_num {
    let mut temp: bc_num = _bc_new_num_nonzeroed_ex_internal(length, scale, persistent);
    memset(
        (*temp).n_value as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        length.wrapping_add(scale),
    );
    return temp;
}
#[no_mangle]
pub unsafe extern "C" fn _bc_new_num_nonzeroed_ex(
    mut length: size_t,
    mut scale: size_t,
    mut persistent: bool,
) -> bc_num {
    return _bc_new_num_nonzeroed_ex_internal(length, scale, persistent);
}
#[no_mangle]
pub unsafe extern "C" fn _bc_free_num_ex(mut num: *mut bc_num, mut persistent: bool) {
    if php_zend_type_core::ptr_is_absent((*num).is_null()) {
        return;
    }
    (**num).n_refs = (**num).n_refs.wrapping_sub(1);
    if (**num).n_refs == 0 as ::core::ffi::c_uint {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(*num as *mut ::core::ffi::c_void);
        } else {
            _efree(*num as *mut ::core::ffi::c_void);
        };
    }
    *num = ::core::ptr::null_mut::<bc_struct>();
}
#[no_mangle]
pub unsafe extern "C" fn bc_init_numbers() {
    bcmath_globals._zero_ = _bc_new_num_ex(
        1 as size_t,
        0 as size_t,
        1 as ::core::ffi::c_int != 0,
    );
    bcmath_globals._one_ = _bc_new_num_ex(
        1 as size_t,
        0 as size_t,
        1 as ::core::ffi::c_int != 0,
    );
    *(*bcmath_globals._one_).n_value.offset(0 as ::core::ffi::c_int as isize) = 1
        as ::core::ffi::c_char;
    bcmath_globals._two_ = _bc_new_num_ex(
        1 as size_t,
        0 as size_t,
        1 as ::core::ffi::c_int != 0,
    );
    *(*bcmath_globals._two_).n_value.offset(0 as ::core::ffi::c_int as isize) = 2
        as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn bc_force_free_number(mut num: *mut bc_num) {
    if 1 as ::core::ffi::c_int != 0 {
        free(*num as *mut ::core::ffi::c_void);
    } else {
        _efree(*num as *mut ::core::ffi::c_void);
    };
    *num = ::core::ptr::null_mut::<bc_struct>();
}
#[no_mangle]
pub unsafe extern "C" fn bc_init_num(mut num: *mut bc_num) {
    *num = bc_copy_num(bcmath_globals._zero_);
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
