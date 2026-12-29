#![forbid(unsafe_code)]
//! Pure ldap_escape logic for ext/ldap, extracted on the
//! pure-Rust line. The adapter owns parameter parsing and
//! zend_string allocation; this kernel builds the escape
//! map, computes the escaped length (with the upstream
//! overflow checks) and writes the escaped bytes, including
//! the DN leading/trailing space rule.

pub const ESCAPE_FILTER: i64 = 0x1;
pub const ESCAPE_DN: i64 = 0x2;

/// Escape map for the given flags; bytes in `ignores` are
/// un-escaped afterwards. With neither flag set every byte
/// is escaped.
pub fn escape_map(flags: i64, ignores: &[u8]) -> [bool; 256] {
    let mut map = [false; 256];
    let mut have_charlist = false;
    if flags & ESCAPE_FILTER != 0 {
        have_charlist = true;
        for &b in b"\\*()\0" {
            map[b as usize] = true;
        }
    }
    if flags & ESCAPE_DN != 0 {
        have_charlist = true;
        for &b in b"\\,=+<>;\"#\r" {
            map[b as usize] = true;
        }
    }
    if !have_charlist {
        map = [true; 256];
    }
    for &b in ignores {
        map[b as usize] = false;
    }
    map
}

/// Escaped length of `value`, or `None` when it would
/// exceed `max_len`. `value` must be non-empty (the caller
/// returns the empty string earlier), matching upstream.
pub fn escaped_len(map: &[bool; 256], value: &[u8], flags: i64, max_len: usize) -> Option<usize> {
    let mut len = 0usize;
    for &v in value {
        let addend = if map[v as usize] { 3 } else { 1 };
        if len > max_len.wrapping_sub(addend) {
            return None;
        }
        len += addend;
    }
    if flags & ESCAPE_DN != 0 && value[0] == b' ' {
        if len > max_len.wrapping_sub(2) {
            return None;
        }
        len += 2;
    }
    if flags & ESCAPE_DN != 0 && value.len() > 1 && value[value.len() - 1] == b' ' {
        if len > max_len.wrapping_sub(2) {
            return None;
        }
        len += 2;
    }
    Some(len)
}

/// Write the escaped form of `value` into `out` (sized by
/// [`escaped_len`]) and return the number of bytes written.
pub fn write_escaped(map: &[bool; 256], value: &[u8], flags: i64, out: &mut [u8]) -> usize {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let dn = flags & ESCAPE_DN != 0;
    let mut p = 0usize;
    for (i, &v) in value.iter().enumerate() {
        if map[v as usize] || (dn && (i == 0 || i + 1 == value.len()) && v == b' ') {
            out[p] = b'\\';
            out[p + 1] = HEX[(v >> 4) as usize];
            out[p + 2] = HEX[(v & 0xf) as usize];
            p += 3;
        } else {
            out[p] = v;
            p += 1;
        }
    }
    p
}

/// ldap_modify_batch entry size: only the keys "attrib",
/// "modtype" and optionally "values" may be present.
pub fn modify_batch_entry_size_valid(size: u32) -> bool {
    size == 2 || size == 3
}

/// ldap_modify_batch modtype values: LDAP_MODIFY_BATCH_ADD
/// (1), REMOVE (2), REPLACE (3) and REMOVE_ALL (0x12).
pub fn modify_batch_modtype_valid(modtype: i64) -> bool {
    matches!(modtype, 1 | 2 | 3 | 0x12)
}

/// Whether a modtype is LDAP_MODIFY_BATCH_REMOVE_ALL,
/// which forbids / does not require the "values" option.
pub fn modify_batch_is_remove_all(modtype: i64) -> bool {
    modtype == 0x12
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escape(value: &[u8], ignores: &[u8], flags: i64) -> Vec<u8> {
        let map = escape_map(flags, ignores);
        let len = escaped_len(&map, value, flags, usize::MAX / 2).unwrap();
        let mut out = vec![0u8; len];
        let written = write_escaped(&map, value, flags, &mut out);
        assert_eq!(written, len);
        out
    }

    #[test]
    fn vectors() {
        assert_eq!(escape(b"a*b(c)", b"", ESCAPE_FILTER), b"a\\2ab\\28c\\29");
        assert_eq!(escape(b"a,b=c", b"", ESCAPE_DN), b"a\\2cb\\3dc");
        assert_eq!(escape(b" lead ", b"", ESCAPE_DN), b"\\20lead\\20");
        assert_eq!(escape(b" ", b"", ESCAPE_DN), b"\\20");
        assert_eq!(escape(b"a b", b"", ESCAPE_DN), b"a b");
        assert_eq!(escape(b"ab", b"", 0), b"\\61\\62");
        assert_eq!(escape(b"a*b", b"*", ESCAPE_FILTER), b"a*b");
        assert_eq!(escape(b"a\0b", b"", ESCAPE_FILTER), b"a\\00b");
        // Overflow guard.
        let map = escape_map(0, b"");
        assert_eq!(escaped_len(&map, b"ab", 0, 5), None);
        assert_eq!(escaped_len(&map, b"ab", 0, 6), Some(6));
        assert!(!modify_batch_entry_size_valid(1));
        assert!(modify_batch_entry_size_valid(2));
        assert!(modify_batch_entry_size_valid(3));
        assert!(!modify_batch_entry_size_valid(4));
        assert!(modify_batch_modtype_valid(1));
        assert!(modify_batch_modtype_valid(2));
        assert!(modify_batch_modtype_valid(3));
        assert!(modify_batch_modtype_valid(0x12));
        assert!(!modify_batch_modtype_valid(0));
        assert!(!modify_batch_modtype_valid(4));
        assert!(modify_batch_is_remove_all(0x12));
        assert!(!modify_batch_is_remove_all(2));
    }
}
