#![forbid(unsafe_code)]

//! Safe kernels for ext/standard basic_functions.c ip2long/long2ip,
//! replacing the libc inet_pton/inet_ntop AF_INET calls there (the
//! inet_pton/inet_ntop functions themselves keep libc for IPv6).
//! Parse rules match glibc inet_pton(AF_INET) as measured on the
//! oracle: exactly four decimal octets, no leading zeros except a
//! single zero, no sign/space/trailing junk, each octet <= 255.

/// ip2long core: dotted quad to host-order u32, None on invalid.
pub fn ipv4_to_long(addr: &[u8]) -> Option<u32> {
    let mut result: u32 = 0;
    let mut parts = 0usize;
    let mut i = 0usize;
    while i < addr.len() {
        if parts == 4 {
            return None;
        }
        let start = i;
        let mut value: u32 = 0;
        while i < addr.len() && addr[i].is_ascii_digit() {
            value = value * 10 + (addr[i] - b'0') as u32;
            if value > 255 {
                return None;
            }
            i += 1;
        }
        let digits = i - start;
        if php_zend_type_core::value_is_zero(digits) || digits > 3 || (digits > 1 && addr[start] == b'0') {
            return None;
        }
        result = (result << 8) | value;
        parts += 1;
        if i < addr.len() {
            if addr[i] != b'.' || parts == 4 {
                return None;
            }
            i += 1;
            if i == addr.len() {
                return None;
            }
        }
    }
    if parts != 4 {
        return None;
    }
    Some(result)
}

/// long2ip core: write dotted quad for the low 32 bits into `out`
/// (adapter buffer is 40 bytes) plus NUL, return length.
pub fn long_to_ipv4(ip: u64, out: &mut [u8]) -> usize {
    let ip = ip as u32;
    let mut pos = 0usize;
    for shift in [24, 16, 8, 0] {
        if shift != 24 {
            out[pos] = b'.';
            pos += 1;
        }
        let octet = (ip >> shift) & 0xff;
        if octet >= 100 {
            out[pos] = b'0' + (octet / 100) as u8;
            pos += 1;
        }
        if octet >= 10 {
            out[pos] = b'0' + ((octet / 10) % 10) as u8;
            pos += 1;
        }
        out[pos] = b'0' + (octet % 10) as u8;
        pos += 1;
    }
    out[pos] = 0;
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_edges() {
        assert_eq!(ipv4_to_long(b"127.0.0.1"), Some(2130706433));
        assert_eq!(ipv4_to_long(b"255.255.255.255"), Some(4294967295));
        assert_eq!(ipv4_to_long(b"0.0.0.0"), Some(0));
        for bad in [
            &b"01.2.3.4"[..],
            b"1.2.3",
            b"1.2.3.4.5",
            b"256.1.1.1",
            b"1.2.3.04",
            b" 1.2.3.4",
            b"1.2.3.4 ",
            b"+1.2.3.4",
            b"0x1.2.3.4",
            b"1..3.4",
            b"1.2.3.-4",
            b"1234.1.1.1",
            b"",
            b"1.2.3.",
            b".1.2.3",
        ] {
            assert_eq!(ipv4_to_long(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn format_edges() {
        let mut buf = [0u8; 40];
        let n = long_to_ipv4(2130706433, &mut buf);
        assert_eq!(&buf[..n], b"127.0.0.1");
        let n = long_to_ipv4(u64::MAX, &mut buf);
        assert_eq!(&buf[..n], b"255.255.255.255");
        let n = long_to_ipv4(4294967296, &mut buf);
        assert_eq!(&buf[..n], b"0.0.0.0");
        assert_eq!(ipv4_to_long(b"192.168.0.1"), Some(3232235521));
    }
}
