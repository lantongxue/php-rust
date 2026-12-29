#![forbid(unsafe_code)]
//! Pure PDO fetch-mode bit splitting.
//!
//! Upstream packs the fetch type in the low nibble and fetch flags
//! in every higher bit (PDO_FETCH_FLAGS = 0xfffffff0).

pub const FETCH_FLAGS: u32 = 0xffff_fff0;

/// Split a packed mode into (flags, fetch type), truncating to
/// 32 bits exactly as the upstream casts do.
pub fn split_fetch_mode(mode: u64) -> (u32, u32) {
    let m = mode as u32;
    (m & FETCH_FLAGS, m & !FETCH_FLAGS)
}

/// Flags part only.
pub fn fetch_flags(mode: u64) -> u32 { split_fetch_mode(mode).0 }
/// Fetch-type part only.
pub fn fetch_type(mode: u64) -> u32 { split_fetch_mode(mode).1 }


/// PDO column index lower bound (checked separately from the
/// column_count upper bound upstream).
pub fn column_index_nonnegative(colno: i64) -> bool {
    colno >= 0
}

/// PDO column index upper bound: colno < column_count.
pub fn column_index_below_count(colno: i64, column_count: i64) -> bool {
    colno < column_count
}

/// PDO fetch mode bitmask range 0 <= mode < first invalid flag.
pub fn fetch_mode_valid(mode_and_flags: i64, first_invalid_flag: i64) -> bool {
    mode_and_flags >= 0 && mode_and_flags < first_invalid_flag
}

/// PDO FETCH_COLUMN argument must be greater than or equal to 0.
pub fn fetch_column_nonnegative(value: i64) -> bool {
    value >= 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pdo_core_vectors() {
        // FETCH_ASSOC=2, FETCH_GROUP=1<<5, FETCH_UNIQUE=1<<6
        assert_eq!(split_fetch_mode(2), (0, 2));
        assert_eq!(split_fetch_mode(2 | 32), (32, 2));
        assert_eq!(split_fetch_mode(7 | 32 | 64), (96, 7));
        assert_eq!(fetch_type(12), 12);
        assert_eq!(fetch_flags(0xffff_ffff), 0xffff_fff0);
        assert_eq!(split_fetch_mode(0x1_0000_0002), (0, 2));

        assert!(column_index_nonnegative(0));
        assert!(!column_index_nonnegative(-1));
        assert!(column_index_below_count(2, 3));
        assert!(!column_index_below_count(3, 3));
        assert!(fetch_mode_valid(0, 1 << 20));
        assert!(!fetch_mode_valid(-1, 1 << 20));
        assert!(!fetch_mode_valid(1 << 20, 1 << 20));
        assert!(fetch_column_nonnegative(0));
        assert!(!fetch_column_nonnegative(-1));

    }
}
