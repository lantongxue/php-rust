//! Streaming MurmurHash3 x86/32 with PHP-compatible serialized state.
//!
//! Algorithm by Austin Appleby, progressive implementation by Shane Day;
//! both were placed in the public domain.

#[inline]
fn mix_word(word: u32) -> u32 {
    word.wrapping_mul(0xcc9e_2d51)
        .rotate_left(15)
        .wrapping_mul(0x1b87_3593)
}

#[inline]
fn push_mixed_word(hash: u32, mixed: u32) -> u32 {
    (hash ^ mixed)
        .rotate_left(13)
        .wrapping_mul(5)
        .wrapping_add(0xe654_6b64)
}

/// Updates a partial hash and the packed tail used by PHP's HashContext.
/// The low two bits count pending bytes; their data is stored at the top.
pub fn update(mut hash: u32, mut carry: u32, mut input: &[u8]) -> (u32, u32) {
    let mut len = carry & 3;
    if len != 0 {
        let count = input.len().min((4 - len) as usize);
        let (prefix, rest) = input.split_at(count);
        for &byte in prefix {
            carry = (carry >> 8) | (u32::from(byte) << 24);
            len += 1;
        }
        input = rest;
        if len == 4 {
            // The original C macro mutates the carry in place before folding it in.
            carry = mix_word(carry);
            hash = push_mixed_word(hash, carry);
            len = 0;
        }
    }
    let mut blocks = input.chunks_exact(4);
    for word in &mut blocks {
        let word = u32::from_le_bytes([word[0], word[1], word[2], word[3]]);
        hash = push_mixed_word(hash, mix_word(word));
    }
    for &byte in blocks.remainder() {
        carry = (carry >> 8) | (u32::from(byte) << 24);
        len += 1;
    }
    // Keep the legacy high bits even when there is no pending tail:
    // the public HashContext serializer records the entire carry word.
    (hash, (carry & !0xff) | len)
}

/// Finalizes a partial hash using its total length modulo 2^32.
pub fn finish(mut hash: u32, carry: u32, total_length: u32) -> u32 {
    let len = carry & 3;
    if len != 0 {
        hash ^= mix_word(carry >> ((4 - len) * 8));
    }
    hash ^= total_length;
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xc2b2_ae35);
    hash ^ (hash >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_vectors_and_every_partition() {
        for (input, expected) in [
            (b"".as_slice(), 0x0000_0000),
            (b"foo".as_slice(), 0xf6a5_c420),
            (b"hello".as_slice(), 0x248b_fa47),
        ] {
            for split in 0..=input.len() {
                let (hash, carry) = update(0, 0, &input[..split]);
                let (hash, carry) = update(hash, carry, &input[split..]);
                assert_eq!(finish(hash, carry, input.len() as u32), expected);
            }
        }
    }

    #[test]
    fn keeps_inactive_carry_bits_for_serialized_contexts() {
        let (hash, carry) = update(42, 0, b"a");
        assert_eq!(carry, 0x6100_0001);
        let (hash, carry) = update(hash, carry, b"bcd");
        assert_eq!(carry, 0x5b94_3300);
        assert_eq!(update(hash, carry, b""), (hash, carry));
        let (whole, whole_carry) = update(42, 0, b"abcd");
        assert_eq!(finish(hash, carry, 4), finish(whole, whole_carry, 4));
    }
}
