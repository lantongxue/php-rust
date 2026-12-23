#![forbid(unsafe_code)]

//! Safe kernel for Zend/zend_string.h zend_inline_hash_func
//! (DJBX33A). The C code unrolls 8/4/3/2/1-byte tails as
//! hash*33^n + sum of signed-char bytes times powers of 33,
//! which is exactly the per-byte recurrence below modulo 2^64,
//! including sign extension of bytes >= 0x80 (char is signed on
//! this platform). The top bit is always set so the result is
//! never a valid integer array key hash.

pub fn inline_hash_func(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 5381;
    for &byte in bytes {
        hash = hash
            .wrapping_mul(33)
            .wrapping_add(i64::from(byte as i8) as u64);
    }
    hash | 0x8000_0000_0000_0000
}

#[cfg(test)]
mod tests {
    use super::inline_hash_func;

    #[test]
    fn known_vectors() {
        // 5381 with top bit set
        assert_eq!(inline_hash_func(b""), 0x8000_0000_0000_1505);
        // 5381*33 + 97 = 177670
        assert_eq!(inline_hash_func(b"a"), 0x8000_0000_0002_b606);
        // signed byte: 5381*33 - 1 = 177572
        assert_eq!(inline_hash_func(&[0xff]), 0x8000_0000_0002_b5a4);
        // lengths crossing the C unroll tails (2,3,4,7,8,9,16)
        for len in [2usize, 3, 4, 7, 8, 9, 16, 31] {
            let data: Vec<u8> = (0..len).map(|i| (i * 37 + 200) as u8).collect();
            let mut expect: u64 = 5381;
            for &b in &data {
                expect = expect.wrapping_mul(33).wrapping_add(i64::from(b as i8) as u64);
            }
            assert_eq!(inline_hash_func(&data), expect | 0x8000_0000_0000_0000);
        }
    }
}
