//! Legacy MD2 interoperability for PHP. Not suitable for new cryptographic uses.

// RFC 1319 permutation, shared unchanged with the original PHP implementation.
const S: [u8; 256] = [
    41, 46, 67, 201, 162, 216, 124, 1, 61, 54, 84, 161, 236, 240, 6, 19,
    98, 167, 5, 243, 192, 199, 115, 140, 152, 147, 43, 217, 188, 76, 130, 202,
    30, 155, 87, 60, 253, 212, 224, 22, 103, 66, 111, 24, 138, 23, 229, 18,
    190, 78, 196, 214, 218, 158, 222, 73, 160, 251, 245, 142, 187, 47, 238, 122,
    169, 104, 121, 145, 21, 178, 7, 63, 148, 194, 16, 137, 11, 34, 95, 33,
    128, 127, 93, 154, 90, 144, 50, 39, 53, 62, 204, 231, 191, 247, 151, 3,
    255, 25, 48, 179, 72, 165, 181, 209, 215, 94, 146, 42, 172, 86, 170, 198,
    79, 184, 56, 210, 150, 164, 125, 182, 118, 252, 107, 226, 156, 116, 4, 241,
    69, 157, 112, 89, 100, 113, 135, 32, 134, 91, 207, 101, 230, 45, 168, 2,
    27, 96, 37, 173, 174, 176, 185, 246, 28, 70, 97, 105, 52, 64, 126, 15,
    85, 71, 163, 35, 221, 81, 175, 58, 195, 92, 249, 206, 186, 197, 234, 38,
    44, 83, 13, 110, 133, 40, 132, 9, 211, 223, 205, 244, 65, 129, 77, 82,
    106, 220, 55, 200, 108, 193, 171, 250, 36, 225, 123, 8, 12, 189, 177, 74,
    120, 136, 149, 139, 227, 99, 232, 109, 233, 203, 213, 254, 59, 0, 29, 57,
    242, 239, 183, 14, 102, 88, 208, 228, 166, 119, 114, 248, 235, 117, 75, 10,
    49, 68, 80, 180, 143, 237, 31, 26, 219, 153, 141, 51, 159, 17, 131, 20,
];

/// Match the 81-byte layout used by PHP's legacy HashContext serializer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Md2Context {
    state: [u8; 48],
    checksum: [u8; 16],
    buffer: [u8; 16],
    in_buffer: u8,
}

impl Md2Context {
    pub const fn new() -> Self {
        Self {
            state: [0; 48],
            checksum: [0; 16],
            buffer: [0; 16],
            in_buffer: 0,
        }
    }

    /// The Zend deserializer writes all raw fields before validating the count.
    pub fn has_valid_buffer_len(&self) -> bool {
        usize::from(self.in_buffer) < self.buffer.len()
    }

    pub fn update(&mut self, mut input: &[u8]) {
        let used = usize::from(self.in_buffer);
        if used > 0 {
            let added = (16 - used).min(input.len());
            self.buffer[used..used + added].copy_from_slice(&input[..added]);
            self.in_buffer += added as u8;
            if self.in_buffer < 16 {
                return;
            }
            transform(&mut self.state, &mut self.checksum, &self.buffer);
            input = &input[added..];
        }
        let (blocks, tail) = input.as_chunks::<16>();
        for block in blocks {
            transform(&mut self.state, &mut self.checksum, block);
        }
        self.buffer[..tail.len()].copy_from_slice(tail);
        self.in_buffer = tail.len() as u8;
    }

    pub fn finalize(&mut self) -> [u8; 16] {
        let used = usize::from(self.in_buffer);
        self.buffer[used..].fill((16 - used) as u8);
        transform(&mut self.state, &mut self.checksum, &self.buffer);
        let checksum = self.checksum;
        transform(&mut self.state, &mut self.checksum, &checksum);
        let mut digest = [0; 16];
        digest.copy_from_slice(&self.state[..16]);
        digest
    }
}

impl Default for Md2Context {
    fn default() -> Self {
        Self::new()
    }
}

fn transform(state: &mut [u8; 48], checksum: &mut [u8; 16], block: &[u8; 16]) {
    let (a, rest) = state.split_at_mut(16);
    let (b, c) = rest.split_at_mut(16);
    b.copy_from_slice(block);
    for ((dst, left), right) in c.iter_mut().zip(a).zip(block) {
        *dst = *left ^ *right;
    }

    let mut t = 0u8;
    for round in 0..18 {
        for x in state.iter_mut() {
            *x ^= S[usize::from(t)];
            t = *x;
        }
        t = t.wrapping_add(round);
    }

    t = checksum[15];
    for (c, byte) in checksum.iter_mut().zip(block) {
        *c ^= S[usize::from(*byte ^ t)];
        t = *c;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc1319_streaming_vectors() {
        for (input, expected) in [
            ("", "8350e5a3e24c153df2275c9f80692773"),
            ("a", "32ec01ec4a6dac72c0ab96fb34c0b5d1"),
            ("abc", "da853b0d3f88d99b30283a69e6ded6bb"),
            ("message digest", "ab4f496bfb2a530b219ff33031fe06b0"),
            ("abcdefghijklmnopqrstuvwxyz", "4e8ddff3650292ab5a4108c3aa47940b"),
            (
                "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                "da33def2a42df13975352846c30338cd",
            ),
            (
                "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
                "d5976f79d83d3a0dc9806c3c66f3efd8",
            ),
        ] {
            for chunk in [1, 7, 15, 16, 17, 128] {
                let mut context = Md2Context::new();
                for bytes in input.as_bytes().chunks(chunk) {
                    context.update(bytes);
                }
                let actual: String = context.finalize().iter()
                    .map(|byte| format!("{byte:02x}")).collect();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn legacy_serialized_shape_and_length_boundary() {
        assert_eq!(core::mem::size_of::<Md2Context>(), 81);
        let mut context = Md2Context::new();
        context.update(b"123456789012345");
        assert_eq!(context.in_buffer, 15);
        assert!(context.has_valid_buffer_len());
        context.in_buffer = 16;
        assert!(!context.has_valid_buffer_len());
    }
}
