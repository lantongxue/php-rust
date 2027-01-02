use php_zend_core::zend_alloc::__zend_malloc;
use php_zend_core::zend_alloc::_efree;
use php_zend_core::zend_alloc::_emalloc;
use php_zend_core::zend_alloc::_emalloc_1024;
use php_zend_core::zend_alloc::_emalloc_112;
use php_zend_core::zend_alloc::_emalloc_1280;
use php_zend_core::zend_alloc::_emalloc_128;
use php_zend_core::zend_alloc::_emalloc_1536;
use php_zend_core::zend_alloc::_emalloc_160;
use php_zend_core::zend_alloc::_emalloc_16;
use php_zend_core::zend_alloc::_emalloc_1792;
use php_zend_core::zend_alloc::_emalloc_192;
use php_zend_core::zend_alloc::_emalloc_2048;
use php_zend_core::zend_alloc::_emalloc_224;
use php_zend_core::zend_alloc::_emalloc_24;
use php_zend_core::zend_alloc::_emalloc_2560;
use php_zend_core::zend_alloc::_emalloc_256;
use php_zend_core::zend_alloc::_emalloc_3072;
use php_zend_core::zend_alloc::_emalloc_320;
use php_zend_core::zend_alloc::_emalloc_32;
use php_zend_core::zend_alloc::_emalloc_384;
use php_zend_core::zend_alloc::_emalloc_40;
use php_zend_core::zend_alloc::_emalloc_448;
use php_zend_core::zend_alloc::_emalloc_48;
use php_zend_core::zend_alloc::_emalloc_512;
use php_zend_core::zend_alloc::_emalloc_56;
use php_zend_core::zend_alloc::_emalloc_640;
use php_zend_core::zend_alloc::_emalloc_64;
use php_zend_core::zend_alloc::_emalloc_768;
use php_zend_core::zend_alloc::_emalloc_80;
use php_zend_core::zend_alloc::_emalloc_896;
use php_zend_core::zend_alloc::_emalloc_8;
use php_zend_core::zend_alloc::_emalloc_96;
use php_zend_core::zend_alloc::_emalloc_huge;
use php_zend_core::zend_alloc::_emalloc_large;
use crate::ext_bcmath_bcmath::bcmath_globals;

use php_zend_helpers::sys::{free, memset};

pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
pub type __uint64_t = u64;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type _zend_bcmath_globals = php_zend_layout::ZendBcmathGlobals<bc_num>;
pub type zend_bcmath_globals = _zend_bcmath_globals;
use php_zend_helpers::zend_safe_address;

use php_zend_helpers::zend_safe_address_guarded;

pub const BC_ARENA_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
fn _bc_new_num_nonzeroed_ex_internal(
    mut length: size_t,
    mut scale: size_t,
    mut persistent: bool,
) -> bc_num {
    unsafe {
    let mut required_size: size_t = zend_safe_address_guarded(
        1 as size_t,
        (::core::mem::size_of::<bc_struct>() as size_t)
            .wrapping_add(ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t))
            .wrapping_add(length),
        scale,
    );
    required_size &= ZEND_MM_ALIGNMENT.wrapping_neg();
    let mut temp: bc_num = ::core::ptr::null_mut::<bc_struct>();
    if !persistent && php_zend_type_core::ptr_is_present((*bcmath_globals.as_ptr()).arena.is_null())
        && required_size
            <= (BC_ARENA_SIZE as size_t).wrapping_sub((*bcmath_globals.as_ptr()).arena_offset)
    {
        temp = (*bcmath_globals.as_ptr()).arena.offset((*bcmath_globals.as_ptr()).arena_offset as isize)
            as bc_num;
        (*bcmath_globals.as_ptr()).arena_offset = bcmath_globals.get()
            .arena_offset
            .wrapping_add(required_size);
        (*temp).n_refs = 2 as ::core::ffi::c_uint;
    } else {
        temp = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            __zend_malloc(required_size)
        } else if false {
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
}
pub fn _bc_new_num_ex(
    mut length: size_t,
    mut scale: size_t,
    mut persistent: bool,
) -> bc_num {
    {
    let mut temp: bc_num = _bc_new_num_nonzeroed_ex_internal(length, scale, persistent);
    php_zend_helpers::c_memset(
        php_zend_helpers::ptr_mut_c(temp).n_value as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        length.wrapping_add(scale),
    );
    return temp;
    }
}
pub fn _bc_new_num_nonzeroed_ex(
    mut length: size_t,
    mut scale: size_t,
    mut persistent: bool,
) -> bc_num {
    return _bc_new_num_nonzeroed_ex_internal(length, scale, persistent);
    }
pub fn _bc_free_num_ex(mut num: *mut bc_num, mut persistent: bool) {
    unsafe {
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
}
pub fn bc_init_numbers() {
    unsafe {
    (*bcmath_globals.as_ptr())._zero_ = _bc_new_num_ex(
        1 as size_t,
        0 as size_t,
        true,
    );
    (*bcmath_globals.as_ptr())._one_ = _bc_new_num_ex(
        1 as size_t,
        0 as size_t,
        true,
    );
    *(*(*bcmath_globals.as_ptr())._one_).n_value.offset(0 as ::core::ffi::c_int as isize) = 1
        as ::core::ffi::c_char;
    (*bcmath_globals.as_ptr())._two_ = _bc_new_num_ex(
        1 as size_t,
        0 as size_t,
        true,
    );
    *(*(*bcmath_globals.as_ptr())._two_).n_value.offset(0 as ::core::ffi::c_int as isize) = 2
        as ::core::ffi::c_char;
    }
}
pub fn bc_force_free_number(mut num: *mut bc_num) {
    unsafe {
    if true {
        free(*num as *mut ::core::ffi::c_void);
    } else {
        _efree(*num as *mut ::core::ffi::c_void);
    };
    *num = ::core::ptr::null_mut::<bc_struct>();
    }
}
pub fn bc_init_num(mut num: *mut bc_num) {
    php_zend_helpers::ptr_write(num, bc_copy_num(php_zend_helpers::ptr_mut(bcmath_globals.as_ptr())._zero_));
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
use php_zend_helpers::bc_copy_num;

