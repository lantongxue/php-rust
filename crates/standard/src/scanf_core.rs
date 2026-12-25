#![forbid(unsafe_code)]

//! Safe kernels for ext/standard scanf.c: ValidateFormat and the
//! %[...] charset builder/membership test. The unsafe adapter in
//! ext_standard_scanf.rs owns the C string, the zend_value_error
//! reporting and the emalloc'd charset buffers; it hands plain
//! slices in here. The locale isdigit predicate comes from the
//! adapter (__ctype_b_loc), so non-C-locale behaviour is unchanged.
//! Format bytes past the end read as NUL, matching the C string.

pub const SCAN_SUPPRESS: i32 = 0x2;
pub const SCAN_WIDTH: i32 = 0x8;
pub const SCAN_MAX_ARGS: i32 = 0xff;
const STATIC_LIST_SIZE: i32 = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum ValidateError {
    /// cannot mix "%" and "%n$" conversion specifiers
    Mix,
    /// Unmatched [ in format string
    UnmatchedBracket,
    /// Bad scan conversion character "%c"
    BadConversion(u8),
    /// "%n$" argument index out of range (got_xpg) or
    /// Different numbers of variable names and field specifiers
    OutOfRange { got_xpg: bool },
    /// Variable is assigned by multiple "%n$" conversion specifiers
    MultipleAssign,
    /// Variable is not assigned by any conversion specifiers
    NotAssigned,
}

fn byte_at(format: &[u8], i: usize) -> u8 {
    format.get(i).copied().unwrap_or(0)
}

/// strtoull(..., 10) starting at `pos`: returns (value as i32, end pos).
/// The first byte is known to be a digit (locale predicate), digits
/// themselves are ASCII; overflow saturates like strtoull.
fn strtoull10(format: &[u8], pos: usize) -> (i32, usize) {
    let mut value: u64 = 0;
    let mut i = pos;
    while byte_at(format, i).is_ascii_digit() {
        let d = (byte_at(format, i) - b'0') as u64;
        value = value
            .checked_mul(10)
            .and_then(|v| v.checked_add(d))
            .unwrap_or(u64::MAX);
        i += 1;
    }
    (value as i32, i)
}

/// ValidateFormat: on success returns the total number of variables
/// (the C totalSubs out-param).
pub fn validate_format(
    format: &[u8],
    num_vars_in: i32,
    isdigit: impl Fn(u8) -> bool,
) -> Result<i32, ValidateError> {
    let mut num_vars = num_vars_in;
    let mut nspace = STATIC_LIST_SIZE;
    if num_vars > nspace {
        nspace = num_vars;
    }
    let mut nassign = vec![0i32; nspace as usize];
    let mut got_sequential = false;
    let mut got_xpg = false;
    let mut obj_index: i32 = 0;
    let mut xpg_size: i32 = 0;
    let mut pos = 0usize; // C `format` cursor
    loop {
        if byte_at(format, pos) == 0 {
            break;
        }
        let mut ch = byte_at(format, pos);
        pos += 1;
        let mut flags = 0i32;
        if ch != b'%' {
            continue;
        }
        ch = byte_at(format, pos);
        pos += 1;
        if ch == b'%' {
            continue;
        }
        if ch == b'*' {
            flags |= SCAN_SUPPRESS;
            ch = byte_at(format, pos);
            pos += 1;
        } else if isdigit(ch) {
            let (value, end) = strtoull10(format, pos - 1);
            if byte_at(format, end) == b'$' {
                pos = end + 1;
                ch = byte_at(format, pos);
                pos += 1;
                got_xpg = true;
                if got_sequential {
                    return Err(ValidateError::Mix);
                }
                if value < 1 || (php_zend_type_core::value_is_nonzero(num_vars) && value > num_vars) {
                    return Err(ValidateError::OutOfRange { got_xpg });
                }
                if php_zend_type_core::value_is_zero(num_vars) {
                    if value > SCAN_MAX_ARGS {
                        return Err(ValidateError::OutOfRange { got_xpg });
                    }
                    xpg_size = xpg_size.max(value);
                }
                obj_index = value - 1;
            } else {
                got_sequential = true;
                if got_xpg {
                    return Err(ValidateError::Mix);
                }
            }
        } else {
            got_sequential = true;
            if got_xpg {
                return Err(ValidateError::Mix);
            }
        }
        if isdigit(ch) {
            let (_value, end) = strtoull10(format, pos - 1);
            pos = end;
            flags |= SCAN_WIDTH;
            ch = byte_at(format, pos);
            pos += 1;
        }
        if ch == b'l' || ch == b'L' || ch == b'h' {
            ch = byte_at(format, pos);
            pos += 1;
        }
        if php_zend_type_core::flags_are_clear(flags, SCAN_SUPPRESS) && php_zend_type_core::value_is_nonzero(num_vars) && obj_index >= num_vars {
            return Err(ValidateError::OutOfRange { got_xpg });
        }
        match ch {
            b'n' | b'd' | b'D' | b'i' | b'o' | b'x' | b'X' | b'u' | b'f' | b'e' | b'E'
            | b'g' | b's' | b'c' => {}
            b'[' => {
                // scan to the closing ], honouring ^ and a literal
                // leading ]; running off the end is unmatched
                if byte_at(format, pos) == 0 {
                    return Err(ValidateError::UnmatchedBracket);
                }
                ch = byte_at(format, pos);
                pos += 1;
                if ch == b'^' {
                    if byte_at(format, pos) == 0 {
                        return Err(ValidateError::UnmatchedBracket);
                    }
                    ch = byte_at(format, pos);
                    pos += 1;
                }
                if ch == b']' {
                    if byte_at(format, pos) == 0 {
                        return Err(ValidateError::UnmatchedBracket);
                    }
                    ch = byte_at(format, pos);
                    pos += 1;
                }
                while ch != b']' {
                    if byte_at(format, pos) == 0 {
                        return Err(ValidateError::UnmatchedBracket);
                    }
                    ch = byte_at(format, pos);
                    pos += 1;
                }
            }
            _ => {
                return Err(ValidateError::BadConversion(ch));
            }
        }
        if php_zend_type_core::flags_are_clear(flags, SCAN_SUPPRESS) {
            if obj_index >= nspace {
                let old_nspace = nspace;
                if php_zend_type_core::value_is_nonzero(xpg_size) {
                    nspace = xpg_size;
                } else {
                    nspace += STATIC_LIST_SIZE;
                }
                nassign.resize(nspace as usize, 0);
                let _ = old_nspace;
            }
            nassign[obj_index as usize] += 1;
            obj_index += 1;
        }
    }
    if php_zend_type_core::value_is_zero(num_vars) {
        num_vars = if php_zend_type_core::value_is_nonzero(xpg_size) { xpg_size } else { obj_index };
    }
    for i in 0..num_vars {
        if nassign[i as usize] > 1 {
            return Err(ValidateError::MultipleAssign);
        } else if php_zend_type_core::value_is_zero(xpg_size) && nassign[i as usize] == 0 {
            return Err(ValidateError::NotAssigned);
        }
    }
    Ok(num_vars)
}

/// First BuildCharSet pass: (exclude, chars capacity, ranges capacity)
/// exactly as the C allocation sizing computes them. `format` starts
/// just after "%[" and is known to contain a closing ']'.
pub fn charset_alloc_sizes(format: &[u8]) -> (bool, usize, usize) {
    let mut pos = 0usize;
    let mut exclude = false;
    if byte_at(format, pos) == b'^' {
        exclude = true;
        pos += 1;
    }
    let start = pos;
    let mut end = pos + 1;
    let mut ch = byte_at(format, pos);
    if ch == b']' {
        ch = byte_at(format, end);
        end += 1;
    }
    let mut nranges = 0usize;
    while ch != b']' {
        if ch == b'-' {
            nranges += 1;
        }
        ch = byte_at(format, end);
        end += 1;
    }
    (exclude, end - start - 1, nranges)
}

/// Second BuildCharSet pass: fill `chars` / `ranges` (capacities from
/// charset_alloc_sizes), returning (nchars, nranges, consumed) where
/// consumed is the offset just past the closing ']'. Byte compares
/// are signed-char compares, as in C.
pub fn build_charset(
    format: &[u8],
    chars: &mut [u8],
    ranges: &mut [(i8, i8)],
) -> (usize, usize, usize) {
    let mut pos = 0usize;
    if byte_at(format, pos) == b'^' {
        pos += 1;
    }
    let mut nchars = 0usize;
    let mut nranges = 0usize;
    let mut ch = byte_at(format, pos);
    pos += 1;
    let mut start = ch as i8;
    if ch == b']' || ch == b'-' {
        chars[nchars] = ch;
        nchars += 1;
        ch = byte_at(format, pos);
        pos += 1;
    }
    while ch != b']' {
        if byte_at(format, pos) == b'-' {
            start = ch as i8;
        } else if ch == b'-' {
            if byte_at(format, pos) == b']' {
                chars[nchars] = start as u8;
                nchars += 1;
                chars[nchars] = ch;
                nchars += 1;
            } else {
                ch = byte_at(format, pos);
                pos += 1;
                if start < ch as i8 {
                    ranges[nranges] = (start, ch as i8);
                } else {
                    ranges[nranges] = (ch as i8, start);
                }
                nranges += 1;
            }
        } else {
            chars[nchars] = ch;
            nchars += 1;
        }
        ch = byte_at(format, pos);
        pos += 1;
    }
    (nchars, nranges, pos)
}

pub fn char_in_set(
    exclude: bool,
    chars: &[u8],
    ranges: &[(i8, i8)],
    c: i32,
) -> bool {
    let ch = c as i8;
    let mut matched = chars.iter().any(|&x| x as i8 == ch);
    if !matched {
        matched = ranges.iter().any(|&(lo, hi)| lo <= ch && ch <= hi);
    }
    if exclude {
        !matched
    } else {
        matched
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn isdigit(c: u8) -> bool {
        c.is_ascii_digit()
    }

    #[test]
    fn validate() {
        assert_eq!(validate_format(b"%d %s", 2, isdigit), Ok(2));
        assert_eq!(validate_format(b"%d %s", 0, isdigit), Ok(2));
        assert_eq!(validate_format(b"%% %*d %2$s %1$d", 2, isdigit), Ok(2));
        assert_eq!(validate_format(b"%2$s %1$d", 0, isdigit), Ok(2));
        assert_eq!(
            validate_format(b"%d %1$s", 2, isdigit),
            Err(ValidateError::Mix)
        );
        assert_eq!(
            validate_format(b"%1$d %s", 2, isdigit),
            Err(ValidateError::Mix)
        );
        assert_eq!(
            validate_format(b"%3$d", 2, isdigit),
            Err(ValidateError::OutOfRange { got_xpg: true })
        );
        assert_eq!(
            validate_format(b"%d %d", 1, isdigit),
            Err(ValidateError::OutOfRange { got_xpg: false })
        );
        assert_eq!(
            validate_format(b"%q", 1, isdigit),
            Err(ValidateError::BadConversion(b'q'))
        );
        assert_eq!(
            validate_format(b"%[abc", 1, isdigit),
            Err(ValidateError::UnmatchedBracket)
        );
        assert_eq!(validate_format(b"%[^]a-z]", 1, isdigit), Ok(1));
        assert_eq!(
            validate_format(b"%1$d %1$d", 2, isdigit),
            Err(ValidateError::MultipleAssign)
        );
        assert_eq!(
            validate_format(b"%*d", 1, isdigit),
            Err(ValidateError::NotAssigned)
        );
        assert_eq!(validate_format(b"%10ld %5c", 2, isdigit), Ok(2));
        assert_eq!(validate_format(b"", 0, isdigit), Ok(0));
    }

    #[test]
    fn charset() {
        let (exclude, cap, rcap) = charset_alloc_sizes(b"^]a-z0-9-]");
        assert!(exclude);
        let mut chars = vec![0u8; cap];
        let mut ranges = vec![(0i8, 0i8); rcap];
        let (nchars, nranges, consumed) =
            build_charset(b"^]a-z0-9-]", &mut chars, &mut ranges);
        assert_eq!(consumed, 10);
        assert!(char_in_set(exclude, &chars[..nchars], &ranges[..nranges], b'!' as i32));
        assert!(!char_in_set(exclude, &chars[..nchars], &ranges[..nranges], b'm' as i32));
        assert!(!char_in_set(exclude, &chars[..nchars], &ranges[..nranges], b']' as i32));
        assert!(!char_in_set(exclude, &chars[..nchars], &ranges[..nranges], b'-' as i32));
        assert!(!char_in_set(exclude, &chars[..nchars], &ranges[..nranges], b'5' as i32));
    }
}
