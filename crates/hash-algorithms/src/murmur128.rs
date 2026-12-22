//! MurmurHash3 128-bit streaming kernels (x86 4x32 and x64 2x64
//! variants), faithful safe port of php-src ext/hash/murmur/PMurHash128.c.
//!
//! State is the caller-owned `h` lanes plus `carry` lanes; the low
//! nibble of the last carry lane holds the number of buffered tail
//! bytes (0..=15), exactly as in the C original, so serialized
//! contexts stay byte-compatible.

const C1: u32 = 0x239b_961b;
const C2: u32 = 0xab0e_9789;
const C3: u32 = 0x38b3_4ae5;
const C4: u32 = 0xa1e3_8b93;
const C1L: u64 = 0x87c3_7b91_1142_53d5;
const C2L: u64 = 0x4cf5_ad43_2745_937f;

fn fmix32(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

fn fmix64(mut k: u64) -> u64 {
    k ^= k >> 33;
    k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
    k ^= k >> 33;
    k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    k ^= k >> 33;
    k
}

fn mix_x86(h: &mut [u32; 4], k: &mut [u32; 4]) {
    k[0] = k[0].wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
    h[0] ^= k[0];
    h[0] = h[0].rotate_left(19).wrapping_add(h[1]);
    h[0] = h[0].wrapping_mul(5).wrapping_add(0x561c_cd1b);
    k[1] = k[1].wrapping_mul(C2).rotate_left(16).wrapping_mul(C3);
    h[1] ^= k[1];
    h[1] = h[1].rotate_left(17).wrapping_add(h[2]);
    h[1] = h[1].wrapping_mul(5).wrapping_add(0x0bca_a747);
    k[2] = k[2].wrapping_mul(C3).rotate_left(17).wrapping_mul(C4);
    h[2] ^= k[2];
    h[2] = h[2].rotate_left(15).wrapping_add(h[3]);
    h[2] = h[2].wrapping_mul(5).wrapping_add(0x96cd_1c35);
    k[3] = k[3].wrapping_mul(C4).rotate_left(18).wrapping_mul(C1);
    h[3] ^= k[3];
    h[3] = h[3].rotate_left(13).wrapping_add(h[0]);
    h[3] = h[3].wrapping_mul(5).wrapping_add(0x32ac_3b17);
}

/// Feed one tail byte into the carry lanes; mixes a full block when
/// the 16th byte arrives. Returns the new buffered byte count.
fn feed_x86(h: &mut [u32; 4], k: &mut [u32; 4], mut n: usize, byte: u8) -> usize {
    let lane = n / 4;
    k[lane] = (k[lane] >> 8) | ((byte as u32) << 24);
    n += 1;
    if n == 16 {
        mix_x86(h, k);
        n = 0;
    }
    n
}

pub fn process_x86(h: &mut [u32; 4], carry: &mut [u32; 4], key: &[u8]) {
    let mut k = *carry;
    let mut n = (k[3] & 15) as usize;
    let mut input = key;
    // Complete a partially buffered block first, if possible.
    let need = (16 - n) & 15;
    if need != 0 && need <= input.len() {
        for &byte in &input[..need] {
            n = feed_x86(h, &mut k, n, byte);
        }
        input = &input[need..];
    }
    // Whole 16-byte blocks (little-endian lanes, as getblock32).
    let blocks = input.len() / 16;
    for block in 0..blocks {
        let chunk = &input[block * 16..block * 16 + 16];
        for lane in 0..4 {
            k[lane] = u32::from_le_bytes([
                chunk[lane * 4],
                chunk[lane * 4 + 1],
                chunk[lane * 4 + 2],
                chunk[lane * 4 + 3],
            ]);
        }
        mix_x86(h, &mut k);
    }
    // Tail bytes into the carry.
    for &byte in &input[blocks * 16..] {
        n = feed_x86(h, &mut k, n, byte);
    }
    *carry = k;
    carry[3] = (carry[3] & !0xff) | n as u32;
}

pub fn result_x86(h: &[u32; 4], carry: &[u32; 4], total_length: u32) -> [u32; 4] {
    let [mut h1, mut h2, mut h3, mut h4] = *h;
    let n = (carry[3] & 15) as usize;
    if n >= 13 {
        let mut k4 = carry[3] >> ((16 - n) * 8);
        k4 = k4.wrapping_mul(C4).rotate_left(18).wrapping_mul(C1);
        h4 ^= k4;
    }
    if n >= 9 {
        let mut k3 = if n >= 13 {
            carry[2]
        } else {
            carry[2] >> ((12 - n) * 8)
        };
        k3 = k3.wrapping_mul(C3).rotate_left(17).wrapping_mul(C4);
        h3 ^= k3;
    }
    if n >= 5 {
        let mut k2 = if n >= 9 {
            carry[1]
        } else {
            carry[1] >> ((8 - n) * 8)
        };
        k2 = k2.wrapping_mul(C2).rotate_left(16).wrapping_mul(C3);
        h2 ^= k2;
    }
    if n >= 1 {
        let mut k1 = if n >= 5 {
            carry[0]
        } else {
            carry[0] >> ((4 - n) * 8)
        };
        k1 = k1.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        h1 ^= k1;
    }
    h1 ^= total_length;
    h2 ^= total_length;
    h3 ^= total_length;
    h4 ^= total_length;
    h1 = h1.wrapping_add(h2).wrapping_add(h3).wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);
    h1 = fmix32(h1);
    h2 = fmix32(h2);
    h3 = fmix32(h3);
    h4 = fmix32(h4);
    h1 = h1.wrapping_add(h2).wrapping_add(h3).wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);
    [h1, h2, h3, h4]
}

fn mix_x64(h: &mut [u64; 2], k: &mut [u64; 2]) {
    k[0] = k[0].wrapping_mul(C1L).rotate_left(31).wrapping_mul(C2L);
    h[0] ^= k[0];
    h[0] = h[0].rotate_left(27).wrapping_add(h[1]);
    h[0] = h[0].wrapping_mul(5).wrapping_add(0x52dc_e729);
    k[1] = k[1].wrapping_mul(C2L).rotate_left(33).wrapping_mul(C1L);
    h[1] ^= k[1];
    h[1] = h[1].rotate_left(31).wrapping_add(h[0]);
    h[1] = h[1].wrapping_mul(5).wrapping_add(0x3849_5ab5);
}

fn feed_x64(h: &mut [u64; 2], k: &mut [u64; 2], mut n: usize, byte: u8) -> usize {
    let lane = n / 8;
    k[lane] = (k[lane] >> 8) | ((byte as u64) << 56);
    n += 1;
    if n == 16 {
        mix_x64(h, k);
        n = 0;
    }
    n
}

pub fn process_x64(h: &mut [u64; 2], carry: &mut [u64; 2], key: &[u8]) {
    let mut k = *carry;
    let mut n = (k[1] & 15) as usize;
    let mut input = key;
    let need = (16 - n) & 15;
    if need != 0 && need <= input.len() {
        for &byte in &input[..need] {
            n = feed_x64(h, &mut k, n, byte);
        }
        input = &input[need..];
    }
    let blocks = input.len() / 16;
    for block in 0..blocks {
        let chunk = &input[block * 16..block * 16 + 16];
        for lane in 0..2 {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&chunk[lane * 8..lane * 8 + 8]);
            k[lane] = u64::from_le_bytes(bytes);
        }
        mix_x64(h, &mut k);
    }
    for &byte in &input[blocks * 16..] {
        n = feed_x64(h, &mut k, n, byte);
    }
    *carry = k;
    carry[1] = (carry[1] & !0xff) | n as u64;
}

pub fn result_x64(h: &[u64; 2], carry: &[u64; 2], total_length: u32) -> [u64; 2] {
    let [mut h1, mut h2] = *h;
    let n = (carry[1] & 15) as usize;
    if n != 0 {
        let mut k1 = carry[0];
        if n > 8 {
            let mut k2 = carry[1] >> ((16 - n) * 8);
            k2 = k2.wrapping_mul(C2L).rotate_left(33).wrapping_mul(C1L);
            h2 ^= k2;
        } else {
            k1 >>= (8 - n) * 8;
        }
        k1 = k1.wrapping_mul(C1L).rotate_left(31).wrapping_mul(C2L);
        h1 ^= k1;
    }
    h1 ^= total_length as u64;
    h2 ^= total_length as u64;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix64(h1);
    h2 = fmix64(h2);
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    [h1, h2]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest_x86(seed: u32, parts: &[&[u8]]) -> [u32; 4] {
        let mut h = [seed; 4];
        let mut carry = [0u32; 4];
        let mut total = 0u32;
        for part in parts {
            process_x86(&mut h, &mut carry, part);
            total += part.len() as u32;
        }
        result_x86(&h, &carry, total)
    }

    fn digest_x64(seed: u32, parts: &[&[u8]]) -> [u64; 2] {
        let mut h = [seed as u64; 2];
        let mut carry = [0u64; 2];
        let mut total = 0u32;
        for part in parts {
            process_x64(&mut h, &mut carry, part);
            total += part.len() as u32;
        }
        result_x64(&h, &carry, total)
    }

    #[test]
    fn x86_known_vectors() {
        // Oracle: hash('murmur3c', ...) lanes in big-endian hex order.
        assert_eq!(digest_x86(0, &[b""]), [0, 0, 0, 0]);
        assert_eq!(
            digest_x86(0, &[b"abc"]),
            [0x75cd_c6d1, 0xa2b0_06a5, 0xa2b0_06a5, 0xa2b0_06a5]
        );
        assert_eq!(
            digest_x86(42, &[b"abc"]),
            [0x5bcf_0fbe, 0x8741_bbe9, 0x8741_bbe9, 0x8741_bbe9]
        );
    }

    #[test]
    fn x64_known_vectors() {
        assert_eq!(digest_x64(0, &[b""]), [0, 0]);
        assert_eq!(
            digest_x64(0, &[b"abc"]),
            [0xb496_3f3f_3fad_7867, 0x3ba2_7441_26ca_2d52]
        );
        assert_eq!(
            digest_x64(42, &[b"abc"]),
            [0x0d85_089f_b3cf_f7d6, 0x7510_712b_4235_3d30]
        );
    }

    #[test]
    fn streaming_split_equivalence() {
        let data: Vec<u8> = (0..500u32).map(|i| (i * 37 + 11) as u8).collect();
        for split in [1usize, 7, 15, 16, 17, 100, 499] {
            assert_eq!(
                digest_x86(7, &[&data]),
                digest_x86(7, &[&data[..split], &data[split..]])
            );
            assert_eq!(
                digest_x64(7, &[&data]),
                digest_x64(7, &[&data[..split], &data[split..]])
            );
        }
    }
}
