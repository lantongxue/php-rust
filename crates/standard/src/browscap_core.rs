#![forbid(unsafe_code)]

//! Safe kernels for ext/standard browscap.c pattern handling: the
//! prefix/contains pre-filters and the wildcard-pattern to regex
//! conversion. The unsafe adapter in ext_standard_browscap.rs owns
//! the zend_string allocation and hands plain slices in here; the
//! ASCII lowercase map stays adapter-side (zend_tolower_map) and is
//! passed in as a closure.

#[inline]
pub fn is_placeholder(c: u8) -> bool {
    c == b'?' || c == b'*'
}

pub fn compute_prefix_len(pattern: &[u8]) -> u8 {
    let mut i = 0usize;
    while i < pattern.len() {
        if is_placeholder(pattern[i]) {
            break;
        }
        i += 1;
    }
    if i < 255 {
        i as u8
    } else {
        255
    }
}

/// Returns (end position, contains_start, contains_len).
pub fn compute_contains(pattern: &[u8], start_pos: usize) -> (usize, u16, u8) {
    let mut i = start_pos;
    while i < pattern.len() {
        if !is_placeholder(pattern[i])
            && i + 1 < pattern.len()
            && !is_placeholder(pattern[i + 1])
        {
            break;
        }
        i += 1;
    }
    let contains_start = i as u16;
    while i < pattern.len() {
        if is_placeholder(pattern[i]) {
            break;
        }
        i += 1;
    }
    let span = i - contains_start as usize;
    let contains_len = if span < 255 { span as u8 } else { 255 };
    (i, contains_start, contains_len)
}

pub fn compute_regex_len(pattern: &[u8]) -> usize {
    let mut len = pattern.len();
    for &c in pattern {
        match c {
            b'*' | b'.' | b'\\' | b'(' | b')' | b'~' | b'+' => {
                len += 1;
            }
            _ => {}
        }
    }
    len + 4
}

/// Write the converted regex ("~^...$~" plus NUL) into `out`, which
/// must hold at least compute_regex_len(pattern) + 1 bytes. Returns
/// the length without the trailing NUL.
pub fn convert_pattern_write(
    pattern: &[u8],
    tolower: impl Fn(u8) -> u8,
    out: &mut [u8],
) -> usize {
    let mut j = 0usize;
    out[j] = b'~';
    j += 1;
    out[j] = b'^';
    j += 1;
    for &c in pattern {
        match c {
            b'?' => {
                out[j] = b'.';
            }
            b'*' => {
                out[j] = b'.';
                j += 1;
                out[j] = b'*';
            }
            b'.' | b'\\' | b'(' | b')' | b'~' | b'+' => {
                out[j] = b'\\';
                j += 1;
                out[j] = c;
            }
            _ => {
                out[j] = tolower(c);
            }
        }
        j += 1;
    }
    out[j] = b'$';
    j += 1;
    out[j] = b'~';
    j += 1;
    out[j] = 0;
    j
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tolower(c: u8) -> u8 {
        c.to_ascii_lowercase()
    }

    #[test]
    fn prefix_and_contains() {
        assert_eq!(compute_prefix_len(b"Mozilla/*"), 8);
        assert_eq!(compute_prefix_len(b"*"), 0);
        assert_eq!(compute_prefix_len(b"abc"), 3);
        assert_eq!(compute_prefix_len(&[b'a'; 300]), 255);
        // contains: first run of >=2 non-placeholder bytes
        assert_eq!(compute_contains(b"*ab*cd", 0), (3, 1, 2));
        assert_eq!(compute_contains(b"a*b", 0), (3, 3, 0));
        assert_eq!(compute_contains(b"??xyz?", 2), (5, 2, 3));
        assert_eq!(compute_contains(b"***", 0), (3, 3, 0));
    }

    #[test]
    fn regex_conversion() {
        let pat = b"Mozilla/* (compatible; MSIE ?.0; +Win~NT\\x)";
        let mut buf = vec![0u8; compute_regex_len(pat) + 1];
        let n = convert_pattern_write(pat, tolower, &mut buf);
        assert_eq!(
            &buf[..n],
            b"~^mozilla/.* \\(compatible; msie .\\.0; \\+win\\~nt\\\\x\\)$~"
        );
        assert_eq!(buf[n], 0);
        assert_eq!(compute_regex_len(b""), 4);
        let mut buf = [0u8; 8];
        let n = convert_pattern_write(b"", tolower, &mut buf);
        assert_eq!(&buf[..n], b"~^$~");
    }
}
