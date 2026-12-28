#![forbid(unsafe_code)]
//! Pure preg_quote escaping logic for ext/pcre, extracted on the
//! pure-Rust line. The adapter owns zval parsing and zend_string
//! allocation; this kernel only counts and writes the escaped
//! bytes, preserving upstream semantics exactly (special set,
//! NUL byte becomes \000, delimiter byte escaped, a zero
//! delimiter never double-escapes the NUL case).

/// Bytes upstream preg_quote always backslash-escapes:
/// . \ + * ? [ ^ ] $ ( ) { } = ! > < | : - #
fn is_special(c: u8) -> bool {
    matches!(
        c,
        b'.' | b'\\'
            | b'+'
            | b'*'
            | b'?'
            | b'['
            | b'^'
            | b']'
            | b'$'
            | b'('
            | b')'
            | b'{'
            | b'}'
            | b'='
            | b'!'
            | b'>'
            | b'<'
            | b'|'
            | b':'
            | b'-'
            | b'#'
    )
}

/// Extra output length beyond the input length (upstream
/// extra_len): 1 per escaped byte, 3 per NUL byte.
pub fn quote_extra_len(input: &[u8], delim: u8) -> usize {
    let mut extra = 0usize;
    for &c in input {
        if is_special(c) {
            extra += 1;
        } else if c == 0 {
            extra += 3;
        } else if c == delim {
            extra += 1;
        }
    }
    extra
}

/// Write the quoted form into `out` (must hold
/// input.len() + quote_extra_len(input, delim) bytes) and
/// return the number of bytes written.
pub fn write_quoted(input: &[u8], delim: u8, out: &mut [u8]) -> usize {
    let mut q = 0usize;
    for &c in input {
        if is_special(c) {
            out[q] = b'\\';
            out[q + 1] = c;
            q += 2;
        } else if c == 0 {
            out[q] = b'\\';
            out[q + 1] = b'0';
            out[q + 2] = b'0';
            out[q + 3] = b'0';
            q += 4;
        } else {
            if c == delim {
                out[q] = b'\\';
                q += 1;
            }
            out[q] = c;
            q += 1;
        }
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quoted(input: &[u8], delim: u8) -> Vec<u8> {
        let mut out = vec![0u8; input.len() + quote_extra_len(input, delim)];
        let n = write_quoted(input, delim, &mut out);
        out.truncate(n);
        out
    }

    #[test]
    fn vectors() {
        assert_eq!(quoted(b"abc", 0), b"abc");
        assert_eq!(quoted(b"a.b*c", 0), br"a\.b\*c");
        assert_eq!(quoted(b".\\+*?[^]$(){}=!><|:-#", 0).len(), 42);
        assert_eq!(quoted(b"a/b", b'/'), br"a\/b");
        assert_eq!(quoted(b"a/b", 0), b"a/b");
        assert_eq!(quoted(b"a\0b", 0), br"a\000b");
        assert_eq!(quote_extra_len(b"a\0b", 0), 3);
        assert_eq!(quoted(&[0xff, b'.'], 0), vec![0xff, b'\\', b'.']);
        assert_eq!(quoted(b"", b'/'), b"");
    }
}
