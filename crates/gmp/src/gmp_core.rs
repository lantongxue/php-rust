#![forbid(unsafe_code)]
//! Pure base-detection logic for ext/gmp, extracted on the
//! pure-Rust line. The adapter owns zval parsing, error
//! reporting and the libgmp calls; this kernel only decides
//! the effective base and prefix skip for a numeric string
//! and whether a base argument is in range, preserving
//! upstream semantics exactly (0x/0o/0b prefixes only when
//! the given base is 0 or already matches, case-insensitive
//! prefix letter, leading C-locale whitespace skipped).

/// GMP_MAX_BASE.
pub const MAX_BASE: i64 = 62;

/// Upstream gmp_verify_base range check: 0 (auto-detect) or
/// 2..=MAX_BASE.
pub fn base_valid(base: i64) -> bool {
    base == 0 || (2..=MAX_BASE).contains(&base)
}

/// Decide (effective_base, skip_bytes) for convert_zstr_to_gmp:
/// skip leading whitespace (space, \t, \n, \v, \f, \r — the
/// C-locale isspace set the adapter's ctype table uses), then
/// a 0x/0o/0b prefix sets the base and is skipped only when
/// `base` is 0 or already equals the prefix base. skip_bytes
/// counts from the start of `input` to the first digit byte
/// handed to mpz_set_str (whitespace plus optional prefix).
pub fn detect_base(input: &[u8], base: i64) -> (i64, usize) {
    let mut i = 0usize;
    while i < input.len()
        && matches!(input[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
    {
        i += 1;
    }
    let rest = &input[i..];
    if rest.len() >= 2 && rest[0] == b'0' {
        let prefix = match rest[1] {
            b'x' | b'X' => Some(16),
            b'o' | b'O' => Some(8),
            b'b' | b'B' => Some(2),
            _ => None,
        };
        if let Some(p) = prefix {
            if base == 0 || base == p {
                return (p, i + 2);
            }
        }
    }
    (base, i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert!(base_valid(0));
        assert!(base_valid(2));
        assert!(base_valid(62));
        assert!(!base_valid(1));
        assert!(!base_valid(63));
        assert!(!base_valid(-2));
        assert_eq!(detect_base(b"0x1f", 0), (16, 2));
        assert_eq!(detect_base(b"0X1F", 16), (16, 2));
        assert_eq!(detect_base(b"0x1f", 10), (10, 0));
        assert_eq!(detect_base(b"0o17", 0), (8, 2));
        assert_eq!(detect_base(b"0B101", 0), (2, 2));
        assert_eq!(detect_base(b"  \t0x1f", 0), (16, 5));
        assert_eq!(detect_base(b" 123", 0), (0, 1));
        assert_eq!(detect_base(b"0123", 0), (0, 0));
        assert_eq!(detect_base(b"0", 0), (0, 0));
        assert_eq!(detect_base(b"", 0), (0, 0));
        assert_eq!(detect_base(b"-0x1f", 0), (0, 0));
    }
}
