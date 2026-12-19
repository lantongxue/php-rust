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

fn logical_state_byte(lanes: &[u64; 25], index: usize) -> u8 {
    let lane = index / 8;
    let stored = (lanes[lane] >> (8 * (index % 8))) as u8;
    if (COMPLEMENT_MASK >> lane) & 1 == 0 { stored } else { !stored }
}

pub fn extract_bytes(lanes: &[u64; 25], offset: usize, bytes: &mut [u8]) -> bool {
    if offset.checked_add(bytes.len()).map_or(true, |end| end > STATE_BYTES) {
        return false;
    }
    for (index, byte) in (offset..).zip(bytes) {
        *byte = logical_state_byte(lanes, index);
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

// The legacy ABI stores complemented native-endian lanes in a byte array.
fn load_sponge_lanes(state: &[u8; STATE_BYTES]) -> [u64; 25] {
    std::array::from_fn(|lane| {
        let start = lane * 8;
        u64::from_ne_bytes(state[start..start + 8].try_into().expect("eight-byte lane"))
    })
}

fn store_sponge_lanes(state: &mut [u8; STATE_BYTES], lanes: &[u64; 25]) {
    for (bytes, lane) in state.chunks_exact_mut(8).zip(lanes) {
        bytes.copy_from_slice(&lane.to_ne_bytes());
    }
}

fn sponge_byte_rate(rate_bits: u32) -> Option<usize> {
    match rate_bits {
        8..=1600 if rate_bits % 8 == 0 => Some((rate_bits / 8) as usize),
        _ => None,
    }
}

/// Initialize the serialized state for the 24-round sponge.
pub fn sponge24_initialize(rate_bits: u32, capacity_bits: u32) -> Option<[u8; STATE_BYTES]> {
    sponge_initialize(rate_bits, capacity_bits)
}

/// Initialize the serialized state for the 12-round sponge.
pub fn sponge12_initialize(rate_bits: u32, capacity_bits: u32) -> Option<[u8; STATE_BYTES]> {
    sponge_initialize(rate_bits, capacity_bits)
}

fn sponge_initialize(rate_bits: u32, capacity_bits: u32) -> Option<[u8; STATE_BYTES]> {
    if rate_bits.wrapping_add(capacity_bits) != 1600 {
        return None;
    }
    sponge_byte_rate(rate_bits)?;
    let mut state = [0; STATE_BYTES];
    store_sponge_lanes(&mut state, &initialized_lanes());
    Some(state)
}

/// Absorb into a legacy-layout sponge and return its next byte cursor.
/// Invalid rates and cursors leave the state unchanged.
pub fn sponge24_absorb(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    input: &[u8],
) -> Option<u32> {
    sponge_absorb::<false>(state, rate_bits, byte_index, input)
}

/// Absorb with the 12-round permutation and return the next byte cursor.
pub fn sponge12_absorb(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    input: &[u8],
) -> Option<u32> {
    sponge_absorb::<true>(state, rate_bits, byte_index, input)
}

fn permute_sponge<const TWELVE_ROUNDS: bool>(lanes: &mut [u64; 25]) {
    if TWELVE_ROUNDS {
        let _ = permute_n_complemented(lanes, 12);
    } else {
        permute_complemented(lanes);
    }
}

fn sponge_absorb<const TWELVE_ROUNDS: bool>(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    mut input: &[u8],
) -> Option<u32> {
    let rate = sponge_byte_rate(rate_bits)?;
    let mut index = usize::try_from(byte_index).ok()?;
    if index >= rate {
        return None;
    }
    if input.is_empty() {
        return Some(byte_index);
    }
    let mut lanes = load_sponge_lanes(state);
    if index != 0 {
        let take = (rate - index).min(input.len());
        let _ = add_bytes(&mut lanes, index, &input[..take]);
        index += take;
        input = &input[take..];
        if index == rate {
            permute_sponge::<TWELVE_ROUNDS>(&mut lanes);
            index = 0;
        }
    }
    if input.len() >= rate {
        if !TWELVE_ROUNDS && rate % 8 == 0 {
            let consumed = absorb_complemented(&mut lanes, rate / 8, input);
            input = &input[consumed..];
        } else {
            let mut blocks = input.chunks_exact(rate);
            for block in &mut blocks {
                let _ = add_bytes(&mut lanes, 0, block);
                permute_sponge::<TWELVE_ROUNDS>(&mut lanes);
            }
            input = blocks.remainder();
        }
    }
    if !input.is_empty() {
        let _ = add_bytes(&mut lanes, index, input);
        index += input.len();
    }
    store_sponge_lanes(state, &lanes);
    Some(index as u32)
}

/// Apply a nonzero delimiter and pad the absorbing sponge.
pub fn sponge24_pad(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    suffix: u8,
) -> bool {
    sponge_pad::<false>(state, rate_bits, byte_index, suffix)
}

/// Read output bytes, applying the default delimiter on the first call,
/// even when the first requested output is empty. Returns the next cursor.
/// The writer also permits output slots backed by uninitialized ABI storage.
pub fn sponge24_squeeze<T>(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    squeezing: bool,
    output: &mut [T],
    write: impl FnMut(&mut T, u8),
) -> Option<u32> {
    sponge_squeeze::<false, T>(state, rate_bits, byte_index, squeezing, output, write)
}

/// Apply a nonzero delimiter and pad the absorbing sponge.
pub fn sponge12_pad(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    suffix: u8,
) -> bool {
    sponge_pad::<true>(state, rate_bits, byte_index, suffix)
}

/// Read output bytes, applying the default delimiter on the first call,
/// even when the first requested output is empty. Returns the next cursor.
/// The writer also permits output slots backed by uninitialized ABI storage.
pub fn sponge12_squeeze<T>(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    squeezing: bool,
    output: &mut [T],
    write: impl FnMut(&mut T, u8),
) -> Option<u32> {
    sponge_squeeze::<true, T>(state, rate_bits, byte_index, squeezing, output, write)
}

fn sponge_pad_lanes<const TWELVE_ROUNDS: bool>(lanes: &mut [u64; 25], rate: usize, index: usize, suffix: u8) {
    let _ = add_bytes(lanes, index, &[suffix]);
    if suffix & 0x80 != 0 && index == rate - 1 {
        permute_sponge::<TWELVE_ROUNDS>(lanes);
    }
    let _ = add_bytes(lanes, rate - 1, &[0x80]);
    permute_sponge::<TWELVE_ROUNDS>(lanes);
}

fn sponge_pad<const TWELVE_ROUNDS: bool>(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    suffix: u8,
) -> bool {
    let Some(rate) = sponge_byte_rate(rate_bits) else { return false; };
    let Ok(index) = usize::try_from(byte_index) else { return false; };
    if index >= rate || suffix == 0 {
        return false;
    }
    let mut lanes = load_sponge_lanes(state);
    sponge_pad_lanes::<TWELVE_ROUNDS>(&mut lanes, rate, index, suffix);
    store_sponge_lanes(state, &lanes);
    true
}

fn sponge_squeeze<const TWELVE_ROUNDS: bool, T>(
    state: &mut [u8; STATE_BYTES],
    rate_bits: u32,
    byte_index: u32,
    squeezing: bool,
    mut output: &mut [T],
    mut write: impl FnMut(&mut T, u8),
) -> Option<u32> {
    let rate = sponge_byte_rate(rate_bits)?;
    let mut index = usize::try_from(byte_index).ok()?;
    if index > rate || (!squeezing && index == rate) {
        return None;
    }
    if squeezing && output.is_empty() {
        return Some(byte_index);
    }
    let mut lanes = load_sponge_lanes(state);
    if !squeezing {
        sponge_pad_lanes::<TWELVE_ROUNDS>(&mut lanes, rate, index, 0x01);
        index = 0;
    }
    while !output.is_empty() {
        if index == rate {
            permute_sponge::<TWELVE_ROUNDS>(&mut lanes);
            index = 0;
        }
        let count = (rate - index).min(output.len());
        let (head, tail) = output.split_at_mut(count);
        for (at, slot) in (index..).zip(head) {
            write(slot, logical_state_byte(&lanes, at));
        }
        index += count;
        output = tail;
    }
    store_sponge_lanes(state, &lanes);
    Some(index as u32)
}

#[cfg(test)]
mod sponge24_tests {
    use super::{sponge24_absorb, sponge24_initialize, sponge24_pad, sponge24_squeeze};

    #[test]
    fn chunking_preserves_serialized_state_and_cursor() {
        let bytes: Vec<u8> = (0..611).map(|n| (n % 251) as u8).collect();
        for rate in [8, 72, 576, 1088, 1600] {
            let mut whole = sponge24_initialize(rate, 1600 - rate).unwrap();
            let mut split = whole;
            let expected = sponge24_absorb(&mut whole, rate, 0, &bytes);
            let mut index = 0;
            for part in bytes.chunks(17) {
                assert_eq!(sponge24_absorb(&mut split, rate, index, &[]), Some(index));
                index = sponge24_absorb(&mut split, rate, index, part).unwrap();
            }
            assert_eq!(Some(index), expected);
            assert_eq!(split, whole);
        }
    }

    #[test]
    fn invalid_rate_or_cursor_does_not_change_state() {
        assert_eq!(sponge24_initialize(0, 1600), None);
        assert_eq!(sponge24_initialize(7, 1593), None);
        assert_eq!(sponge24_initialize(1088, 500), None);

        let mut state = sponge24_initialize(1088, 512).unwrap();
        let before = state;
        assert_eq!(sponge24_absorb(&mut state, 0, 0, b"input"), None);
        assert_eq!(sponge24_absorb(&mut state, 1088, 136, b"input"), None);
        assert_eq!(state, before);
    }

    fn store_byte(slot: &mut u8, byte: u8) { *slot = byte; }

    #[test]
    fn empty_first_squeeze_applies_the_default_suffix() {
        let mut implicit = sponge24_initialize(1088, 512).unwrap();
        let index = sponge24_absorb(&mut implicit, 1088, 0, b"test").unwrap();
        let mut explicit = implicit;
        assert!(sponge24_pad(&mut explicit, 1088, index, 0x01));
        assert_eq!(sponge24_squeeze(&mut implicit, 1088, index, false, &mut [], store_byte), Some(0));
        assert_eq!(implicit, explicit);
    }

    #[test]
    fn split_output_keeps_the_full_block_cursor_until_more_is_requested() {
        let mut split = sponge24_initialize(1088, 512).unwrap();
        let index = sponge24_absorb(&mut split, 1088, 0, &[0x5a; 135]).unwrap();
        assert!(sponge24_pad(&mut split, 1088, index, 0x81));
        let mut whole = split;
        let mut a = [0; 273];
        let mut b = [0; 273];
        let index = sponge24_squeeze(&mut split, 1088, 0, true, &mut a[..136], store_byte).unwrap();
        assert_eq!(index, 136);
        assert_eq!(sponge24_squeeze(&mut split, 1088, index, true, &mut [], store_byte), Some(136));
        assert_eq!(sponge24_squeeze(&mut split, 1088, index, true, &mut a[136..], store_byte), Some(1));
        assert_eq!(sponge24_squeeze(&mut whole, 1088, 0, true, &mut b, store_byte), Some(1));
        assert_eq!(a, b);
        assert_eq!(split, whole);
    }


    #[test]
    fn twelve_round_split_absorb_agrees_with_its_whole_input_path() {
        use super::{sponge12_absorb, sponge12_initialize};
        let data = [0x5a; 337];
        for rate in [8, 72, 1088, 1344, 1600] {
            let mut a = sponge12_initialize(rate, 1600 - rate).unwrap();
            let mut b = a;
            let mut c = a;
            let cursor = sponge12_absorb(&mut a, rate, 0, &data).unwrap();
            let mut next = 0;
            for part in data.chunks(31) {
                next = sponge12_absorb(&mut b, rate, next, part).unwrap();
            }
            assert_eq!(next, cursor);
            assert_eq!(a, b);
            assert_eq!(sponge24_absorb(&mut c, rate, 0, &data), Some(cursor));
            assert_ne!(a, c);
        }
    }


    #[test]
    fn twelve_round_output_can_resume_at_a_block_boundary() {
        use super::{sponge12_absorb, sponge12_initialize, sponge12_pad, sponge12_squeeze};
        let mut split = sponge12_initialize(1344, 256).unwrap();
        let index = sponge12_absorb(&mut split, 1344, 0, &[0x72; 167]).unwrap();
        let before = split;
        assert!(!sponge12_pad(&mut split, 1344, index, 0));
        assert_eq!(split, before);
        assert!(sponge12_pad(&mut split, 1344, index, 0xff));
        let mut whole = split;
        let mut a = [0; 338];
        let mut b = [0; 338];
        let p = sponge12_squeeze(&mut split, 1344, 0, true, &mut a[..168], store_byte).unwrap();
        assert_eq!(p, 168);
        assert_eq!(sponge12_squeeze(&mut split, 1344, p, true, &mut [], store_byte), Some(p));
        assert_eq!(sponge12_squeeze(&mut split, 1344, p, true, &mut a[168..], store_byte), Some(2));
        assert_eq!(sponge12_squeeze(&mut whole, 1344, 0, true, &mut b, store_byte), Some(2));
        assert_eq!(a, b);
        assert_eq!(split, whole);
    }

}
