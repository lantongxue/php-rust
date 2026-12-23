#![forbid(unsafe_code)]

//! Safe kernels for ext/standard url.c encode/decode. The unsafe
//! adapters in ext_standard_url.rs own zend_string allocation and
//! the locale ctype table lookup, and hand plain slices in here.

const HEXCHARS: &[u8; 16] = b"0123456789ABCDEF";

/// php_url_encode_impl write core: percent-encode `src` into `out`
/// (adapter sized it 3*len) and return the written length. `raw`
/// selects rawurlencode rules (`~` unescaped, space percent-encoded)
/// over urlencode rules (space becomes `+`, `~` encoded).
pub fn url_encode(src: &[u8], raw: bool, out: &mut [u8]) -> usize {
    let mut pos = 0usize;
    for &c in src {
        if !raw && c == b' ' {
            out[pos] = b'+';
            pos += 1;
        } else if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.') || (raw && c == b'~')
        {
            out[pos] = c;
            pos += 1;
        } else {
            out[pos] = b'%';
            out[pos + 1] = HEXCHARS[(c >> 4) as usize];
            out[pos + 2] = HEXCHARS[(c & 0xf) as usize];
            pos += 3;
        }
    }
    pos
}

/// php_htoi_single: hex digit value via the original branchless
/// arithmetic (valid for bytes the caller checked as xdigit).
pub fn htoi_single(x: u8) -> u32 {
    9 * ((x >> 6) as u32) + ((x & 0xf) as u32)
}

/// php_url_decode_ex core, in place: `buf` holds the source on
/// entry; decoded bytes are compacted to the front (write index
/// never passes read index, mirroring the C dest<=src invariant)
/// and the decoded length returned. `is_xdigit` is the adapter's
/// locale ctype-table predicate, kept out of the safe core so
/// locale behaviour is unchanged. `plus_as_space` selects
/// urldecode over rawurldecode. A NUL terminator is written at
/// the returned length when the buffer has room, as in C.
pub fn url_decode_in_place(
    buf: &mut [u8],
    plus_as_space: bool,
    is_xdigit: impl Fn(u8) -> bool,
) -> usize {
    let len = buf.len();
    let mut read = 0usize;
    let mut write = 0usize;
    while read < len {
        let c = buf[read];
        if plus_as_space && c == b'+' {
            buf[write] = b' ';
            read += 1;
        } else if c == b'%'
            && len - read >= 3
            && is_xdigit(buf[read + 1])
            && is_xdigit(buf[read + 2])
        {
            buf[write] = (htoi_single(buf[read + 1]) * 16 + htoi_single(buf[read + 2])) as u8;
            read += 3;
        } else {
            buf[write] = c;
            read += 1;
        }
        write += 1;
    }
    if write < len {
        buf[write] = 0;
    }
    write
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(src: &[u8], raw: bool) -> Vec<u8> {
        let mut out = vec![0u8; src.len() * 3];
        let n = url_encode(src, raw, &mut out);
        out.truncate(n);
        out
    }

    fn dec(src: &[u8]) -> Vec<u8> {
        let mut buf = src.to_vec();
        let n = url_decode_in_place(&mut buf, true, |c| c.is_ascii_hexdigit());
        buf.truncate(n);
        buf
    }

    #[test]
    fn encode_rules() {
        assert_eq!(enc(b"a b~c/d", false), b"a+b%7Ec%2Fd");
        assert_eq!(enc(b"a b~c/d", true), b"a%20b~c%2Fd");
        assert_eq!(enc(b"AZaz09-_.", false), b"AZaz09-_.");
        assert_eq!(enc(&[0, 255, b'\n'], true), b"%00%FF%0A");
        assert_eq!(enc(b"", false), b"");
    }

    #[test]
    fn decode_rules() {
        assert_eq!(dec(b"a+b%7Ec%2fd"), b"a b~c/d");
        assert_eq!(dec(b"%41%4a%4A"), b"AJJ");
        assert_eq!(dec(b"%"), b"%");
        assert_eq!(dec(b"%4"), b"%4");
        assert_eq!(dec(b"%zz%4z"), b"%zz%4z");
        assert_eq!(dec(b"100%25"), b"100%");
        assert_eq!(dec(b""), b"");
        // roundtrip all byte values both modes
        let all: Vec<u8> = (0..=255u8).collect();
        assert_eq!(dec(&enc(&all, false)), all);
        assert_eq!(dec(&enc(&all, true)), all);
    }
}
