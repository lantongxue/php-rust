#![forbid(unsafe_code)]

//! Safe kernels for ext/filter sanitizing_filters.c. The unsafe
//! adapters own zval/smart_str/zend_string allocation and the
//! delayed-OOM handling; plain slices and append closures cross
//! into here.

/// php_filter_encode_html core: bytes flagged in `chars` become
/// `&#N;` entities, other runs pass through. `append` receives
/// the same segment sequence as the original smart_str appends;
/// `oom` is polled after every byte (delayed-OOM check), false
/// return means the adapter must discard the output.
pub fn encode_html(
    src: &[u8],
    chars: &[u8; 256],
    append: &mut dyn FnMut(&[u8]),
    oom: &dyn Fn() -> bool,
) -> bool {
    let mut last_output = 0;
    for idx in 0..src.len() {
        let c = src[idx];
        if chars[c as usize] != 0 {
            append(&src[last_output..idx]);
            append(b"&#");
            let mut num = [0u8; 3];
            let mut n = c;
            let mut pos = 3;
            loop {
                pos -= 1;
                num[pos] = b'0' + n % 10;
                n /= 10;
                if php_zend_type_core::value_is_zero(n) {
                    break;
                }
            }
            append(&num[pos..]);
            append(b";");
            last_output = idx + 1;
        }
        if oom() {
            return false;
        }
    }
    append(&src[last_output..]);
    true
}

/// php_filter_encode_url core: bytes not in `allowed` become
/// `%XX` (uppercase hex). Writes into `out` (3x src capacity),
/// returns bytes written.
pub fn encode_url_write(src: &[u8], allowed: &[u8], out: &mut [u8]) -> usize {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encode = [true; 256];
    for &c in allowed {
        encode[c as usize] = false;
    }
    let mut p = 0;
    for &c in src {
        if encode[c as usize] {
            out[p] = b'%';
            out[p + 1] = HEX[(c >> 4) as usize];
            out[p + 2] = HEX[(c & 15) as usize];
            p += 3;
        } else {
            out[p] = c;
            p += 1;
        }
    }
    p
}

/// php_filter_strip core: drop low (<32), high (>=127) and/or
/// backtick bytes per flags. Writes into `out` (src capacity),
/// returns bytes written.
pub fn strip_write(
    src: &[u8],
    strip_low: bool,
    strip_high: bool,
    strip_backtick: bool,
    out: &mut [u8],
) -> usize {
    let mut c = 0;
    for &b in src {
        if b >= 127 && strip_high {
            continue;
        }
        if b < 32 && strip_low {
            continue;
        }
        if b == b'`' && strip_backtick {
            continue;
        }
        out[c] = b;
        c += 1;
    }
    c
}

/// filter_map_update core: flag every byte in `allowed`.
pub fn map_update(map: &mut [u64; 256], flag: u64, allowed: &[u8]) {
    for &c in allowed {
        map[c as usize] = flag;
    }
}

/// filter_map_apply core: keep only flagged bytes. Writes into
/// `out` (src capacity), returns bytes written.
pub fn map_apply_write(src: &[u8], map: &[u64; 256], out: &mut [u8]) -> usize {
    let mut c = 0;
    for &b in src {
        if map[b as usize] != 0 {
            out[c] = b;
            c += 1;
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_entities() {
        let mut chars = [0u8; 256];
        chars[b'"' as usize] = 1;
        chars[b'\'' as usize] = 1;
        chars[1] = 1;
        chars[200] = 1;
        let mut out = Vec::new();
        assert!(encode_html(b"a\"b'c\x01\xc8d", &chars,
            &mut |s| out.extend_from_slice(s), &|| false));
        assert_eq!(out, b"a&#34;b&#39;c&#1;&#200;d");
        let mut out2 = Vec::new();
        assert!(!encode_html(b"abc", &chars,
            &mut |s| out2.extend_from_slice(s), &|| true));
    }

    #[test]
    fn url_and_strip_and_map() {
        let mut out = [0u8; 64];
        let n = encode_url_write(b"a b~c/d", b"abcd-._", &mut out);
        assert_eq!(&out[..n], b"a%20b%7Ec%2Fd");
        let n = strip_write(b"a\x01b\x7fc`d\x80e", true, true, true, &mut out);
        assert_eq!(&out[..n], b"abcde");
        let n = strip_write(b"a\x01b", false, false, false, &mut out);
        assert_eq!(&out[..n], b"a\x01b");
        let mut map = [0u64; 256];
        map_update(&mut map, 1, b"abc012");
        let n = map_apply_write(b"a1b2c3!@", &map, &mut out);
        assert_eq!(&out[..n], b"a1b2c");
    }
}
