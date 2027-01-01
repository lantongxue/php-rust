#![forbid(unsafe_code)]

//! Safe kernels for ext/standard exec.c escapeshellcmd/arg. The
//! unsafe adapter in ext_standard_exec.rs owns the zend_string
//! allocation, the cmd_max_len.get() checks and the libc mblen call
//! (locale multibyte length, passed in as a closure over the
//! remaining input). Kernels write into a caller-sized buffer
//! (2*len for cmd, 4*len+2 for arg) and return the output length;
//! the adapter writes the trailing NUL.

pub fn escape_shell_cmd_write(
    input: &[u8],
    mblen: impl Fn(&[u8]) -> i32,
    out: &mut [u8],
) -> usize {
    let l = input.len();
    let mut x = 0usize;
    let mut y = 0usize;
    // position of the matching quote found by the last memchr, if any
    let mut p: Option<usize> = None;
    while x < l {
        let mb_len = mblen(&input[x..]);
        if php_zend_type_core::value_is_nonnegative(mb_len) {
            if mb_len > 1 {
                let n = mb_len as usize;
                out[y..y + n].copy_from_slice(&input[x..x + n]);
                y += n;
                x += n - 1;
            } else {
                match input[x] {
                    b'"' | b'\'' => {
                        let mut escape = true;
                        if p.is_none() {
                            // memchr for the same quote in the rest
                            if let Some(off) =
                                input[x + 1..].iter().position(|&c| c == input[x])
                            {
                                p = Some(x + 1 + off);
                                escape = false;
                            }
                        }
                        if escape {
                            if let Some(pp) = p {
                                if input[pp] == input[x] {
                                    p = None;
                                } else {
                                    out[y] = b'\\';
                                    y += 1;
                                }
                            } else {
                                out[y] = b'\\';
                                y += 1;
                            }
                        }
                        out[y] = input[x];
                        y += 1;
                    }
                    b'#' | b'&' | b';' | b'`' | b'|' | b'*' | b'?' | b'~' | b'<'
                    | b'>' | b'^' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'$'
                    | b'\\' | b'\n' | 0xff => {
                        out[y] = b'\\';
                        y += 1;
                        out[y] = input[x];
                        y += 1;
                    }
                    _ => {
                        out[y] = input[x];
                        y += 1;
                    }
                }
            }
        }
        x += 1;
    }
    y
}

pub fn escape_shell_arg_write(
    input: &[u8],
    mblen: impl Fn(&[u8]) -> i32,
    out: &mut [u8],
) -> usize {
    let l = input.len();
    let mut x = 0usize;
    let mut y = 0usize;
    out[y] = b'\'';
    y += 1;
    while x < l {
        let mb_len = mblen(&input[x..]);
        if php_zend_type_core::value_is_nonnegative(mb_len) {
            if mb_len > 1 {
                let n = mb_len as usize;
                out[y..y + n].copy_from_slice(&input[x..x + n]);
                y += n;
                x += n - 1;
            } else {
                if input[x] == b'\'' {
                    out[y] = b'\'';
                    y += 1;
                    out[y] = b'\\';
                    y += 1;
                    out[y] = b'\'';
                    y += 1;
                }
                out[y] = input[x];
                y += 1;
            }
        }
        x += 1;
    }
    out[y] = b'\'';
    y += 1;
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mblen1(_: &[u8]) -> i32 {
        1
    }

    #[test]
    fn shell_cmd() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"ls -la", b"ls -la"),
            (b"a;b|c&d", b"a\\;b\\|c\\&d"),
            (b"echo 'hi'", b"echo 'hi'"),
            (b"echo 'hi", b"echo \\'hi"),
            (b"echo \"hi\"", b"echo \"hi\""),
            (b"a'b\"c'd", b"a'b\\\"c'd"),
            (b"$HOME `id` $(x)", b"\\$HOME \\`id\\` \\$\\(x\\)"),
            (b"a\xffb", b"a\\\xffb"),
            (b"a#b~c", b"a\\#b\\~c"),
        ];
        for (input, expected) in cases {
            let mut buf = vec![0u8; input.len() * 2 + 1];
            let n = escape_shell_cmd_write(input, mblen1, &mut buf);
            assert_eq!(&buf[..n], *expected, "input {:?}", input);
        }
    }

    #[test]
    fn shell_arg() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"hello", b"'hello'"),
            (b"it's", b"'it'\\''s'"),
            (b"", b"''"),
            (b"a b$c", b"'a b$c'"),
        ];
        for (input, expected) in cases {
            let mut buf = vec![0u8; input.len() * 4 + 3];
            let n = escape_shell_arg_write(input, mblen1, &mut buf);
            assert_eq!(&buf[..n], *expected, "input {:?}", input);
        }
        // multibyte passthrough + invalid byte dropped
        let mut buf = [0u8; 32];
        let n = escape_shell_arg_write(b"a\xc3\xa9b\xffc", |s| {
            if s[0] == 0xc3 {
                2
            } else if s[0] == 0xff {
                -1
            } else {
                1
            }
        }, &mut buf);
        assert_eq!(&buf[..n], b"'a\xc3\xa9bc'");
    }
}
