// Keccak-p[1600, 24], following the step ordering in FIPS 202.
// The separate adapter preserves PHP's existing complemented-lane layout.
const ROUND: [u64; 24] = [
    0x0000000000000001, 0x0000000000008082, 0x800000000000808a, 0x8000000080008000,
    0x000000000000808b, 0x0000000080000001, 0x8000000080008081, 0x8000000000008009,
    0x000000000000008a, 0x0000000000000088, 0x0000000080008009, 0x000000008000000a,
    0x000000008000808b, 0x800000000000008b, 0x8000000000008089, 0x8000000000008003,
    0x8000000000008002, 0x8000000000000080, 0x000000000000800a, 0x800000008000000a,
    0x8000000080008081, 0x8000000000008080, 0x0000000080000001, 0x8000000080008008,
];
const ROT: [u32; 25] = [
     0,  1, 62, 28, 27,
    36, 44,  6, 55, 20,
     3, 10, 43, 25, 39,
    41, 45, 15, 21,  8,
    18,  2, 61, 56, 14,
];

pub fn permute(lanes: &mut [u64; 25]) {
    permute_from(lanes, 0);
}

fn permute_from(lanes: &mut [u64; 25], first: usize) {
    for &rc in &ROUND[first..] {
        let columns: [u64; 5] = std::array::from_fn(|x| {
            lanes[x] ^ lanes[x + 5] ^ lanes[x + 10] ^ lanes[x + 15] ^ lanes[x + 20]
        });
        let theta: [u64; 5] = std::array::from_fn(|x| {
            columns[(x + 4) % 5] ^ columns[(x + 1) % 5].rotate_left(1)
        });
        let mut moved = [0; 25];
        for y in 0..5 {
            for x in 0..5 {
                let i = x + 5 * y;
                moved[y + 5 * ((2 * x + 3 * y) % 5)] =
                    (lanes[i] ^ theta[x]).rotate_left(ROT[i]);
            }
        }
        for y in 0..5 {
            for x in 0..5 {
                lanes[x + 5 * y] = moved[x + 5 * y]
                    ^ ((!moved[(x + 1) % 5 + 5 * y]) & moved[(x + 2) % 5 + 5 * y]);
            }
        }
        lanes[0] ^= rc;
    }
}

pub fn permute_complemented(lanes: &mut [u64; 25]) {
    assert!(permute_n_complemented(lanes, 24));
}

pub fn permute_n_complemented(lanes: &mut [u64; 25], rounds: usize) -> bool {
    let Some(first) = 24usize.checked_sub(rounds) else { return false; };
    const COMPLEMENTED: [usize; 6] = [1, 2, 8, 12, 17, 20];
    for lane in COMPLEMENTED { lanes[lane] = !lanes[lane]; }
    permute_from(lanes, first);
    for lane in COMPLEMENTED { lanes[lane] = !lanes[lane]; }
    true
}

pub fn absorb_complemented(lanes: &mut [u64; 25], lane_count: usize, input: &[u8]) -> usize {
    if !(1..=25).contains(&lane_count) { return 0; }
    const COMPLEMENTED: [usize; 6] = [1, 2, 8, 12, 17, 20];
    let block_len = lane_count * 8;
    let blocks = input.chunks_exact(block_len);
    let consumed = input.len() - blocks.remainder().len();
    for lane in COMPLEMENTED { lanes[lane] = !lanes[lane]; }
    for block in blocks {
        for (lane, chunk) in lanes.iter_mut().zip(block.chunks_exact(8)) {
            *lane ^= u64::from_le_bytes(chunk.try_into().expect("an exact 8-byte lane"));
        }
        permute(lanes);
    }
    for lane in COMPLEMENTED { lanes[lane] = !lanes[lane]; }
    consumed
}

const STATE_BYTES: usize = 200;
const COMPLEMENT_MASK: u32 =
    (1 << 1) | (1 << 2) | (1 << 8) | (1 << 12) | (1 << 17) | (1 << 20);

pub fn add_bytes(lanes: &mut [u64; 25], offset: usize, bytes: &[u8]) -> bool {
    if offset.checked_add(bytes.len()).map_or(true, |end| end > STATE_BYTES) {
        return false;
    }
    for (index, &byte) in (offset..).zip(bytes) {
        lanes[index / 8] ^= u64::from(byte) << (8 * (index % 8));
    }
    true
}

pub fn extract_bytes(lanes: &[u64; 25], offset: usize, bytes: &mut [u8]) -> bool {
    if offset.checked_add(bytes.len()).map_or(true, |end| end > STATE_BYTES) {
        return false;
    }
    for (index, byte) in (offset..).zip(bytes) {
        let lane = index / 8;
        let stored = (lanes[lane] >> (8 * (index % 8))) as u8;
        *byte = if (COMPLEMENT_MASK >> lane) & 1 == 0 { stored } else { !stored };
    }
    true
}

pub fn initialized_lanes() -> [u64; 25] {
    std::array::from_fn(|lane| if COMPLEMENT_MASK & (1 << lane) != 0 { u64::MAX } else { 0 })
}

pub fn overwrite_bytes(lanes: &mut [u64; 25], offset: usize, bytes: &[u8]) -> bool {
    if offset.checked_add(bytes.len()).map_or(true, |end| end > STATE_BYTES) {
        return false;
    }
    for (at, &byte) in (offset..).zip(bytes) {
        let lane = at / 8;
        let shift = 8 * (at % 8);
        let encoded = if COMPLEMENT_MASK & (1 << lane) != 0 { !byte } else { byte };
        lanes[lane] = (lanes[lane] & !(0xffu64 << shift)) | (u64::from(encoded) << shift);
    }
    true
}

pub fn zero_prefix(lanes: &mut [u64; 25], count: usize) -> bool {
    let zeros = [0u8; STATE_BYTES];
    zeros.get(..count).map_or(false, |prefix| overwrite_bytes(lanes, 0, prefix))
}

/// XOR the logical state range into an existing buffer.
pub fn extract_xor(lanes: &[u64; 25], offset: usize, bytes: &mut [u8]) -> bool {
    let mut logical = [0u8; STATE_BYTES];
    let Some(state) = logical.get_mut(..bytes.len()) else { return false; };
    if !extract_bytes(lanes, offset, state) {
        return false;
    }
    for (byte, mask) in bytes.iter_mut().zip(state) {
        *byte ^= *mask;
    }
    true
}
