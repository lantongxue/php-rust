#![forbid(unsafe_code)]

//! Safe kernel for ext/standard uniqid.c formatting. The unsafe
//! adapter in ext_standard_uniqid.rs owns gettimeofday, the
//! prev_tv.get() busy-wait, the random seed bytes and the zend_string
//! allocation. The C code formats with
//! zend_strpprintf("%s%08x%05x", prefix, sec, usec) or, with
//! more_entropy, "%s%08x%05x%.8F" with seed in [0, 10]. The
//! prefix is a C string there, so it stops at the first NUL;
//! sec/usec are c_int printed as unsigned hex.

pub fn format_uniqid(prefix: &[u8], sec: i32, usec: i32, seed: Option<f64>) -> Vec<u8> {
    let prefix_len = prefix.iter().position(|&b| b == 0).unwrap_or(prefix.len());
    let mut out = Vec::with_capacity(prefix_len + 23);
    out.extend_from_slice(&prefix[..prefix_len]);
    push_hex(&mut out, sec as u32, 8);
    push_hex(&mut out, usec as u32, 5);
    if let Some(seed) = seed {
        // %.8F: locale-independent fixed notation, 8 fraction digits.
        out.extend_from_slice(format!("{seed:.8}").as_bytes());
    }
    out
}

fn push_hex(out: &mut Vec<u8>, value: u32, width: usize) {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut buf = [b'0'; 8];
    let mut v = value;
    let mut i = 8;
    while php_zend_type_core::value_is_nonzero(v) {
        i -= 1;
        buf[i] = DIGITS[(v & 0xf) as usize];
        v >>= 4;
    }
    // %0Nx: zero-pad to width, longer values print in full.
    let digits = &buf[i..];
    for _ in digits.len()..width {
        out.push(b'0');
    }
    out.extend_from_slice(digits);
}

#[cfg(test)]
mod tests {
    use super::format_uniqid;

    #[test]
    fn plain_and_entropy() {
        assert_eq!(
            format_uniqid(b"pre", 0x1234_abcd, 0xabcde, None),
            b"pre1234abcdabcde"
        );
        assert_eq!(format_uniqid(b"", 0, 0, None), b"0000000000000");
        assert_eq!(
            format_uniqid(b"x", 1, 0xf_ffff, Some(1.5)),
            b"x00000001fffff1.50000000"
        );
        assert_eq!(
            format_uniqid(b"", -1, -1, Some(10.0)),
            b"ffffffffffffffff10.00000000"
        );
        // prefix stops at first NUL (C %s semantics)
        assert_eq!(format_uniqid(b"a\0b", 2, 3, None), b"a0000000200003");
        assert_eq!(format_uniqid(b"", 0, 0, Some(0.0)), b"00000000000000.00000000");
    }
}
