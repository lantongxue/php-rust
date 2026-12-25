#![forbid(unsafe_code)]

//! Safe kernels for ext/standard versioning.c (php_canonicalize_version
//! and php_version_compare). The unsafe adapters in
//! ext_standard_versioning.rs own the C-string allocation and pass the
//! locale ctype predicates in, so non-C-locale isdigit/isalnum behaviour
//! is preserved exactly.

/// php_canonicalize_version core: writes the canonical form of `version`
/// (without NUL) into `out`, which must hold at least `2 * version.len()`
/// bytes, and returns its length.
pub fn canonicalize_version(
    version: &[u8],
    is_digit: &dyn Fn(u8) -> bool,
    is_alnum: &dyn Fn(u8) -> bool,
    out: &mut [u8],
) -> usize {
    if version.is_empty() {
        return 0;
    }
    let mut q = 0usize;
    let mut lp = version[0];
    out[q] = lp;
    q += 1;
    for &p in &version[1..] {
        let lq = out[q - 1];
        if p == b'-' || p == b'_' || p == b'+' {
            if lq != b'.' {
                out[q] = b'.';
                q += 1;
            }
        } else if (!is_digit(lp) && lp != b'.' && is_digit(p) && p != b'.')
            || (is_digit(lp) && lp != b'.' && !is_digit(p) && p != b'.')
        {
            if lq != b'.' {
                out[q] = b'.';
                q += 1;
            }
            out[q] = p;
            q += 1;
        } else if is_alnum(p) {
            out[q] = p;
            q += 1;
        } else if lq != b'.' {
            out[q] = b'.';
            q += 1;
        }
        lp = p;
    }
    if out[q - 1] == b'.' {
        q -= 1;
    }
    q
}

const SPECIAL_FORMS: &[(&[u8], i32)] = &[
    (b"dev", 0),
    (b"alpha", 1),
    (b"a", 1),
    (b"beta", 2),
    (b"b", 2),
    (b"RC", 3),
    (b"rc", 3),
    (b"#", 4),
    (b"pl", 5),
    (b"p", 5),
];

fn special_order(form: &[u8]) -> i32 {
    for &(name, order) in SPECIAL_FORMS {
        if form.starts_with(name) {
            return order;
        }
    }
    -1
}

fn compare_special_version_forms(form1: &[u8], form2: &[u8]) -> i32 {
    let found1 = special_order(form1);
    let found2 = special_order(form2);
    match found1.cmp(&found2) {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Greater => 1,
        core::cmp::Ordering::Equal => 0,
    }
}

fn compare_numeric_version_forms(num1: &[u8], num2: &[u8]) -> i32 {
    let num1 = strip_leading_zeros(num1);
    let num2 = strip_leading_zeros(num2);
    let len1 = digit_run(num1);
    let len2 = digit_run(num2);
    if len1 != len2 {
        return if len1 < len2 { -1 } else { 1 };
    }
    match num1[..len1].cmp(&num2[..len2]) {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Greater => 1,
        core::cmp::Ordering::Equal => 0,
    }
}

fn strip_leading_zeros(mut s: &[u8]) -> &[u8] {
    while s.first() == Some(&b'0') {
        s = &s[1..];
    }
    s
}

fn digit_run(s: &[u8]) -> usize {
    s.iter().take_while(|b| b.is_ascii_digit()).count()
}

fn byte_at(s: &[u8], i: usize) -> u8 {
    s.get(i).copied().unwrap_or(0)
}

/// php_version_compare core on NUL-free byte strings.
pub fn version_compare(
    orig_ver1: &[u8],
    orig_ver2: &[u8],
    is_digit: &dyn Fn(u8) -> bool,
    is_alnum: &dyn Fn(u8) -> bool,
) -> i32 {
    if orig_ver1.is_empty() || orig_ver2.is_empty() {
        if orig_ver1.is_empty() && orig_ver2.is_empty() {
            return 0;
        }
        return if !orig_ver1.is_empty() { 1 } else { -1 };
    }
    let ver1 = canonical_or_raw(orig_ver1, is_digit, is_alnum);
    let ver2 = canonical_or_raw(orig_ver2, is_digit, is_alnum);
    let (mut p1, mut p2) = (0usize, 0usize);
    // n1/n2 start non-null in the C code and hold the dot position of
    // the last compared segment (None once a side has no more dots).
    let (mut n1, mut n2) = (Some(0usize), Some(0usize));
    let mut compare = 0i32;
    while byte_at(&ver1, p1) != 0 && byte_at(&ver2, p2) != 0 && n1.is_some() && n2.is_some() {
        n1 = find_dot(&ver1, p1);
        n2 = find_dot(&ver2, p2);
        let seg1 = &ver1[p1..n1.unwrap_or(ver1.len())];
        let seg2 = &ver2[p2..n2.unwrap_or(ver2.len())];
        let d1 = is_digit(byte_at(seg1, 0));
        let d2 = is_digit(byte_at(seg2, 0));
        compare = if d1 && d2 {
            compare_numeric_version_forms(seg1, seg2)
        } else if !d1 && !d2 {
            compare_special_version_forms(seg1, seg2)
        } else if d1 {
            compare_special_version_forms(b"#N#", seg2)
        } else {
            compare_special_version_forms(seg1, b"#N#")
        };
        if php_zend_type_core::value_is_nonzero(compare) {
            break;
        }
        if let Some(n) = n1 {
            p1 = n + 1;
        }
        if let Some(n) = n2 {
            p2 = n + 1;
        }
    }
    if php_zend_type_core::value_is_zero(compare) {
        if n1.is_some() {
            if is_digit(byte_at(&ver1, p1)) {
                compare = 1;
            } else {
                compare = version_compare(&ver1[p1.min(ver1.len())..], b"#N#", is_digit, is_alnum);
            }
        } else if n2.is_some() {
            if is_digit(byte_at(&ver2, p2)) {
                compare = -1;
            } else {
                compare = version_compare(b"#N#", &ver2[p2.min(ver2.len())..], is_digit, is_alnum);
            }
        }
    }
    compare
}

fn canonical_or_raw(
    version: &[u8],
    is_digit: &dyn Fn(u8) -> bool,
    is_alnum: &dyn Fn(u8) -> bool,
) -> Vec<u8> {
    if version.first() == Some(&b'#') {
        return version.to_vec();
    }
    let mut buf = vec![0u8; version.len() * 2];
    let len = canonicalize_version(version, is_digit, is_alnum, &mut buf);
    buf.truncate(len);
    buf
}

fn find_dot(s: &[u8], from: usize) -> Option<usize> {
    s[from..].iter().position(|&b| b == b'.').map(|i| from + i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digit(b: u8) -> bool {
        b.is_ascii_digit()
    }
    fn alnum(b: u8) -> bool {
        b.is_ascii_alphanumeric()
    }
    fn canon(v: &[u8]) -> Vec<u8> {
        let mut buf = vec![0u8; v.len() * 2 + 1];
        let len = canonicalize_version(v, &digit, &alnum, &mut buf);
        buf.truncate(len);
        buf
    }
    fn cmp(a: &[u8], b: &[u8]) -> i32 {
        version_compare(a, b, &digit, &alnum)
    }

    #[test]
    fn canonicalize_cases() {
        // Expected values measured on the C oracle via version_compare
        // probes and the php.net canonicalization examples.
        assert_eq!(canon(b"1.0.0alpha1"), b"1.0.0.alpha.1");
        assert_eq!(canon(b"1.0.0-alpha.1"), b"1.0.0.alpha.1");
        assert_eq!(canon(b"1_0+0"), b"1.0.0");
        assert_eq!(canon(b""), b"");
        assert_eq!(canon(b"1..2"), b"1.2");
        assert_eq!(canon(b"1.0."), b"1.0");
        assert_eq!(canon(b"v1.2"), b"v.1.2");
    }

    #[test]
    fn compare_cases() {
        assert_eq!(cmp(b"1.0.0", b"1.0.0"), 0);
        assert_eq!(cmp(b"1.0.0alpha1", b"1.0.0"), -1);
        assert_eq!(cmp(b"1.0.0", b"1.0.0alpha1"), 1);
        assert_eq!(cmp(b"1.0.0-dev", b"1.0.0-alpha"), -1);
        assert_eq!(cmp(b"1.0.0RC1", b"1.0.0"), -1);
        assert_eq!(cmp(b"1.0.0pl1", b"1.0.0"), 1);
        assert_eq!(cmp(b"1.0", b"1.0.0"), -1);
        assert_eq!(cmp(b"2.0", b"10.0"), -1);
        assert_eq!(cmp(b"1.0.0b2", b"1.0.0beta1"), 1);
        assert_eq!(cmp(b"", b""), 0);
        assert_eq!(cmp(b"1.0", b""), 1);
        assert_eq!(cmp(b"", b"1.0"), -1);
        assert_eq!(cmp(b"1.0.0#", b"1.0.0"), 0);
    }
}
