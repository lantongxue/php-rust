#![forbid(unsafe_code)]

#[derive(Clone, Copy)]
pub(super) struct Costs {
    pub insert: i64,
    pub replace: i64,
    pub delete: i64,
}

impl Costs {
    pub(super) fn order_inputs<'a>(self, left: &'a [u8], right: &'a [u8]) -> (&'a [u8], &'a [u8]) {
        if left.len() < right.len() && self.insert == self.replace && self.replace == self.delete {
            (right, left)
        } else {
            (left, right)
        }
    }

    pub(super) fn empty_distance(self, left: &[u8], right: &[u8]) -> Option<i64> {
        if left.is_empty() {
            Some((right.len() as i64).wrapping_mul(self.insert))
        } else if right.is_empty() {
            Some((left.len() as i64).wrapping_mul(self.delete))
        } else {
            None
        }
    }
}

/// Compute the byte-wise weighted distance using two initialized rows from the caller.
pub(super) fn distance<'a>(
    left: &[u8],
    right: &[u8],
    costs: Costs,
    mut previous: &'a mut [i64],
    mut current: &'a mut [i64],
) -> i64 {
    debug_assert_eq!(previous.len(), right.len() + 1);
    debug_assert_eq!(current.len(), previous.len());
    for (i, value) in previous.iter_mut().enumerate() {
        *value = (i as i64).wrapping_mul(costs.insert);
    }
    for &a in left {
        current[0] = previous[0].wrapping_add(costs.delete);
        for (i, &b) in right.iter().enumerate() {
            let replace = previous[i].wrapping_add(if a == b { 0 } else { costs.replace });
            let delete = previous[i + 1].wrapping_add(costs.delete);
            let insert = current[i].wrapping_add(costs.insert);
            current[i + 1] = replace.min(delete).min(insert);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(left: &[u8], right: &[u8], costs: Costs) -> i64 {
        if let Some(value) = costs.empty_distance(left, right) {
            return value;
        }
        let (left, right) = costs.order_inputs(left, right);
        let mut first = vec![123; right.len() + 1];
        let mut second = vec![123; right.len() + 1];
        distance(left, right, costs, &mut first, &mut second)
    }

    #[test]
    fn directional_costs_and_empty_strings() {
        let costs = Costs { insert: 2, replace: 9, delete: 5 };
        assert_eq!(edit(b"a", b"ab", costs), 2);
        assert_eq!(edit(b"ab", b"a", costs), 5);
        assert_eq!(edit(b"", b"ab", costs), 4);
        assert_eq!(edit(b"ab", b"", costs), 10);
    }

    #[test]
    fn same_bytes_do_not_shortcut_negative_costs() {
        let costs = Costs { insert: -1, replace: -1, delete: -1 };
        assert_eq!(edit(b"a", b"a", costs), -2);
    }

    #[test]
    fn counts_bytes_instead_of_characters() {
        let costs = Costs { insert: 1, replace: 1, delete: 1 };
        assert_eq!(edit(b"a\0b", b"a\0c", costs), 1);
        assert_eq!(edit("é".as_bytes(), b"e", costs), 2);
        assert_eq!(edit(&[0xff, 0], &[0xff, 0, 0x80], costs), 1);
    }
}
