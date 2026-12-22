//! RIPEMD-128/160/256/320 compatibility for PHP hash contexts.

/// Message word selection, left line (rounds of 16 steps).
const R: [u8; 80] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    7, 4, 13, 1, 10, 6, 15, 3, 12, 0, 9, 5, 2, 14, 11, 8,
    3, 10, 14, 4, 9, 15, 8, 1, 2, 7, 0, 6, 13, 11, 5, 12,
    1, 9, 11, 10, 0, 8, 12, 4, 13, 3, 7, 15, 14, 5, 6, 2,
    4, 0, 5, 9, 7, 12, 2, 10, 14, 1, 3, 8, 11, 6, 15, 13,
];
/// Message word selection, right (parallel) line.
const RR: [u8; 80] = [
    5, 14, 7, 0, 9, 2, 11, 4, 13, 6, 15, 8, 1, 10, 3, 12,
    6, 11, 3, 7, 0, 13, 5, 10, 14, 15, 8, 12, 4, 9, 1, 2,
    15, 5, 1, 3, 7, 14, 6, 9, 11, 8, 12, 2, 10, 0, 4, 13,
    8, 6, 4, 1, 3, 11, 15, 0, 5, 12, 2, 13, 9, 7, 10, 14,
    12, 15, 10, 4, 1, 5, 8, 7, 6, 2, 13, 14, 0, 3, 9, 11,
];
/// Rotation amounts, left line.
const S: [u8; 80] = [
    11, 14, 15, 12, 5, 8, 7, 9, 11, 13, 14, 15, 6, 7, 9, 8,
    7, 6, 8, 13, 11, 9, 7, 15, 7, 12, 15, 9, 11, 7, 13, 12,
    11, 13, 6, 7, 14, 9, 13, 15, 14, 8, 13, 6, 5, 12, 7, 5,
    11, 12, 14, 15, 14, 15, 9, 8, 9, 14, 5, 6, 8, 6, 5, 12,
    9, 15, 5, 11, 6, 8, 13, 12, 5, 12, 13, 14, 11, 8, 5, 6,
];
/// Rotation amounts, right line.
const SS: [u8; 80] = [
    8, 9, 9, 11, 13, 15, 15, 5, 7, 7, 8, 11, 14, 14, 12, 6,
    9, 13, 15, 7, 12, 8, 9, 11, 7, 7, 12, 7, 6, 15, 13, 11,
    9, 7, 15, 11, 8, 6, 6, 14, 12, 13, 5, 14, 13, 13, 7, 5,
    15, 5, 8, 11, 14, 14, 6, 14, 6, 9, 12, 9, 12, 5, 15, 8,
    8, 5, 12, 9, 12, 5, 14, 6, 8, 13, 6, 5, 15, 13, 11, 11,
];
/// Round constants, left line.
const K: [u32; 5] = [0x0000_0000, 0x5a82_7999, 0x6ed9_eba1, 0x8f1b_bcdc, 0xa953_fd4e];
/// Round constants, right line of the 64-step variants.
const KK: [u32; 4] = [0x50a2_8be6, 0x5c4d_d124, 0x6d70_3ef3, 0x0000_0000];
/// Round constants, right line of the 80-step variants.
const KK160: [u32; 5] = [0x50a2_8be6, 0x5c4d_d124, 0x6d70_3ef3, 0x7a6d_76e9, 0x0000_0000];

fn f(round: usize, b: u32, c: u32, d: u32) -> u32 {
    match round {
        0 => b ^ c ^ d,
        1 => (b & c) | (!b & d),
        2 => (b | !c) ^ d,
        3 => (b & d) | (c & !d),
        _ => b ^ (c | !d),
    }
}

/// Preserve the layout used by PHP hash contexts: state words, the
/// bit count split over two words, then the partial-block buffer.
/// `N` is the state word count and selects the variant
/// (4 = RIPEMD-128, 5 = RIPEMD-160, 8 = RIPEMD-256, 10 = RIPEMD-320),
/// so serialization specs are unchanged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RipemdContext<const N: usize> {
    pub state: [u32; N],
    pub count: [u32; 2],
    pub buffer: [u8; 64],
}

pub type Ripemd128Context = RipemdContext<4>;
pub type Ripemd160Context = RipemdContext<5>;
pub type Ripemd256Context = RipemdContext<8>;
pub type Ripemd320Context = RipemdContext<10>;

impl<const N: usize> RipemdContext<N> {
    pub fn new() -> Self {
        let mut state = [0u32; N];
        let init: &[u32] = match N {
            4 => &[0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476],
            5 => &[0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0],
            8 => &[
                0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476,
                0x7654_3210, 0xfedc_ba98, 0x89ab_cdef, 0x0123_4567,
            ],
            _ => &[
                0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0,
                0x7654_3210, 0xfedc_ba98, 0x89ab_cdef, 0x0123_4567, 0x3c2d_1e0f,
            ],
        };
        state.copy_from_slice(init);
        Self { state, count: [0; 2], buffer: [0; 64] }
    }

    pub fn update(&mut self, mut input: &[u8]) {
        let index = ((self.count[0] >> 3) & 0x3f) as usize;
        let bits = (input.len() as u32) << 3;
        self.count[0] = self.count[0].wrapping_add(bits);
        if self.count[0] < bits {
            self.count[1] = self.count[1].wrapping_add(1);
        }
        self.count[1] = self.count[1].wrapping_add((input.len() >> 29) as u32);

        if index != 0 {
            let fill = (64 - index).min(input.len());
            self.buffer[index..index + fill].copy_from_slice(&input[..fill]);
            if index + fill != 64 {
                return;
            }
            let block = self.buffer;
            self.transform(&block);
            input = &input[fill..];
        }
        let (blocks, tail) = input.as_chunks::<64>();
        for block in blocks {
            self.transform(block);
        }
        self.buffer[..tail.len()].copy_from_slice(tail);
    }

    /// Finalize into `digest` (exactly `4 * N` bytes) and clear the
    /// context, matching the C Final functions.
    pub fn finalize_and_clear(&mut self, digest: &mut [u8]) {
        let bits = [self.count[0].to_le_bytes(), self.count[1].to_le_bytes()].concat();
        let index = ((self.count[0] >> 3) & 0x3f) as usize;
        let pad_len = if index < 56 { 56 - index } else { 120 - index };
        let mut padding = [0u8; 64];
        padding[0] = 0x80;
        self.update(&padding[..pad_len]);
        self.update(&bits);
        for (out, word) in digest.chunks_exact_mut(4).zip(self.state) {
            out.copy_from_slice(&word.to_le_bytes());
        }
        self.state = [0; N];
        self.count = [0; 2];
        self.buffer = [0; 64];
    }

    fn transform(&mut self, block: &[u8; 64]) {
        let mut x = [0u32; 16];
        for (word, bytes) in x.iter_mut().zip(block.chunks_exact(4)) {
            *word = u32::from_le_bytes(bytes.try_into().unwrap());
        }
        match N {
            4 | 8 => self.transform64(&x),
            _ => self.transform80(&x),
        }
    }

    /// 64-step variants: RIPEMD-128 (N=4, cross combine) and
    /// RIPEMD-256 (N=8, independent right line, lane swaps after
    /// each round, additive combine).
    fn transform64(&mut self, x: &[u32; 16]) {
        let (mut a, mut b, mut c, mut d) =
            (self.state[0], self.state[1], self.state[2], self.state[3]);
        let (mut aa, mut bb, mut cc, mut dd) = if N == 8 {
            (self.state[4], self.state[5], self.state[6], self.state[7])
        } else {
            (a, b, c, d)
        };
        for round in 0..4 {
            for step in 0..16 {
                let j = round * 16 + step;
                let tmp = a
                    .wrapping_add(f(round, b, c, d))
                    .wrapping_add(x[R[j] as usize])
                    .wrapping_add(K[round])
                    .rotate_left(u32::from(S[j]));
                a = d; d = c; c = b; b = tmp;
                let tmp = aa
                    .wrapping_add(f(3 - round, bb, cc, dd))
                    .wrapping_add(x[RR[j] as usize])
                    .wrapping_add(KK[round])
                    .rotate_left(u32::from(SS[j]));
                aa = dd; dd = cc; cc = bb; bb = tmp;
            }
            if N == 8 {
                match round {
                    0 => core::mem::swap(&mut a, &mut aa),
                    1 => core::mem::swap(&mut b, &mut bb),
                    2 => core::mem::swap(&mut c, &mut cc),
                    _ => core::mem::swap(&mut d, &mut dd),
                }
            }
        }
        if N == 8 {
            for (slot, lane) in self.state.iter_mut().zip([a, b, c, d, aa, bb, cc, dd]) {
                *slot = slot.wrapping_add(lane);
            }
        } else {
            let tmp = self.state[1].wrapping_add(c).wrapping_add(dd);
            self.state[1] = self.state[2].wrapping_add(d).wrapping_add(aa);
            self.state[2] = self.state[3].wrapping_add(a).wrapping_add(bb);
            self.state[3] = self.state[0].wrapping_add(b).wrapping_add(cc);
            self.state[0] = tmp;
        }
    }

    /// 80-step variants: RIPEMD-160 (N=5, cross combine) and
    /// RIPEMD-320 (N=10, independent right line, lane swaps after
    /// each round, additive combine).
    fn transform80(&mut self, x: &[u32; 16]) {
        let (mut a, mut b, mut c, mut d, mut e) = (
            self.state[0], self.state[1], self.state[2], self.state[3], self.state[4],
        );
        let (mut aa, mut bb, mut cc, mut dd, mut ee) = if N == 10 {
            (self.state[5], self.state[6], self.state[7], self.state[8], self.state[9])
        } else {
            (a, b, c, d, e)
        };
        for round in 0..5 {
            for step in 0..16 {
                let j = round * 16 + step;
                let tmp = a
                    .wrapping_add(f(round, b, c, d))
                    .wrapping_add(x[R[j] as usize])
                    .wrapping_add(K[round])
                    .rotate_left(u32::from(S[j]))
                    .wrapping_add(e);
                a = e; e = d; d = c.rotate_left(10); c = b; b = tmp;
                let tmp = aa
                    .wrapping_add(f(4 - round, bb, cc, dd))
                    .wrapping_add(x[RR[j] as usize])
                    .wrapping_add(KK160[round])
                    .rotate_left(u32::from(SS[j]))
                    .wrapping_add(ee);
                aa = ee; ee = dd; dd = cc.rotate_left(10); cc = bb; bb = tmp;
            }
            if N == 10 {
                match round {
                    0 => core::mem::swap(&mut b, &mut bb),
                    1 => core::mem::swap(&mut d, &mut dd),
                    2 => core::mem::swap(&mut a, &mut aa),
                    3 => core::mem::swap(&mut c, &mut cc),
                    _ => core::mem::swap(&mut e, &mut ee),
                }
            }
        }
        if N == 10 {
            for (slot, lane) in
                self.state.iter_mut().zip([a, b, c, d, e, aa, bb, cc, dd, ee])
            {
                *slot = slot.wrapping_add(lane);
            }
        } else {
            let tmp = self.state[1].wrapping_add(c).wrapping_add(dd);
            self.state[1] = self.state[2].wrapping_add(d).wrapping_add(ee);
            self.state[2] = self.state[3].wrapping_add(e).wrapping_add(aa);
            self.state[3] = self.state[4].wrapping_add(a).wrapping_add(bb);
            self.state[4] = self.state[0].wrapping_add(b).wrapping_add(cc);
            self.state[0] = tmp;
        }
    }
}

impl<const N: usize> Default for RipemdContext<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn digest<const N: usize>(input: &[u8]) -> String {
        let mut ctx = RipemdContext::<N>::new();
        ctx.update(input);
        let mut out = vec![0u8; 4 * N];
        ctx.finalize_and_clear(&mut out);
        hex(&out)
    }

    #[test]
    fn oracle_vectors() {
        // Measured on the C oracle (php-src sapi/cli) 2026-12-22.
        let a55 = [b'a'; 55];
        let a56 = [b'a'; 56];
        let a64 = [b'a'; 64];
        let digits: Vec<u8> = b"0123456789".repeat(100);
        assert_eq!(digest::<4>(b""), "cdf26213a150dc3ecb610f18f6b38b46");
        assert_eq!(digest::<4>(b"abc"), "c14a12199c66e4ba84636b0f69144c77");
        assert_eq!(digest::<4>(&a55), "418486955c126b27903aa01fef5d5d15");
        assert_eq!(digest::<4>(&a56), "6356ebd92cd62ee084789c6ec8eb3de3");
        assert_eq!(digest::<4>(&a64), "680716ac638f0d601982c696d37e5e56");
        assert_eq!(digest::<4>(&digits), "da53ab43a2068e3e69b531386775fa67");
        assert_eq!(digest::<5>(b""), "9c1185a5c5e9fc54612808977ee8f548b2258d31");
        assert_eq!(digest::<5>(b"abc"), "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc");
        assert_eq!(digest::<5>(&a55), "0d8a8c9063a48576a7c97e9f95253a6e53ff6765");
        assert_eq!(digest::<5>(&a56), "e72334b46c83cc70bef979e15453706c95b888be");
        assert_eq!(digest::<5>(&a64), "9dfb7d374ad924f3f88de96291c33e9abed53e32");
        assert_eq!(digest::<5>(&digits), "51356235fe8773ef6507f188b7628e2c4ed42b9f");
        assert_eq!(
            digest::<8>(b""),
            "02ba4c4e5f8ecd1877fc52d64d30e37a2d9774fb1e5d026380ae0168e3c5522d"
        );
        assert_eq!(
            digest::<8>(b"abc"),
            "afbd6e228b9d8cbbcef5ca2d03e6dba10ac0bc7dcbe4680e1e42d2e975459b65"
        );
        assert_eq!(
            digest::<8>(&a56),
            "d210e3e343f73334320d4b8f28fc8079ca06f30f0ba6f7baa8928a707ac45593"
        );
        assert_eq!(
            digest::<8>(&digits),
            "9aec045541919fc58148b0b8c40630a48f2399e9fb0dbc63dc9122a5198f0c89"
        );
        assert_eq!(
            digest::<10>(b""),
            "22d65d5661536cdc75c1fdf5c6de7b41b9f27325ebc61e8557177d705a0ec880151c3a32a00899b8"
        );
        assert_eq!(
            digest::<10>(b"abc"),
            "de4c01b3054f8930a79d09ae738e92301e5a17085beffdc1b8d116713e74f82fa942d64cdbc4682d"
        );
        assert_eq!(
            digest::<10>(&a64),
            "6e815badcf69d2978caf8b8bbaba941239f9847d1ff140062484cb57a0745bccf21c427705fdd30d"
        );
        assert_eq!(
            digest::<10>(&digits),
            "6367879c071269325624e7e094c3dd96a847302e7105c4565156cc9b26b2cc5134c547666ae7fcc3"
        );
    }

    #[test]
    fn chunked_updates_match_one_shot() {
        let input: Vec<u8> = (0..5000u32).map(|i| (i * 31 % 251) as u8).collect();
        macro_rules! check {
            ($n:expr) => {{
                let mut ctx = RipemdContext::<$n>::new();
                for chunk in input.chunks(17) {
                    ctx.update(chunk);
                }
                let mut out = vec![0u8; 4 * $n];
                ctx.finalize_and_clear(&mut out);
                assert_eq!(hex(&out), digest::<$n>(&input));
                assert_eq!(ctx.count, [0; 2]);
            }};
        }
        check!(4);
        check!(5);
        check!(8);
        check!(10);
    }
}
