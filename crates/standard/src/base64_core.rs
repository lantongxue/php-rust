#![forbid(unsafe_code)]

//! Safe scalar kernels for ext/standard base64.c
//! (php_base64_encode_impl / php_base64_decode_impl). The SIMD paths in
//! ext_standard_base64.rs keep their own unsafe code and call these
//! kernels for the tail; the default path is entirely these kernels.

const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encode `input` into `out` (at least `4 * ceil(input.len()/3)` bytes),
/// returning the number of bytes written (no NUL terminator).
pub fn encode(input: &[u8], out: &mut [u8], no_padding: bool) -> usize {
    let mut q = 0usize;
    let mut chunks = input.chunks_exact(3);
    for c in &mut chunks {
        out[q] = TABLE[(c[0] >> 2) as usize];
        out[q + 1] = TABLE[(((c[0] & 0x3) << 4) + (c[1] >> 4)) as usize];
        out[q + 2] = TABLE[(((c[1] & 0xf) << 2) + (c[2] >> 6)) as usize];
        out[q + 3] = TABLE[(c[2] & 0x3f) as usize];
        q += 4;
    }
    let rem = chunks.remainder();
    if !rem.is_empty() {
        out[q] = TABLE[(rem[0] >> 2) as usize];
        q += 1;
        if rem.len() > 1 {
            out[q] = TABLE[(((rem[0] & 0x3) << 4) + (rem[1] >> 4)) as usize];
            out[q + 1] = TABLE[((rem[1] & 0xf) << 2) as usize];
            q += 2;
            if !no_padding {
                out[q] = b'=';
                q += 1;
            }
        } else {
            out[q] = TABLE[((rem[0] & 0x3) << 4) as usize];
            q += 1;
            if !no_padding {
                out[q] = b'=';
                out[q + 1] = b'=';
                q += 2;
            }
        }
    }
    q
}

fn reverse(ch: u8) -> i32 {
    match ch {
        b'A'..=b'Z' => (ch - b'A') as i32,
        b'a'..=b'z' => (ch - b'a' + 26) as i32,
        b'0'..=b'9' => (ch - b'0' + 52) as i32,
        b'+' => 62,
        b'/' => 63,
        // Whitespace is skipped even in strict mode (reverse table -1);
        // everything else is invalid (-2).
        b'\t' | b'\n' | b'\r' | b' ' => -1,
        _ => -2,
    }
}

/// Decode `input` into `out` starting at offset `*outl` (the SIMD paths
/// hand over a partially filled buffer), updating `*outl` to the total
/// length on success. Returns false on strict-mode failure, matching
/// php_base64_decode_impl's 0 return.
pub fn decode(input: &[u8], out: &mut [u8], outl: &mut usize, strict: bool) -> bool {
    let mut i = 0usize;
    let mut padding = 0usize;
    let mut j = *outl;
    for &byte in input {
        if byte == b'=' {
            padding += 1;
            continue;
        }
        let ch = reverse(byte);
        if !strict {
            if php_zend_type_core::value_is_negative(ch) {
                continue;
            }
        } else {
            if ch == -1 {
                continue;
            }
            if ch == -2 || php_zend_type_core::value_is_nonzero(padding) {
                return false;
            }
        }
        match i % 4 {
            0 => {
                out[j] = (ch << 2) as u8;
            }
            1 => {
                out[j] |= (ch >> 4) as u8;
                j += 1;
                out[j] = ((ch & 0xf) << 4) as u8;
            }
            2 => {
                out[j] |= (ch >> 2) as u8;
                j += 1;
                out[j] = ((ch & 0x3) << 6) as u8;
            }
            _ => {
                out[j] |= ch as u8;
                j += 1;
            }
        }
        i += 1;
    }
    if strict && i % 4 == 1 {
        return false;
    }
    if strict
        && php_zend_type_core::value_is_nonzero(padding)
        && (padding > 2 || (i + padding) % 4 != 0)
    {
        return false;
    }
    *outl = j;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(input: &[u8], no_padding: bool) -> Vec<u8> {
        let mut buf = vec![0u8; input.len() * 2 + 4];
        let n = encode(input, &mut buf, no_padding);
        buf.truncate(n);
        buf
    }
    fn dec(input: &[u8], strict: bool) -> Option<Vec<u8>> {
        let mut buf = vec![0u8; input.len() + 4];
        let mut outl = 0usize;
        if decode(input, &mut buf, &mut outl, strict) {
            buf.truncate(outl);
            Some(buf)
        } else {
            None
        }
    }

    #[test]
    fn encode_cases() {
        // Vectors measured on the C oracle (base64_encode).
        assert_eq!(enc(b"", false), b"");
        assert_eq!(enc(b"f", false), b"Zg==");
        assert_eq!(enc(b"fo", false), b"Zm8=");
        assert_eq!(enc(b"foo", false), b"Zm9v");
        assert_eq!(enc(b"hello world", false), b"aGVsbG8gd29ybGQ=");
        assert_eq!(enc(b"\xff\xfe\xfd", false), b"//79");
        assert_eq!(enc(b"f", true), b"Zg");
        assert_eq!(enc(b"fo", true), b"Zm8");
    }

    #[test]
    fn decode_cases() {
        assert_eq!(dec(b"Zm9v", false), Some(b"foo".to_vec()));
        assert_eq!(dec(b"Zg==", false), Some(b"f".to_vec()));
        assert_eq!(dec(b"Zg", false), Some(b"f".to_vec()));
        assert_eq!(dec(b"aGVs bG8=\n", false), Some(b"hello".to_vec()));
        assert_eq!(dec(b"Zm9v!", false), Some(b"foo".to_vec()));
        assert_eq!(dec(b"Zm9v!", true), None);
        assert_eq!(dec(b"Zg==", true), Some(b"f".to_vec()));
        assert_eq!(dec(b"Zg=", true), None);
        assert_eq!(dec(b"Z", true), None);
        assert_eq!(dec(b"Zm=v", true), None);
        assert_eq!(dec(b"Zm9v====", true), None);
        assert_eq!(dec(b"", true), Some(b"".to_vec()));
    }
}
