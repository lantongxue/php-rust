//! The byte-matching core of PHP's `similar_text`.
#![forbid(unsafe_code)]

#[derive(Default)]
struct Match {
    left: usize,
    right: usize,
    len: usize,
    improved: bool,
}

fn longest(left: &[u8], right: &[u8]) -> Match {
    let mut best = Match::default();
    for i in 0..left.len() {
        let a = &left[i..];
        if a.len() <= best.len {
            break;
        }
        for j in 0..right.len() {
            let b = &right[j..];
            if a.len() <= best.len || b.len() <= best.len {
                break;
            }
            if a[0] != b[0] || a[best.len] != b[best.len] {
                continue;
            }
            let len = a.iter().zip(b).take_while(|(x, y)| x == y).count();
            // Equal-length matches do not replace the first one. Prefix
            // scoring also depends on whether the record improved twice.
            if len > best.len {
                best = Match {
                    left: i,
                    right: j,
                    len,
                    improved: php_zend_type_core::value_is_nonzero(best.len),
                };
            }
        }
    }
    best
}

pub fn score(mut left: &[u8], mut right: &[u8]) -> usize {
    let mut pending = Vec::new();
    let mut total = 0;
    loop {
        let matched = longest(left, right);
        if php_zend_type_core::value_is_nonzero(matched.len) {
            total += matched.len;
            let tails = (
                &left[matched.left + matched.len..],
                &right[matched.right + matched.len..],
            );
            let prefixes = (&left[..matched.left], &right[..matched.right]);
            let score_prefix = matched.improved && !prefixes.0.is_empty() && !prefixes.1.is_empty();
            let score_tail = !tails.0.is_empty() && !tails.1.is_empty();
            // Evaluate a single remaining range in place and defer a tail
            // only when there are two branches. This avoids call-stack depth
            // proportional to the input for matches that split repeatedly.
            if score_prefix {
                if score_tail {
                    pending.push(tails);
                }
                (left, right) = prefixes;
                continue;
            }
            if score_tail {
                (left, right) = tails;
                continue;
            }
        }
        match pending.pop() {
            Some(pair) => (left, right) = pair,
            None => return total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{longest, score};

    #[test]
    fn first_longest_match_wins() {
        assert_eq!(score(b"aa", b"aba"), 2);
        assert_eq!(score(b"a", b"aa"), 1);
        let matched = longest(b"zabxab", b"qabwab");
        assert_eq!((matched.left, matched.right, matched.len), (1, 1, 2));
    }

    #[test]
    fn order_matters() {
        assert_eq!(score(b"PHP IS GREAT", b"WITH MYSQL"), 3);
        assert_eq!(score(b"WITH MYSQL", b"PHP IS GREAT"), 2);
    }

    #[test]
    fn raw_bytes_and_empty_inputs() {
        assert_eq!(score(b"A\0B", b"Z\0Y"), 1);
        assert_eq!(score(b"\xff\0", b"\xff\0"), 2);
        assert_eq!(score(b"", b"apple"), 0);
        assert_eq!(score(b"apple", b""), 0);
    }

    #[test]
    fn prefix_requires_a_second_record() {
        // At offsets (1,2), "bb" beats the earlier one-byte record;
        // the first bytes therefore contribute one more match.
        assert_eq!(score(b"abb", b"acbb"), 3);
        let max = longest(b"abb", b"xbb");
        assert!(!max.improved);
        assert_eq!(score(b"abb", b"xbb"), 2);
    }
}
