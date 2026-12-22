//! XXH32 streaming hash (xxHash), safe implementation.
//! The state layout matches PHP's XXH32_state_t exactly so the
//! hash context serialize spec keeps working unchanged.

const PRIME32_1: u32 = 0x9E37_79B1;
const PRIME32_2: u32 = 0x85EB_CA77;
const PRIME32_3: u32 = 0xC2B2_AE3D;
const PRIME32_4: u32 = 0x27D4_EB2F;
const PRIME32_5: u32 = 0x1656_67B1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Xxh32State {
    pub total_len_32: u32,
    pub large_len: u32,
    pub v: [u32; 4],
    pub mem32: [u32; 4],
    pub memsize: u32,
    pub reserved: u32,
}

fn round(acc: u32, input: u32) -> u32 {
    acc.wrapping_add(input.wrapping_mul(PRIME32_2))
        .rotate_left(13)
        .wrapping_mul(PRIME32_1)
}

impl Xxh32State {
    pub const fn new() -> Self {
        Self {
            total_len_32: 0,
            large_len: 0,
            v: [0; 4],
            mem32: [0; 4],
            memsize: 0,
            reserved: 0,
        }
    }

    /// XXH32_reset: the trailing `reserved` field is preserved,
    /// matching the C memcpy of size-4.
    pub fn reset(&mut self, seed: u32) {
        self.total_len_32 = 0;
        self.large_len = 0;
        self.v = [
            seed.wrapping_add(PRIME32_1).wrapping_add(PRIME32_2),
            seed.wrapping_add(PRIME32_2),
            seed,
            seed.wrapping_sub(PRIME32_1),
        ];
        self.mem32 = [0; 4];
        self.memsize = 0;
    }

    fn buffer(&self) -> [u8; 16] {
        let mut out = [0u8; 16];
        for (i, lane) in self.mem32.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&lane.to_ne_bytes());
        }
        out
    }

    fn store_buffer(&mut self, buf: &[u8; 16]) {
        for (i, lane) in self.mem32.iter_mut().enumerate() {
            *lane = u32::from_ne_bytes(buf[i * 4..i * 4 + 4].try_into().unwrap());
        }
    }

    pub fn update(&mut self, mut input: &[u8]) {
        self.total_len_32 = self.total_len_32.wrapping_add(input.len() as u32);
        if input.len() >= 16 || self.total_len_32 >= 16 {
            self.large_len = 1;
        }
        let memsize = self.memsize as usize;
        if memsize + input.len() < 16 {
            let mut buf = self.buffer();
            buf[memsize..memsize + input.len()].copy_from_slice(input);
            self.store_buffer(&buf);
            self.memsize += input.len() as u32;
            return;
        }
        if memsize != 0 {
            let mut buf = self.buffer();
            buf[memsize..16].copy_from_slice(&input[..16 - memsize]);
            for i in 0..4 {
                let lane = u32::from_le_bytes(buf[i * 4..i * 4 + 4].try_into().unwrap());
                self.v[i] = round(self.v[i], lane);
            }
            input = &input[16 - memsize..];
            self.memsize = 0;
        }
        let (stripes, tail) = input.as_chunks::<16>();
        for stripe in stripes {
            for i in 0..4 {
                let lane = u32::from_le_bytes(stripe[i * 4..i * 4 + 4].try_into().unwrap());
                self.v[i] = round(self.v[i], lane);
            }
        }
        if !tail.is_empty() {
            let mut buf = self.buffer();
            buf[..tail.len()].copy_from_slice(tail);
            self.store_buffer(&buf);
            self.memsize = tail.len() as u32;
        }
    }

    pub fn digest(&self) -> u32 {
        let mut h = if self.large_len != 0 {
            self.v[0]
                .rotate_left(1)
                .wrapping_add(self.v[1].rotate_left(7))
                .wrapping_add(self.v[2].rotate_left(12))
                .wrapping_add(self.v[3].rotate_left(18))
        } else {
            self.v[2].wrapping_add(PRIME32_5)
        };
        h = h.wrapping_add(self.total_len_32);
        let buf = self.buffer();
        let rest = &buf[..self.memsize as usize];
        let (chunks, tail) = rest.as_chunks::<4>();
        for chunk in chunks {
            h = h
                .wrapping_add(u32::from_le_bytes(*chunk).wrapping_mul(PRIME32_3))
                .rotate_left(17)
                .wrapping_mul(PRIME32_4);
        }
        for &byte in tail {
            h = h
                .wrapping_add((byte as u32).wrapping_mul(PRIME32_5))
                .rotate_left(11)
                .wrapping_mul(PRIME32_1);
        }
        h ^= h >> 15;
        h = h.wrapping_mul(PRIME32_2);
        h ^= h >> 13;
        h = h.wrapping_mul(PRIME32_3);
        h ^= h >> 16;
        h
    }
}

impl Default for Xxh32State {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(seed: u32, parts: &[&[u8]]) -> u32 {
        let mut state = Xxh32State::new();
        state.reset(seed);
        for part in parts {
            state.update(part);
        }
        state.digest()
    }

    #[test]
    fn known_vectors() {
        // Measured on the C oracle via hash('xxh32', ...).
        assert_eq!(hash(0, &[b""]), 0x02cc_5d05);
        assert_eq!(hash(0, &[b"a"]), 0x550d_7456);
        assert_eq!(hash(0, &[b"abc"]), 0x32d1_53ff);
        assert_eq!(hash(0, &[b"hello world"]), 0xcebb_6622);
        assert_eq!(hash(0, &[&[b'x'; 100]]), 0x4bd3_0d3a);
        assert_eq!(hash(42, &[b"abc"]), 0x0147_abfe);
    }

    #[test]
    fn streaming_matches_one_shot() {
        let data: Vec<u8> = (0..200u8).collect();
        let one = hash(7, &[&data]);
        for split in [1usize, 15, 16, 17, 31, 64, 199] {
            assert_eq!(hash(7, &[&data[..split], &data[split..]]), one, "split {split}");
        }
    }
}
