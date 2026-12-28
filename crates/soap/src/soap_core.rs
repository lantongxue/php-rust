#![forbid(unsafe_code)]
//! Pure XML Schema whiteSpace facet transforms for ext/soap,
//! extracted on the pure-Rust line. Adapters own the NUL
//! terminated buffer; kernels work on the byte slice before
//! the terminator, exactly as upstream.

/// `whiteSpace_replace`: tab, newline and carriage return
/// each become a space, in place.
pub fn whitespace_replace(bytes: &mut [u8]) {
    for b in bytes.iter_mut() {
        if matches!(*b, b'\t' | b'\n' | b'\r') {
            *b = b' ';
        }
    }
}

/// `whiteSpace_collapse`: replace, then trim leading and
/// trailing spaces and collapse interior runs to one space,
/// in place. Returns the new length.
pub fn whitespace_collapse(bytes: &mut [u8]) -> usize {
    whitespace_replace(bytes);
    let mut start = 0;
    while start < bytes.len() && bytes[start] == b' ' {
        start += 1;
    }
    let mut pos = 0;
    let mut old = 0u8;
    let mut i = start;
    while i < bytes.len() {
        if bytes[i] != b' ' || old != b' ' {
            bytes[pos] = bytes[i];
            pos += 1;
        }
        old = bytes[i];
        i += 1;
    }
    if old == b' ' {
        pos -= 1;
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        let mut b = *b"a\tb\nc\rd e";
        whitespace_replace(&mut b);
        assert_eq!(&b, b"a b c d e");
        let collapse = |s: &[u8]| {
            let mut v = s.to_vec();
            let n = whitespace_collapse(&mut v);
            v.truncate(n);
            v
        };
        assert_eq!(collapse(b""), b"");
        assert_eq!(collapse(b"   "), b"");
        assert_eq!(collapse(b"  a  b\t\tc \n"), b"a b c");
        assert_eq!(collapse(b"abc"), b"abc");
        assert_eq!(collapse(b" a"), b"a");
        assert_eq!(collapse(b"a "), b"a");
    }
}
