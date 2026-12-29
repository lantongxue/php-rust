#![forbid(unsafe_code)]
//! Pure openssl key-type / error-code mapping helpers.

/// OPENSSL_KEYTYPE_* (0..=7) to EVP_PKEY_* via caller-supplied NID table;
/// unknown types yield -1 (upstream).
pub fn evp_pkey_type(key_type: i32, table: [i32; 8]) -> i32 {
    if (0..8).contains(&key_type) {
        table[key_type as usize]
    } else {
        -1
    }
}

/// NUL-terminated key-type name; unknown types yield "" (upstream).
pub fn evp_pkey_name(key_type: i32) -> &'static [u8] {
    match key_type {
        0 => b"RSA\0",
        1 => b"DSA\0",
        2 => b"DH\0",
        3 => b"EC\0",
        4 => b"X25519\0",
        5 => b"ED25519\0",
        6 => b"X448\0",
        7 => b"ED448\0",
        _ => b"\0",
    }
}

/// ERR_GET_REASON: system-flagged codes mask with INT_MAX, others with
/// ERR_REASON_MASK (0x7fffff).
pub fn err_get_reason(errcode: u64, system_flag: u64, system_mask: u64) -> i32 {
    if errcode & system_flag != 0 {
        (errcode & system_mask) as i32
    } else {
        (errcode & 0x7fffff) as i32
    }
}


/// Certificate validity days: 0..=LONG_MAX/86400 (caller max).
pub fn cert_days_valid(days: i64, max: i64) -> bool { (0..=max).contains(&days) }
/// SSL security_level context option: 0..=5.
pub fn security_level_valid(level: i64) -> bool { (0..=5).contains(&level) }
/// OPENSSL_ENCODING_DER/SMIME/PEM = 0/1/2, else -1 sentinel
/// (classification only; adapter keeps upstream check order).
pub fn encoding_kind(encoding: i64) -> i64 {
    if (0..=2).contains(&encoding) { encoding } else { -1 }
}
/// pbkdf2 password/salt length must fit i32.
pub fn pbkdf2_len_too_long(len: usize) -> bool { len > i32::MAX as usize }
/// pbkdf2 key_length/iterations must fit i32.
pub fn int32_arg_valid(v: i64) -> bool {
    (i32::MIN as i64..=i32::MAX as i64).contains(&v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openssl_core_vectors() {
        let table = [6, 116, 28, 408, 1034, 1087, 1035, 1088];
        assert_eq!(evp_pkey_type(0, table), 6);
        assert_eq!(evp_pkey_type(7, table), 1088);
        assert_eq!(evp_pkey_type(8, table), -1);
        assert_eq!(evp_pkey_type(-1, table), -1);
        assert_eq!(evp_pkey_name(0), b"RSA\0");
        assert_eq!(evp_pkey_name(5), b"ED25519\0");
        assert_eq!(evp_pkey_name(99), b"\0");
        let flag = (i32::MAX as u64) + 1;
        assert_eq!(err_get_reason(0x123456, flag, i32::MAX as u64), 0x123456);
        assert_eq!(err_get_reason(0x7f123456, flag, i32::MAX as u64), 0x123456);
        assert_eq!(
            err_get_reason(flag | 0x12345678, flag, i32::MAX as u64),
            0x12345678
        );
        assert!(cert_days_valid(0, 100) && cert_days_valid(100, 100));
        assert!(!cert_days_valid(-1, 100) && !cert_days_valid(101, 100));
        assert!(security_level_valid(0) && security_level_valid(5));
        assert!(!security_level_valid(-1) && !security_level_valid(6));
        assert_eq!(encoding_kind(0), 0);
        assert_eq!(encoding_kind(2), 2);
        assert_eq!(encoding_kind(3), -1);
        assert_eq!(encoding_kind(-1), -1);
        assert!(!pbkdf2_len_too_long(2147483647) && pbkdf2_len_too_long(2147483648));
        assert!(int32_arg_valid(-2147483648) && int32_arg_valid(2147483647));
        assert!(!int32_arg_valid(2147483648));
    }
}
