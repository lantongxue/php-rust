#![forbid(unsafe_code)]

//! Safe kernel for ext/standard/filters.c php_dechunk: HTTP
//! chunked transfer decoding in place. State values match the
//! original _php_chunked_filter_state enum; the adapter owns
//! the php_chunked_filter_data struct fields.

pub const CHUNK_SIZE_START: u32 = 0;
pub const CHUNK_SIZE: u32 = 1;
pub const CHUNK_SIZE_EXT: u32 = 2;
pub const CHUNK_SIZE_CR: u32 = 3;
pub const CHUNK_SIZE_LF: u32 = 4;
pub const CHUNK_BODY: u32 = 5;
pub const CHUNK_BODY_CR: u32 = 6;
pub const CHUNK_BODY_LF: u32 = 7;
pub const CHUNK_TRAILER: u32 = 8;
pub const CHUNK_ERROR: u32 = 9;

/// Decode chunked data in `buf` in place, returning the number
/// of body bytes written to the front of `buf`. `state` and
/// `chunk_size` carry over between calls.
pub fn dechunk(buf: &mut [u8], state: &mut u32, chunk_size: &mut usize) -> usize {
    let len = buf.len();
    let mut p = 0usize;
    let mut out = 0usize;
    let mut out_len = 0usize;
    while p < len {
        // Entry dispatch: where in the sequence this state resumes.
        // 0 = size digits, 1 = size ext, 2 = size CR, 3 = size LF,
        // 4 = body, 5 = body CR, 6 = body LF check.
        let mut stage = match *state {
            CHUNK_SIZE_START => {
                *chunk_size = 0;
                0
            }
            CHUNK_SIZE => 0,
            CHUNK_SIZE_EXT => 1,
            CHUNK_SIZE_CR => 2,
            CHUNK_SIZE_LF => 3,
            CHUNK_BODY => 4,
            CHUNK_BODY_CR => 5,
            CHUNK_BODY_LF => 6,
            CHUNK_TRAILER => {
                p = len;
                continue;
            }
            CHUNK_ERROR => {
                if p != out {
                    buf.copy_within(p..len, out);
                }
                out_len += len - p;
                return out_len;
            }
            _ => continue,
        };
        if php_zend_type_core::value_is_zero(stage) {
            while p < len {
                let digit = match buf[p] {
                    b'0'..=b'9' => (buf[p] - b'0') as usize,
                    b'A'..=b'F' => (buf[p] - b'A' + 10) as usize,
                    b'a'..=b'f' => (buf[p] - b'a' + 10) as usize,
                    _ => {
                        *state = if *state == CHUNK_SIZE_START {
                            CHUNK_ERROR
                        } else {
                            CHUNK_SIZE_EXT
                        };
                        break;
                    }
                };
                if *chunk_size > usize::MAX / 16 {
                    *state = CHUNK_ERROR;
                    break;
                }
                *chunk_size = chunk_size.wrapping_mul(16).wrapping_add(digit);
                *state = CHUNK_SIZE;
                p += 1;
            }
            if *state == CHUNK_ERROR {
                continue;
            }
            if p == len {
                return out_len;
            }
            stage = 1;
        }
        if php_zend_type_core::value_is_one(stage) {
            while p < len && buf[p] != b'\r' && buf[p] != b'\n' {
                p += 1;
            }
            if p == len {
                return out_len;
            }
            stage = 2;
        }
        if stage == 2 {
            if buf[p] == b'\r' {
                p += 1;
                if p == len {
                    *state = CHUNK_SIZE_LF;
                    return out_len;
                }
            }
            stage = 3;
        }
        if stage == 3 {
            if buf[p] == b'\n' {
                p += 1;
                if *chunk_size == 0 {
                    *state = CHUNK_TRAILER;
                    continue;
                } else if p == len {
                    *state = CHUNK_BODY;
                    return out_len;
                }
            } else {
                *state = CHUNK_ERROR;
                continue;
            }
            stage = 4;
        }
        if stage == 4 {
            if len - p >= *chunk_size {
                if p != out {
                    buf.copy_within(p..p + *chunk_size, out);
                }
                out += *chunk_size;
                out_len += *chunk_size;
                p += *chunk_size;
                if p == len {
                    *state = CHUNK_BODY_CR;
                    return out_len;
                }
            } else {
                if p != out {
                    buf.copy_within(p..len, out);
                }
                *chunk_size -= len - p;
                *state = CHUNK_BODY;
                out_len += len - p;
                return out_len;
            }
            stage = 5;
        }
        if stage == 5 {
            if buf[p] == b'\r' {
                p += 1;
                if p == len {
                    *state = CHUNK_BODY_LF;
                    return out_len;
                }
            }
        }
        if buf[p] == b'\n' {
            p += 1;
            *state = CHUNK_SIZE_START;
        } else {
            *state = CHUNK_ERROR;
        }
    }
    out_len
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(chunks: &[&[u8]]) -> (Vec<u8>, u32) {
        let mut state = CHUNK_SIZE_START;
        let mut size = 0usize;
        let mut all = Vec::new();
        for c in chunks {
            let mut buf = c.to_vec();
            let n = dechunk(&mut buf, &mut state, &mut size);
            all.extend_from_slice(&buf[..n]);
        }
        (all, state)
    }

    #[test]
    fn dechunk_cases() {
        assert_eq!(run(&[b"4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n"]).0, b"Wikipedia");
        assert_eq!(run(&[b"4;ext=1\r\nWiki\r\n0\r\nX-T: 1\r\n\r\n"]).0, b"Wiki");
        // split across calls at every boundary
        let full = b"a\r\n0123456789\r\n0\r\n\r\n";
        for cut in 0..full.len() {
            assert_eq!(run(&[&full[..cut], &full[cut..]]).0, b"0123456789", "cut {cut}");
        }
        // LF-only line endings
        assert_eq!(run(&[b"3\nabc\n0\n\n"]).0, b"abc");
        // error: bad size char at start, rest passes through
        let (out, st) = run(&[b"zz\r\nhello"]);
        assert_eq!(st, CHUNK_ERROR);
        assert_eq!(out, b"zz\r\nhello");
        // error mid-body terminator
        let (out, st) = run(&[b"3\r\nabcXmore"]);
        assert_eq!(out, b"abcXmore");
        assert_eq!(st, CHUNK_ERROR);
    }
}
