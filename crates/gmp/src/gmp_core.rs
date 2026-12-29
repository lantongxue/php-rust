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

/// Upstream gmp_import_export_validate word-order decode:
/// options & (LSW|MSW) of 2 (LSW) gives order -1, 1 (MSW)
/// or 0 (unspecified) gives 1, both bits together (3) is
/// the multiple-options error (None).
pub fn word_order(options: i64) -> Option<i32> {
    match options & 0b11 {
        2 => Some(-1),
        1 | 0 => Some(1),
        _ => None,
    }
}

/// Upstream gmp_import_export_validate endian decode:
/// options & (LITTLE|BIG|NATIVE) of 4 gives -1, 8 gives 1,
/// 16 or 0 gives 0 (native), any combination is the
/// multiple-options error (None).
pub fn endian_order(options: i64) -> Option<i32> {
    match options & 0b11100 {
        4 => Some(-1),
        8 => Some(1),
        16 | 0 => Some(0),
        _ => None,
    }
}

/// Upstream gmp_strval base range: 2..=62 or -36..=-2
/// (negative selects the uppercase digit alphabet).
pub fn strval_base_valid(base: i64) -> bool {
    (2..=MAX_BASE).contains(&base) || (-36..=-2).contains(&base)
}

/// Upstream gmp_div_qr/gmp_div_r/gmp_div_q rounding mode:
/// GMP_ROUND_ZERO (0), GMP_ROUND_PLUSINF (1) or
/// GMP_ROUND_MINUSINF (2).
pub fn round_mode_valid(round: i64) -> bool {
    matches!(round, 0..=2)
}


/// mpz_sgn from the _mp_size limb count sign: -1/0/1.
pub fn mpz_sign(mp_size: i32) -> i32 {
    mp_size.signum()
}

/// Non-negative long argument guard (gmp_binomial $k,
/// gmp_pow $exponent).
pub fn nonnegative_arg_valid(v: i64) -> bool {
    v >= 0
}

/// gmp_import/gmp_export word size guard: at least 1.
pub fn word_size_valid(size: i64) -> bool {
    size >= 1
}


/// gmp_random_bits count must lie in 1..=maxbits (INT_MAX).
pub fn random_bits_valid(bits: i64, maxbits: i64) -> bool {
    bits >= 1 && bits <= maxbits
}

/// gmp_setbit/clrbit/testbit index: non-negative and the
/// limb index stays below INT_MAX.
pub fn bit_index_valid(index: i64, numb_bits: i64) -> bool {
    index >= 0 && index / numb_bits < i32::MAX as i64
}

/// gmp_root/rootrem nth classification: 1 non-positive,
/// 2 even nth with negative radicand, else 0. The two
/// callers keep their different non-positive messages.
pub fn root_nth_error(nth: i64, radicand_negative: bool) -> i32 {
    if nth <= 0 {
        1
    } else if nth % 2 == 0 && radicand_negative {
        2
    } else {
        0
    }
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
        assert_eq!(word_order(0), Some(1));
        assert_eq!(word_order(1), Some(1));
        assert_eq!(word_order(2), Some(-1));
        assert_eq!(word_order(3), None);
        assert_eq!(word_order(2 | 16), Some(-1));
        assert_eq!(endian_order(0), Some(0));
        assert_eq!(endian_order(4), Some(-1));
        assert_eq!(endian_order(8), Some(1));
        assert_eq!(endian_order(16), Some(0));
        assert_eq!(endian_order(4 | 8), None);
        assert_eq!(endian_order(4 | 16), None);
        assert_eq!(endian_order(8 | 16), None);
        assert!(strval_base_valid(2));
        assert!(strval_base_valid(62));
        assert!(strval_base_valid(-2));
        assert!(strval_base_valid(-36));
        assert!(!strval_base_valid(0));
        assert!(!strval_base_valid(1));
        assert!(!strval_base_valid(-1));
        assert!(!strval_base_valid(63));
        assert!(!strval_base_valid(-37));
        assert!(round_mode_valid(0));
        assert!(round_mode_valid(1));
        assert!(round_mode_valid(2));
        assert!(!round_mode_valid(3));
        assert!(!round_mode_valid(-1));
        assert_eq!(mpz_sign(-3), -1);
        assert_eq!(mpz_sign(0), 0);
        assert_eq!(mpz_sign(5), 1);
        assert!(nonnegative_arg_valid(0));
        assert!(!nonnegative_arg_valid(-1));
        assert!(word_size_valid(1));
        assert!(!word_size_valid(0));
        assert!(random_bits_valid(1, 2147483647));
        assert!(random_bits_valid(2147483647, 2147483647));
        assert!(!random_bits_valid(0, 2147483647));
        assert!(!random_bits_valid(2147483648, 2147483647));
        assert!(bit_index_valid(0, 64));
        assert!(!bit_index_valid(-1, 64));
        assert!(bit_index_valid(64 * 2147483646, 64));
        assert!(!bit_index_valid(64 * 2147483647, 64));
        assert_eq!(root_nth_error(0, false), 1);
        assert_eq!(root_nth_error(-2, true), 1);
        assert_eq!(root_nth_error(2, true), 2);
        assert_eq!(root_nth_error(3, true), 0);
        assert_eq!(root_nth_error(2, false), 0);
    }
}
