//! Safe kernels for Zend numeric helpers that upstream
//! provides as static-inline copies in many translation
//! units. The unsafe adapters in each TU own the pointer
//! writes; the digit logic lives here once.
#![forbid(unsafe_code)]

/// zend_print_ulong_to_buf: digits written backwards ending
/// with a NUL at buf[20]; returns the start index. The
/// adapter copies buf[start..=20] to the caller's end pointer.
pub fn print_ulong_to_buf(num: u64) -> ([u8; 21], usize) {
    let mut buf = [0u8; 21];
    let mut pos = 20usize;
    let mut n = num;
    loop {
        pos -= 1;
        buf[pos] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    (buf, pos)
}

/// zend_print_long_to_buf: sign handled via two's-complement
/// negation, so i64::MIN prints correctly.
pub fn print_long_to_buf(num: i64) -> ([u8; 21], usize) {
    if num < 0 {
        let (mut buf, start) = print_ulong_to_buf((!(num as u64)).wrapping_add(1));
        buf[start - 1] = b'-';
        (buf, start - 1)
    } else {
        print_ulong_to_buf(num as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::{print_long_to_buf, print_ulong_to_buf};

    #[test]
    fn print_to_buf_vectors() {
        let check_u = |n: u64, want: &[u8]| {
            let (buf, start) = print_ulong_to_buf(n);
            assert_eq!(&buf[start..20], want);
            assert_eq!(buf[20], 0);
        };
        let check_i = |n: i64, want: &[u8]| {
            let (buf, start) = print_long_to_buf(n);
            assert_eq!(&buf[start..20], want);
            assert_eq!(buf[20], 0);
        };
        check_u(0, b"0");
        check_u(9, b"9");
        check_u(10, b"10");
        check_u(u64::MAX, b"18446744073709551615");
        check_i(0, b"0");
        check_i(-1, b"-1");
        check_i(i64::MAX, b"9223372036854775807");
        check_i(i64::MIN, b"-9223372036854775808");
    }
}
