//! SHA-3 (Keccak) hash-instance glue kernel, extracted from
//! the translated ext/hash sha3 code. The context layout
//! (sponge state/rate/byteIOIndex/squeezing,
//! fixedOutputLength, delimitedSuffix, tail padding to the
//! 224-byte PHP_SHA3_CTX) matches the C context exactly, so
//! the serialize spec `b200IiIIB` is unchanged. The sponge
//! itself lives in [`super::keccak`]; this module is the
//! Keccak_HashInitialize/Update/Final/Squeeze logic,
//! including the partial-bit final-byte handling.

use super::keccak::{sponge24_absorb, sponge24_initialize, sponge24_pad, sponge24_squeeze};

pub const SUCCESS: u32 = 0;
pub const FAIL: u32 = 1;
pub const BAD_HASHLEN: u32 = 2;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct KeccakSponge {
    pub state: [u8; 200],
    pub rate: u32,
    pub byte_io_index: u32,
    pub squeezing: i32,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct KeccakHashContext {
    pub sponge: KeccakSponge,
    pub fixed_output_length: u32,
    pub delimited_suffix: u8,
    pub _tail_padding: [u8; 7],
}

impl KeccakHashContext {
    pub fn initialize(
        &mut self,
        rate: u32,
        capacity: u32,
        hashbitlen: u32,
        delimited_suffix: u8,
    ) -> u32 {
        if delimited_suffix == 0 {
            return FAIL;
        }
        let Some(state) = sponge24_initialize(rate, capacity) else {
            return FAIL;
        };
        self.sponge = KeccakSponge {
            state,
            rate,
            byte_io_index: 0,
            squeezing: 0,
        };
        self.fixed_output_length = hashbitlen;
        self.delimited_suffix = delimited_suffix;
        SUCCESS
    }

    fn absorb(&mut self, input: &[u8]) -> u32 {
        if self.sponge.squeezing != 0 {
            return FAIL;
        }
        let Some(next) = sponge24_absorb(
            &mut self.sponge.state,
            self.sponge.rate,
            self.sponge.byte_io_index,
            input,
        ) else {
            return FAIL;
        };
        self.sponge.byte_io_index = next;
        SUCCESS
    }

    /// `data` must hold at least `databitlen` bits (the final
    /// partial byte included when `databitlen % 8 != 0`).
    pub fn update(&mut self, data: &[u8], databitlen: usize) -> u32 {
        let whole = databitlen / 8;
        let rem = databitlen % 8;
        let ret = self.absorb(&data[..whole]);
        if rem == 0 || ret != SUCCESS {
            return ret;
        }
        let last_byte = data[whole];
        let delimited_last =
            u16::from(last_byte) | (u16::from(self.delimited_suffix) << rem);
        if delimited_last & 0xff00 == 0 {
            self.delimited_suffix = (delimited_last & 0xff) as u8;
            SUCCESS
        } else {
            let ret = self.absorb(&[(delimited_last & 0xff) as u8]);
            self.delimited_suffix = (delimited_last >> 8 & 0xff) as u8;
            ret
        }
    }

    fn squeeze_bytes(&mut self, output: &mut [u8]) -> u32 {
        let squeezing = self.sponge.squeezing != 0;
        let Some(next) = sponge24_squeeze(
            &mut self.sponge.state,
            self.sponge.rate,
            self.sponge.byte_io_index,
            squeezing,
            output,
            |slot, byte| *slot = byte,
        ) else {
            return FAIL;
        };
        self.sponge.byte_io_index = next;
        if self.sponge.squeezing == 0 {
            self.sponge.squeezing = 1;
        }
        SUCCESS
    }

    pub fn finalize(&mut self, output: &mut [u8]) -> u32 {
        if self.delimited_suffix == 0
            || self.sponge.squeezing != 0
            || !sponge24_pad(
                &mut self.sponge.state,
                self.sponge.rate,
                self.sponge.byte_io_index,
                self.delimited_suffix,
            )
        {
            return FAIL;
        }
        self.sponge.byte_io_index = 0;
        self.sponge.squeezing = 1;
        let len = (self.fixed_output_length / 8) as usize;
        self.squeeze_bytes(&mut output[..len])
    }

    pub fn squeeze(&mut self, output: &mut [u8], databitlen: usize) -> u32 {
        if databitlen % 8 != 0 {
            return FAIL;
        }
        self.squeeze_bytes(&mut output[..databitlen / 8])
    }
}

/// One-shot SHA-3 digest for the four PHP variants.
pub fn sha3_digest(bits: u32, input: &[u8], output: &mut [u8]) -> u32 {
    let mut ctx = KeccakHashContext {
        sponge: KeccakSponge {
            state: [0; 200],
            rate: 0,
            byte_io_index: 0,
            squeezing: 0,
        },
        fixed_output_length: 0,
        delimited_suffix: 0,
        _tail_padding: [0; 7],
    };
    let ret = ctx.initialize(1600 - 2 * bits, 2 * bits, bits, 0x6);
    if ret != SUCCESS {
        return ret;
    }
    let ret = ctx.update(input, input.len() * 8);
    if ret != SUCCESS {
        return ret;
    }
    ctx.finalize(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn oracle_vectors() {
        // Vectors measured on the C oracle (hash('sha3-*', ...)).
        let cases: [(u32, &str, &str); 8] = [
            (224, "", "6b4e03423667dbb73b6e15454f0eb1abd4597f9a1b078e3f5b5a6bc7"),
            (224, "abc", "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf"),
            (256, "", "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a"),
            (256, "abc", "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"),
            (384, "", "0c63a75b845e4f7d01107d852e4c2485c51a50aaaa94fc61995e71bbee983a2ac3713831264adb47fb6bd1e058d5f004"),
            (384, "abc", "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25"),
            (512, "", "a69f73cca23a9ac5c8b567dc185a756e97c982164fe25859e0d1dcc1475c80a615b2123af1f5f94c11e3e9402c3ac558f500199d95b6d3e301758586281dcd26"),
            (512, "abc", "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0"),
        ];
        for (bits, input, expected) in cases {
            let mut out = [0u8; 64];
            assert_eq!(sha3_digest(bits, input.as_bytes(), &mut out), SUCCESS);
            assert_eq!(hex(&out[..(bits / 8) as usize]), expected, "sha3-{bits} {input:?}");
        }
        assert_eq!(core::mem::size_of::<KeccakHashContext>(), 224);
    }

    #[test]
    fn chunked_matches_one_shot() {
        let input: Vec<u8> = (0..4096u32).map(|i| (i * 31 + 7) as u8).collect();
        for bits in [224u32, 256, 384, 512] {
            let mut one = [0u8; 64];
            assert_eq!(sha3_digest(bits, &input, &mut one), SUCCESS);
            let mut ctx = KeccakHashContext {
                sponge: KeccakSponge { state: [0; 200], rate: 0, byte_io_index: 0, squeezing: 0 },
                fixed_output_length: 0,
                delimited_suffix: 0,
                _tail_padding: [0; 7],
            };
            assert_eq!(ctx.initialize(1600 - 2 * bits, 2 * bits, bits, 0x6), SUCCESS);
            for chunk in input.chunks(37) {
                assert_eq!(ctx.update(chunk, chunk.len() * 8), SUCCESS);
            }
            let mut two = [0u8; 64];
            assert_eq!(ctx.finalize(&mut two), SUCCESS);
            assert_eq!(one, two, "sha3-{bits}");
        }
    }
}
