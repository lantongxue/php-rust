#![forbid(unsafe_code)]
//! Pure DNS record-type name classification for ext/standard
//! dns.c (checkdnsrr), extracted on the pure-Rust line. The
//! adapter owns zend_string access and the resolver call; this
//! kernel is the exact upstream name table, matched ASCII
//! case-insensitively (zend_binary_strcasecmp semantics).

/// Record type value for a checkdnsrr type name, or None for
/// an invalid name (adapter raises the ValueError). Note
/// HINFO is not accepted upstream despite the DNS_T_HINFO
/// constant existing.
pub fn dns_record_type(name: &[u8]) -> Option<i32> {
    Some(match name {
        _ if name.eq_ignore_ascii_case(b"A") => 1,
        _ if name.eq_ignore_ascii_case(b"NS") => 2,
        _ if name.eq_ignore_ascii_case(b"MX") => 15,
        _ if name.eq_ignore_ascii_case(b"PTR") => 12,
        _ if name.eq_ignore_ascii_case(b"ANY") => 255,
        _ if name.eq_ignore_ascii_case(b"SOA") => 6,
        _ if name.eq_ignore_ascii_case(b"CAA") => 257,
        _ if name.eq_ignore_ascii_case(b"TXT") => 16,
        _ if name.eq_ignore_ascii_case(b"CNAME") => 5,
        _ if name.eq_ignore_ascii_case(b"AAAA") => 28,
        _ if name.eq_ignore_ascii_case(b"SRV") => 33,
        _ if name.eq_ignore_ascii_case(b"NAPTR") => 35,
        _ if name.eq_ignore_ascii_case(b"A6") => 38,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(dns_record_type(b"A"), Some(1));
        assert_eq!(dns_record_type(b"a"), Some(1));
        assert_eq!(dns_record_type(b"NS"), Some(2));
        assert_eq!(dns_record_type(b"mx"), Some(15));
        assert_eq!(dns_record_type(b"Ptr"), Some(12));
        assert_eq!(dns_record_type(b"ANY"), Some(255));
        assert_eq!(dns_record_type(b"SOA"), Some(6));
        assert_eq!(dns_record_type(b"CAA"), Some(257));
        assert_eq!(dns_record_type(b"TXT"), Some(16));
        assert_eq!(dns_record_type(b"cname"), Some(5));
        assert_eq!(dns_record_type(b"AAAA"), Some(28));
        assert_eq!(dns_record_type(b"SRV"), Some(33));
        assert_eq!(dns_record_type(b"NAPTR"), Some(35));
        assert_eq!(dns_record_type(b"A6"), Some(38));
        assert_eq!(dns_record_type(b"HINFO"), None);
        assert_eq!(dns_record_type(b""), None);
        assert_eq!(dns_record_type(b"AA"), None);
        assert_eq!(dns_record_type(b"A\0"), None);
    }
}
