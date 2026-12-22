//! HAVAL (3/4/5 passes, 128-256 bit output) for PHP hash contexts.

const D0: [u32; 8] = [
    0x243f6a88, 0x85a308d3, 0x13198a2e, 0x03707344, 0xa4093822, 0x299f31d0, 0x082efa98, 0xec4e6c89,
];
const K2: [u32; 32] = [
    0x452821e6, 0x38d01377, 0xbe5466cf, 0x34e90c6c, 0xc0ac29b7, 0xc97c50dd, 0x3f84d5b5, 0xb5470917,
    0x9216d5d9, 0x8979fb1b, 0xd1310ba6, 0x98dfb5ac, 0x2ffd72db, 0xd01adfb7, 0xb8e1afed, 0x6a267e96,
    0xba7c9045, 0xf12c7f99, 0x24a19947, 0xb3916cf7, 0x0801f2e2, 0x858efc16, 0x636920d8, 0x71574e69,
    0xa458fea3, 0xf4933d7e, 0x0d95748f, 0x728eb658, 0x718bcd58, 0x82154aee, 0x7b54a41d, 0xc25a59b5,
];
const K3: [u32; 32] = [
    0x9c30d539, 0x2af26013, 0xc5d1b023, 0x286085f0, 0xca417918, 0xb8db38ef, 0x8e79dcb0, 0x603a180e,
    0x6c9e0e8b, 0xb01e8a3e, 0xd71577c1, 0xbd314b27, 0x78af2fda, 0x55605c60, 0xe65525f3, 0xaa55ab94,
    0x57489862, 0x63e81440, 0x55ca396a, 0x2aab10b6, 0xb4cc5c34, 0x1141e8ce, 0xa15486af, 0x7c72e993,
    0xb3ee1411, 0x636fbc2a, 0x2ba9c55d, 0x741831f6, 0xce5c3e16, 0x9b87931e, 0xafd6ba33, 0x6c24cf5c,
];
const K4: [u32; 32] = [
    0x7a325381, 0x28958677, 0x3b8f4898, 0x6b4bb9af, 0xc4bfe81b, 0x66282193, 0x61d809cc, 0xfb21a991,
    0x487cac60, 0x5dec8032, 0xef845d5d, 0xe98575b1, 0xdc262302, 0xeb651b88, 0x23893e81, 0xd396acc5,
    0x0f6d6ff3, 0x83f44239, 0x2e0b4482, 0xa4842004, 0x69c8f04a, 0x9e1f9b5e, 0x21c66842, 0xf6e96c9a,
    0x670c9c61, 0xabd388f0, 0x6a51a0d2, 0xd8542f68, 0x960fa728, 0xab5133a3, 0x6eef0b6c, 0x137a3be4,
];
const K5: [u32; 32] = [
    0xba3bf050, 0x7efb2a98, 0xa1f1651d, 0x39af0176, 0x66ca593e, 0x82430e88, 0x8cee8619, 0x456f9fb4,
    0x7d84a5c3, 0x3b8b5ebe, 0xe06f75d8, 0x85c12073, 0x401a449f, 0x56c16aa6, 0x4ed3aa62, 0x363f7706,
    0x1bfedf72, 0x429b023d, 0x37d0d724, 0xd00a1248, 0xdb0fead3, 0x49f1c09b, 0x075372c9, 0x80991b7b,
    0x25d479d8, 0xf6e8def7, 0xe3fe501a, 0xb6794c3b, 0x976ce0bd, 0x04c006ba, 0xc1a94fb6, 0x409f60c4,
];
const I2: [i16; 32] = [
    5, 14, 26, 18, 11, 28, 7, 16, 0, 23, 20, 22, 1, 10, 4, 8,
    30, 3, 21, 9, 17, 24, 29, 6, 19, 12, 15, 13, 2, 25, 31, 27,
];
const I3: [i16; 32] = [
    19, 9, 4, 20, 28, 17, 8, 22, 29, 14, 25, 12, 24, 30, 16, 26,
    31, 15, 7, 3, 1, 0, 18, 27, 13, 6, 21, 10, 23, 11, 5, 2,
];
const I4: [i16; 32] = [
    24, 4, 0, 14, 2, 7, 28, 23, 26, 6, 30, 20, 18, 25, 19, 3,
    22, 11, 31, 21, 8, 27, 12, 9, 1, 29, 5, 15, 17, 10, 16, 13,
];
const I5: [i16; 32] = [
    27, 3, 21, 26, 17, 11, 20, 29, 19, 0, 12, 7, 13, 8, 31, 10,
    5, 9, 14, 30, 18, 6, 28, 24, 2, 23, 16, 22, 4, 1, 25, 15,
];
const M0: [i16; 32] = [
    0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1,
    0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1,
];
const M1: [i16; 32] = [
    1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2,
    1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2,
];
const M2: [i16; 32] = [
    2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3,
    2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3,
];
const M3: [i16; 32] = [
    3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4,
    3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4,
];
const M4: [i16; 32] = [
    4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5,
    4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5,
];
const M5: [i16; 32] = [
    5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6,
    5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6,
];
const M6: [i16; 32] = [
    6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7,
    6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 7,
];
const M7: [i16; 32] = [
    7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0,
    7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0,
];

/// Preserve the layout used by PHP hash contexts: state words,
/// the split bit count, the 128-byte partial-block buffer, the
/// pass count, the output size in bits, and the transform
/// function pointer slot (kept for layout; dispatch is by the
/// pass count and the pointer is never called from safe code).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HavalContext {
    pub state: [u32; 8],
    pub count: [u32; 2],
    pub buffer: [u8; 128],
    pub passes: i8,
    pub output: i16,
    pub transform: Option<unsafe extern "C" fn(*mut u32, *const u8)>,
}

impl HavalContext {
    pub fn new(passes: i8, output: i16) -> Self {
        Self {
            state: D0,
            count: [0; 2],
            buffer: [0; 128],
            passes,
            output,
            transform: None,
        }
    }

    pub fn update(&mut self, mut input: &[u8]) {
        let index = ((self.count[0] >> 3) & 0x7f) as usize;
        let bits = (input.len() as u32) << 3;
        self.count[0] = self.count[0].wrapping_add(bits);
        if self.count[0] < bits {
            self.count[1] = self.count[1].wrapping_add(1);
        }
        self.count[1] = self.count[1].wrapping_add((input.len() >> 29) as u32);

        let part_len = 128 - index;
        if input.len() >= part_len {
            self.buffer[index..].copy_from_slice(&input[..part_len]);
            let block = self.buffer;
            self.transform(&block);
            input = &input[part_len..];
            let (blocks, tail) = input.as_chunks::<128>();
            for block in blocks {
                self.transform(block);
            }
            self.buffer[..tail.len()].copy_from_slice(tail);
        } else {
            self.buffer[index..index + input.len()].copy_from_slice(input);
        }
    }

    /// Finalize into `digest` (output/8 bytes) and clear the
    /// context, matching the C Final functions.
    pub fn finalize_and_clear(&mut self, digest: &mut [u8]) {
        // Length trailer: version/passes/output byte, output
        // high byte, then the 64-bit little-endian bit count.
        let mut bits = [0u8; 10];
        bits[0] = (1 & 0x7)
            | ((self.passes as u8 & 0x7) << 3)
            | (((self.output as u16 & 0x3) as u8) << 6);
        bits[1] = (self.output >> 2) as u8;
        bits[2..6].copy_from_slice(&self.count[0].to_le_bytes());
        bits[6..10].copy_from_slice(&self.count[1].to_le_bytes());
        let index = ((self.count[0] >> 3) & 0x7f) as usize;
        let pad_len = if index < 118 { 118 - index } else { 246 - index };
        let mut padding = [0u8; 128];
        padding[0] = 1;
        self.update(&padding[..pad_len]);
        self.update(&bits);

        let mut state = self.state;
        match self.output {
            128 => {
                state[3] = state[3].wrapping_add( (state[7] & 0xff000000 | state[6] & 0xff0000 | state[5] & 0xff00 | state[4] & 0xff), );
                state[2] = state[2].wrapping_add( ((state[7] & 0xff0000 | state[6] & 0xff00 | state[5] & 0xff) << 8 as ::core::ffi::c_int | (state[4] & 0xff000000) >> 24 as ::core::ffi::c_int), );
                state[1] = state[1].wrapping_add( ((state[7] & 0xff00 | state[6] & 0xff) << 16 as ::core::ffi::c_int | (state[5] & 0xff000000 | state[4] & 0xff0000) >> 16 as ::core::ffi::c_int), );
                state[0] = state[0].wrapping_add( ((state[7] & 0xff) << 24 as ::core::ffi::c_int | (state[6] & 0xff000000 | state[5] & 0xff0000 | state[4] & 0xff00) >> 8 as ::core::ffi::c_int), );
            }
            160 => {
                state[4] = state[4].wrapping_add( ((state[7] & 0xfe000000 | state[6] & 0x1f80000 | state[5] & 0x7f000) >> 12 as ::core::ffi::c_int), );
                state[3] = state[3].wrapping_add( (state[7] & 0x1f80000 | state[6] & 0x7f000 | state[5] & 0xfc0) >> 6 as ::core::ffi::c_int, );
                state[2] = state[2].wrapping_add( state[7] & 0x7f000 | state[6] & 0xfc0 | state[5] & 0x3f, );
                state[1] = state[1].wrapping_add( ((state[7] & 0xfc0 | state[6] & 0x3f | state[5] & 0xfe000000) >> 25 as ::core::ffi::c_int | (state[7] & 0xfc0 | state[6] & 0x3f | state[5] & 0xfe000000) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int), );
                state[0] = state[0].wrapping_add( ((state[7] & 0x3f | state[6] & 0xfe000000 | state[5] & 0x1f80000) >> 19 as ::core::ffi::c_int | (state[7] & 0x3f | state[6] & 0xfe000000 | state[5] & 0x1f80000) << 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int), );
            }
            192 => {
                state[5] = state[5].wrapping_add( ((state[7] & 0xfc000000 | state[6] & 0x3e00000) >> 21 as ::core::ffi::c_int), );
                state[4] = state[4].wrapping_add( (state[7] & 0x3e00000 | state[6] & 0x1f0000) >> 16 as ::core::ffi::c_int, );
                state[3] = state[3].wrapping_add( (state[7] & 0x1f0000 | state[6] & 0xfc00) >> 10 as ::core::ffi::c_int, );
                state[2] = state[2].wrapping_add( (state[7] & 0xfc00 | state[6] & 0x3e0) >> 5 as ::core::ffi::c_int, );
                state[1] = state[1].wrapping_add( state[7] & 0x3e0 | state[6] & 0x1f, );
                state[0] = state[0].wrapping_add( ((state[7] & 0x1f | state[6] & 0xfc000000) >> 26 as ::core::ffi::c_int | (state[7] & 0x1f | state[6] & 0xfc000000) << 32 as ::core::ffi::c_int - 26 as ::core::ffi::c_int), );
            }
            224 => {
                state[6] = state[6].wrapping_add(state[7] & 0xf);
                state[5] = state[5].wrapping_add((state[7] >> 4) & 0x1f);
                state[4] = state[4].wrapping_add((state[7] >> 9) & 0xf);
                state[3] = state[3].wrapping_add((state[7] >> 13) & 0x1f);
                state[2] = state[2].wrapping_add((state[7] >> 18) & 0xf);
                state[1] = state[1].wrapping_add((state[7] >> 22) & 0x1f);
                state[0] = state[0].wrapping_add((state[7] >> 27) & 0x1f);
            }
            _ => {}
        }
        for (out, word) in digest.chunks_exact_mut(4).zip(state) {
            out.copy_from_slice(&word.to_le_bytes());
        }
        *self = Self {
            state: [0; 8],
            count: [0; 2],
            buffer: [0; 128],
            passes: 0,
            output: 0,
            transform: None,
        };
    }

    fn transform(&mut self, block: &[u8; 128]) {
        let mut x = [0u32; 32];
        for (word, bytes) in x.iter_mut().zip(block.chunks_exact(4)) {
            *word = u32::from_le_bytes(bytes.try_into().unwrap());
        }
        let m: [&[i16; 32]; 8] = [&M0, &M1, &M2, &M3, &M4, &M5, &M6, &M7];
        let mut e = self.state;
        for pass in 1..=self.passes {
            for i in 0..32 {
                let f = match (self.passes, pass) {
                    (3, 1) => e[m[2][i] as usize] & e[m[3][i] as usize] ^ e[m[6][i] as usize] & e[m[0][i] as usize] ^ e[m[5][i] as usize] & e[m[1][i] as usize] ^ e[m[4][i] as usize] & e[m[2][i] as usize] ^ e[m[4][i] as usize],
                    (3, 2) => e[m[3][i] as usize] & e[m[5][i] as usize] & e[m[0][i] as usize] ^ e[m[5][i] as usize] & e[m[1][i] as usize] & e[m[2][i] as usize] ^ e[m[3][i] as usize] & e[m[5][i] as usize] ^ e[m[3][i] as usize] & e[m[1][i] as usize] ^ e[m[5][i] as usize] & e[m[4][i] as usize] ^ e[m[0][i] as usize] & e[m[2][i] as usize] ^ e[m[1][i] as usize] & e[m[2][i] as usize] ^ e[m[6][i] as usize] & e[m[5][i] as usize] ^ e[m[6][i] as usize],
                    (3, 3) => e[m[5][i] as usize] & e[m[4][i] as usize] & e[m[3][i] as usize] ^ e[m[5][i] as usize] & e[m[2][i] as usize] ^ e[m[4][i] as usize] & e[m[1][i] as usize] ^ e[m[3][i] as usize] & e[m[6][i] as usize] ^ e[m[0][i] as usize] & e[m[3][i] as usize] ^ e[m[0][i] as usize],
                    (4, 1) => e[m[3][i] as usize] & e[m[1][i] as usize] ^ e[m[5][i] as usize] & e[m[6][i] as usize] ^ e[m[4][i] as usize] & e[m[2][i] as usize] ^ e[m[0][i] as usize] & e[m[3][i] as usize] ^ e[m[0][i] as usize],
                    (4, 2) => e[m[6][i] as usize] & e[m[1][i] as usize] & e[m[0][i] as usize] ^ e[m[1][i] as usize] & e[m[2][i] as usize] & e[m[5][i] as usize] ^ e[m[6][i] as usize] & e[m[1][i] as usize] ^ e[m[6][i] as usize] & e[m[2][i] as usize] ^ e[m[1][i] as usize] & e[m[3][i] as usize] ^ e[m[0][i] as usize] & e[m[5][i] as usize] ^ e[m[2][i] as usize] & e[m[5][i] as usize] ^ e[m[4][i] as usize] & e[m[1][i] as usize] ^ e[m[4][i] as usize],
                    (4, 3) => e[m[2][i] as usize] & e[m[0][i] as usize] & e[m[6][i] as usize] ^ e[m[2][i] as usize] & e[m[3][i] as usize] ^ e[m[0][i] as usize] & e[m[4][i] as usize] ^ e[m[6][i] as usize] & e[m[1][i] as usize] ^ e[m[5][i] as usize] & e[m[6][i] as usize] ^ e[m[5][i] as usize],
                    (4, 4) => e[m[1][i] as usize] & e[m[2][i] as usize] & e[m[5][i] as usize] ^ e[m[2][i] as usize] & e[m[0][i] as usize] & e[m[4][i] as usize] ^ e[m[5][i] as usize] & e[m[0][i] as usize] & e[m[6][i] as usize] ^ e[m[1][i] as usize] & e[m[0][i] as usize] ^ e[m[2][i] as usize] & e[m[6][i] as usize] ^ e[m[5][i] as usize] & e[m[0][i] as usize] ^ e[m[5][i] as usize] & e[m[4][i] as usize] ^ e[m[5][i] as usize] & e[m[6][i] as usize] ^ e[m[0][i] as usize] & e[m[4][i] as usize] ^ e[m[0][i] as usize] & e[m[6][i] as usize] ^ e[m[3][i] as usize] & e[m[0][i] as usize] ^ e[m[3][i] as usize],
                    (5, 1) => e[m[2][i] as usize] & e[m[1][i] as usize] ^ e[m[5][i] as usize] & e[m[4][i] as usize] ^ e[m[0][i] as usize] & e[m[3][i] as usize] ^ e[m[6][i] as usize] & e[m[2][i] as usize] ^ e[m[6][i] as usize],
                    (5, 2) => e[m[4][i] as usize] & e[m[3][i] as usize] & e[m[0][i] as usize] ^ e[m[3][i] as usize] & e[m[1][i] as usize] & e[m[2][i] as usize] ^ e[m[4][i] as usize] & e[m[3][i] as usize] ^ e[m[4][i] as usize] & e[m[1][i] as usize] ^ e[m[3][i] as usize] & e[m[6][i] as usize] ^ e[m[0][i] as usize] & e[m[2][i] as usize] ^ e[m[1][i] as usize] & e[m[2][i] as usize] ^ e[m[5][i] as usize] & e[m[3][i] as usize] ^ e[m[5][i] as usize],
                    (5, 3) => e[m[1][i] as usize] & e[m[3][i] as usize] & e[m[4][i] as usize] ^ e[m[1][i] as usize] & e[m[0][i] as usize] ^ e[m[3][i] as usize] & e[m[6][i] as usize] ^ e[m[4][i] as usize] & e[m[2][i] as usize] ^ e[m[5][i] as usize] & e[m[4][i] as usize] ^ e[m[5][i] as usize],
                    (5, 4) => e[m[4][i] as usize] & e[m[0][i] as usize] & e[m[2][i] as usize] ^ e[m[0][i] as usize] & e[m[3][i] as usize] & e[m[5][i] as usize] ^ e[m[2][i] as usize] & e[m[3][i] as usize] & e[m[1][i] as usize] ^ e[m[4][i] as usize] & e[m[3][i] as usize] ^ e[m[0][i] as usize] & e[m[1][i] as usize] ^ e[m[2][i] as usize] & e[m[3][i] as usize] ^ e[m[2][i] as usize] & e[m[5][i] as usize] ^ e[m[2][i] as usize] & e[m[1][i] as usize] ^ e[m[3][i] as usize] & e[m[5][i] as usize] ^ e[m[3][i] as usize] & e[m[1][i] as usize] ^ e[m[6][i] as usize] & e[m[3][i] as usize] ^ e[m[6][i] as usize],
                    (5, 5) => e[m[3][i] as usize] & e[m[0][i] as usize] ^ e[m[4][i] as usize] & e[m[5][i] as usize] ^ e[m[6][i] as usize] & e[m[2][i] as usize] ^ e[m[1][i] as usize] & e[m[3][i] as usize] & e[m[4][i] as usize] & e[m[6][i] as usize] ^ e[m[1][i] as usize] & e[m[5][i] as usize] ^ e[m[1][i] as usize],
                    _ => unreachable!(),
                };
                let mut v = f.rotate_right(7)
                    .wrapping_add(e[m[7][i] as usize].rotate_right(11));
                v = v.wrapping_add(match pass {
                    1 => x[i],
                    2 => x[I2[i] as usize].wrapping_add(K2[i]),
                    3 => x[I3[i] as usize].wrapping_add(K3[i]),
                    4 => x[I4[i] as usize].wrapping_add(K4[i]),
                    _ => x[I5[i] as usize].wrapping_add(K5[i]),
                });
                e[7 - i % 8] = v;
            }
        }
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add(e[i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn digest(passes: i8, output: i16, input: &[u8]) -> String {
        let mut ctx = HavalContext::new(passes, output);
        ctx.update(input);
        let mut out = vec![0u8; (output / 8) as usize];
        ctx.finalize_and_clear(&mut out);
        hex(&out)
    }

    #[test]
    fn oracle_vectors() {
        // Measured on the C oracle (php-src sapi/cli) 2026-12-22.
        assert_eq!(digest(3, 128, b""), "c68f39913f901f3ddf44c707357a7d70");
        assert_eq!(digest(3, 128, b"abc"), "9e40ed883fb63e985d299b40cda2b8f2");
        assert_eq!(digest(3, 128, &[b'a'; 55]), "5cf4289eadc00664049fa827d46359b7");
        assert_eq!(digest(3, 128, &[b'a'; 64]), "fd3c1558d0147d509ac4bb78378b5f33");
        assert_eq!(
            digest(5, 256, b""),
            "be417bb4dd5cfb76c7126f4f8eeb1553a449039307b1a3cd451dbfdc0fbbe330"
        );
        assert_eq!(
            digest(5, 256, &b"0123456789".repeat(100)),
            "91986644e17f494126a7adcd1741768bf5fc610a85c8d92e56bf4b3cfb54329f"
        );
        assert_eq!(digest(3, 160, b""), "d353c3ae22a25401d257643836d7231a9a95f953");
        assert_eq!(digest(3, 160, b"abc"), "b21e876c4d391e2a897661149d83576b5530a089");
        assert_eq!(digest(5, 192, b""), "4839d0626f95935e17ee2fc4509387bbe2cc46cb382ffe85");
        assert_eq!(digest(5, 192, b"abc"), "d12091104555b00119a8d07808a3380bf9e60018915b9025");
        assert_eq!(digest(4, 224, b""), "3e56243275b3b81561750550e36fcd676ad2f5dd9e15f2e89e6ed78e");
        assert_eq!(
            digest(4, 224, &b"0123456789".repeat(100)),
            "f33c394ee2ed7d0392dd3fde5e0e3fff447652e7def10282ed686749"
        );
    }

    #[test]
    fn chunked_updates_match_one_shot() {
        let input: Vec<u8> = (0..5000u32).map(|i| (i * 31 % 251) as u8).collect();
        for passes in [3, 4, 5] {
            for output in [128, 160, 192, 224, 256] {
                let mut ctx = HavalContext::new(passes, output);
                for chunk in input.chunks(17) {
                    ctx.update(chunk);
                }
                let mut out = vec![0u8; (output / 8) as usize];
                ctx.finalize_and_clear(&mut out);
                assert_eq!(hex(&out), digest(passes, output, &input));
            }
        }
    }
}
