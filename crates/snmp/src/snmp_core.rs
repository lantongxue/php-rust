#![forbid(unsafe_code)]
//! Pure security name mapping for ext/snmp, extracted on the
//! pure-Rust line. The adapter owns session fields, OID
//! pointers and error reporting; this kernel only maps the
//! level/protocol names (ASCII case-insensitive, exact
//! length, upstream abbreviations kept) to small indices.

fn eq_ci(input: &[u8], name: &[u8]) -> bool {
    input.len() == name.len()
        && input
            .iter()
            .zip(name.iter())
            .all(|(a, b)| a.eq_ignore_ascii_case(b))
}

/// Security level: 1 noAuthNoPriv/nanp, 2 authNoPriv/anp,
/// 3 authPriv/ap (SNMP_SEC_LEVEL_* values).
pub fn sec_level(name: &[u8]) -> Option<i32> {
    if eq_ci(name, b"noAuthNoPriv") || eq_ci(name, b"nanp") {
        Some(1)
    } else if eq_ci(name, b"authNoPriv") || eq_ci(name, b"anp") {
        Some(2)
    } else if eq_ci(name, b"authPriv") || eq_ci(name, b"ap") {
        Some(3)
    } else {
        None
    }
}

/// Auth protocol index: 0 MD5, 1 SHA, 2 SHA256, 3 SHA512.
pub fn auth_protocol(name: &[u8]) -> Option<usize> {
    if eq_ci(name, b"MD5") {
        Some(0)
    } else if eq_ci(name, b"SHA") {
        Some(1)
    } else if eq_ci(name, b"SHA256") {
        Some(2)
    } else if eq_ci(name, b"SHA512") {
        Some(3)
    } else {
        None
    }
}

/// Priv protocol index: 0 DES, 1 AES128/AES.
pub fn priv_protocol(name: &[u8]) -> Option<usize> {
    if eq_ci(name, b"DES") {
        Some(0)
    } else if eq_ci(name, b"AES128") || eq_ci(name, b"AES") {
        Some(1)
    } else {
        None
    }
}

/// Session timeout range -1..=LONG_MAX (microseconds,
/// -1 = default), upstream bounds kept.
pub fn timeout_valid(timeout: i64) -> bool {
    (-1..=i64::MAX).contains(&timeout)
}

/// Session retries range -1..=INT_MAX (-1 = default).
pub fn retries_valid(retries: i64) -> bool {
    (-1..=2147483647).contains(&retries)
}

/// Remote port parsed from the hostname suffix,
/// range 0..=USHRT_MAX.
pub fn remote_port_valid(port: i32) -> bool {
    (0..=65535).contains(&port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(sec_level(b"noAuthNoPriv"), Some(1));
        assert_eq!(sec_level(b"NANP"), Some(1));
        assert_eq!(sec_level(b"authNoPriv"), Some(2));
        assert_eq!(sec_level(b"anp"), Some(2));
        assert_eq!(sec_level(b"AUTHPRIV"), Some(3));
        assert_eq!(sec_level(b"ap"), Some(3));
        assert_eq!(sec_level(b"auth"), None);
        assert_eq!(sec_level(b""), None);
        assert_eq!(auth_protocol(b"md5"), Some(0));
        assert_eq!(auth_protocol(b"SHA"), Some(1));
        assert_eq!(auth_protocol(b"sha256"), Some(2));
        assert_eq!(auth_protocol(b"SHA512"), Some(3));
        assert_eq!(auth_protocol(b"SHA1"), None);
        assert_eq!(priv_protocol(b"des"), Some(0));
        assert_eq!(priv_protocol(b"AES128"), Some(1));
        assert_eq!(priv_protocol(b"aes"), Some(1));
        assert_eq!(priv_protocol(b"AES256"), None);
        assert!(!timeout_valid(-2));
        assert!(timeout_valid(-1));
        assert!(timeout_valid(0));
        assert!(timeout_valid(i64::MAX));
        assert!(!retries_valid(-2));
        assert!(retries_valid(-1));
        assert!(retries_valid(2147483647));
        assert!(!retries_valid(2147483648));
        assert!(!remote_port_valid(-1));
        assert!(remote_port_valid(0));
        assert!(remote_port_valid(65535));
        assert!(!remote_port_valid(65536));
    }
}
