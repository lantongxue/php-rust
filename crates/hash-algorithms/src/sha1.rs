//! SHA-1 compatibility for existing PHP APIs; do not use it for new designs.
use zeroize::Zeroize;

/// Layout and bit-count order are part of PHP's hash-context serialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sha1Context {
    pub state: [u32; 5],
    pub count: [u32; 2],
    pub buffer: [u8; 64],
}

impl Sha1Context {
    pub const fn new() -> Self {
        Self {
            state: [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0],
            count: [0; 2],
            buffer: [0; 64],
        }
    }

    fn bits(&self) -> u64 {
        u64::from(self.count[0]) | (u64::from(self.count[1]) << 32)
    }

    pub fn update(&mut self, input: &[u8]) {
        let bits = self.bits();
        let index = ((bits >> 3) & 63) as usize;
        let next = bits.wrapping_add((input.len() as u64).wrapping_mul(8));
        self.count = [next as u32, (next >> 32) as u32];

        let needed = 64 - index;
        if input.len() < needed {
            self.buffer[index..index + input.len()].copy_from_slice(input);
            return;
        }

        // Retain the legacy buffer contents so serialized contexts match.
        let (first, rest) = input.split_at(needed);
        self.buffer[index..].copy_from_slice(first);
        compress(&mut self.state, &self.buffer);
        let (blocks, tail) = rest.as_chunks::<64>();
        for block in blocks {
            compress(&mut self.state, block);
        }
        self.buffer[..tail.len()].copy_from_slice(tail);
    }

    pub fn finalize_and_reset(&mut self) -> [u8; 20] {
        let bits = self.bits();
        let offset = ((bits >> 3) & 63) as usize;
        let pad_len = if offset < 56 { 56 - offset } else { 120 - offset };
        let mut padding = [0; 64];
        padding[0] = 0x80;
        self.update(&padding[..pad_len]);
        self.update(&bits.to_be_bytes());

        let mut result = [0; 20];
        for (out, word) in result.chunks_exact_mut(4).zip(self.state) {
            out.copy_from_slice(&word.to_be_bytes());
        }
        self.state.zeroize();
        self.count.zeroize();
        self.buffer.zeroize();
        result
    }
}

impl Default for Sha1Context {
    fn default() -> Self {
        Self::new()
    }
}

fn compress(state: &mut [u32; 5], block: &[u8; 64]) {
    let mut words = [0u32; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }

    let [mut a, mut b, mut c, mut d, mut e] = *state;
    for i in 0..80 {
        let j = i & 15;
        if i >= 16 {
            words[j] = (words[(i - 3) & 15] ^ words[(i - 8) & 15]
                ^ words[(i - 14) & 15] ^ words[j]).rotate_left(1);
        }
        let (f, k) = match i {
            0..=19 => ((b & c) | (!b & d), 0x5a82_7999),
            20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
            40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
            _ => (b ^ c ^ d, 0xca62_c1d6),
        };
        let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e)
            .wrapping_add(k).wrapping_add(words[j]);
        (a, b, c, d, e) = (t, a, b.rotate_left(30), c, d);
    }
    for (word, working) in state.iter_mut().zip([a, b, c, d, e]) {
        *word = word.wrapping_add(working);
    }
    words.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(chunks: &[&[u8]]) -> String {
        let mut context = Sha1Context::new();
        for chunk in chunks {
            context.update(chunk);
        }
        let hash = context.finalize_and_reset();
        assert_eq!((context.state, context.count, context.buffer), ([0; 5], [0; 2], [0; 64]));
        hash.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn known_sha1_vectors() {
        assert_eq!(digest(&[b""]), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(digest(&[b"a", b"", b"bc"]), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(digest(&[b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"]),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1");
        let block = [b'a'; 1_000];
        assert_eq!(digest(&[block.as_slice(); 1_000]), "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
    }
}
