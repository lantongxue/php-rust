#![forbid(unsafe_code)]

//! Safe kernels for ext/filter logical_filters.c. The unsafe
//! adapters own zval/option/exception handling and hand plain
//! slices in here.

/// php_filter_parse_hex core: parse a hex string into a zend_long,
/// None on a non-hex byte or overflow past ULONG_MAX (the
/// original bound is `!(zend_long)0` cast to zend_ulong, i.e.
/// u64::MAX, so values wrap into negative zend_longs).
pub fn parse_hex(src: &[u8]) -> Option<i64> {
    let mut ctx: u64 = 0;
    for &c in src {
        let n = match c {
            b'0'..=b'9' => (c - b'0') as u64,
            b'a'..=b'f' => (c - (b'a' - 10)) as u64,
            b'A'..=b'F' => (c - (b'A' - 10)) as u64,
            _ => return None,
        };
        if ctx > u64::MAX / 16 {
            return None;
        }
        ctx = ctx.wrapping_mul(16);
        if ctx > u64::MAX.wrapping_sub(n) {
            return None;
        }
        ctx = ctx.wrapping_add(n);
    }
    Some(ctx as i64)
}

/// php_filter_validate_mac shape/hex core: 14-byte dotted form
/// (3 tokens of 4) or 17-byte `-`/`:` form (6 tokens of 2), each
/// token hex, separators consistent. `exp_separator` is the
/// validated one-byte "separator" option when set.
pub fn validate_mac(input: &[u8], exp_separator: Option<u8>) -> bool {
    let (tokens, length, separator) = if input.len() == 14 {
        (3usize, 4usize, b'.')
    } else if input.len() == 17 && input[2] == b'-' {
        (6, 2, b'-')
    } else if input.len() == 17 && input[2] == b':' {
        (6, 2, b':')
    } else {
        return false;
    };
    if let Some(exp) = exp_separator {
        if separator != exp {
            return false;
        }
    }
    for i in 0..tokens {
        let offset = i * (length + 1);
        if i < tokens - 1 && input[offset + length] != separator {
            return false;
        }
        if parse_hex(&input[offset..offset + length]).is_none() {
            return false;
        }
    }
    true
}

/// php_filter_validate_domain_ex core. `is_alnum` is the locale
/// ctype predicate supplied by the adapter (non-C locale
/// behaviour unchanged). Reads past the logical end in the
/// original (stripped trailing dot / NUL terminator) are
/// reproduced via the full slice plus a 0 fallback.
pub fn validate_domain(domain: &[u8], hostname: bool, is_alnum: impl Fn(u8) -> bool) -> bool {
    let mut l = domain.len();
    if php_zend_type_core::value_is_positive(l) && domain[l - 1] == b'.' {
        l -= 1;
    }
    if l > 253 {
        return false;
    }
    let first = domain.first().copied().unwrap_or(0);
    if first == b'.' || (hostname && !is_alnum(first)) {
        return false;
    }
    let next = |idx: usize| domain.get(idx + 1).copied().unwrap_or(0);
    let mut i: u8 = 1;
    for idx in 0..l {
        let c = domain[idx];
        if c == b'.' {
            if next(idx) == b'.'
                || (hostname && (!is_alnum(domain[idx - 1]) || !is_alnum(next(idx))))
            {
                return false;
            }
            i = 1;
        } else {
            if i > 63
                || (hostname && (c != b'-' || next(idx) == 0) && !is_alnum(c))
            {
                return false;
            }
            i = i.wrapping_add(1);
        }
    }
    true
}

/// is_userinfo_valid core (validate_url user/password parts).
/// Locale predicates from the adapter. Faithful quirks: a NUL
/// byte matches the strchr terminator and counts as valid, and
/// the first %-escape hex digit is checked with isdigit only.
pub fn is_userinfo_valid(
    s: &[u8],
    is_alpha: impl Fn(u8) -> bool,
    is_digit: impl Fn(u8) -> bool,
    is_xdigit: impl Fn(u8) -> bool,
) -> bool {
    const VALID: &[u8] = b"-._~!$&'()*+,;=:";
    let mut idx = 0;
    while idx < s.len() {
        let c = s[idx];
        if is_alpha(c) || is_digit(c) || php_zend_type_core::value_is_zero(c) || VALID.contains(&c) {
            idx += 1;
        } else if c == b'%'
            && idx + 2 < s.len()
            && is_digit(s[idx + 1])
            && is_xdigit(s[idx + 2])
        {
            idx += 3;
        } else {
            return false;
        }
    }
    true
}

/// php_filter_is_valid_ipv6_hostname bracket check: returns the
/// inner slice for a `[..]` host, None otherwise. The adapter
/// runs the IPv6 validator on the inner part.
pub fn ipv6_hostname_inner(s: &[u8]) -> Option<&[u8]> {
    if s.len() >= 2 && s[0] == b'[' && s[s.len() - 1] == b']' {
        Some(&s[1..s.len() - 1])
    } else {
        None
    }
}

/// _php_filter_validate_ipv4 core: writes the four octets into
/// `ip` (at least 4 slots) as it goes, like the original.
pub fn validate_ipv4(s: &[u8], ip: &mut [i32]) -> bool {
    let mut idx = 0;
    let mut n = 0;
    while idx < s.len() {
        if !s[idx].is_ascii_digit() {
            return false;
        }
        let leading_zero = s[idx] == b'0';
        let mut m = 1;
        let mut num = (s[idx] - b'0') as i32;
        idx += 1;
        while idx < s.len() && s[idx].is_ascii_digit() {
            num = num * 10 + (s[idx] - b'0') as i32;
            idx += 1;
            m += 1;
            if num > 255 || m > 3 {
                return false;
            }
        }
        if leading_zero && (php_zend_type_core::value_is_nonzero(num) || m > 1) {
            return false;
        }
        ip[n] = num;
        n += 1;
        if n == 4 {
            return idx == s.len();
        } else if idx >= s.len() || s[idx] != b'.' {
            return false;
        } else {
            idx += 1;
        }
    }
    false
}

/// _php_filter_validate_ipv6 core. `ip` is the optional 8-block
/// output (None from the hostname check), written with the same
/// partial/compression behaviour as the original.
pub fn validate_ipv6(s: &[u8], ip: Option<&mut [i32; 8]>) -> bool {
    let mut ip = ip;
    let mut compressed_pos: i32 = -1;
    let mut blocks: i32 = 0;
    let mut ip4elm = [0i32; 4];
    let mut has_ipv4 = false;
    if !s.contains(&b':') {
        return false;
    }
    let mut end = s.len();
    if let Some(dot) = s.iter().position(|&c| c == b'.') {
        let mut p = dot;
        while php_zend_type_core::value_is_positive(p) && s[p - 1] != b':' {
            p -= 1;
        }
        if !validate_ipv4(&s[p..], &mut ip4elm) {
            return false;
        }
        end = p;
        if end < 2 {
            return false;
        }
        if s[p - 2] != b':' {
            end -= 1;
        }
        blocks = 2;
        has_ipv4 = true;
    }
    let mut idx = 0;
    while idx < end {
        if s[idx] == b':' {
            idx += 1;
            if idx >= end {
                return false;
            }
            if s[idx] == b':' {
                if php_zend_type_core::value_is_nonnegative(compressed_pos) {
                    return false;
                }
                if let Some(a) = ip.as_deref_mut() {
                    if blocks < 8 {
                        a[blocks as usize] = -1;
                    }
                }
                compressed_pos = blocks;
                blocks += 1;
                idx += 1;
                if idx == end {
                    if blocks > 8 {
                        return false;
                    }
                    break;
                }
            } else if idx - 1 == 0 {
                return false;
            }
        }
        let mut n: u32 = 0;
        let mut num: u32 = 0;
        while idx < end {
            let v = match s[idx] {
                b'0'..=b'9' => (s[idx] - b'0') as u32,
                b'a'..=b'f' => (s[idx] - b'a') as u32 + 10,
                b'A'..=b'F' => (s[idx] - b'A') as u32 + 10,
                _ => break,
            };
            num = num.wrapping_mul(16).wrapping_add(v);
            n += 1;
            idx += 1;
        }
        if let Some(a) = ip.as_deref_mut() {
            if blocks < 8 {
                a[blocks as usize] = num as i32;
            }
        }
        if n < 1 || n > 4 {
            return false;
        }
        blocks += 1;
        if blocks > 8 {
            return false;
        }
    }
    if let Some(a) = ip.as_deref_mut() {
        if has_ipv4 {
            for slot in a.iter_mut().take(5) {
                *slot = 0;
            }
            a[5] = 0xffff;
            a[6] = 256 * ip4elm[0] + ip4elm[1];
            a[7] = 256 * ip4elm[2] + ip4elm[3];
        } else if php_zend_type_core::value_is_nonnegative(compressed_pos) && blocks <= 8 {
            let offset = 8 - blocks;
            let mut i = 7;
            while i > compressed_pos + offset {
                a[i as usize] = a[(i - offset) as usize];
                i -= 1;
            }
            let mut i = compressed_pos + offset;
            while i >= compressed_pos {
                a[i as usize] = 0;
                i -= 1;
            }
        }
    }
    (php_zend_type_core::value_is_nonnegative(compressed_pos) && blocks <= 8) || blocks == 8
}

/// ipv4_get_status_flags core (range tables verbatim).
/// Returns (global, reserved, private, in_special_range);
/// false last element means no special range matched.
pub fn ipv4_status_flags(ip: &[i32]) -> (bool, bool, bool, bool) {
    let mut global = false;
    let mut reserved = false;
    let mut private = false;
    if ip[0] == 0 {
        reserved = true;
    } else if ip[0] == 0
        && ip[1] == 0
        && ip[2] == 0
        && ip[3] == 0
    {
        reserved = true;
    } else if ip[0] == 10 {
        private = true;
    } else if !(ip[0] == 100
        && ip[1] >= 64
        && ip[1] <= 127)
    {
        if ip[0] == 127 {
            reserved = true;
        } else if ip[0]
            == 169
            && ip[1] == 254
        {
            reserved = true;
        } else if ip[0]
            == 172
            && ip[1] >= 16
            && ip[1] <= 31
        {
            private = true;
        } else if !(ip[0]
            == 192
            && ip[1] == 0
            && ip[2] == 0)
        {
            if !(ip[0]
                == 192
                && ip[1]
                    == 0
                && ip[2]
                    == 0
                && ip[3]
                    >= 0
                && ip[3]
                    <= 7)
            {
                if !(ip[0]
                    == 192
                    && ip[1]
                        == 0
                    && ip[2]
                        == 2)
                {
                    if ip[0]
                        == 192
                        && ip[1]
                            == 88
                        && ip[2]
                            == 99
                    {
                        global = true;
                    } else if ip[0]
                        == 192
                        && ip[1]
                            == 168
                    {
                        private = true;
                    } else if !(ip[0]
                        == 198
                        && ip[1]
                            >= 18
                        && ip[1]
                            <= 19)
                    {
                        if !(ip[0]
                            == 198
                            && ip[1]
                                == 51
                            && ip[2]
                                == 100)
                        {
                            if !(ip[0]
                                == 203
                                && ip[1]
                                    == 0
                                && ip[2]
                                    == 113)
                            {
                                if ip[0]
                                    >= 240
                                    && ip[1]
                                        <= 255
                                {
                                    reserved = true;
                                } else if ip[0]
                                    == 255
                                    && ip[1]
                                        == 255
                                    && ip[2]
                                        == 255
                                    && ip[3]
                                        == 255
                                {
                                    reserved = true;
                                } else {
                                    return (global, reserved, private, false)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return (global, reserved, private, true);
}

/// ipv6_get_status_flags core (range tables verbatim).
/// Returns (global, reserved, private, in_special_range);
/// false last element means no special range matched.
pub fn ipv6_status_flags(ip: &[i32]) -> (bool, bool, bool, bool) {
    let mut global = false;
    let mut reserved = false;
    let mut private = false;
    if ip[0] == 0
        && ip[1] == 0
        && ip[2] == 0
        && ip[3] == 0
        && ip[4] == 0
        && ip[5] == 0
        && ip[6] == 0
        && ip[7] == 0
    {
        reserved = true;
    } else if ip[0] == 0
        && ip[1] == 0
        && ip[2] == 0
        && ip[3] == 0
        && ip[4] == 0
        && ip[5] == 0
        && ip[6] == 0
        && ip[7] == 1
    {
        reserved = true;
    } else if ip[0] == 0x64
        && ip[1] == 0xff9b
    {
        global = true;
    } else if ip[0] == 0
        && ip[1] == 0
        && ip[2] == 0
        && ip[3] == 0
        && ip[4] == 0
        && ip[5] == 0xffff
    {
        reserved = true;
    } else if !(ip[0]
        == 0x100
        && ip[1] == 0
        && ip[2] == 0
        && ip[3] == 0)
    {
        if !(ip[0] == 0x2001
            && ip[1] == 0)
        {
            if !(ip[0]
                == 0x2001
                && ip[1]
                    <= 0x1ff)
            {
                if !(ip[0]
                    == 0x2001
                    && ip[1]
                        == 0x2
                    && ip[2]
                        == 0)
                {
                    if !(ip[0]
                        == 0x2001
                        && ip[1]
                            == 0xdb8)
                    {
                        if !(ip[0]
                            == 0x2001
                            && ip[1]
                                >= 0x10
                            && ip[1]
                                <= 0x1f)
                        {
                            if !(ip[0]
                                == 0x2002)
                            {
                                if ip[0]
                                    >= 0xfc00
                                    && ip[0]
                                        <= 0xfdff
                                {
                                    private = true;
                                } else if ip[0]
                                    >= 0xfe80
                                    && ip[0]
                                        <= 0xfebf
                                {
                                    reserved = true;
                                } else {
                                    return (global, reserved, private, false)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return (global, reserved, private, true);
}

/// php_filter_parse_int core: optional sign, no leading zeros
/// (bare "0" ok), at most MAX_LENGTH_OF_LONG-1 digits after the
/// first, overflow-checked accumulation. None on failure.
pub fn parse_int(s: &[u8]) -> Option<i64> {
    let (is_negative, rest) = match s.first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if rest == b"0" {
        return Some(0);
    }
    if rest.is_empty() || !(b'1'..=b'9').contains(&rest[0]) {
        return None;
    }
    let mut ctx: i64 = (if is_negative { -1 } else { 1 }) * (rest[0] - b'0') as i64;
    let tail = &rest[1..];
    if tail.len() > 19 {
        return None;
    }
    for &c in tail {
        if !c.is_ascii_digit() {
            return None;
        }
        let digit = (c - b'0') as i64;
        if !is_negative && ctx <= (i64::MAX - digit) / 10 {
            ctx = ctx * 10 + digit;
        } else if is_negative && ctx >= (i64::MIN + digit) / 10 {
            ctx = ctx * 10 - digit;
        } else {
            return None;
        }
    }
    Some(ctx)
}

/// php_filter_parse_octal core: octal digits only (empty ok,
/// value 0), overflow bound ULONG_MAX like parse_hex.
pub fn parse_octal(s: &[u8]) -> Option<i64> {
    let mut ctx: u64 = 0;
    for &c in s {
        if !(b'0'..=b'7').contains(&c) {
            return None;
        }
        let n = (c - b'0') as u64;
        if ctx > u64::MAX / 8 {
            return None;
        }
        ctx = ctx.wrapping_mul(8);
        if ctx > u64::MAX.wrapping_sub(n) {
            return None;
        }
        ctx = ctx.wrapping_add(n);
    }
    Some(ctx as i64)
}

/// php_filter_validate_email patterns (PCRE orchestration stays
/// in the adapter; the pattern bytes live here). Unicode variant
/// adds \pL\pN and the u modifier.
pub const EMAIL_REGEXP_UNICODE: &[u8] = b"/^(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){255,})(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){65,}@)(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E\\pL\\pN]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F\\pL\\pN]|(?:\\x5C[\\x00-\\x7F]))*\\x22))(?:\\.(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E\\pL\\pN]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F\\pL\\pN]|(?:\\x5C[\\x00-\\x7F]))*\\x22)))*@(?:(?:(?!.*[^.]{64,})(?:(?:(?:xn--)?[a-z0-9]+(?:-+[a-z0-9]+)*\\.){1,126}){1,}(?:(?:[a-z][a-z0-9]*)|(?:(?:xn--)[a-z0-9]+))(?:-+[a-z0-9]+)*)|(?:\\[(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){7})|(?:(?!(?:.*[a-f0-9][:\\]]){7,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?)))|(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){5}:)|(?:(?!(?:.*[a-f0-9]:){5,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3}:)?)))?(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))(?:\\.(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))){3}))\\]))$/iDu";
pub const EMAIL_REGEXP: &[u8] = b"/^(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){255,})(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){65,}@)(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F]|(?:\\x5C[\\x00-\\x7F]))*\\x22))(?:\\.(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F]|(?:\\x5C[\\x00-\\x7F]))*\\x22)))*@(?:(?:(?!.*[^.]{64,})(?:(?:(?:xn--)?[a-z0-9]+(?:-+[a-z0-9]+)*\\.){1,126}){1,}(?:(?:[a-z][a-z0-9]*)|(?:(?:xn--)[a-z0-9]+))(?:-+[a-z0-9]+)*)|(?:\\[(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){7})|(?:(?!(?:.*[a-f0-9][:\\]]){7,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?)))|(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){5}:)|(?:(?!(?:.*[a-f0-9]:){5,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3}:)?)))?(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))(?:\\.(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))){3}))\\]))$/iD";

/// php_filter_boolean core: trim space/tab/CR/VT/LF both ends,
/// then 1/0/on/no/yes/off/true/false (case-insensitive via the
/// adapter's locale tolower). Returns 1, 0, or -1 for invalid;
/// empty after trim is 0.
pub fn parse_boolean(s: &[u8], lower: impl Fn(u8) -> u8) -> i32 {
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\r' | 0x0b | b'\n');
    let mut start = 0;
    while start < s.len() && ws(s[start]) {
        start += 1;
    }
    let mut end = s.len();
    if end > start {
        while ws(s[end - 1]) {
            end -= 1;
            if end == start {
                break;
            }
        }
    }
    let t = &s[start..end];
    let eq = |word: &[u8]| {
        t.len() == word.len()
            && t.iter().zip(word).all(|(&c, &w)| lower(c) == w)
    };
    match t.len() {
        0 => 0,
        1 if t == b"1" => 1,
        1 if t == b"0" => 0,
        2 if eq(b"on") => 1,
        2 if eq(b"no") => 0,
        3 if eq(b"yes") => 1,
        3 if eq(b"off") => 0,
        4 if eq(b"true") => 1,
        5 if eq(b"false") => 0,
        _ => -1,
    }
}


/// php_filter_float input trim: leading/trailing space, tab, CR,
/// VT, LF (the original's explicit list, not locale isspace).
pub fn trim_float_input(s: &[u8]) -> &[u8] {
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\r' | 0x0b | b'\n');
    let mut start = 0;
    while start < s.len() && ws(s[start]) {
        start += 1;
    }
    let mut end = s.len();
    while end > start && ws(s[end - 1]) {
        end -= 1;
    }
    &s[start..end]
}

/// php_filter_float scan/normalize core: validate the trimmed
/// input as a float with the given decimal separator and
/// optional thousand separators, writing the normalized form
/// (decimal separator rewritten to '.') into `out`. Returns the
/// written length, or None on any invalid shape or trailing
/// junk. `tsd_sep` is the thousand-separator byte set up to its
/// first NUL; a NUL input byte always counts as a separator,
/// matching the original strchr(tsd_sep, 0) terminator hit.
/// Reads at end-of-input see `end_byte`, the byte just past the
/// trimmed input (a trimmed whitespace byte or the zend_string
/// NUL terminator), matching the original pointer reads; a
/// decimal separator matching it consumes past the end and
/// fails, as in the original.
pub fn scan_float(
    s: &[u8],
    dec_sep: u8,
    allow_thousand: bool,
    tsd_sep: &[u8],
    end_byte: u8,
    out: &mut [u8],
) -> Option<usize> {
    let at = |i: usize| -> u8 { s.get(i).copied().unwrap_or(end_byte) };
    let mut i = 0usize;
    let mut w = 0usize;
    if i < s.len() && (at(i) == b'+' || at(i) == b'-') {
        out[w] = at(i);
        w += 1;
        i += 1;
    }
    let mut first = true;
    loop {
        let mut n = 0usize;
        while i < s.len() && at(i).is_ascii_digit() {
            n += 1;
            out[w] = at(i);
            w += 1;
            i += 1;
        }
        if i == s.len() || at(i) == dec_sep || at(i) == b'e' || at(i) == b'E' {
            if !first && n != 3 {
                return None;
            }
            if at(i) == dec_sep {
                if i >= s.len() {
                    return None;
                }
                out[w] = b'.';
                w += 1;
                i += 1;
                while i < s.len() && at(i).is_ascii_digit() {
                    out[w] = at(i);
                    w += 1;
                    i += 1;
                }
            }
            if at(i) == b'e' || at(i) == b'E' {
                if i >= s.len() {
                    return None;
                }
                out[w] = at(i);
                w += 1;
                i += 1;
                if i < s.len() && (at(i) == b'+' || at(i) == b'-') {
                    out[w] = at(i);
                    w += 1;
                    i += 1;
                }
                while i < s.len() && at(i).is_ascii_digit() {
                    out[w] = at(i);
                    w += 1;
                    i += 1;
                }
            }
            break;
        }
        if !(allow_thousand && (at(i) == 0 || tsd_sep.contains(&at(i)))) {
            return None;
        }
        if if first { n < 1 || n > 3 } else { n != 3 } {
            return None;
        }
        first = false;
        i += 1;
    }
    if i != s.len() {
        return None;
    }
    Some(w)
}


/// php_filter_validate_url decision logic after URI parsing.
/// Scheme matching keeps C's asymmetry: http/https compare ASCII
/// case-insensitively (zend_binary_strcasecmp), while the
/// mailto/news/file host exemptions compare case-sensitively
/// (zend_string_equals_cstr). Host/userinfo validity booleans are
/// computed by the adapter (they need zend_string/locale access);
/// `userinfo_valid` already folds in absent user/password.
/// Returns true when the URL is valid.
#[allow(clippy::too_many_arguments)]
pub fn validate_url_decision(
    scheme: Option<&[u8]>,
    host_present: bool,
    path_present: bool,
    query_present: bool,
    path_required: bool,
    query_required: bool,
    parser_is_php_parse_url: bool,
    host_is_valid_ipv6: bool,
    host_is_valid_domain: bool,
    userinfo_valid: bool,
) -> bool {
    let is_http = scheme.is_some_and(|s| {
        s.eq_ignore_ascii_case(b"http") || s.eq_ignore_ascii_case(b"https")
    });
    if is_http {
        if !host_present {
            return false;
        }
        if parser_is_php_parse_url && !host_is_valid_ipv6 && !host_is_valid_domain {
            return false;
        }
    }
    let scheme = match scheme {
        Some(s) => s,
        None => return false,
    };
    if !host_present && scheme != b"mailto" && scheme != b"news" && scheme != b"file" {
        return false;
    }
    if path_required && !path_present {
        return false;
    }
    if query_required && !query_present {
        return false;
    }
    if parser_is_php_parse_url && !userinfo_valid {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parse() {
        assert_eq!(parse_hex(b"ff"), Some(255));
        assert_eq!(parse_hex(b"FF"), Some(255));
        assert_eq!(parse_hex(b""), Some(0));
        assert_eq!(parse_hex(b"7fffffffffffffff"), Some(i64::MAX));
        assert_eq!(parse_hex(b"8000000000000000"), Some(i64::MIN));
        assert_eq!(parse_hex(b"ffffffffffffffff"), Some(-1));
        assert_eq!(parse_hex(b"10000000000000000"), None);
        assert_eq!(parse_hex(b"fg"), None);
    }

    #[test]
    fn mac_shapes() {
        assert!(validate_mac(b"01:23:45:67:89:ab", None));
        assert!(validate_mac(b"01-23-45-67-89-AB", None));
        assert!(validate_mac(b"0123.4567.89ab", None));
        assert!(validate_mac(b"01:23:45:67:89:ab", Some(b':')));
        assert!(!validate_mac(b"01:23:45:67:89:ab", Some(b'-')));
        assert!(!validate_mac(b"01:23-45:67:89:ab", None));
        assert!(!validate_mac(b"01:23:45:67:89:ag", None));
        assert!(!validate_mac(b"0123:4567:89ab", None));
        assert!(!validate_mac(b"01:23:45:67:89", None));
        assert!(!validate_mac(b"", None));
    }
    #[test]
    fn domain_shapes() {
        let alnum = |c: u8| c.is_ascii_alphanumeric();
        assert!(validate_domain(b"example.com", true, alnum));
        assert!(validate_domain(b"example.com.", true, alnum));
        assert!(validate_domain(b"", false, alnum));
        assert!(!validate_domain(b"", true, alnum));
        assert!(!validate_domain(b".example.com", false, alnum));
        assert!(!validate_domain(b"example..com", false, alnum));
        assert!(!validate_domain(b"-example.com", true, alnum));
        assert!(validate_domain(b"-example.com", false, alnum));
        assert!(!validate_domain(b"example-.com", true, alnum));
        assert!(validate_domain(b"a-b.example", true, alnum));
        assert!(!validate_domain(b"example.com-", true, alnum));
        assert!(validate_domain(b"example.com-", false, alnum));
        assert!(!validate_domain(b"exa mple.com", true, alnum));
        assert!(validate_domain(&[b'a'; 63], true, alnum));
        assert!(!validate_domain(&[b'a'; 64], true, alnum));
        let d253 = [vec![b'a'; 63], vec![b'.'], vec![b'a'; 63], vec![b'.'],
                    vec![b'a'; 63], vec![b'.'], vec![b'a'; 61]].concat();
        assert_eq!(d253.len(), 253);
        assert!(validate_domain(&d253, false, alnum));
        let mut d254 = d253.clone(); d254.push(b'a');
        assert!(!validate_domain(&d254, false, alnum));
        assert!(!validate_domain(&[b'a'; 253], false, alnum));
    }

    #[test]
    fn userinfo_shapes() {
        let alpha = |c: u8| c.is_ascii_alphabetic();
        let digit = |c: u8| c.is_ascii_digit();
        let xdigit = |c: u8| c.is_ascii_hexdigit();
        assert!(is_userinfo_valid(b"user.name-1_~!$&'()*+,;=:", alpha, digit, xdigit));
        assert!(is_userinfo_valid(b"", alpha, digit, xdigit));
        assert!(is_userinfo_valid(b"a%1fb", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a%afb", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a%1", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a%", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a b", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a/b", alpha, digit, xdigit));
        assert!(is_userinfo_valid(b"a\0b", alpha, digit, xdigit));
    }

    #[test]
    fn ipv6_hostname_brackets() {
        assert_eq!(ipv6_hostname_inner(b"[::1]"), Some(&b"::1"[..]));
        assert_eq!(ipv6_hostname_inner(b"[]"), Some(&b""[..]));
        assert_eq!(ipv6_hostname_inner(b"::1"), None);
        assert_eq!(ipv6_hostname_inner(b"["), None);
        assert_eq!(ipv6_hostname_inner(b""), None);
        assert_eq!(ipv6_hostname_inner(b"[::1"), None);
    }
    #[test]
    fn ipv4_shapes() {
        let mut ip = [0i32; 8];
        assert!(validate_ipv4(b"192.168.0.1", &mut ip));
        assert_eq!(&ip[..4], &[192, 168, 0, 1]);
        assert!(validate_ipv4(b"0.0.0.0", &mut ip));
        assert!(validate_ipv4(b"255.255.255.255", &mut ip));
        assert!(!validate_ipv4(b"256.0.0.1", &mut ip));
        assert!(!validate_ipv4(b"01.2.3.4", &mut ip));
        assert!(!validate_ipv4(b"00.2.3.4", &mut ip));
        assert!(!validate_ipv4(b"1.2.3", &mut ip));
        assert!(!validate_ipv4(b"1.2.3.4.5", &mut ip));
        assert!(!validate_ipv4(b"1.2.3.4 ", &mut ip));
        assert!(!validate_ipv4(b"", &mut ip));
        assert!(!validate_ipv4(b"1..2.3", &mut ip));
        assert!(!validate_ipv4(b"1234.1.1.1", &mut ip));
    }

    #[test]
    fn ipv6_shapes() {
        assert!(validate_ipv6(b"::1", None));
        assert!(validate_ipv6(b"::", None));
        assert!(validate_ipv6(b"2001:db8::1", None));
        assert!(validate_ipv6(b"1:2:3:4:5:6:7:8", None));
        assert!(!validate_ipv6(b"1:2:3:4:5:6:7:8:9", None));
        assert!(!validate_ipv6(b"1::2::3", None));
        assert!(!validate_ipv6(b":1:2:3:4:5:6:7:8", None));
        assert!(!validate_ipv6(b"12345::", None));
        assert!(!validate_ipv6(b"gggg::", None));
        assert!(!validate_ipv6(b"1.2.3.4", None));
        assert!(validate_ipv6(b"::ffff:192.168.0.1", None));
        assert!(validate_ipv6(b"::192.168.0.1", None));
        assert!(!validate_ipv6(b"::ffff:999.1.1.1", None));
        assert!(!validate_ipv6(b"", None));
        let mut ip = [0i32; 8];
        assert!(validate_ipv6(b"2001:db8::1", Some(&mut ip)));
        assert_eq!(ip, [0x2001, 0xdb8, 0, 0, 0, 0, 0, 1]);
        assert!(validate_ipv6(b"::ffff:192.168.0.1", Some(&mut ip)));
        assert_eq!(ip, [0, 0, 0, 0, 0, 0xffff, 0xc0a8, 1]);
    }

    #[test]
    fn ip_status_flags() {
        assert_eq!(ipv4_status_flags(&[10, 0, 0, 1]), (false, false, true, true));
        assert_eq!(ipv4_status_flags(&[192, 168, 1, 1]), (false, false, true, true));
        assert_eq!(ipv4_status_flags(&[127, 0, 0, 1]), (false, true, false, true));
        assert_eq!(ipv4_status_flags(&[8, 8, 8, 8]), (false, false, false, false));
        assert_eq!(ipv6_status_flags(&[0, 0, 0, 0, 0, 0, 0, 1]), (false, true, false, true));
        assert_eq!(ipv6_status_flags(&[0xfe80, 0, 0, 0, 0, 0, 0, 1]), (false, true, false, true));
        assert_eq!(ipv6_status_flags(&[0x2001, 0xdb8, 0, 0, 0, 0, 0, 1]), (false, false, false, true));
    }
    #[test]
    fn int_octal_parse() {
        assert_eq!(parse_int(b"0"), Some(0));
        assert_eq!(parse_int(b"-0"), Some(0));
        assert_eq!(parse_int(b"+0"), Some(0));
        assert_eq!(parse_int(b"123"), Some(123));
        assert_eq!(parse_int(b"-123"), Some(-123));
        assert_eq!(parse_int(b"0123"), None);
        assert_eq!(parse_int(b""), None);
        assert_eq!(parse_int(b"-"), None);
        assert_eq!(parse_int(b"12a"), None);
        assert_eq!(parse_int(b"9223372036854775807"), Some(i64::MAX));
        assert_eq!(parse_int(b"9223372036854775808"), None);
        assert_eq!(parse_int(b"-9223372036854775808"), Some(i64::MIN));
        assert_eq!(parse_int(b"-9223372036854775809"), None);
        assert_eq!(parse_octal(b""), Some(0));
        assert_eq!(parse_octal(b"777"), Some(511));
        assert_eq!(parse_octal(b"8"), None);
        assert_eq!(parse_octal(b"1777777777777777777777"), Some(-1));
        assert_eq!(parse_octal(b"2000000000000000000000"), None);
    }
    #[test]
    fn boolean_parse() {
        let lower = |c: u8| c.to_ascii_lowercase();
        assert_eq!(parse_boolean(b"", lower), 0);
        assert_eq!(parse_boolean(b"  \t\r\n", lower), 0);
        assert_eq!(parse_boolean(b"1", lower), 1);
        assert_eq!(parse_boolean(b"0", lower), 0);
        assert_eq!(parse_boolean(b" ON ", lower), 1);
        assert_eq!(parse_boolean(b"No", lower), 0);
        assert_eq!(parse_boolean(b"yEs", lower), 1);
        assert_eq!(parse_boolean(b"off", lower), 0);
        assert_eq!(parse_boolean(b"TRUE", lower), 1);
        assert_eq!(parse_boolean(b"False", lower), 0);
        assert_eq!(parse_boolean(b"2", lower), -1);
        assert_eq!(parse_boolean(b"truthy", lower), -1);
        assert_eq!(parse_boolean(b"\x0ctrue", lower), -1);
        assert_eq!(EMAIL_REGEXP_UNICODE.len(), 1097);
        assert_eq!(EMAIL_REGEXP.len(), 1072);
    }
    #[test]
    fn float_trim_and_scan() {
        assert_eq!(trim_float_input(b" \t\r\x0b\n1.5 \n"), b"1.5");
        assert_eq!(trim_float_input(b"   "), b"");
        let mut out = [0u8; 64];
        let scan = |s: &[u8], dec: u8, allow: bool, tsd: &[u8], out: &mut [u8]| {
            scan_float(s, dec, allow, tsd, 0, out).map(|w| out[..w].to_vec())
        };
        assert_eq!(scan(b"-1,234.5e+2", b'.', true, b"',.", &mut out).unwrap(), b"-1234.5e+2");
        assert_eq!(scan(b"1,23", b'.', true, b"',.", &mut out), None);
        assert_eq!(scan(b"1234,567", b'.', true, b"',.", &mut out), None);
        assert_eq!(scan(b"1,234", b'.', false, b"',.", &mut out), None);
        assert_eq!(scan(b"1\x00234", b'.', true, b"',.", &mut out).unwrap(), b"1234");
        assert_eq!(scan(b"1,5", b',', false, b"", &mut out).unwrap(), b"1.5");
        assert_eq!(scan(b"1\x005", 0, false, b"", &mut out).unwrap(), b"1.5");
        assert_eq!(scan(b"1.5x", b'.', false, b"", &mut out), None);
        assert_eq!(scan(b".5", b'.', false, b"", &mut out).unwrap(), b".5");
        assert_eq!(scan(b"5.", b'.', false, b"", &mut out).unwrap(), b"5.");
        assert_eq!(scan(b"1e", b'.', false, b"", &mut out).unwrap(), b"1e");
        // end_byte is the trimmed trailing byte: dec_sep NUL does
        // not match it, dec_sep newline does and overruns.
        assert_eq!(
            scan_float(b"-3", 0, false, b"", b'\n', &mut out).map(|w| out[..w].to_vec()).unwrap(),
            b"-3"
        );
        assert_eq!(scan_float(b"1.5", b'\n', false, b"", b'\n', &mut out), None);
    }


    #[test]
    fn validate_url_rules() {
        let v = |scheme, host, path, query, pr, qr, php, v6, dom, ui| {
            validate_url_decision(scheme, host, path, query, pr, qr, php, v6, dom, ui)
        };
        assert!(v(Some(b"http"), true, true, false, false, false, true, false, true, true));
        assert!(v(Some(b"HTTP"), true, false, false, false, false, true, true, false, true));
        assert!(!v(Some(b"https"), false, true, false, false, false, true, false, false, true));
        assert!(!v(Some(b"http"), true, true, false, false, false, true, false, false, true));
        // non-php parser skips domain and userinfo checks
        assert!(v(Some(b"http"), true, true, false, false, false, false, false, false, false));
        assert!(!v(Some(b"http"), true, true, false, false, false, true, false, true, false));
        // host exemptions are case-sensitive
        assert!(v(Some(b"mailto"), false, true, false, false, false, true, false, false, true));
        assert!(!v(Some(b"MAILTO"), false, true, false, false, false, true, false, false, true));
        assert!(v(Some(b"file"), false, true, false, false, false, true, false, false, true));
        assert!(!v(None, true, true, true, false, false, true, false, true, true));
        assert!(!v(Some(b"ftp"), true, false, false, true, false, true, false, true, true));
        assert!(!v(Some(b"ftp"), true, true, false, false, true, true, false, true, true));
    }
}
