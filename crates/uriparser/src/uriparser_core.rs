#![forbid(unsafe_code)]
//! Pure uriparser character classification helpers.

pub fn hexdig_to_int(hexdig: i32) -> u8 {
    match hexdig {
        48..=57 => (9 + hexdig - '9' as i32) as u8,
        97..=102 => (15 + hexdig - 'f' as i32) as u8,
        65..=70 => (15 + hexdig - 'F' as i32) as u8,
        _ => 0,
    }
}

pub fn hex_to_letter(value: u32, uppercase: bool) -> i8 {
    let c = match value {
        0..=9 => b'0' + value as u8,
        10..=14 => (if uppercase { b'A' } else { b'a' }) + (value as u8 - 10),
        _ => {
            if uppercase {
                b'F'
            } else {
                b'f'
            }
        }
    };
    c as i8
}

pub fn is_unreserved(code: i32) -> bool {
    // Upstream set: alphanumerics plus '-' '.' '_' '~' (48 and 45 listed first).
    matches!(code, 48 | 45 | 46 | 95 | 126)
        || (65..=90).contains(&code)
        || (97..=122).contains(&code)
        || (49..=57).contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uriparser_core_vectors() {
        assert_eq!(hexdig_to_int(b'0' as i32), 0);
        assert_eq!(hexdig_to_int(b'9' as i32), 9);
        assert_eq!(hexdig_to_int(b'a' as i32), 10);
        assert_eq!(hexdig_to_int(b'F' as i32), 15);
        assert_eq!(hexdig_to_int(b'g' as i32), 0);
        assert_eq!(hexdig_to_int(-1), 0);
        assert_eq!(hex_to_letter(0, true), b'0' as i8);
        assert_eq!(hex_to_letter(10, true), b'A' as i8);
        assert_eq!(hex_to_letter(14, false), b'e' as i8);
        // Upstream default arm: any other value yields F/f.
        assert_eq!(hex_to_letter(15, true), b'F' as i8);
        assert_eq!(hex_to_letter(99, false), b'f' as i8);
        for c in [b'A', b'z', b'0', b'-', b'.', b'_', b'~'] {
            assert!(is_unreserved(c as i32));
        }
        for c in [b'/', b'%', b' ', b'+', 0] {
            assert!(!is_unreserved(c as i32));
        }
    }
}
