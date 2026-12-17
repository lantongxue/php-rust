//! Legacy MD4 interoperability for PHP. Not suitable for new cryptographic uses.
use zeroize::Zeroize;

/// The PHP HashContext serializer depends on this layout and the buffered bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Md4Context {
    pub state: [u32; 4],
    pub count: [u32; 2],
    pub buffer: [u8; 64],
}

impl Md4Context {
    pub const fn new() -> Self {
        Self {
            state: [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476],
            count: [0; 2],
            buffer: [0; 64],
        }
    }

    fn bit_count(&self) -> u64 {
        (u64::from(self.count[1]) << 32) | u64::from(self.count[0])
    }

    pub fn update(&mut self, input: &[u8]) {
        let used = ((self.count[0] >> 3) & 63) as usize;
        let bits = self.bit_count().wrapping_add((input.len() as u64) << 3);
        self.count = [bits as u32, (bits >> 32) as u32];
        let space = 64 - used;
        if input.len() < space {
            self.buffer[used..used + input.len()].copy_from_slice(input);
            return;
        }

        // PHP serializes the entire buffer, including the first full block
        // from an update and any bytes beyond the current tail.
        self.buffer[used..].copy_from_slice(&input[..space]);
        compress(&mut self.state, &self.buffer);
        let (blocks, tail) = input[space..].as_chunks::<64>();
        for block in blocks {
            compress(&mut self.state, block);
        }
        self.buffer[..tail.len()].copy_from_slice(tail);
    }

    pub fn finalize_and_clear(&mut self) -> [u8; 16] {
        let bits = self.bit_count().to_le_bytes();
        let used = ((self.count[0] >> 3) & 63) as usize;
        let pad_len = if used < 56 { 56 - used } else { 120 - used };
        let mut pad = [0; 64];
        pad[0] = 0x80;
        self.update(&pad[..pad_len]);
        self.update(&bits);

        let mut digest = [0; 16];
        for (out, word) in digest.chunks_exact_mut(4).zip(self.state) {
            out.copy_from_slice(&word.to_le_bytes());
        }
        self.state.zeroize();
        self.count.zeroize();
        self.buffer.zeroize();
        digest
    }
}

impl Default for Md4Context {
    fn default() -> Self {
        Self::new()
    }
}

fn compress(state: &mut [u32; 4], block: &[u8; 64]) {
    const ROT: [[u32; 4]; 3] = [[3, 7, 11, 19], [3, 5, 9, 13], [3, 9, 11, 15]];
    const ROUND3_ORDER: [usize; 16] = [0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15];
    let mut words = [0u32; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_le_bytes(*bytes);
    }
    let [mut a, mut b, mut c, mut d] = *state;
    for (round, rotations) in ROT.into_iter().enumerate() {
        for i in 0..16 {
            let (f, word, constant) = match round {
                0 => ((b & c) | (!b & d), i, 0),
                1 => ((b & c) | (b & d) | (c & d), (i % 4) * 4 + i / 4, 0x5a82_7999),
                _ => (b ^ c ^ d, ROUND3_ORDER[i], 0x6ed9_eba1),
            };
            let next = a
                .wrapping_add(f)
                .wrapping_add(words[word])
                .wrapping_add(constant)
                .rotate_left(rotations[i % 4]);
            (a, b, c, d) = (d, next, b, c);
        }
    }
    for (state, value) in state.iter_mut().zip([a, b, c, d]) {
        *state = state.wrapping_add(value);
    }
    words.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc1320_vectors_with_varying_chunks() {
        for (input, expected) in [
            ("", "31d6cfe0d16ae931b73c59d7e0c089c0"),
            ("a", "bde52cb31de33e46245e05fbdbd6fb24"),
            ("abc", "a448017aaf21d8525fc10ae87aa6729d"),
            ("message digest", "d9130a8164549fe818874806e1c7014b"),
            ("abcdefghijklmnopqrstuvwxyz", "d79e1c308aa5bbcdeea8ed63df412da9"),
            (
                "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                "043f8582f241db351ce627e153e7f0e4",
            ),
            (
                "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
                "e33b4ddc9c38f2199c3e7b164fcc0536",
            ),
        ] {
            for chunk in [1, 7, 32, 64, 128] {
                let mut context = Md4Context::new();
                for bytes in input.as_bytes().chunks(chunk) {
                    context.update(bytes);
                }
                let actual: String = context.finalize_and_clear().iter()
                    .map(|byte| format!("{byte:02x}")).collect();
                assert_eq!(actual, expected);
                assert_eq!(context.state, [0; 4]);
                assert_eq!(context.count, [0; 2]);
                assert_eq!(context.buffer, [0; 64]);
            }
        }
    }

    #[test]
    fn retained_buffer_matches_legacy_serialization() {
        let mut context = Md4Context::new();
        let input = [0x5c; 64];
        context.update(&input);
        context.update(&[0xff; 3]);
        assert_eq!(context.count, [67 * 8, 0]);
        assert_eq!(&context.buffer[..3], &[0xff; 3]);
        assert_eq!(&context.buffer[3..], &[0x5c; 61]);
    }

    #[test]
    fn bit_count_wraps_across_both_words() {
        let mut context = Md4Context::new();
        context.count = [0xffff_fff8, u32::MAX];
        context.update(&[0]);
        assert_eq!(context.count, [0, 0]);
    }
}
