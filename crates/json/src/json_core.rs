#![forbid(unsafe_code)]
//! Pure scanner/encoder decision logic for ext/json,
//! extracted on the pure-Rust line. The adapters in
//! ext_json_scanner.rs / ext_json_encoder.rs own the scanner
//! cursor and smart_str buffer; this kernel only decodes hex
//! digits / UCS-2 escapes and decides double validity,
//! preserving the upstream semantics exactly (invalid hex
//! digit contributes -1 shifted into the code, as upstream).

pub fn hex_to_int(code: u8) -> i32 {
    match code {
        b'0'..=b'9' => (code - b'0') as i32,
        b'A'..=b'F' => (code - (b'A' - 10)) as i32,
        b'a'..=b'f' => (code - (b'a' - 10)) as i32,
        _ => -1,
    }
}

/// Decode the hex digits in memory order: the last byte is
/// the least significant nibble (upstream reads backwards
/// from the scanner cursor).
pub fn ucs2_to_int(bytes: &[u8]) -> i32 {
    let mut code: i32 = 0;
    for (i, b) in bytes.iter().rev().enumerate() {
        code |= hex_to_int(*b) << (i * 4);
    }
    code
}

pub fn is_valid_double(d: f64) -> bool {
    !d.is_infinite() && !d.is_nan()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(hex_to_int(b'9'), 9);
        assert_eq!(hex_to_int(b'F'), 15);
        assert_eq!(hex_to_int(b'f'), 15);
        assert_eq!(hex_to_int(b'g'), -1);
        assert_eq!(ucs2_to_int(b"0041"), 0x41);
        assert_eq!(ucs2_to_int(b"D83D"), 0xD83D);
        assert_eq!(ucs2_to_int(b""), 0);
        assert!(is_valid_double(1.5));
        assert!(!is_valid_double(f64::INFINITY));
        assert!(!is_valid_double(f64::NEG_INFINITY));
        assert!(!is_valid_double(f64::NAN));
    }
}
