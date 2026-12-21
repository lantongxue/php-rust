#![forbid(unsafe_code)]

use core::mem::MaybeUninit;

/// Byte classification supplied by the embedding PHP runtime's locale.
pub struct Locale<'a> {
    pub upper: &'a [i32; 256],
    pub class: &'a [u16; 256],
    pub alpha: u16,
}

impl Locale<'_> {
    fn alpha(&self, b: u8) -> bool {
        self.class[b as usize] & self.alpha != 0
    }

    fn upper(&self, b: u8) -> u8 {
        self.upper[b as usize] as u8
    }
}

fn vowel(b: u8) -> bool {
    matches!(b, b'A' | b'E' | b'I' | b'O' | b'U')
}

fn soft(b: u8) -> bool {
    matches!(b, b'E' | b'I' | b'Y')
}

/// Produces traditional PHP Metaphone, returning the required phoneme count.
/// Writes only within out; if out does not hold the complete result plus NUL,
/// the caller can grow it and retry. Limit zero means unlimited.
pub fn encode(src: &[u8], limit: usize, locale: &Locale<'_>, out: &mut [MaybeUninit<u8>]) -> usize {
    encode_with(src, limit, locale, |i, b| {
        if let Some(slot) = out.get_mut(i) {
            slot.write(b);
        }
    })
}

fn encode_with(src: &[u8], limit: usize, locale: &Locale<'_>, mut emit: impl FnMut(usize, u8)) -> usize {
    let word = src.split(|&b| b == 0).next().unwrap_or_default();
    let read = |i| locale.upper(word.get(i).copied().unwrap_or(0));
    let end = limit == 0;
    let mut written = 0;
    let mut phoneme = |b, written: &mut usize| {
        emit(*written, b);
        *written += 1;
    };
    let mut i = word.iter().position(|&b| locale.alpha(b)).unwrap_or(word.len());
    if i < word.len() {
        let first = read(i);
        let next = read(i + 1);
        let initial = match (first, next) {
            (b'A', b'E') => Some((b'E', 2)),
            (b'G' | b'K' | b'P', b'N') => Some((b'N', 2)),
            (b'W', b'R') => Some((b'R', 2)),
            (b'W', b'H') => Some((b'W', 2)),
            (b'W', b) if vowel(b) => Some((b'W', 2)),
            (b'X', _) => Some((b'S', 1)),
            (b, _) if vowel(b) => Some((b, 1)),
            _ => None,
        };
        if let Some((byte, advance)) = initial {
            phoneme(byte, &mut written);
            i += advance;
        }
    }

    while i < word.len() && (end || written < limit) {
        if !locale.alpha(word[i]) {
            i += 1;
            continue;
        }
        let current = read(i);
        let prev = i.checked_sub(1).map_or(0, read);
        if current == prev && current != b'C' {
            i += 1;
            continue;
        }
        let next = read(i + 1);
        let after = read(i + 2);
        let (one, skip) = match current {
            b'B' if prev != b'M' => (b'B', 0),
            b'C' if next == b'I' && after == b'A' => (b'X', 0),
            b'C' if soft(next) => (if prev == b'S' { 0 } else { b'S' }, 0),
            b'C' if next == b'H' => (b'X', 1),
            b'C' => (b'K', 0),
            b'D' if next == b'G' && soft(after) => (b'J', 1),
            b'D' => (b'T', 0),
            b'G' if next == b'H' => {
                let back3 = i.checked_sub(3).map_or(0, read);
                let back4 = i.checked_sub(4).map_or(0, read);
                if matches!(back3, b'B' | b'D' | b'H') || back4 == b'H' {
                    (0, 0)
                } else {
                    (b'F', 1)
                }
            }
            b'G' if next == b'N' => {
                if !locale.alpha(after) || (after == b'E' && read(i + 3) == b'D') {
                    (0, 0)
                } else {
                    (b'K', 0)
                }
            }
            b'G' if soft(next) && prev != b'G' => (b'J', 0),
            b'G' => (b'K', 0),
            b'H' if vowel(next) && !matches!(prev, b'C' | b'G' | b'P' | b'S' | b'T') => (b'H', 0),
            b'K' if prev != b'C' => (b'K', 0),
            b'P' => (if next == b'H' { b'F' } else { b'P' }, 0),
            b'Q' => (b'K', 0),
            b'S' | b'T' if next == b'I' && matches!(after, b'O' | b'A') => (b'X', 0),
            b'S' if next == b'H' => (b'X', 1),
            b'T' if next == b'H' => (b'0', 1),
            b'T' if next == b'C' && after == b'H' => (0, 0),
            b'S' | b'T' => (current, 0),
            b'V' => (b'F', 0),
            b'W' | b'Y' if vowel(next) => (current, 0),
            b'X' => {
                // PHP checks the limit before a rule, not between phonemes.
                phoneme(b'K', &mut written);
                (b'S', 0)
            }
            b'Z' => (b'S', 0),
            b'F' | b'J' | b'L' | b'M' | b'N' | b'R' => (current, 0),
            _ => (0, 0),
        };
        if one != 0 {
            phoneme(one, &mut written);
        }
        i += 1 + skip;
    }
    emit(written, 0);
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_rules_nul_and_limits() {
        let upper = core::array::from_fn(|i| (i as u8).to_ascii_uppercase().into());
        let class = core::array::from_fn(|i| u16::from((i as u8).is_ascii_alphabetic()));
        let locale = Locale { upper: &upper, class: &class, alpha: 1 };
        for (src, limit, expected) in [
            (b"Aegis".as_slice(), 0, b"EJS".as_slice()),
            (b"Knuth", 0, b"N0"),
            (b"Thomas", 0, b"0MS"),
            (b"ax", 2, b"AKS"),
            (b"ax\0tail", 0, b"AKS"),
            (b"123", 0, b""),
        ] {
            let mut out = Vec::new();
            let size = encode_with(src, limit, &locale, |_, b| out.push(b));
            assert_eq!(&out[..size], expected);
            assert_eq!(out[size], 0);
        }
    }
}
