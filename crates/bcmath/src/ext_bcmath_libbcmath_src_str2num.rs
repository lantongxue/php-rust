#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_add_epi8, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmplt_epi8,
    _mm_loadu_si128, _mm_set_epi8, _mm_set1_epi8, _mm_movemask_epi8, _mm_setzero_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, _mm_add_epi8, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmplt_epi8,
    _mm_loadu_si128, _mm_set_epi8, _mm_set1_epi8, _mm_movemask_epi8, _mm_setzero_si128,
};
// c2rust skipped the __m128i_u typedef (Unsupported type Vector);
// the unaligned vector type is __m128i for these pointer-cast uses
// (round 529, after ext_mbstring_mbstring).
pub type __m128i_u = __m128i;
extern "C" {
    static mut bcmath_globals: zend_bcmath_globals;
    fn bc_copy_and_toggle_bcd(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        source_end: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn _bc_new_num_nonzeroed_ex(
        length: size_t,
        scale: size_t,
        persistent: bool,
    ) -> bc_num;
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
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si128 {
    pub __v: __m128i_u,
}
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
#[inline]
unsafe extern "C" fn bc_count_digits(
    mut str: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let offset: __m128i = _mm_set1_epi8(
        (SCHAR_MIN - '0' as i32) as ::core::ffi::c_schar as ::core::ffi::c_char,
    ) as __m128i;
    let threshold: __m128i = _mm_set1_epi8(
        (SCHAR_MIN + ('9' as i32 + 1 as ::core::ffi::c_int - '0' as i32))
            as ::core::ffi::c_char,
    ) as __m128i;
    while str.offset(::core::mem::size_of::<__m128i>() as usize as isize) <= end {
        let mut bytes: __m128i = _mm_loadu_si128(str as *const __m128i_u);
        bytes = _mm_add_epi8(bytes, offset);
        bytes = _mm_cmplt_epi8(bytes, threshold);
        let mut mask: ::core::ffi::c_int = _mm_movemask_epi8(bytes);
        if mask != 0xffff as ::core::ffi::c_int {
            return str
                .offset((!mask as ::core::ffi::c_uint).trailing_zeros() as i32 as isize);
        }
        str = str.offset(::core::mem::size_of::<__m128i>() as usize as isize);
    }
    while *str as ::core::ffi::c_int >= '0' as i32
        && *str as ::core::ffi::c_int <= '9' as i32
    {
        str = str.offset(1);
    }
    return str;
}
#[inline]
unsafe extern "C" fn bc_skip_zero_reverse(
    mut scanner: *const ::core::ffi::c_char,
    mut stop: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let c_zero_repeat: __m128i = _mm_set1_epi8('0' as i32 as ::core::ffi::c_char)
        as __m128i;
    while scanner.offset(-(::core::mem::size_of::<__m128i>() as usize as isize)) >= stop
    {
        scanner = scanner.offset(-(::core::mem::size_of::<__m128i>() as usize as isize));
        let mut bytes: __m128i = _mm_loadu_si128(scanner as *const __m128i_u);
        bytes = _mm_cmpeq_epi8(bytes, c_zero_repeat);
        let mut mask: ::core::ffi::c_int = _mm_movemask_epi8(bytes);
        if !((mask != 0xffff as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0)
        {
            continue;
        }
        scanner = scanner.offset(::core::mem::size_of::<__m128i>() as usize as isize);
        break;
    }
    while scanner.offset(-(1 as ::core::ffi::c_int as isize)) >= stop
        && *scanner.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            == '0' as i32
    {
        scanner = scanner.offset(-1);
    }
    return scanner;
}
#[no_mangle]
pub unsafe extern "C" fn bc_str2num(
    mut num: *mut bc_num,
    mut str: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
    mut scale: size_t,
    mut full_scale: *mut size_t,
    mut auto_scale: bool,
) -> bool {
    let mut nptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut current_block: u64;
    let mut str_scale: size_t = 0 as size_t;
    let mut ptr: *const ::core::ffi::c_char = str;
    let mut fractional_ptr: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut fractional_end: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut zero_int: bool = false_0 != 0;
    if *ptr as ::core::ffi::c_int == '+' as i32
        || *ptr as ::core::ffi::c_int == '-' as i32
    {
        ptr = ptr.offset(1);
    }
    while *ptr as ::core::ffi::c_int == '0' as i32 {
        ptr = ptr.offset(1);
    }
    let mut integer_ptr: *const ::core::ffi::c_char = ptr;
    ptr = bc_count_digits(ptr, end);
    let mut digits: size_t = ptr.offset_from(integer_ptr) as ::core::ffi::c_long
        as size_t;
    let mut decimal_point: *const ::core::ffi::c_char = if *ptr as ::core::ffi::c_int
        == '.' as i32
    {
        ptr
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
    if !((php_zend_type_core::ptr_is_absent(decimal_point.is_null()) && *ptr as ::core::ffi::c_int != '\0' as i32)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0)
    {
        if php_zend_type_core::ptr_is_present(decimal_point.is_null()) {
            fractional_end = decimal_point.offset(1 as ::core::ffi::c_int as isize);
            fractional_ptr = fractional_end;
            if (*fractional_ptr as ::core::ffi::c_int == '\0' as i32)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if php_zend_type_core::ptr_is_present(full_scale.is_null()) {
                    *full_scale = 0 as size_t;
                }
                current_block = 18205247673831092478;
            } else {
                fractional_end = bc_count_digits(fractional_ptr, end);
                if (*fractional_end as ::core::ffi::c_int != '\0' as i32)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    current_block = 8814961983132439004;
                } else {
                    if php_zend_type_core::ptr_is_present(full_scale.is_null()) {
                        *full_scale = fractional_end.offset_from(fractional_ptr)
                            as ::core::ffi::c_long as size_t;
                    }
                    fractional_end = bc_skip_zero_reverse(
                        fractional_end,
                        fractional_ptr,
                    );
                    str_scale = fractional_end.offset_from(fractional_ptr)
                        as ::core::ffi::c_long as size_t;
                    if str_scale > scale && !auto_scale {
                        fractional_end = fractional_end
                            .offset(-(str_scale.wrapping_sub(scale) as isize));
                        str_scale = scale;
                        if php_zend_type_core::value_is_positive(str_scale) {
                            let mut fractional_new_end: *const ::core::ffi::c_char = bc_skip_zero_reverse(
                                fractional_end,
                                fractional_ptr,
                            );
                            str_scale = str_scale
                                .wrapping_sub(
                                    fractional_end.offset_from(fractional_new_end)
                                        as ::core::ffi::c_long as size_t,
                                );
                            fractional_end = fractional_new_end;
                        }
                    }
                    current_block = 18205247673831092478;
                }
            }
        } else {
            if php_zend_type_core::ptr_is_present(full_scale.is_null()) {
                *full_scale = 0 as size_t;
            }
            current_block = 18205247673831092478;
        }
        match current_block {
            8814961983132439004 => {}
            _ => {
                if digits.wrapping_add(str_scale) == 0 as size_t {
                    *num = bc_copy_num(bcmath_globals._zero_);
                    return true_0 != 0;
                } else {
                    if php_zend_type_core::value_is_zero(digits) {
                        zero_int = true_0 != 0;
                        digits = 1 as size_t;
                    }
                    *num = _bc_new_num_nonzeroed_ex(
                        digits,
                        str_scale,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (**num).n_sign = (if *str as ::core::ffi::c_int == '-' as i32 {
                        MINUS as ::core::ffi::c_int
                    } else {
                        PLUS as ::core::ffi::c_int
                    }) as sign;
                    nptr = (**num).n_value;
                    if zero_int {
                        let fresh0 = nptr;
                        nptr = nptr.offset(1);
                        *fresh0 = 0 as ::core::ffi::c_char;
                        nptr = bc_copy_and_toggle_bcd(
                            nptr,
                            fractional_ptr,
                            fractional_end,
                        );
                    } else {
                        let mut integer_end: *const ::core::ffi::c_char = integer_ptr
                            .offset(digits as isize);
                        nptr = bc_copy_and_toggle_bcd(nptr, integer_ptr, integer_end);
                        if php_zend_type_core::value_is_positive(str_scale) {
                            nptr = bc_copy_and_toggle_bcd(
                                nptr,
                                fractional_ptr,
                                fractional_end,
                            );
                        }
                    }
                    return true_0 != 0;
                }
            }
        }
    }
    *num = bc_copy_num(bcmath_globals._zero_);
    return false_0 != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SCHAR_MIN: ::core::ffi::c_int = -__SCHAR_MAX__ - 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
pub const __SCHAR_MAX__: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
