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

/// Pattern modifier byte to (compile options, extra options)
/// bit masks, upstream php_pcre_compile_impl switch. PCRE2 bit
/// values embedded: CASELESS 0x8, MULTILINE 0x400,
/// NO_AUTO_CAPTURE 0x2000, DOTALL 0x20, EXTENDED 0x80,
/// ANCHORED 0x80000000, DOLLAR_ENDONLY 0x10,
/// EXTRA_CASELESS_RESTRICT 0x80 (extra), UNGREEDY 0x40000,
/// UTF 0x80000 | UCP 0x20000 | NEVER_BACKSLASH_C 0x100000
/// for 'u', DUPNAMES 0x40. 'S', 'X', space, LF and CR are
/// accepted and ignored; 'e' and everything else (including
/// NUL and negative signed-char values) is unknown (None),
/// which the adapter reports as an unknown-modifier warning.
pub fn modifier_options(c: i32) -> Option<(u32, u32)> {
    Some(match c {
        105 => (0x8, 0),
        109 => (0x400, 0),
        110 => (0x2000, 0),
        115 => (0x20, 0),
        120 => (0x80, 0),
        65 => (0x8000_0000, 0),
        68 => (0x10, 0),
        114 => (0, 0x80),
        85 => (0x4_0000, 0),
        117 => (0x8_0000 | 0x2_0000 | 0x10_0000, 0),
        74 => (0x40, 0),
        83 | 88 | 32 | 10 | 13 => (0, 0),
        _ => return None,
    })
}


/// NUL-terminated error message for a php_pcre_error_code
/// (adapter returns the byte pointer as *const c_char).
/// Codes 2/3 (backtrack/recursion) sort after 4/5 upstream;
/// unknown codes fall through to "Unknown error".
pub fn error_msg(error_code: u32) -> &'static [u8] {
    match error_code {
        0 => b"No error\0",
        1 => b"Internal error\0",
        4 => b"Malformed UTF-8 characters, possibly incorrectly encoded\0",
        5 => b"The offset did not correspond to the beginning of a valid UTF-8 code point\0",
        2 => b"Backtrack limit exhausted\0",
        3 => b"Recursion limit exhausted\0",
        6 => b"JIT stack limit exhausted\0",
        _ => b"Unknown error\0",
    }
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
        assert_eq!(modifier_options(b'i' as i32), Some((0x8, 0)));
        assert_eq!(modifier_options(b'm' as i32), Some((0x400, 0)));
        assert_eq!(modifier_options(b'n' as i32), Some((0x2000, 0)));
        assert_eq!(modifier_options(b's' as i32), Some((0x20, 0)));
        assert_eq!(modifier_options(b'x' as i32), Some((0x80, 0)));
        assert_eq!(modifier_options(b'A' as i32), Some((0x8000_0000, 0)));
        assert_eq!(modifier_options(b'D' as i32), Some((0x10, 0)));
        assert_eq!(modifier_options(b'r' as i32), Some((0, 0x80)));
        assert_eq!(modifier_options(b'U' as i32), Some((0x4_0000, 0)));
        assert_eq!(modifier_options(b'u' as i32), Some((0x1a_0000, 0)));
        assert_eq!(modifier_options(b'J' as i32), Some((0x40, 0)));
        assert_eq!(modifier_options(b'S' as i32), Some((0, 0)));
        assert_eq!(modifier_options(b'X' as i32), Some((0, 0)));
        assert_eq!(modifier_options(b' ' as i32), Some((0, 0)));
        assert_eq!(modifier_options(10), Some((0, 0)));
        assert_eq!(modifier_options(13), Some((0, 0)));
        assert_eq!(modifier_options(b'e' as i32), None);
        assert_eq!(modifier_options(0), None);
        assert_eq!(modifier_options(-1), None);
        assert_eq!(error_msg(0), b"No error\0");
        assert_eq!(error_msg(2), b"Backtrack limit exhausted\0");
        assert_eq!(error_msg(6), b"JIT stack limit exhausted\0");
        assert_eq!(error_msg(7), b"Unknown error\0");
    }
}
