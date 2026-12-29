#![forbid(unsafe_code)]
//! Pure base64 variant/length decisions for ext/sodium,
//! extracted on the pure-Rust line. The adapter owns
//! libsodium calls and exceptions; this kernel only
//! validates the variant identifier and computes the
//! encoded length (including the NUL terminator), with the
//! upstream overflow guard.

/// Valid variants are 1, 3, 5 and 7 (original/urlsafe,
/// with/without padding), checked exactly as upstream:
/// bits outside 0x6 must be exactly 0x1.
pub fn valid_base64_variant(variant: i64) -> bool {
    (variant as u32) & !0x6u32 == 0x1
}

/// Encoded length including the NUL terminator, or `None`
/// on the upstream arithmetic-overflow guard.
pub fn bin2base64_len(bin_len: usize, variant: i64, max_len: usize) -> Option<usize> {
    if bin_len >= max_len / 4 * 3 - 3 - 1 {
        return None;
    }
    let rem = bin_len % 3;
    let tail = if rem == 0 {
        0
    } else if variant & 2 != 0 {
        // No-padding variants emit rem + 1 chars.
        rem + 1
    } else {
        4
    };
    Some(bin_len / 3 * 4 + tail + 1)
}


/// pwhash opslimit/memlimit (and kdf subkey_id) lower bound.
pub fn limit_valid(v: i64, min: i64) -> bool { v >= min }
/// crypto_kdf_derive_from_key subkey length: 1 = below
/// BYTES_MIN, 2 = above BYTES_MAX or ZSTR_MAX_LEN, 0 = ok.
/// Order matters: negatives classify as below-min first.
pub fn kdf_subkey_len_error(len: i64, min: i64, max: i64, zstr_max: usize) -> i32 {
    if len < min { 1 } else if len > max || len as usize > zstr_max { 2 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        for v in [1, 3, 5, 7] {
            assert!(valid_base64_variant(v), "{v}");
        }
        for v in [0, 2, 4, 6, 8, 9, -1, -7] {
            assert!(!valid_base64_variant(v), "{v}");
        }
        // Padded variants (1, 5): full groups of 4.
        assert_eq!(bin2base64_len(0, 1, usize::MAX / 2), Some(1));
        assert_eq!(bin2base64_len(1, 1, usize::MAX / 2), Some(5));
        assert_eq!(bin2base64_len(2, 5, usize::MAX / 2), Some(5));
        assert_eq!(bin2base64_len(3, 1, usize::MAX / 2), Some(5));
        assert_eq!(bin2base64_len(4, 1, usize::MAX / 2), Some(9));
        // No-padding variants (3, 7): rem + 1 tail chars.
        assert_eq!(bin2base64_len(1, 3, usize::MAX / 2), Some(3));
        assert_eq!(bin2base64_len(2, 7, usize::MAX / 2), Some(4));
        assert_eq!(bin2base64_len(4, 3, usize::MAX / 2), Some(7));
        assert_eq!(bin2base64_len(5, 3, usize::MAX / 2), Some(8));
        // Overflow guard boundary: max/4*3-4.
        assert_eq!(bin2base64_len(8, 1, 16), None);
        assert_eq!(bin2base64_len(7, 1, 16), Some(13));
        assert!(limit_valid(1, 1) && limit_valid(5, 1) && !limit_valid(0, 1));
        assert_eq!(kdf_subkey_len_error(16, 16, 64, usize::MAX), 0);
        assert_eq!(kdf_subkey_len_error(64, 16, 64, usize::MAX), 0);
        assert_eq!(kdf_subkey_len_error(15, 16, 64, usize::MAX), 1);
        assert_eq!(kdf_subkey_len_error(-1, 16, 64, usize::MAX), 1);
        assert_eq!(kdf_subkey_len_error(65, 16, 64, usize::MAX), 2);
        assert_eq!(kdf_subkey_len_error(64, 16, 64, 32), 2);
    }
}
