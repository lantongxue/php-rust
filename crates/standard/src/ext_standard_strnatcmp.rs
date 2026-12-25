use core::cmp::Ordering;
use core::ffi::{c_char, c_int};

#[path = "natural_compare_core.rs"]
mod natural_compare_core;

extern "C" {
    fn isdigit(c: c_int) -> c_int;
    fn isspace(c: c_int) -> c_int;
    fn toupper(c: c_int) -> c_int;
}

/// # Safety
/// Each nonempty input must be readable for its stated length.
#[no_mangle]
pub unsafe extern "C" fn strnatcmp_ex(
    a: *const c_char,
    a_len: usize,
    b: *const c_char,
    b_len: usize,
    is_case_insensitive: bool,
) -> c_int {
    let order = if php_zend_type_core::value_is_zero(a_len) || php_zend_type_core::value_is_zero(b_len) {
        a_len.cmp(&b_len)
    } else {
        // SAFETY: the caller supplies byte ranges of these nonzero lengths.
        let (a, b) = unsafe {
            (
                core::slice::from_raw_parts(a.cast::<u8>(), a_len),
                core::slice::from_raw_parts(b.cast::<u8>(), b_len),
            )
        };
        natural_compare_core::compare(
            a,
            b,
            // All ctype arguments are valid unsigned-byte values.
            |c| unsafe { isdigit(c.into()) != 0 },
            |c| unsafe { isspace(c.into()) != 0 },
            |c| if is_case_insensitive { unsafe { toupper(c.into()) as u8 } } else { c },
        )
    };
    match order {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
