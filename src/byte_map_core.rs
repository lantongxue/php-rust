//! Three-argument byte translation used by strtr and byte-oriented filters.
#![forbid(unsafe_code)]

pub(super) enum Translation {
    Empty,
    Single(u8, u8),
    Table([u8; 256]),
}

impl Translation {
    pub(super) fn new(from: &[u8], to: &[u8]) -> Self {
        let pairs = from.iter().copied().zip(to.iter().copied());
        match pairs.len() {
            0 => Self::Empty,
            1 => Self::Single(from[0], to[0]),
            _ => {
                let mut table = core::array::from_fn(|i| i as u8);
                for (from, to) in pairs {
                    table[usize::from(from)] = to;
                }
                Self::Table(table)
            }
        }
    }

    pub(super) fn map(&self, byte: u8) -> u8 {
        match self {
            Self::Single(from, to) if byte == *from => *to,
            Self::Table(table) => table[usize::from(byte)],
            _ => byte,
        }
    }

    pub(super) fn first_replacement(&self, bytes: &[u8]) -> Option<usize> {
        match self {
            Self::Empty => None,
            // The one-byte PHP path allocates on a hit even for an identity map.
            Self::Single(from, _) => {
                // Fast rejection of a block uses the standard slice byte search.
                // Only scan a matching block for the exact first index.
                const BLOCK: usize = 2048;
                bytes.chunks(BLOCK).enumerate().find_map(|(i, block)| {
                    if block.contains(from) {
                        block
                            .iter()
                            .position(|byte| byte == from)
                            .map(|offset| i * BLOCK + offset)
                    } else {
                        None
                    }
                })
            }
            Self::Table(table) => bytes
                .iter()
                .position(|&byte| table[usize::from(byte)] != byte),
        }
    }

    pub(super) fn translate_in_place(&self, bytes: &mut [u8]) {
        match self {
            Self::Empty => (),
            Self::Single(from, to) => {
                for byte in bytes {
                    if byte == from {
                        *byte = *to;
                    }
                }
            }
            Self::Table(table) => {
                for byte in bytes {
                    *byte = table[usize::from(*byte)];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_mappings_overwrite_and_do_not_chain() {
        let m = Translation::new(b"aabb\0\xff", b"xbcc!\0");
        let mut out = *b"ab\0\xff";
        m.translate_in_place(&mut out);
        assert_eq!(out, *b"bc!\0");
        assert_eq!(m.map(b'a'), b'b');
    }

    #[test]
    fn first_index_at_block_boundaries_and_tail() {
        let m = Translation::new(&[0xff], &[0]);
        let baseline = vec![0u8; 4101];
        assert_eq!(m.first_replacement(&baseline), None);
        for i in [0, 1, 2047, 2048, 2049, 4095, 4096, 4100] {
            let mut data = baseline.clone();
            data[i] = 0xff;
            data[4100] = 0xff;
            assert_eq!(m.first_replacement(&data), Some(i));
        }
    }

    #[test]
    fn mapping_uses_the_shorter_list_and_preserves_reuse_rule() {
        assert_eq!(Translation::new(b"abc", b"a").first_replacement(b"za"), Some(1));
        assert_eq!(Translation::new(b"ab", b"ab").first_replacement(b"ab"), None);
        assert_eq!(Translation::new(b"", b"x").first_replacement(b"x"), None);
    }
}
