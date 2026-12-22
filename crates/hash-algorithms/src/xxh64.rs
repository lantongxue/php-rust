//! XXH64 streaming hash (xxHash), safe implementation.
//! The state layout matches PHP's XXH64_state_t exactly so the
//! hash context serialize spec keeps working unchanged.

const PRIME64_1: u64 = 0x9E37_79B1_85EB_CA87;
const PRIME64_2: u64 = 0xC2B2_AE3D_27D4_EB4F;
const PRIME64_3: u64 = 0x1656_67B1_9E37_79F9;
const PRIME64_4: u64 = 0x85EB_CA77_C2B2_AE63;
const PRIME64_5: u64 = 0x27D4_EB2F_1656_67C5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Xxh64State {
    pub total_len: u64,
    pub v: [u64; 4],
    pub mem64: [u64; 4],
    pub memsize: u32,
    pub reserved32: u32,
    pub reserved64: u64,
}

fn round(acc: u64, input: u64) -> u64 {
    acc.wrapping_add(input.wrapping_mul(PRIME64_2))
        .rotate_left(31)
        .wrapping_mul(PRIME64_1)
}

fn merge_round(acc: u64, val: u64) -> u64 {
    let acc = acc ^ round(0, val);
    acc.wrapping_mul(PRIME64_1).wrapping_add(PRIME64_4)
}

impl Xxh64State {
    pub const fn new() -> Self {
        Self {
            total_len: 0,
            v: [0; 4],
            mem64: [0; 4],
            memsize: 0,
            reserved32: 0,
            reserved64: 0,
        }
    }

    /// XXH64_reset: the trailing `reserved64` field is preserved,
    /// matching the C memcpy of size-8.
    pub fn reset(&mut self, seed: u64) {
        self.total_len = 0;
        self.v = [
            seed.wrapping_add(PRIME64_1).wrapping_add(PRIME64_2),
            seed.wrapping_add(PRIME64_2),
            seed,
            seed.wrapping_sub(PRIME64_1),
        ];
        self.mem64 = [0; 4];
        self.memsize = 0;
        self.reserved32 = 0;
    }

    fn buffer(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for (i, lane) in self.mem64.iter().enumerate() {
            out[i * 8..i * 8 + 8].copy_from_slice(&lane.to_ne_bytes());
        }
        out
    }

    fn store_buffer(&mut self, buf: &[u8; 32]) {
        for (i, lane) in self.mem64.iter_mut().enumerate() {
            *lane = u64::from_ne_bytes(buf[i * 8..i * 8 + 8].try_into().unwrap());
        }
    }

    pub fn update(&mut self, mut input: &[u8]) {
        self.total_len = self.total_len.wrapping_add(input.len() as u64);
        let memsize = self.memsize as usize;
        if memsize + input.len() < 32 {
            let mut buf = self.buffer();
            buf[memsize..memsize + input.len()].copy_from_slice(input);
            self.store_buffer(&buf);
            self.memsize += input.len() as u32;
            return;
        }
        if memsize != 0 {
            let mut buf = self.buffer();
            buf[memsize..32].copy_from_slice(&input[..32 - memsize]);
            for i in 0..4 {
                let lane = u64::from_le_bytes(buf[i * 8..i * 8 + 8].try_into().unwrap());
                self.v[i] = round(self.v[i], lane);
            }
            input = &input[32 - memsize..];
            self.memsize = 0;
        }
        let (stripes, tail) = input.as_chunks::<32>();
        for stripe in stripes {
            for i in 0..4 {
                let lane = u64::from_le_bytes(stripe[i * 8..i * 8 + 8].try_into().unwrap());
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

    pub fn digest(&self) -> u64 {
        let mut h = if self.total_len >= 32 {
            let mut h = self.v[0]
                .rotate_left(1)
                .wrapping_add(self.v[1].rotate_left(7))
                .wrapping_add(self.v[2].rotate_left(12))
                .wrapping_add(self.v[3].rotate_left(18));
            for lane in self.v {
                h = merge_round(h, lane);
            }
            h
        } else {
            self.v[2].wrapping_add(PRIME64_5)
        };
        h = h.wrapping_add(self.total_len);
        let buf = self.buffer();
        let rest = &buf[..self.memsize as usize];
        let (chunks, tail) = rest.as_chunks::<8>();
        for chunk in chunks {
            let k = round(0, u64::from_le_bytes(*chunk));
            h ^= k;
            h = h.rotate_left(27).wrapping_mul(PRIME64_1).wrapping_add(PRIME64_4);
        }
        let (chunks4, tail) = tail.as_chunks::<4>();
        for chunk in chunks4 {
            h ^= (u32::from_le_bytes(*chunk) as u64).wrapping_mul(PRIME64_1);
            h = h.rotate_left(23).wrapping_mul(PRIME64_2).wrapping_add(PRIME64_3);
        }
        for &byte in tail {
            h ^= (byte as u64).wrapping_mul(PRIME64_5);
            h = h.rotate_left(11).wrapping_mul(PRIME64_1);
        }
        h ^= h >> 33;
        h = h.wrapping_mul(PRIME64_2);
        h ^= h >> 29;
        h = h.wrapping_mul(PRIME64_3);
        h ^= h >> 32;
        h
    }
}

impl Default for Xxh64State {
    fn default() -> Self {
        Self::new()
    }
}


/// XXH64_avalanche, also used by the XXH3 code paths.
#[inline]
pub fn avalanche64(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(PRIME64_2);
    h ^= h >> 29;
    h = h.wrapping_mul(PRIME64_3);
    h ^= h >> 32;
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(seed: u64, parts: &[&[u8]]) -> u64 {
        let mut state = Xxh64State::new();
        state.reset(seed);
        for part in parts {
            state.update(part);
        }
        state.digest()
    }

    #[test]
    fn known_vectors() {
        // Measured on the C oracle via hash('xxh64', ...).
        assert_eq!(hash(0, &[b""]), 0xef46_db37_51d8_e999);
        assert_eq!(hash(0, &[b"a"]), 0xd24e_c4f1_a98c_6e5b);
        assert_eq!(hash(0, &[b"abc"]), 0x44bc_2cf5_ad77_0999);
        assert_eq!(hash(0, &[b"hello world"]), 0x45ab_6734_b21e_6968);
        assert_eq!(hash(0, &[&[b'x'; 100]]), 0x92f0_de5a_88a3_c094);
        assert_eq!(hash(42, &[b"abc"]), 0x13c1_d910_7027_70e6);
    }

    #[test]
    fn streaming_matches_one_shot() {
        let data: Vec<u8> = (0..200u8).collect();
        let one = hash(7, &[&data]);
        for split in [1usize, 31, 32, 33, 63, 64, 199] {
            assert_eq!(hash(7, &[&data[..split], &data[split..]]), one, "split {split}");
        }
    }
}
