#![forbid(unsafe_code)]
//! Pure filter name/id table logic for ext/filter, extracted on
//! the pure-Rust line. Adapters own the C-string dereference and
//! the function-pointer table; this kernel only decides which
//! entry matches, preserving upstream lookup semantics exactly
//! (first match wins; duplicate ids keep table order).

/// (name, id) in upstream filter_list order.
pub const FILTER_TABLE: [(&[u8], i32); 21] = [
    (b"int", 0x101),
    (b"boolean", 0x102),
    (b"float", 0x103),
    (b"validate_regexp", 0x110),
    (b"validate_domain", 0x115),
    (b"validate_url", 0x111),
    (b"validate_email", 0x112),
    (b"validate_ip", 0x113),
    (b"validate_mac", 0x114),
    (b"string", 0x201),
    (b"stripped", 0x201),
    (b"encoded", 0x202),
    (b"special_chars", 0x203),
    (b"full_special_chars", 0x20a),
    (b"unsafe_raw", 0x204),
    (b"email", 0x205),
    (b"url", 0x206),
    (b"number_int", 0x207),
    (b"number_float", 0x208),
    (b"add_slashes", 0x20b),
    (b"callback", 0x400),
];

/// FILTER_DEFAULT / FILTER_UNSAFE_RAW id.
pub const FILTER_DEFAULT_ID: i32 = 0x204;

/// Bytes up to the first NUL, matching strcmp/strcasecmp.
pub fn c_str_bytes(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|&b| b == 0) {
        Some(n) => &bytes[..n],
        None => bytes,
    }
}

/// filter_id(): exact (strcmp) first-match lookup.
pub fn filter_id(name: &[u8]) -> Option<i32> {
    let name = c_str_bytes(name);
    FILTER_TABLE.iter().find(|(n, _)| *n == name).map(|(_, id)| *id)
}

/// filter.default ini update: strcasecmp first-match lookup.
pub fn filter_id_case_insensitive(name: &[u8]) -> Option<i32> {
    let name = c_str_bytes(name);
    FILTER_TABLE
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, id)| *id)
}

/// php_find_filter(): first entry with this id, else the first
/// FILTER_DEFAULT entry, else entry 0.
pub fn find_filter_index(id: i64) -> usize {
    if let Some(i) = FILTER_TABLE.iter().position(|(_, fid)| *fid as i64 == id) {
        return i;
    }
    FILTER_TABLE
        .iter()
        .position(|(_, fid)| *fid == FILTER_DEFAULT_ID)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(filter_id(b"int"), Some(0x101));
        assert_eq!(filter_id(b"validate_email"), Some(0x112));
        assert_eq!(filter_id(b"stripped"), Some(0x201));
        assert_eq!(filter_id(b"callback"), Some(0x400));
        assert_eq!(filter_id(b"INT"), None);
        assert_eq!(filter_id(b""), None);
        assert_eq!(filter_id(b"int\0junk"), Some(0x101));
        assert_eq!(filter_id_case_insensitive(b"INT"), Some(0x101));
        assert_eq!(filter_id_case_insensitive(b"Unsafe_Raw"), Some(0x204));
        assert_eq!(filter_id_case_insensitive(b"nope"), None);
        assert_eq!(find_filter_index(0x201), 9);
        assert_eq!(find_filter_index(0x204), 14);
        assert_eq!(find_filter_index(0x999), 14);
        assert_eq!(find_filter_index(-1), 14);
    }
}
