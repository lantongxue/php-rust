//! MD5 compatibility for PHP; not suitable for new cryptographic uses.
use zeroize::Zeroize;

/// Preserve the layout and the split byte count used by PHP hash contexts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Md5Context {
    pub lo: u32,
    pub hi: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub buffer: [u8; 64],
    pub block: [u32; 16],
}

impl Md5Context {
    pub const fn new() -> Self {
        Self {
            lo: 0, hi: 0,
            a: 0x6745_2301, b: 0xefcd_ab89, c: 0x98ba_dcfe, d: 0x1032_5476,
            buffer: [0; 64], block: [0; 16],
        }
    }

    pub fn update(&mut self, mut input: &[u8]) {
        let used = (self.lo & 63) as usize;
        let count = u64::from(self.lo).wrapping_add(input.len() as u64);
        self.lo = (count & 0x1fff_ffff) as u32;
        self.hi = self.hi.wrapping_add((count >> 29) as u32);

        if used != 0 {
            let fill = (64 - used).min(input.len());
            self.buffer[used..used + fill].copy_from_slice(&input[..fill]);
            if used + fill != 64 {
                return;
            }
            // Split field borrows so the compression routine can work directly
            // on the buffered block without aliasing the context.
            compress((&mut self.a, &mut self.b, &mut self.c, &mut self.d), &self.buffer);
            input = &input[fill..];
        }
        let (blocks, tail) = input.as_chunks::<64>();
        for block in blocks {
            compress((&mut self.a, &mut self.b, &mut self.c, &mut self.d), block);
        }
        self.buffer[..tail.len()].copy_from_slice(tail);
    }

    pub fn finalize_and_clear(&mut self) -> [u8; 16] {
        let used = (self.lo & 63) as usize;
        let bits = (u64::from(self.hi) << 32) | (u64::from(self.lo) << 3);
        let pad_len = if used < 56 { 56 - used } else { 120 - used };
        let mut padding = [0; 64];
        padding[0] = 0x80;
        self.update(&padding[..pad_len]);
        self.update(&bits.to_le_bytes());

        let mut result = [0; 16];
        for (out, word) in result.chunks_exact_mut(4).zip([self.a, self.b, self.c, self.d]) {
            out.copy_from_slice(&word.to_le_bytes());
        }
        self.lo.zeroize();
        self.hi.zeroize();
        self.a.zeroize();
        self.b.zeroize();
        self.c.zeroize();
        self.d.zeroize();
        self.buffer.zeroize();
        self.block.zeroize();
        result
    }
}

impl Default for Md5Context {
    fn default() -> Self {
        Self::new()
    }
}

fn compress(state: (&mut u32, &mut u32, &mut u32, &mut u32), block: &[u8; 64]) {
    // RFC 1321 round rotations and additive constants.
    const ROT: [[u32; 4]; 4] = [[7, 12, 17, 22], [5, 9, 14, 20], [4, 11, 16, 23], [6, 10, 15, 21]];
    const K: [u32; 64] = [
        0xd76a_a478, 0xe8c7_b756, 0x2420_70db, 0xc1bd_ceee, 0xf57c_0faf, 0x4787_c62a, 0xa830_4613, 0xfd46_9501,
        0x6980_98d8, 0x8b44_f7af, 0xffff_5bb1, 0x895c_d7be, 0x6b90_1122, 0xfd98_7193, 0xa679_438e, 0x49b4_0821,
        0xf61e_2562, 0xc040_b340, 0x265e_5a51, 0xe9b6_c7aa, 0xd62f_105d, 0x0244_1453, 0xd8a1_e681, 0xe7d3_fbc8,
        0x21e1_cde6, 0xc337_07d6, 0xf4d5_0d87, 0x455a_14ed, 0xa9e3_e905, 0xfcef_a3f8, 0x676f_02d9, 0x8d2a_4c8a,
        0xfffa_3942, 0x8771_f681, 0x6d9d_6122, 0xfde5_380c, 0xa4be_ea44, 0x4bde_cfa9, 0xf6bb_4b60, 0xbebf_bc70,
        0x289b_7ec6, 0xeaa1_27fa, 0xd4ef_3085, 0x0488_1d05, 0xd9d4_d039, 0xe6db_99e5, 0x1fa2_7cf8, 0xc4ac_5665,
        0xf429_2244, 0x432a_ff97, 0xab94_23a7, 0xfc93_a039, 0x655b_59c3, 0x8f0c_cc92, 0xffef_f47d, 0x8584_5dd1,
        0x6fa8_7e4f, 0xfe2c_e6e0, 0xa301_4314, 0x4e08_11a1, 0xf753_7e82, 0xbd3a_f235, 0x2ad7_d2bb, 0xeb86_d391,
    ];
    let mut words = [0u32; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_le_bytes(*bytes);
    }
    let (sa, sb, sc, sd) = state;
    let (mut a, mut b, mut c, mut d) = (*sa, *sb, *sc, *sd);
    for (i, k) in K.into_iter().enumerate() {
        let (f, word) = match i {
            0..=15 => ((b & c) | (!b & d), i),
            16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
            32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
            _ => (c ^ (b | !d), (7 * i) % 16),
        };
        let t = a.wrapping_add(f).wrapping_add(k).wrapping_add(words[word]);
        (a, b, c, d) = (d, b.wrapping_add(t.rotate_left(ROT[i / 16][i % 4])), b, c);
    }
    *sa = sa.wrapping_add(a);
    *sb = sb.wrapping_add(b);
    *sc = sc.wrapping_add(c);
    *sd = sd.wrapping_add(d);
    words.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_match_md5_vectors() {
        for (parts, expected) in [
            (&[b"".as_slice()][..], "d41d8cd98f00b204e9800998ecf8427e"),
            (&[b"a".as_slice(), b"bc"][..], "900150983cd24fb0d6963f7d28e17f72"),
            (&[b"1234567890".repeat(8).as_slice()][..], "57edf4a22be3c955ac49da2e2107b67a"),
        ] {
            let mut context = Md5Context::new();
            for part in parts {
                context.update(part);
            }
            let got: String = context.finalize_and_clear().iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(got, expected);
            assert_eq!((context.a, context.lo, context.buffer, context.block), (0, 0, [0; 64], [0; 16]));
        }
    }
}
