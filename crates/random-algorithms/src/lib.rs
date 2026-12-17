//! Algorithm cores for PHP's deterministic Random engines.
#![forbid(unsafe_code)]

/// Xoshiro256** state transitions, not suitable for cryptographic randomness.
pub mod xoshiro256starstar {
    const JUMP: [u64; 4] = [
        0x180ec6d33cfd0aba, 0xd5a61266f0c9392c, 0xa9582618e03fc9aa, 0x39abdc4529b1661c,
    ];
    const JUMP_LONG: [u64; 4] = [
        0x76e15d3efefdcbbf, 0xc5004e441c522fb3, 0x77710069854ee241, 0x39109bb02acbe635,
    ];

    /// Expands PHP's unsigned 64-bit seed using SplitMix64.
    pub fn seed64(mut seed: u64) -> [u64; 4] {
        core::array::from_fn(|_| {
            seed = seed.wrapping_add(0x9e3779b97f4a7c15);
            let v = (seed ^ (seed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            let v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
            v ^ (v >> 31)
        })
    }

    #[inline]
    pub fn next(state: &mut [u64; 4]) -> u64 {
        let result = state[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = state[1] << 17;
        state[2] ^= state[0];
        state[3] ^= state[1];
        state[1] ^= state[2];
        state[0] ^= state[3];
        state[2] ^= t;
        state[3] = state[3].rotate_left(45);
        result
    }

    fn advance(state: &mut [u64; 4], polynomial: [u64; 4]) {
        let mut acc = [0; 4];
        for word in polynomial {
            for bit in 0..u64::BITS {
                if word & (1 << bit) != 0 {
                    for (out, &v) in acc.iter_mut().zip(state.iter()) {
                        *out ^= v;
                    }
                }
                next(state);
            }
        }
        *state = acc;
    }

    /// Advances by 2^128 steps.
    pub fn jump(state: &mut [u64; 4]) {
        advance(state, JUMP);
    }

    /// Advances by 2^192 steps.
    pub fn jump_long(state: &mut [u64; 4]) {
        advance(state, JUMP_LONG);
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn seeded_sequence() {
            let mut s = seed64(0);
            assert_eq!(s, [0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, 0x06c45d188009454f, 0xf88bb8a8724c81ec]);
            assert_eq!(next(&mut s), 0x99ec5f36cb75f2b4);
        }

        #[test]
        fn jump_reference() {
            let mut s = seed64(0);
            jump(&mut s);
            assert_eq!(s, [0xfee4f58cd4a88d82, 0xeb57cb7870f7d5a3, 0x076f2d192bd2720f, 0xb0a71cb77110d77b]);
            assert_eq!(next(&mut s), 0x376215edc846d62c);
        }

        #[test]
        fn long_jump_reference() {
            let mut s = seed64(0);
            jump_long(&mut s);
            assert_eq!(s, [0xaf65dfebc3f98b67, 0xbb26b6403a6dd452, 0xbf68673518d166bd, 0x4c9939968279ffa0]);
            assert_eq!(next(&mut s), 0xe704a522a72937eb);
        }
    }
}
