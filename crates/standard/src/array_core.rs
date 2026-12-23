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
        if n_left == 0 {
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

#[cfg(test)]
mod tests {
    use super::shuffle_indices;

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
}
