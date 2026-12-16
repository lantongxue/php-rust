//! Incremental CRCs used by PHP's hash extension and `crc32()`.

pub const INIT: u32 = u32::MAX;

#[derive(Clone, Copy)]
pub enum Variant {
    /// PHP's non-reflected CRC-32. The hash extension writes it little-endian.
    Crc32,
    /// Reflected IEEE CRC-32, also used by PHP's integer-returning `crc32()`.
    Crc32B,
    /// Reflected Castagnoli CRC-32.
    Crc32C,
}

const fn table(polynomial: u32, reflected: bool) -> [u32; 256] {
    let mut entries = [0; 256];
    let mut index = 0;
    while index < entries.len() {
        let mut value = if reflected { index as u32 } else { (index as u32) << 24 };
        let mut bit = 0;
        while bit < 8 {
            value = if reflected {
                (value >> 1) ^ if value & 1 != 0 { polynomial } else { 0 }
            } else {
                (value << 1) ^ if value & 0x8000_0000 != 0 { polynomial } else { 0 }
            };
            bit += 1;
        }
        entries[index] = value;
        index += 1;
    }
    entries
}

const FORWARD: [u32; 256] = table(0x04c1_1db7, false);
const IEEE: [u32; 256] = table(0xedb8_8320, true);
const CASTAGNOLI: [u32; 256] = table(0x82f6_3b78, true);

pub fn update(state: u32, bytes: &[u8], variant: Variant) -> u32 {
    let entries = match variant {
        Variant::Crc32 => {
            return bytes.iter().fold(state, |crc, &byte| {
                (crc << 8) ^ FORWARD[usize::from((crc >> 24) as u8 ^ byte)]
            });
        }
        Variant::Crc32B => &IEEE,
        Variant::Crc32C => &CASTAGNOLI,
    };
    bytes.iter().fold(state, |crc, &byte| {
        (crc >> 8) ^ entries[usize::from(crc as u8 ^ byte)]
    })
}

pub fn digest(state: u32, variant: Variant) -> [u8; 4] {
    match variant {
        Variant::Crc32 => (!state).to_le_bytes(),
        Variant::Crc32B | Variant::Crc32C => (!state).to_be_bytes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_vectors() {
        let bytes = b"123456789";
        for (variant, expected) in [
            (Variant::Crc32, [0x18, 0x19, 0x89, 0xfc]),
            (Variant::Crc32B, [0xcb, 0xf4, 0x39, 0x26]),
            (Variant::Crc32C, [0xe3, 0x06, 0x92, 0x83]),
        ] {
            assert_eq!(digest(update(INIT, bytes, variant), variant), expected);
            assert_eq!(digest(update(INIT, b"", variant), variant), [0; 4]);
        }
    }

    #[test]
    fn streamed_binary_data_matches_one_shot() {
        let bytes: Vec<u8> = (0..65539).map(|i| ((i * 131) ^ (i >> 5)) as u8).collect();
        for variant in [Variant::Crc32, Variant::Crc32B, Variant::Crc32C] {
            for initial in [0, 1, 0x1357_9bdf, INIT] {
                let streamed = bytes.chunks(113).fold(initial, |s, b| update(s, b, variant));
                assert_eq!(streamed, update(initial, &bytes, variant));
            }
        }
    }
}
