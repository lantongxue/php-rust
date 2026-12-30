#![forbid(unsafe_code)]

//! Safe index-based kernel for Zend/zend_sort.c. The unsafe adapter in
//! zend_sort.rs owns the raw base pointer and element size and passes
//! compare/swap closures over element indices, so the exact comparison
//! and swap sequence of the C algorithm is preserved.

type Cmp<'a> = &'a mut dyn FnMut(usize, usize) -> i32;
type Swp<'a> = &'a mut dyn FnMut(usize, usize);

fn sort_2(a: usize, b: usize, cmp: Cmp, swp: Swp) {
    if cmp(a, b) > 0 {
        swp(a, b);
    }
}

fn sort_3(a: usize, b: usize, c: usize, cmp: Cmp, swp: Swp) {
    if cmp(a, b) <= 0 {
        if cmp(b, c) <= 0 {
            return;
        }
        swp(b, c);
        if cmp(a, b) > 0 {
            swp(a, b);
        }
        return;
    }
    if cmp(c, b) <= 0 {
        swp(a, c);
        return;
    }
    swp(a, b);
    if cmp(b, c) > 0 {
        swp(b, c);
    }
}

fn sort_4(a: usize, b: usize, c: usize, d: usize, cmp: Cmp, swp: Swp) {
    sort_3(a, b, c, cmp, swp);
    if cmp(c, d) > 0 {
        swp(c, d);
        if cmp(b, c) > 0 {
            swp(b, c);
            if cmp(a, b) > 0 {
                swp(a, b);
            }
        }
    }
}

fn sort_5(a: usize, b: usize, c: usize, d: usize, e: usize, cmp: Cmp, swp: Swp) {
    sort_4(a, b, c, d, cmp, swp);
    if cmp(d, e) > 0 {
        swp(d, e);
        if cmp(c, d) > 0 {
            swp(c, d);
            if cmp(b, c) > 0 {
                swp(b, c);
                if cmp(a, b) > 0 {
                    swp(a, b);
                }
            }
        }
    }
}

/// zend_insert_sort on the index range [base, base + nmemb).
pub fn insert_sort(base: usize, nmemb: usize, cmp: Cmp, swp: Swp) {
    match nmemb {
        0 | 1 => {}
        2 => sort_2(base, base + 1, cmp, swp),
        3 => sort_3(base, base + 1, base + 2, cmp, swp),
        4 => sort_4(base, base + 1, base + 2, base + 3, cmp, swp),
        5 => sort_5(base, base + 1, base + 2, base + 3, base + 4, cmp, swp),
        _ => {
            let start = base;
            let end = base + nmemb;
            let sentry = start + 6;
            let mut i = start + 1;
            while i < sentry {
                let mut j = i - 1;
                if cmp(j, i) > 0 {
                    while j != start {
                        j -= 1;
                        if cmp(j, i) > 0 {
                            continue;
                        }
                        j += 1;
                        break;
                    }
                    let mut k = i;
                    while k > j {
                        swp(k, k - 1);
                        k -= 1;
                    }
                }
                i += 1;
            }
            i = sentry;
            while i < end {
                let mut j = i - 1;
                if cmp(j, i) > 0 {
                    loop {
                        j -= 2;
                        if cmp(j, i) <= 0 {
                            j += 1;
                            if cmp(j, i) <= 0 {
                                j += 1;
                            }
                            break;
                        } else {
                            if j == start {
                                break;
                            }
                            if j != start + 1 {
                                continue;
                            }
                            j -= 1;
                            if cmp(i, j) > 0 {
                                j += 1;
                            }
                            break;
                        }
                    }
                    let mut k = i;
                    while k > j {
                        swp(k, k - 1);
                        k -= 1;
                    }
                }
                i += 1;
            }
        }
    }
}

/// zend_sort on the index range [base, base + nmemb).
pub fn sort(mut base: usize, mut nmemb: usize, cmp: Cmp, swp: Swp) {
    loop {
        if nmemb <= 16 {
            insert_sort(base, nmemb, cmp, swp);
            return;
        }
        let start = base;
        let end = base + nmemb;
        let offset = nmemb >> 1;
        let mut pivot = start + offset;
        if nmemb >> 10 != 0 {
            let delta = offset >> 1;
            sort_5(start, start + delta, pivot, pivot + delta, end - 1, cmp, swp);
        } else {
            sort_3(start, pivot, end - 1, cmp, swp);
        }
        swp(start + 1, pivot);
        pivot = start + 1;
        let mut i = pivot + 1;
        let mut j = end - 1;
        'partition: loop {
            if cmp(pivot, i) > 0 {
                i += 1;
                if i == j {
                    break;
                }
            } else {
                j -= 1;
                if j == i {
                    break;
                }
                while cmp(j, pivot) > 0 {
                    j -= 1;
                    if j == i {
                        break 'partition;
                    }
                }
                swp(i, j);
                i += 1;
                if i == j {
                    break;
                }
            }
        }
        swp(pivot, i - 1);
        if (i - 1 - start) < (end - i) {
            sort(start, (i - start) - 1, cmp, swp);
            base = i;
            nmemb = end - i;
        } else {
            sort(i, end - i, cmp, swp);
            nmemb = (i - start) - 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn run_sort(values: &[i64]) -> Vec<i64> {
        let data = RefCell::new(values.to_vec());
        let mut cmp = |a: usize, b: usize| {
            let d = data.borrow();
            match d[a].cmp(&d[b]) {
                core::cmp::Ordering::Less => -1,
                core::cmp::Ordering::Greater => 1,
                core::cmp::Ordering::Equal => 0,
            }
        };
        let mut swp = |a: usize, b: usize| data.borrow_mut().swap(a, b);
        sort(0, values.len(), &mut cmp, &mut swp);
        data.into_inner()
    }

    #[test]
    fn sorts_all_sizes() {
        // Deterministic pseudo-random inputs across the insert-sort,
        // quicksort and median-of-5 thresholds.
        for n in [0usize, 1, 2, 3, 4, 5, 6, 7, 16, 17, 100, 1023, 1024, 5000] {
            let mut state = 0x1234_5678_9abc_def0u64 ^ (n as u64);
            let values: Vec<i64> = (0..n)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    (state % 1000) as i64 - 500
                })
                .collect();
            let mut expected = values.clone();
            expected.sort();
            assert_eq!(run_sort(&values), expected, "n={n}");
        }
        assert_eq!(run_sort(&[5, 4, 3, 2, 1]), vec![1, 2, 3, 4, 5]);
        assert_eq!(run_sort(&[7; 100]), vec![7; 100]);
    }
}
