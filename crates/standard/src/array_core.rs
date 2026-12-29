#![forbid(unsafe_code)]

//! Safe kernels for ext/standard array.c. The unsafe adapter in
//! ext_standard_array.rs owns the HashTable packing/compaction,
//! the random engine state and the zval swaps; kernels drive the
//! index sequences through closures so the exact random-call and
//! swap order of the C algorithm is preserved.

/// php_array_data_shuffle Fisher-Yates loop: for n_left from
/// n_elems-1 down to 1, draw rnd_idx in [0, n_left], bail out
/// (false) if the draw raised, swap positions rnd_idx/n_left
/// when they differ. The adapter's swap closure also performs
/// the hash-iterator update in the iterators branch.
pub fn shuffle_indices(
    n_elems: i64,
    mut range: impl FnMut(i64) -> i64,
    mut has_exception: impl FnMut() -> bool,
    mut swap: impl FnMut(i64, i64),
) -> bool {
    let mut n_left = n_elems;
    loop {
        n_left -= 1;
        if php_zend_type_core::value_is_zero(n_left) {
            break;
        }
        let rnd_idx = range(n_left);
        if has_exception() {
            return false;
        }
        if rnd_idx != n_left {
            swap(rnd_idx, n_left);
        }
    }
    true
}

pub enum PickError {
    /// The random draw raised an exception.
    Exception,
    /// More than `attempts` consecutive duplicate draws.
    Attempts,
}

/// php_array_pick_keys selection loop (num_req already reduced
/// to the complement when it exceeds half of num_avail): draw
/// indices in [0, num_avail) until num_req distinct ones are
/// marked, resetting the consecutive-failure count on each new
/// index and giving up after more than `attempts` duplicates
/// in a row. Returns the mark table indexed by position.
pub fn pick_indices(
    num_avail: u32,
    num_req: i64,
    attempts: i32,
    mut range: impl FnMut(i64) -> i64,
    mut has_exception: impl FnMut() -> bool,
) -> Result<Vec<bool>, PickError> {
    let mut picked = vec![false; num_avail as usize];
    let mut i = num_req;
    let mut failures: i32 = 0;
    while php_zend_type_core::value_is_nonzero(i) {
        let randval = range(i64::from(num_avail) - 1);
        if has_exception() {
            return Err(PickError::Exception);
        }
        if picked[randval as usize] {
            failures += 1;
            if failures > attempts {
                return Err(PickError::Attempts);
            }
        } else {
            picked[randval as usize] = true;
            i -= 1;
            failures = 0;
        }
    }
    Ok(picked)
}

/// Sort comparison kind from a SORT_* type: the SORT_FLAG_CASE
/// bit (8) is stripped, 1 numeric / 2 string / 5 locale string /
/// 6 natural keep their meaning, anything else (including
/// SORT_REGULAR 0) falls back to regular comparison.
pub fn sort_kind(sort_type: i64) -> i64 {
    match sort_type & !8 {
        1 | 2 | 5 | 6 => sort_type & !8,
        _ => 0,
    }
}


/// count() mode: COUNT_NORMAL(0)/COUNT_RECURSIVE(1).
pub fn count_mode_valid(mode: i64) -> bool { matches!(mode, 0 | 1) }
/// extract() type after EXTR_REFS strip: EXTR_OVERWRITE(0)
/// ..=EXTR_IF_EXISTS(6); prefix arg required for 2..=5.
pub fn extract_type_valid(t: i64) -> bool { (0..=6).contains(&t) }
pub fn extract_prefix_required(t: i64) -> bool { (2..=5).contains(&t) }
/// array_multisort flag kind (SORT_FLAG_CASE bit stripped):
/// 1 = order (ASC 4/DESC 3), 2 = type (0,1,2,5,6), 0 = invalid.
pub fn multisort_flag_kind(flag: i64) -> i64 {
    match flag & !8 {
        3 | 4 => 1,
        0 | 1 | 2 | 5 | 6 => 2,
        _ => 0,
    }
}
/// array_rand requested count: 1..=available.
pub fn rand_count_valid(num_req: i64, num_avail: i64) -> bool {
    (1..=num_avail).contains(&num_req)
}
/// array_chunk size must be positive.
pub fn chunk_size_valid(size: i64) -> bool { size >= 1 }

#[cfg(test)]
mod tests {
    use super::{chunk_size_valid, count_mode_valid, extract_prefix_required, extract_type_valid, multisort_flag_kind, pick_indices, rand_count_valid, shuffle_indices, sort_kind, PickError};

    #[test]
    fn sequence_and_bail() {
        // deterministic draws: always 0
        let mut draws = Vec::new();
        let mut swaps = Vec::new();
        let ok = shuffle_indices(
            5,
            |n| {
                draws.push(n);
                0
            },
            || false,
            |a, b| swaps.push((a, b)),
        );
        assert!(ok);
        assert_eq!(draws, [4, 3, 2, 1]);
        assert_eq!(swaps, [(0, 4), (0, 3), (0, 2), (0, 1)]);
        // identity draws: no swaps
        let mut swaps = Vec::new();
        assert!(shuffle_indices(4, |n| n, || false, |a, b| swaps.push((a, b))));
        assert!(swaps.is_empty());
        // exception after second draw bails before its swap
        let count = std::cell::Cell::new(0);
        let mut swaps = Vec::new();
        let ok = shuffle_indices(
            5,
            |_| {
                count.set(count.get() + 1);
                0
            },
            || count.get() == 2,
            |a, b| swaps.push((a, b)),
        );
        assert!(!ok);
        assert_eq!(swaps, [(0, 4)]);
        // n_elems 1: loop body never draws
        assert!(shuffle_indices(1, |_| panic!(), || false, |_, _| panic!()));
    }

    #[test]
    fn sort_kind_vectors() {
        assert_eq!(sort_kind(0), 0);
        assert_eq!(sort_kind(1), 1);
        assert_eq!(sort_kind(2), 2);
        assert_eq!(sort_kind(2 | 8), 2);
        assert_eq!(sort_kind(5), 5);
        assert_eq!(sort_kind(6 | 8), 6);
        assert_eq!(sort_kind(8), 0);
        assert_eq!(sort_kind(999), 0);
        assert_eq!(sort_kind(-1), 0);
    }

    #[test]
    fn pick_sequence() {
        let draws = std::cell::RefCell::new(vec![3i64, 3, 1, 3, 0].into_iter());
        let picked = pick_indices(
            5,
            3,
            50,
            |max| {
                assert_eq!(max, 4);
                draws.borrow_mut().next().unwrap()
            },
            || false,
        )
        .ok()
        .unwrap();
        assert_eq!(picked, [true, true, false, true, false]);
        // attempts: 51 consecutive duplicates after first pick
        let mut n = 0;
        let err = pick_indices(
            5,
            2,
            50,
            |_| {
                n += 1;
                2
            },
            || false,
        );
        assert!(matches!(err, Err(PickError::Attempts)));
        assert_eq!(n, 52);
        // exception bails immediately
        let err = pick_indices(5, 2, 50, |_| 1, || true);
        assert!(matches!(err, Err(PickError::Exception)));
        // num_req 0 (complement of full pick): no draws
        let picked = pick_indices(3, 0, 50, |_| panic!(), || false).ok().unwrap();
        assert_eq!(picked, [false, false, false]);
        assert!(count_mode_valid(0) && count_mode_valid(1) && !count_mode_valid(2));
        assert!(extract_type_valid(0) && extract_type_valid(6) && !extract_type_valid(7) && !extract_type_valid(-1));
        assert!(!extract_prefix_required(1) && extract_prefix_required(2) && extract_prefix_required(5) && !extract_prefix_required(6));
        assert_eq!(multisort_flag_kind(3), 1);
        assert_eq!(multisort_flag_kind(4 | 8), 1);
        assert_eq!(multisort_flag_kind(6), 2);
        assert_eq!(multisort_flag_kind(2 | 8), 2);
        assert_eq!(multisort_flag_kind(7), 0);
        assert_eq!(multisort_flag_kind(-1), 0);
        assert!(rand_count_valid(1, 3) && rand_count_valid(3, 3));
        assert!(!rand_count_valid(0, 3) && !rand_count_valid(4, 3));
        assert!(chunk_size_valid(1) && !chunk_size_valid(0));
    }
}
