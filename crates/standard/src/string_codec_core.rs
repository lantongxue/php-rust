#![forbid(unsafe_code)]

//! Safe byte-codec kernels for ext/standard string functions.
//! The unsafe adapters in src/ext_standard_string.rs own the
//! zend_string allocation and hand plain slices in here.

const HEX: &[u8; 16] = b"0123456789abcdef";

/// bin2hex core: `out` must be exactly `2 * input.len()` bytes.
pub fn hex_encode(input: &[u8], out: &mut [u8]) {
    debug_assert_eq!(out.len(), input.len() * 2);
    for (i, &byte) in input.iter().enumerate() {
        out[2 * i] = HEX[(byte >> 4) as usize];
        out[2 * i + 1] = HEX[(byte & 0x0f) as usize];
    }
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// hex2bin core: `input` must be even length, `out` exactly
/// `input.len() / 2` bytes. Returns false on the first
/// non-hexadecimal byte, matching php_hex2bin's NULL return.
pub fn hex_decode(input: &[u8], out: &mut [u8]) -> bool {
    debug_assert_eq!(input.len() % 2, 0);
    debug_assert_eq!(out.len(), input.len() / 2);
    for (i, pair) in input.chunks_exact(2).enumerate() {
        let hi = match hex_value(pair[0]) {
            Some(v) => v,
            None => return false,
        };
        let lo = match hex_value(pair[1]) {
            Some(v) => v,
            None => return false,
        };
        out[i] = (hi << 4) | lo;
    }
    true
}

/// str_rot13 core.
pub fn rot13(input: &[u8], out: &mut [u8]) {
    debug_assert_eq!(out.len(), input.len());
    for (dst, &byte) in out.iter_mut().zip(input.iter()) {
        *dst = match byte {
            b'a'..=b'm' | b'A'..=b'M' => byte + 13,
            b'n'..=b'z' | b'N'..=b'Z' => byte - 13,
            _ => byte,
        };
    }
}

/// nl2br core, counting pass: number of line breaks, where a
/// "\r\n" or "\n\r" pair counts once (php nl2br semantics).
pub fn nl2br_count(input: &[u8]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'\r' | b'\n' => {
                let other = if input[i] == b'\r' { b'\n' } else { b'\r' };
                if input.get(i + 1) == Some(&other) {
                    i += 1;
                }
                count += 1;
            }
            _ => {}
        }
        i += 1;
    }
    count
}

/// nl2br core, writing pass: `out` must be exactly
/// `input.len() + nl2br_count(input) * repl_len` bytes where
/// repl_len is 6 for XHTML ("<br />") or 4 ("<br>").
pub fn nl2br_write(input: &[u8], is_xhtml: bool, out: &mut [u8]) {
    let repl: &[u8] = if is_xhtml { b"<br />" } else { b"<br>" };
    debug_assert_eq!(out.len(), input.len() + nl2br_count(input) * repl.len());
    let mut o = 0;
    let mut i = 0;
    while i < input.len() {
        let byte = input[i];
        if byte == b'\r' || byte == b'\n' {
            out[o..o + repl.len()].copy_from_slice(repl);
            o += repl.len();
            let other = if byte == b'\r' { b'\n' } else { b'\r' };
            if input.get(i + 1) == Some(&other) {
                out[o] = byte;
                o += 1;
                i += 1;
            }
        }
        out[o] = input[i];
        o += 1;
        i += 1;
    }
    debug_assert_eq!(o, out.len());
}

/// utf8_encode core (ISO-8859-1 to UTF-8): `out` must hold
/// `2 * input.len()` bytes; returns bytes written.
pub fn latin1_to_utf8(input: &[u8], out: &mut [u8]) -> usize {
    debug_assert!(out.len() >= input.len() * 2);
    let mut o = 0;
    for &byte in input {
        if byte < 0x80 {
            out[o] = byte;
            o += 1;
        } else {
            out[o] = 0xc0 | (byte >> 6);
            out[o + 1] = 0x80 | (byte & 0x3f);
            o += 2;
        }
    }
    o
}

fn utf8_lead(byte: u8) -> bool {
    byte < 0x80 || (0xc2..=0xf4).contains(&byte)
}

fn utf8_trail(byte: u8) -> bool {
    (0x80..=0xbf).contains(&byte)
}

/// Faithful port of php_next_utf8_char (ext/standard/html.c
/// get_next_char cs_utf_8): returns (code point, new cursor),
/// or None with the failure advance applied to the cursor.
fn next_utf8_char(input: &[u8], cursor: usize) -> (Option<u32>, usize) {
    let avail = input.len() - cursor;
    if avail < 1 {
        return (None, cursor + 1);
    }
    let c = input[cursor];
    if c < 0x80 {
        (Some(c as u32), cursor + 1)
    } else if c < 0xc2 {
        (None, cursor + 1)
    } else if c < 0xe0 {
        if avail < 2 {
            return (None, cursor + 1);
        }
        if !utf8_trail(input[cursor + 1]) {
            return (None, cursor + if utf8_lead(input[cursor + 1]) { 1 } else { 2 });
        }
        let ch = ((c as u32 & 0x1f) << 6) | (input[cursor + 1] as u32 & 0x3f);
        if ch < 0x80 {
            return (None, cursor + 2);
        }
        (Some(ch), cursor + 2)
    } else if c < 0xf0 {
        if avail < 3 || !utf8_trail(input[cursor + 1]) || !utf8_trail(input[cursor + 2]) {
            if avail < 2 || utf8_lead(input[cursor + 1]) {
                return (None, cursor + 1);
            } else if avail < 3 || utf8_lead(input[cursor + 2]) {
                return (None, cursor + 2);
            } else {
                return (None, cursor + 3);
            }
        }
        let ch = ((c as u32 & 0x0f) << 12)
            | ((input[cursor + 1] as u32 & 0x3f) << 6)
            | (input[cursor + 2] as u32 & 0x3f);
        if ch < 0x800 || (0xd800..=0xdfff).contains(&ch) {
            return (None, cursor + 3);
        }
        (Some(ch), cursor + 3)
    } else if c < 0xf5 {
        if avail < 4
            || !utf8_trail(input[cursor + 1])
            || !utf8_trail(input[cursor + 2])
            || !utf8_trail(input[cursor + 3])
        {
            if avail < 2 || utf8_lead(input[cursor + 1]) {
                return (None, cursor + 1);
            } else if avail < 3 || utf8_lead(input[cursor + 2]) {
                return (None, cursor + 2);
            } else if avail < 4 || utf8_lead(input[cursor + 3]) {
                return (None, cursor + 3);
            } else {
                return (None, cursor + 4);
            }
        }
        let ch = ((c as u32 & 0x07) << 18)
            | ((input[cursor + 1] as u32 & 0x3f) << 12)
            | ((input[cursor + 2] as u32 & 0x3f) << 6)
            | (input[cursor + 3] as u32 & 0x3f);
        if !(0x10000..=0x10ffff).contains(&ch) {
            return (None, cursor + 4);
        }
        (Some(ch), cursor + 4)
    } else {
        (None, cursor + 1)
    }
}

/// utf8_decode core (UTF-8 to ISO-8859-1): invalid sequences and
/// code points above 0xff become '?', exactly like php_utf8_decode.
/// `out` must hold `input.len()` bytes; returns bytes written.
pub fn utf8_to_latin1(input: &[u8], out: &mut [u8]) -> usize {
    debug_assert!(out.len() >= input.len());
    let mut pos = 0;
    let mut o = 0;
    while pos < input.len() {
        let (ch, next) = next_utf8_char(input, pos);
        pos = next;
        out[o] = match ch {
            Some(c) if c <= 0xff => c as u8,
            _ => b'?',
        };
        o += 1;
    }
    o
}

/// str_increment core: input is non-empty ASCII alphanumeric
/// (validated by the adapter). `out` must hold `input.len() + 1`
/// bytes; returns bytes written (input.len() or input.len() + 1
/// on carry out of the most significant position).
pub fn str_increment(input: &[u8], out: &mut [u8]) -> usize {
    debug_assert!(!input.is_empty());
    debug_assert!(out.len() >= input.len() + 1);
    out[..input.len()].copy_from_slice(input);
    let mut position = input.len() - 1;
    loop {
        let c = out[position];
        let carry = match c {
            b'z' | b'Z' => {
                out[position] = c - 25;
                true
            }
            b'9' => {
                out[position] = b'0';
                true
            }
            _ => {
                out[position] = c + 1;
                false
            }
        };
        if !carry {
            return input.len();
        }
        if php_zend_type_core::value_is_zero(position) {
            // Carry out: shift right and prepend '1' for digit
            // strings, otherwise the wrapped first byte itself.
            out.copy_within(..input.len(), 1);
            out[0] = if out[1] == b'0' { b'1' } else { out[1] };
            return input.len() + 1;
        }
        position -= 1;
    }
}

/// str_decrement core: input is non-empty ASCII alphanumeric
/// not starting with '0' (validated by the adapter). `out` must
/// hold `input.len()` bytes; returns bytes written, or None
/// when the value is out of decrement range (single 'a'/'A').
pub fn str_decrement(input: &[u8], out: &mut [u8]) -> Option<usize> {
    debug_assert!(!input.is_empty());
    debug_assert!(out.len() >= input.len());
    out[..input.len()].copy_from_slice(input);
    let mut position = input.len() - 1;
    let carry = loop {
        let c = out[position];
        let carry = match c {
            b'a' | b'A' => {
                out[position] = c + 25;
                true
            }
            b'0' => {
                out[position] = b'9';
                true
            }
            _ => {
                out[position] = c - 1;
                false
            }
        };
        if !carry {
            break false;
        }
        if php_zend_type_core::value_is_zero(position) {
            break true;
        }
        position -= 1;
    };
    if carry || (out[0] == b'0' && input.len() > 1) {
        if php_zend_type_core::value_is_one(input.len()) {
            return None;
        }
        out.copy_within(1..input.len(), 0);
        return Some(input.len() - 1);
    }
    Some(input.len())
}

fn is_heb(byte: u8) -> bool {
    (224..=250).contains(&byte)
}

fn is_blank(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

fn is_newline(byte: u8) -> bool {
    byte == b'\n' || byte == b'\r'
}

fn is_punct(byte: u8) -> bool {
    matches!(byte,
        b'!'..=b'/' | b':'..=b'@' | b'['..=b'`' | b'{'..=b'~')
}

/// hebrev core: logical to visual Hebrew text conversion,
/// faithful port of PHP_FUNCTION(hebrev). Input is non-empty.
/// `heb` is scratch and `out` the result, both `input.len()`
/// bytes; the result is always exactly `input.len()` bytes.
pub fn hebrev(input: &[u8], max_chars: i64, heb: &mut [u8], out: &mut [u8]) {
    let len = input.len();
    debug_assert!(php_zend_type_core::value_is_positive(len) && heb.len() >= len && out.len() >= len);
    // Byte after the end reads as the terminating NUL in C.
    let at = |i: usize| -> u8 { input.get(i).copied().unwrap_or(0) };
    let mut block_start = 0usize;
    let mut block_end = 0usize;
    let mut target = len; // one past the next write position
    let mut heb_block = is_heb(input[0]);
    loop {
        if heb_block {
            while (is_heb(at(block_end + 1))
                || is_blank(at(block_end + 1))
                || is_punct(at(block_end + 1))
                || at(block_end + 1) == b'\n')
                && block_end < len - 1
            {
                block_end += 1;
            }
            for i in block_start..=block_end {
                target -= 1;
                heb[target] = match input[i] {
                    b'(' => b')',
                    b')' => b'(',
                    b'[' => b']',
                    b']' => b'[',
                    b'{' => b'}',
                    b'}' => b'{',
                    b'<' => b'>',
                    b'>' => b'<',
                    b'\\' => b'/',
                    b'/' => b'\\',
                    byte => byte,
                };
            }
            heb_block = false;
        } else {
            while !is_heb(at(block_end + 1))
                && at(block_end + 1) != b'\n'
                && block_end < len - 1
            {
                block_end += 1;
            }
            while (is_blank(input[block_end]) || is_punct(input[block_end]))
                && input[block_end] != b'/'
                && input[block_end] != b'-'
                && block_end > block_start
            {
                block_end -= 1;
            }
            for i in (block_start..=block_end).rev() {
                target -= 1;
                heb[target] = input[i];
            }
            heb_block = true;
        }
        block_start = block_end + 1;
        if block_end >= len - 1 {
            break;
        }
    }
    debug_assert_eq!(target, 0);

    // Line breaking pass over the visual text.
    let mut begin = len - 1;
    let mut end = len - 1;
    let mut o = 0usize;
    loop {
        let mut char_count: i64 = 0;
        while (php_zend_type_core::value_is_zero(max_chars) || (php_zend_type_core::value_is_positive(max_chars) && char_count < max_chars)) && php_zend_type_core::value_is_positive(begin) {
            char_count += 1;
            begin -= 1;
            if is_newline(heb[begin]) {
                while php_zend_type_core::value_is_positive(begin) && is_newline(heb[begin - 1]) {
                    begin -= 1;
                    char_count += 1;
                }
                break;
            }
        }
        if php_zend_type_core::value_is_nonnegative(max_chars) && char_count == max_chars {
            // Try to avoid breaking words.
            let mut new_char_count = char_count;
            let mut new_begin = begin;
            while php_zend_type_core::value_is_positive(new_char_count) {
                if is_blank(heb[new_begin]) || is_newline(heb[new_begin]) {
                    break;
                }
                new_begin += 1;
                new_char_count -= 1;
            }
            if php_zend_type_core::value_is_positive(new_char_count) {
                begin = new_begin;
            }
        }
        let orig_begin = begin;
        if is_blank(heb[begin]) {
            heb[begin] = b'\n';
        }
        while begin <= end && is_newline(heb[begin]) {
            begin += 1;
            if begin > end {
                break;
            }
        }
        if begin <= end {
            out[o..o + (end - begin + 1)].copy_from_slice(&heb[begin..=end]);
            o += end - begin + 1;
        }
        let mut i = orig_begin;
        while i <= end && is_newline(heb[i]) {
            out[o] = heb[i];
            o += 1;
            i += 1;
        }
        begin = orig_begin;
        if php_zend_type_core::value_is_zero(begin) {
            break;
        }
        begin -= 1;
        end = begin;
    }
    debug_assert_eq!(o, len);
}


/// basename core (php_basename): returns the byte range of the
/// basename inside `path`, or None when the ascii-compatible
/// scan finds only slashes (adapter returns zend_empty_string.get()).
/// The non-ascii locale branch walks multibyte characters via
/// the `mblen` callback (rest-of-string slice -> char length,
/// <=0 on error/end) and `mblen_reset` for the mblen(NULL, 0)
/// state reset after an invalid sequence, exactly as the C
/// code does. `suffix` None means no suffix argument; a suffix
/// is stripped only when strictly shorter than the basename.
pub fn basename_range<F: FnMut(&[u8]) -> i32, G: FnMut()>(
    path: &[u8],
    suffix: Option<&[u8]>,
    ascii_compatible: bool,
    mblen: &mut F,
    mblen_reset: &mut G,
) -> Option<(usize, usize)> {
    let (mut start, mut end);
    if ascii_compatible {
        end = path.len();
        while php_zend_type_core::value_is_positive(end) && path[end - 1] == b'/' {
            end -= 1;
        }
        if php_zend_type_core::value_is_zero(end) {
            return None;
        }
        start = end;
        while php_zend_type_core::value_is_positive(start) && path[start - 1] != b'/' {
            start -= 1;
        }
    } else {
        let mut state = 0;
        start = 0;
        end = 0;
        let mut pos = 0usize;
        while pos < path.len() {
            let mut inc_len = if path[pos] == 0 { 1 } else { mblen(&path[pos..]) };
            match inc_len {
                0 => break,
                1 => {
                    if path[pos] == b'/' {
                        if php_zend_type_core::value_is_one(state) {
                            state = 0;
                            end = pos;
                        }
                    } else if php_zend_type_core::value_is_zero(state) {
                        start = pos;
                        state = 1;
                    }
                }
                _ => {
                    if php_zend_type_core::value_is_negative(inc_len) {
                        inc_len = 1;
                        mblen_reset();
                    }
                    if php_zend_type_core::value_is_zero(state) {
                        start = pos;
                        state = 1;
                    }
                }
            }
            pos += inc_len as usize;
        }
        if php_zend_type_core::value_is_one(state) {
            end = pos;
        }
    }
    if let Some(suffix) = suffix {
        if suffix.len() < end - start && &path[end - suffix.len()..end] == suffix {
            end -= suffix.len();
        }
    }
    Some((start, end))
}

/// dirname core (zend_dirname): returns the new length and an
/// optional replacement byte for path[0] ('/' for root, '.' when
/// there is no slash). The adapter writes the replacement and
/// the terminating NUL, as zend_dirname mutates its buffer.
pub fn dirname_len(path: &[u8]) -> (usize, Option<u8>) {
    if path.is_empty() {
        return (0, None);
    }
    let mut end = path.len();
    while php_zend_type_core::value_is_positive(end) && path[end - 1] == b'/' {
        end -= 1;
    }
    if php_zend_type_core::value_is_zero(end) {
        return (1, Some(b'/'));
    }
    while php_zend_type_core::value_is_positive(end) && path[end - 1] != b'/' {
        end -= 1;
    }
    if php_zend_type_core::value_is_zero(end) {
        return (1, Some(b'.'));
    }
    // end is just past the slash separating the last component;
    // walk back over the slash run itself.
    let mut j = end - 1;
    while path[j] == b'/' {
        if php_zend_type_core::value_is_zero(j) {
            return (1, Some(b'/'));
        }
        j -= 1;
    }
    (j + 1, None)
}

/// dirname with levels: copies `path` into `out` (at least
/// path.len() bytes) and applies dirname_len repeatedly with
/// zend's loop semantics (stop when the length stops shrinking
/// or levels are exhausted). Returns the final length; the
/// result is out[..len]. `levels` must be >= 1.
pub fn dirname_levels(path: &[u8], levels: usize, out: &mut [u8]) -> usize {
    debug_assert!(levels >= 1);
    debug_assert!(out.len() >= path.len());
    out[..path.len()].copy_from_slice(path);
    let mut cur = path.len();
    let mut remaining = levels;
    loop {
        let (new_len, replacement) = dirname_len(&out[..cur]);
        if let Some(byte) = replacement {
            out[0] = byte;
        }
        let shrunk = new_len < cur;
        cur = new_len;
        remaining -= 1;
        if !(shrunk && php_zend_type_core::value_is_nonzero(remaining)) {
            break;
        }
    }
    cur
}

/// pathinfo extension core: byte offset where the extension
/// starts in a basename, or None when there is no dot.
pub fn pathinfo_extension_start(basename: &[u8]) -> Option<usize> {
    basename.iter().rposition(|&b| b == b'.').map(|idx| idx + 1)
}

/// pathinfo filename core: length of the filename part of a
/// basename (up to the last dot, or the whole basename).
pub fn pathinfo_filename_len(basename: &[u8]) -> usize {
    basename.iter().rposition(|&b| b == b'.').unwrap_or(basename.len())
}

/// addslashes core: offset of the first byte needing escape
/// (NUL, quote, double quote, backslash), if any.
pub fn addslashes_first_escape(input: &[u8]) -> Option<usize> {
    input
        .iter()
        .position(|&b| matches!(b, 0 | b'\'' | b'"' | b'\\'))
}

/// addslashes core: write `input` escaped into `out`
/// (capacity `2 * input.len()`), copying the first
/// `offset` bytes verbatim. Returns bytes written.
pub fn addslashes_write(input: &[u8], offset: usize, out: &mut [u8]) -> usize {
    out[..offset].copy_from_slice(&input[..offset]);
    let mut written = offset;
    for &byte in &input[offset..] {
        match byte {
            0 => {
                out[written] = b'\\';
                out[written + 1] = b'0';
                written += 2;
            }
            b'\'' | b'"' | b'\\' => {
                out[written] = b'\\';
                out[written + 1] = byte;
                written += 2;
            }
            _ => {
                out[written] = byte;
                written += 1;
            }
        }
    }
    written
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// php_tag_find: normalize `tag` (including angle brackets)
/// and check membership in the lowercased allow `set`
/// (treated as a C string, as strstr does).
fn tag_find(tag: &[u8], set: &[u8]) -> bool {
    if tag.is_empty() {
        return false;
    }
    let set = match set.iter().position(|&b| b == 0) {
        Some(end) => &set[..end],
        None => set,
    };
    let mut norm: Vec<u8> = Vec::with_capacity(tag.len() + 1);
    let mut state = 0;
    let mut done = false;
    let mut t = 0usize;
    let mut c = tag[0].to_ascii_lowercase();
    while !done {
        match c {
            b'<' => norm.push(c),
            b'>' => done = true,
            _ => {
                if !is_space(c) {
                    if php_zend_type_core::value_is_zero(state) {
                        state = 1;
                    }
                    let prev = if php_zend_type_core::value_is_zero(t) { 0 } else { tag[t - 1] };
                    let next = tag.get(t + 1).copied().unwrap_or(0);
                    if c != b'/' || (prev != b'<' && next != b'>') {
                        norm.push(c);
                    }
                } else if php_zend_type_core::value_is_one(state) {
                    done = true;
                }
            }
        }
        t += 1;
        c = tag.get(t).copied().unwrap_or(0).to_ascii_lowercase();
    }
    norm.push(b'>');
    set.windows(norm.len()).any(|w| w == norm.as_slice())
}

/// php_strip_tags_ex core: strip HTML/PHP tags from `buf`
/// in place, returning the new length. `allow` is the
/// allowed-tags string when present. Faithful port of the
/// C state machine (states 0 output, 1 tag, 2 PHP, 3
/// `<!`, 4 comment).
pub fn strip_tags(buf: &mut [u8], allow: Option<&[u8]>, allow_tag_spaces: bool) -> usize {
    let input: Vec<u8> = buf.to_vec();
    let len = input.len();
    let allow_lower: Option<Vec<u8>> =
        allow.map(|a| a.iter().map(|b| b.to_ascii_lowercase()).collect());
    let mut tbuf: Vec<u8> = Vec::new();
    let mut rp = 0usize;
    let mut p = 0usize;
    let mut lc: u8 = 0;
    let mut br: i32 = 0;
    let mut depth: i32 = 0;
    let mut in_q: u8 = 0;
    let mut state: u8 = 0;
    let mut is_xml = false;
    // Byte at p+offset, 0 past the end (estrndup NUL).
    let at = |input: &[u8], idx: isize| -> u8 {
        if php_zend_type_core::value_is_negative(idx) {
            0
        } else {
            input.get(idx as usize).copied().unwrap_or(0)
        }
    };
    'outer: loop {
        match state {
            0 => {
                if p >= len {
                    break 'outer;
                }
                let c = input[p];
                match c {
                    0 => {}
                    b'<' => {
                        if php_zend_type_core::value_is_nonzero(in_q) {
                            // break
                        } else if is_space(at(&input, p as isize + 1)) && !allow_tag_spaces {
                            buf[rp] = c;
                            rp += 1;
                        } else {
                            lc = b'<';
                            state = 1;
                            if allow_lower.is_some() {
                                tbuf.push(b'<');
                            }
                            p += 1;
                            continue 'outer;
                        }
                    }
                    b'>' => {
                        if php_zend_type_core::value_is_nonzero(depth) {
                            depth -= 1;
                        } else if php_zend_type_core::value_is_nonzero(in_q) {
                            // break
                        } else {
                            buf[rp] = c;
                            rp += 1;
                        }
                    }
                    _ => {
                        buf[rp] = c;
                        rp += 1;
                    }
                }
                p += 1;
            }
            1 => {
                if p >= len {
                    break 'outer;
                }
                let c = input[p];
                match c {
                    0 => {}
                    b'<' => {
                        if php_zend_type_core::value_is_nonzero(in_q) {
                            // break
                        } else if is_space(at(&input, p as isize + 1)) && !allow_tag_spaces {
                            if allow_lower.is_some() {
                                tbuf.push(c);
                            }
                        } else {
                            depth += 1;
                        }
                    }
                    b'>' => {
                        if php_zend_type_core::value_is_nonzero(depth) {
                            depth -= 1;
                        } else if php_zend_type_core::value_is_nonzero(in_q) {
                            // break
                        } else {
                            lc = b'>';
                            if is_xml && p >= 1 && input[p - 1] == b'-' {
                                // break
                            } else {
                                in_q = 0;
                                state = 0;
                                is_xml = false;
                                if let Some(allow) = &allow_lower {
                                    tbuf.push(b'>');
                                    if tag_find(&tbuf, allow) {
                                        buf[rp..rp + tbuf.len()].copy_from_slice(&tbuf);
                                        rp += tbuf.len();
                                    }
                                    tbuf.clear();
                                }
                                p += 1;
                                continue 'outer;
                            }
                        }
                    }
                    b'"' | b'\'' => {
                        if php_zend_type_core::value_is_nonzero(p) && (php_zend_type_core::value_is_zero(in_q) || c == in_q) {
                            in_q = if php_zend_type_core::value_is_nonzero(in_q) { 0 } else { c };
                        }
                        if allow_lower.is_some() {
                            tbuf.push(c);
                        }
                    }
                    b'!' => {
                        if p >= 1 && input[p - 1] == b'<' {
                            state = 3;
                            lc = c;
                            p += 1;
                            continue 'outer;
                        } else if allow_lower.is_some() {
                            tbuf.push(c);
                        }
                    }
                    b'?' => {
                        if p >= 1 && input[p - 1] == b'<' {
                            br = 0;
                            state = 2;
                            p += 1;
                            continue 'outer;
                        } else if allow_lower.is_some() {
                            tbuf.push(c);
                        }
                    }
                    _ => {
                        if allow_lower.is_some() {
                            tbuf.push(c);
                        }
                    }
                }
                p += 1;
            }
            2 => {
                if p >= len {
                    break 'outer;
                }
                let c = input[p];
                match c {
                    b'(' => {
                        if lc != b'"' && lc != b'\'' {
                            lc = b'(';
                            br += 1;
                        }
                    }
                    b')' => {
                        if lc != b'"' && lc != b'\'' {
                            lc = b')';
                            br -= 1;
                        }
                    }
                    b'>' => {
                        if php_zend_type_core::value_is_nonzero(depth) {
                            depth -= 1;
                        } else if php_zend_type_core::value_is_nonzero(in_q) {
                            // break
                        } else if php_zend_type_core::value_is_zero(br) && p >= 1 && lc != b'"' && input[p - 1] == b'?' {
                            in_q = 0;
                            state = 0;
                            tbuf.clear();
                            p += 1;
                            continue 'outer;
                        }
                    }
                    b'"' | b'\'' => {
                        if p >= 1 && input[p - 1] != b'\\' {
                            if lc == c {
                                lc = 0;
                            } else if lc != b'\\' {
                                lc = c;
                            }
                            if php_zend_type_core::value_is_nonzero(p) && (php_zend_type_core::value_is_zero(in_q) || c == in_q) {
                                in_q = if php_zend_type_core::value_is_nonzero(in_q) { 0 } else { c };
                            }
                        }
                    }
                    b'l' | b'L' => {
                        if state == 2
                            && p > 4
                            && matches!(input[p - 1], b'm' | b'M')
                            && matches!(input[p - 2], b'x' | b'X')
                            && input[p - 3] == b'?'
                            && input[p - 4] == b'<'
                        {
                            state = 1;
                            is_xml = true;
                            p += 1;
                            continue 'outer;
                        }
                    }
                    _ => {}
                }
                p += 1;
            }
            3 => {
                if p >= len {
                    break 'outer;
                }
                let c = input[p];
                match c {
                    b'>' => {
                        if php_zend_type_core::value_is_nonzero(depth) {
                            depth -= 1;
                        } else if php_zend_type_core::value_is_nonzero(in_q) {
                            // break
                        } else {
                            in_q = 0;
                            state = 0;
                            tbuf.clear();
                            p += 1;
                            continue 'outer;
                        }
                    }
                    b'"' | b'\'' => {
                        if php_zend_type_core::value_is_nonzero(p) && input[p - 1] != b'\\' && (php_zend_type_core::value_is_zero(in_q) || c == in_q) {
                            in_q = if php_zend_type_core::value_is_nonzero(in_q) { 0 } else { c };
                        }
                    }
                    b'-' => {
                        if p >= 2 && input[p - 1] == b'-' && input[p - 2] == b'!' {
                            state = 4;
                            p += 1;
                            continue 'outer;
                        }
                    }
                    b'E' | b'e' => {
                        if p > 6
                            && matches!(input[p - 1], b'p' | b'P')
                            && matches!(input[p - 2], b'y' | b'Y')
                            && matches!(input[p - 3], b't' | b'T')
                            && matches!(input[p - 4], b'c' | b'C')
                            && matches!(input[p - 5], b'o' | b'O')
                            && matches!(input[p - 6], b'd' | b'D')
                        {
                            state = 1;
                            p += 1;
                            continue 'outer;
                        }
                    }
                    _ => {}
                }
                p += 1;
            }
            _ => {
                // state 4: comment body
                let mut advanced = false;
                while p < len {
                    let c = input[p];
                    if c == b'>' && php_zend_type_core::value_is_zero(in_q) && p >= 2 && input[p - 1] == b'-' && input[p - 2] == b'-' {
                        in_q = 0;
                        state = 0;
                        tbuf.clear();
                        p += 1;
                        advanced = true;
                        break;
                    }
                    p += 1;
                }
                if !advanced {
                    break 'outer;
                }
            }
        }
    }
    if rp < len {
        buf[rp] = 0;
    }
    rp
}


/// strrev core: write `source` reversed into `output`, whose
/// last slot is the Zend string NUL terminator.
pub fn reverse_bytes(source: &[u8], output: &mut [::core::mem::MaybeUninit<u8>]) {
    let (terminator, bytes) = output.split_last_mut().expect("Zend string terminator");
    debug_assert_eq!(source.len(), bytes.len());
    for (&byte, slot) in source.iter().rev().zip(bytes) {
        slot.write(byte);
    }
    terminator.write(0);
}

/// ucfirst core: zend_toupper_map is the pure ASCII map
/// (verified against zend_operators.rs: only a-z differ),
/// not locale dependent.
pub fn ucfirst_byte(byte: u8) -> u8 {
    byte.to_ascii_uppercase()
}

/// lcfirst core: zend_tolower_map, likewise pure ASCII.
pub fn lcfirst_byte(byte: u8) -> u8 {
    byte.to_ascii_lowercase()
}

#[derive(Clone, Copy)]
pub enum CharMaskWarning {
    MissingStart,
    MissingEnd,
    Descending,
    Invalid,
}
pub fn fill_char_mask(input: &[u8], mask: &mut [u8; 256], mut warn: impl FnMut(CharMaskWarning)) -> bool {
    mask.fill(0);
    let mut ok = true;
    let mut i = 0;
    while let Some(&byte) = input.get(i) {
        match &input[i..] {
            [first, b'.', b'.', last, ..] if first <= last => {
                mask[usize::from(*first)..=usize::from(*last)].fill(1);
                i += 4;
                continue;
            }
            [b'.', b'.', ..] => {
                let warning = if php_zend_type_core::value_is_zero(i) {
                    CharMaskWarning::MissingStart
                } else if let Some(&end) = input.get(i + 2) {
                    if input[i - 1] > end {
                        CharMaskWarning::Descending
                    } else {
                        CharMaskWarning::Invalid
                    }
                } else {
                    CharMaskWarning::MissingEnd
                };
                warn(warning);
                ok = false;
            }
            _ => mask[usize::from(byte)] = 1,
        }
        // Advance one byte after a warning, exactly as for a literal byte.
        i += 1;
    }
    ok
}
pub fn trim_bytes(bytes: &[u8], left: bool, right: bool, matches: impl Fn(u8) -> bool) -> &[u8] {
    let start = if left {
        bytes.iter().position(|&byte| !matches(byte)).unwrap_or(bytes.len())
    } else {
        0
    };
    let remaining = &bytes[start..];
    let end = if right {
        remaining.iter().rposition(|&byte| !matches(byte)).map_or(0, |i| i + 1)
    } else {
        remaining.len()
    };
    &remaining[..end]
}
pub fn is_default_trim_byte(byte: u8) -> bool {
    matches!(byte, b' ' | b'\n' | b'\r' | b'\t' | 0x0b | 0)
}
pub fn strip_c_slashes_in_place(bytes: &mut [u8]) -> usize {
    fn hex(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    let Some(mut read) = bytes.iter().position(|&byte| byte == b'\\') else {
        return bytes.len();
    };
    let mut written = read;
    while read < bytes.len() {
        if bytes[read] != b'\\' {
            let len = bytes[read..]
                .iter()
                .position(|&byte| byte == b'\\')
                .unwrap_or(bytes.len() - read);
            bytes.copy_within(read..read + len, written);
            read += len;
            written += len;
            continue;
        }
        read += 1;
        let Some(&first) = bytes.get(read) else {
            bytes[written] = b'\\';
            written += 1;
            break;
        };
        read += 1;
        let byte = match first {
            b'n' => b'\n',
            b'r' => b'\r',
            b'a' => 7,
            b't' => b'\t',
            b'v' => 11,
            b'b' => 8,
            b'f' => 12,
            b'x' => {
                if let Some(first) = bytes.get(read).copied().and_then(hex) {
                    read += 1;
                    if let Some(second) = bytes.get(read).copied().and_then(hex) {
                        read += 1;
                        (first << 4) | second
                    } else {
                        first
                    }
                } else {
                    b'x'
                }
            }
            b'0'..=b'7' => {
                let mut value = first - b'0';
                for _ in 0..2 {
                    let Some(&(next @ b'0'..=b'7')) = bytes.get(read) else { break; };
                    // PHP keeps only the low byte of a three-digit octal value.
                    value = value.wrapping_mul(8).wrapping_add(next - b'0');
                    read += 1;
                }
                value
            }
            other => other,
        };
        bytes[written] = byte;
        written += 1;
    }
    written
}
pub fn write_addcslashes(
    input: &[u8],
    flags: &[u8; 256],
    output: &mut [::core::mem::MaybeUninit<u8>],
) -> usize {
    let capacity = output.len();
    let mut tail = output;
    let mut input = input;
    while let Some((&byte, rest)) = input.split_first() {
        if flags[usize::from(byte)] == 0 {
            // Copy an entire unescaped run rather than writing each byte.
            let run = 1 + rest
                .iter()
                .position(|&b| flags[usize::from(b)] != 0)
                .unwrap_or(rest.len());
            tail[..run].write_copy_of_slice(&input[..run]);
            tail = &mut tail[run..];
            input = &input[run..];
            continue;
        }
        input = rest;
        let fixed = match byte {
            b'\n' => Some(b'n'),
            b'\t' => Some(b't'),
            b'\r' => Some(b'r'),
            7 => Some(b'a'),
            11 => Some(b'v'),
            8 => Some(b'b'),
            12 => Some(b'f'),
            32..=126 => Some(byte),
            _ => None,
        };
        if let Some(second) = fixed {
            tail[..2].write_copy_of_slice(&[b'\\', second]);
            tail = &mut tail[2..];
        } else {
            tail[..4].write_copy_of_slice(&[
                b'\\',
                b'0' + (byte >> 6),
                b'0' + ((byte >> 3) & 7),
                b'0' + (byte & 7),
            ]);
            tail = &mut tail[4..];
        }
    }
    tail[0].write(0);
    capacity - tail.len()
}
pub mod stripslashes_bytes {
    #[inline]
    fn next_slash(bytes: &[u8]) -> usize {
        // Check many bytes at once without target-specific intrinsics or alignment
        // requirements. The word test only detects presence; locate the exact byte
        // inside a matching block so the result doesn't depend on endianness.
        const SLASH: u64 = u64::from_ne_bytes([b'\\'; 8]);
        const LO: u64 = u64::from_ne_bytes([1; 8]);
        const HI: u64 = u64::from_ne_bytes([0x80; 8]);

        #[inline]
        fn has_slash(word: [u8; 8]) -> bool {
            let word = u64::from_ne_bytes(word) ^ SLASH;
            ((word.wrapping_sub(LO) & !word) & HI) != 0
        }

        let (blocks, tail) = bytes.as_chunks::<32>();
        for (index, block) in blocks.iter().enumerate() {
            let (words, _) = block.as_chunks::<8>();
            let hit = has_slash(words[0])
                | has_slash(words[1])
                | has_slash(words[2])
                | has_slash(words[3]);
            if hit {
                return 32 * index + block.iter().position(|&byte| byte == b'\\').unwrap();
            }
        }
        32 * blocks.len()
            + tail.iter().position(|&byte| byte == b'\\').unwrap_or(tail.len())
    }

    pub fn in_place(bytes: &mut [u8]) -> usize {
        let mut read = next_slash(bytes);
        let mut written = read;
        while read < bytes.len() {
            // Decode one local block before scanning again. This avoids a full
            // block search for each escape when backslashes are common.
            let end = read + 32.min(bytes.len() - read);
            while read < end {
                let mut byte = bytes[read];
                read += 1;
                if byte == b'\\' {
                    // An unpaired trailing backslash is discarded.
                    let Some(&escaped) = bytes.get(read) else {
                        return written;
                    };
                    byte = if escaped == b'0' { 0 } else { escaped };
                    read += 1;
                }
                // At least one consumed byte is still ahead of this write.
                bytes[written] = byte;
                written += 1;
            }

            let run = next_slash(&bytes[read..]);
            if php_zend_type_core::value_is_nonzero(run) {
                bytes.copy_within(read..read + run, written);
            }
            written += run;
            read += run;
        }
        written
    }
}
pub fn count_string_bytes(bytes: &[u8]) -> [i32; 256] {
    // Preserve the previous release build's signed 32-bit counters.
    let mut counts = [0i32; 256];
    for &byte in bytes {
        let count = &mut counts[usize::from(byte)];
        *count = count.wrapping_add(1);
    }
    counts
}
pub fn select_counted_bytes(counts: &[i32; 256], present: bool, output: &mut [u8; 256]) -> usize {
    let mut len = 0;
    for (byte, &count) in (0..=u8::MAX).zip(counts) {
        if (php_zend_type_core::value_is_nonzero(count)) == present {
            output[len] = byte;
            len += 1;
        }
    }
    len
}
pub fn fill_string_pattern(dst: &mut [::core::mem::MaybeUninit<u8>], pattern: &[u8]) {
    if dst.is_empty() {
        return;
    }
    debug_assert!(!pattern.is_empty());
    if let [byte] = pattern {
        dst.fill(::core::mem::MaybeUninit::new(*byte));
        return;
    }
    let mut filled = dst.len().min(pattern.len());
    dst[..filled].write_copy_of_slice(&pattern[..filled]);
    while filled < dst.len() {
        // The initialized prefix starts at the beginning of the pattern.
        let copy = filled.min(dst.len() - filled);
        dst.copy_within(..copy, filled);
        filled += copy;
    }
}
pub fn write_repeated_string(input: &[u8], output: &mut [::core::mem::MaybeUninit<u8>]) {
    let (nul, bytes) = output.split_last_mut().expect("Zend string terminator");
    fill_string_pattern(bytes, input);
    nul.write(0);
}
pub fn write_padded_string(
    input: &[u8],
    pattern: &[u8],
    left: usize,
    output: &mut [::core::mem::MaybeUninit<u8>],
) {

    let (nul, bytes) = output.split_last_mut().expect("Zend string terminator");
    let (left_pad, rest) = bytes.split_at_mut(left);
    let (body, right_pad) = rest.split_at_mut(input.len());
    fill_string_pattern(left_pad, pattern);
    body.write_copy_of_slice(input);
    fill_string_pattern(right_pad, pattern);
    nul.write(0);
}
/// str_pad pad-type validation and left-pad split:
/// STR_PAD_LEFT=0 takes all, STR_PAD_BOTH=2 takes half
/// (floor), STR_PAD_RIGHT=1 takes none; other types None
/// (adapter raises the ValueError).
pub fn pad_left_count(pad_type: i64, num_pad_chars: usize) -> Option<usize> {
    match pad_type {
        0 => Some(num_pad_chars),
        1 => Some(0),
        2 => Some(num_pad_chars / 2),
        _ => None,
    }
}
pub fn word_count_bounds(bytes: &[u8], mask: &[u8; 256]) -> (usize, usize) {
    let start = usize::from(bytes.first().is_some_and(|&byte| {
        matches!(byte, b'\'' | b'-') && mask[usize::from(byte)] == 0
    }));
    let end = bytes.len()
        - usize::from(bytes.last() == Some(&b'-') && mask[usize::from(b'-')] == 0);
    (start, end)
}
pub fn word_count_step(
    bytes: &[u8],
    mask: &[u8; 256],
    offset: &mut usize,
    end: usize,
    is_alpha: impl Fn(u8) -> bool,
) -> Option<::core::ops::Range<usize>> {
    let start = *offset;
    let len = bytes[start..end]
        .iter()
        .take_while(|&&byte| {
            is_alpha(byte) || mask[usize::from(byte)] != 0 || matches!(byte, b'\'' | b'-')
        })
        .count();
    let stop = start + len;
    *offset = stop + usize::from(stop < end);
    (php_zend_type_core::value_is_nonzero(len)).then_some(start..stop)
}
pub fn substr_compare_start(haystack_len: usize, offset: i64) -> Option<usize> {
    if php_zend_type_core::value_is_negative(offset) {
        let distance = usize::try_from(offset.unsigned_abs()).unwrap_or(usize::MAX);
        Some(haystack_len.saturating_sub(distance))
    } else {
        usize::try_from(offset).ok().filter(|&start| start <= haystack_len)
    }
}
pub fn substr_compare_ascii_case_insensitive(lhs: &[u8], rhs: &[u8], limit: usize) -> i32 {
    let lhs = &lhs[..lhs.len().min(limit)];
    let rhs = &rhs[..rhs.len().min(limit)];
    let common = lhs.len().min(rhs.len());
    let prefix = common.min(8);
    // Small comparisons and early mismatches should not pay for a full block.
    let byte_difference = |a: &[u8], b: &[u8]| {
        a.iter().zip(b).find_map(|(&a, &b)| {
            let diff = i32::from(a.to_ascii_lowercase()) - i32::from(b.to_ascii_lowercase());
            (php_zend_type_core::value_is_nonzero(diff)).then_some(diff)
        })
    };
    if let Some(diff) = byte_difference(&lhs[..prefix], &rhs[..prefix]) {
        return diff;
    }
    let (left, left_tail) = lhs[prefix..common].as_chunks::<32>();
    let (right, right_tail) = rhs[prefix..common].as_chunks::<32>();
    for (a, b) in left.iter().zip(right) {
        // Accumulate all folded-byte differences in a block so the compiler
        // can compare the block together. Recover the first exact difference.
        let any = a.iter().zip(b).fold(0, |acc, (&x, &y)| {
            acc | (x.to_ascii_lowercase() ^ y.to_ascii_lowercase())
        });
        if php_zend_type_core::value_is_nonzero(any) {
            return byte_difference(a, b).expect("different folded bytes");
        }
    }
    if let Some(diff) = byte_difference(left_tail, right_tail) {
        return diff;
    }
    match lhs.len().cmp(&rhs.len()) {
        ::core::cmp::Ordering::Less => -1,
        ::core::cmp::Ordering::Equal => 0,
        ::core::cmp::Ordering::Greater => 1,
    }
}
/// substr_compare case-sensitive core: zend_binary_strncmp
/// semantics over slices — memcmp magnitude (first differing
/// unsigned byte difference) over the common prefix capped at
/// `limit`, then -1/0/1 by the capped lengths. The C version's
/// same-pointer shortcut is the adapter's to keep.
pub fn binary_strncmp_limit(lhs: &[u8], rhs: &[u8], limit: usize) -> i32 {
    let lhs = &lhs[..lhs.len().min(limit)];
    let rhs = &rhs[..rhs.len().min(limit)];
    for (&a, &b) in lhs.iter().zip(rhs.iter()) {
        if a != b {
            return i32::from(a) - i32::from(b);
        }
    }
    match lhs.len().cmp(&rhs.len()) {
        ::core::cmp::Ordering::Less => -1,
        ::core::cmp::Ordering::Equal => 0,
        ::core::cmp::Ordering::Greater => 1,
    }
}
/// quotemeta core: writes `input` into `out` (at least
/// `2 * input.len()` bytes) with a backslash before each of
/// `. \ + * ? [ ^ ] $ ( )`, returning the number of bytes written.
pub fn write_quotemeta(input: &[u8], out: &mut [u8]) -> usize {
    let mut q = 0usize;
    for &c in input {
        if matches!(c, b'.' | b'\\' | b'+' | b'*' | b'?' | b'[' | b'^' | b']' | b'$' | b'(' | b')') {
            out[q] = b'\\';
            q += 1;
        }
        out[q] = c;
        q += 1;
    }
    q
}

/// ucwords core: uppercases (ASCII map, as zend_toupper_map) the first
/// byte and every byte following a delimiter in `mask`, in place.
pub fn ucwords_in_place(bytes: &mut [u8], mask: &[u8; 256]) {
    if bytes.is_empty() {
        return;
    }
    bytes[0] = ucfirst_byte(bytes[0]);
    for i in 0..bytes.len() - 1 {
        if mask[bytes[i] as usize] != 0 {
            bytes[i + 1] = ucfirst_byte(bytes[i + 1]);
        }
    }
}

/// substr_count core: non-overlapping occurrences of `needle`
/// (non-empty) in `haystack`.
pub fn substr_count(haystack: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() {
        return 0;
    }
    if php_zend_type_core::value_is_one(needle.len()) {
        return haystack.iter().filter(|&&b| b == needle[0]).count();
    }
    let mut count = 0usize;
    let mut pos = 0usize;
    while pos + needle.len() <= haystack.len() {
        match haystack[pos..]
            .windows(needle.len())
            .position(|w| w == needle)
        {
            Some(found) => {
                count += 1;
                pos += found + needle.len();
            }
            None => break,
        }
    }
    count
}

fn find_delim(delim: &[u8], input: &[u8], from: usize) -> Option<usize> {
    if delim.is_empty() || from > input.len() {
        return None;
    }
    input[from..]
        .windows(delim.len())
        .position(|w| w == delim)
        .map(|p| from + p)
}

/// explode core for limit > 1 (php_explode): piece ranges of
/// `input` split on `delim`, at most `limit` pieces, the last
/// piece holding the unsplit remainder. A single whole-input
/// range means the delimiter never occurred.
pub fn explode_ranges(delim: &[u8], input: &[u8], limit: i64) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0usize;
    let mut limit = limit;
    loop {
        match find_delim(delim, input, start) {
            None => break,
            Some(p) => {
                ranges.push((start, p));
                start = p + delim.len();
                // php_explode continues only while another
                // delimiter exists and --limit stays > 1; the
                // remainder then becomes the final piece.
                match find_delim(delim, input, start) {
                    Some(_) if {
                        limit -= 1;
                        limit > 1
                    } => {}
                    _ => break,
                }
            }
        }
    }
    ranges.push((start, input.len()));
    ranges
}

/// explode core for php_zend_type_core::value_is_negative(limit) (php_explode_negative_limit):
/// all pieces except the last `-limit` ones. Empty when the
/// delimiter never occurs or nothing would be returned.
pub fn explode_negative_ranges(delim: &[u8], input: &[u8], limit: i64) -> Vec<(usize, usize)> {
    let mut starts = vec![0usize];
    let mut pos = 0usize;
    while let Some(p) = find_delim(delim, input, pos) {
        pos = p + delim.len();
        starts.push(pos);
    }
    if php_zend_type_core::value_is_one(starts.len()) {
        return Vec::new();
    }
    let to_return = starts.len() as i64 + limit;
    if php_zend_type_core::value_is_nonpositive(to_return) {
        return Vec::new();
    }
    (0..to_return as usize)
        .map(|i| (starts[i], starts[i + 1] - delim.len()))
        .collect()
}

/// substr_replace core, bounds: clamp `from`/`length` against
/// `str_len` exactly as php_substr_replace does (negative from
/// counts from the end, negative length stops that far from
/// the end, both clamped into range).
pub fn substr_replace_bounds(str_len: usize, from: i64, length: i64) -> (usize, usize) {
    let len = str_len as i64;
    let f = if php_zend_type_core::value_is_negative(from) {
        (len + from).max(0)
    } else {
        from.min(len)
    };
    let mut l = if php_zend_type_core::value_is_negative(length) {
        (len - f + length).max(0)
    } else {
        length
    };
    if l > len - f {
        l = len - f;
    }
    (f as usize, l as usize)
}

/// substr_replace core, writing pass: `out` must be exactly
/// `input.len() - length + repl.len()` bytes, with
/// `(from, length)` from substr_replace_bounds.
pub fn write_substr_replace(input: &[u8], repl: &[u8], from: usize, length: usize, out: &mut [u8]) {
    debug_assert_eq!(out.len(), input.len() - length + repl.len());
    out[..from].copy_from_slice(&input[..from]);
    out[from..from + repl.len()].copy_from_slice(repl);
    out[from + repl.len()..].copy_from_slice(&input[from + length..]);
}

/// str_split core: chunk ranges of `str_len` bytes in pieces
/// of `width` (width >= 1, validated by the adapter). Empty
/// input yields no ranges.
pub fn str_split_ranges(str_len: usize, width: usize) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0usize;
    while start < str_len {
        let end = (start + width).min(str_len);
        ranges.push((start, end));
        start = end;
    }
    ranges
}

/// strtok core: next token in `input` (the not yet consumed
/// remainder) split on any byte in `tok`. Returns
/// (token_start, token_end, next_offset) relative to `input`,
/// or None when the remainder is all delimiter bytes (the
/// adapter then ends tokenization). Leading delimiters are
/// skipped; an empty `tok` yields the whole remainder.
pub fn strtok_next(input: &[u8], tok: &[u8]) -> Option<(usize, usize, usize)> {
    let mut table = [false; 256];
    for &b in tok {
        table[b as usize] = true;
    }
    let start = input.iter().position(|&b| !table[b as usize])?;
    let end = input[start..]
        .iter()
        .position(|&b| table[b as usize])
        .map(|p| start + p)
        .unwrap_or(input.len());
    Some((start, end, end + 1))
}

/// str_replace core, writing pass (php_str_to_str): replace
/// non-overlapping `needle` occurrences in `haystack` with
/// `repl`, writing into `out` (sized by the adapter for the
/// worst case) and returning the written length. An empty
/// needle copies the haystack unchanged.
pub fn write_str_replace(haystack: &[u8], needle: &[u8], repl: &[u8], out: &mut [u8]) -> usize {
    if needle.is_empty() {
        out[..haystack.len()].copy_from_slice(haystack);
        return haystack.len();
    }
    let mut written = 0usize;
    let mut pos = 0usize;
    while pos + needle.len() <= haystack.len() {
        match haystack[pos..]
            .windows(needle.len())
            .position(|w| w == needle)
        {
            Some(found) => {
                out[written..written + found].copy_from_slice(&haystack[pos..pos + found]);
                written += found;
                out[written..written + repl.len()].copy_from_slice(repl);
                written += repl.len();
                pos += found + needle.len();
            }
            None => break,
        }
    }
    out[written..written + (haystack.len() - pos)].copy_from_slice(&haystack[pos..]);
    written + (haystack.len() - pos)
}

/// str_replace core, equal-length in-place pass: needle and
/// repl have the same length, replacements overwrite `buf`.
pub fn replace_in_place_same_len(buf: &mut [u8], needle: &[u8], repl: &[u8]) {
    debug_assert_eq!(needle.len(), repl.len());
    if needle.is_empty() {
        return;
    }
    let mut pos = 0usize;
    while pos + needle.len() <= buf.len() {
        match buf[pos..].windows(needle.len()).position(|w| w == needle) {
            Some(found) => {
                buf[pos + found..pos + found + repl.len()].copy_from_slice(repl);
                pos += found + needle.len();
            }
            None => break,
        }
    }
}

/// strtr array core: find the next longest-match replacement
/// at or after `pos` in `input`. `first_bytes` marks bytes
/// that can start a key, `lengths` marks key lengths present,
/// and `lookup` reports whether a candidate slice is a key
/// (the adapter owns the hash table and value conversion).
/// Returns (match_pos, match_len).
pub fn strtr_next_match<F: FnMut(&[u8]) -> bool>(
    input: &[u8],
    pos: usize,
    minlen: usize,
    maxlen: usize,
    first_bytes: &[bool; 256],
    lengths: &[bool],
    mut lookup: F,
) -> Option<(usize, usize)> {
    let mut p = pos;
    while p + minlen <= input.len() {
        if first_bytes[input[p] as usize] {
            let mut len = maxlen.min(input.len() - p);
            while len >= minlen {
                if lengths.get(len).copied().unwrap_or(false) && lookup(&input[p..p + len]) {
                    return Some((p, len));
                }
                len -= 1;
            }
        }
        p += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let input = [0x00u8, 0x01, 0xab, 0xcd, 0xef, 0xff, b'a', b'\n'];
        let mut encoded = [0u8; 16];
        hex_encode(&input, &mut encoded);
        assert_eq!(&encoded, b"0001abcdefff610a");
        let mut decoded = [0u8; 8];
        assert!(hex_decode(&encoded, &mut decoded));
        assert_eq!(decoded, input);
        // uppercase accepted
        assert!(hex_decode(b"ABCD", &mut decoded[..2]));
        assert_eq!(&decoded[..2], &[0xab, 0xcd]);
    }

    #[test]
    fn hex_decode_rejects_non_hex() {
        let mut out = [0u8; 2];
        assert!(!hex_decode(b"zz11", &mut out));
        assert!(!hex_decode(b"11zz", &mut out));
        assert!(!hex_decode(b"1g11", &mut out));
    }

    #[test]
    fn rot13_cases() {
        let mut out = [0u8; 13];
        rot13(b"Hello, World!", &mut out);
        assert_eq!(&out, b"Uryyb, Jbeyq!");
        let mut back = [0u8; 13];
        rot13(&out, &mut back);
        assert_eq!(&back, b"Hello, World!");
    }

    #[test]
    fn nl2br_cases() {
        assert_eq!(nl2br_count(b"a\nb\r\nc\rd\n\re"), 4);
        assert_eq!(nl2br_count(b"no breaks"), 0);
        assert_eq!(nl2br_count(b"\r\n"), 1);
        assert_eq!(nl2br_count(b"\n\r"), 1);
        let input = b"a\nb\r\nc";
        let mut out = [0u8; 6 + 2 * 6];
        nl2br_write(input, true, &mut out);
        assert_eq!(&out, b"a<br />\nb<br />\r\nc");
        let mut out2 = [0u8; 6 + 2 * 4];
        nl2br_write(input, false, &mut out2);
        assert_eq!(&out2, b"a<br>\nb<br>\r\nc");
    }

    #[test]
    fn latin1_utf8_roundtrip() {
        let input = [b'a', 0xe9, 0xff, 0x80, b'z'];
        let mut encoded = [0u8; 10];
        let n = latin1_to_utf8(&input, &mut encoded);
        assert_eq!(&encoded[..n], "aéÿ\u{80}z".as_bytes());
        let mut decoded = [0u8; 10];
        let m = utf8_to_latin1(&encoded[..n], &mut decoded);
        assert_eq!(&decoded[..m], &input);
    }

    #[test]
    fn utf8_decode_invalid() {
        // lone continuation, overlong, surrogate, >0xff, truncated
        let cases: &[(&[u8], &[u8])] = &[
            (b"\x80a", b"?a"),
            (b"\xc0\xaf", b"??"),
            (b"\xed\xa0\x80", b"?"),
            ("€".as_bytes(), b"?"),
            (b"\xc3", b"?"),
            (b"\xe2\x82", b"?"),
            (b"\xf0\x9f\x98\x80x", b"?x"),
            (b"\xff\xfe", b"??"),
        ];
        for (input, expected) in cases {
            let mut out = [0u8; 16];
            let n = utf8_to_latin1(input, &mut out);
            assert_eq!(&out[..n], *expected, "input {input:?}");
        }
    }

    #[test]
    fn str_increment_cases() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"a", b"b"),
            (b"z", b"aa"),
            (b"Z", b"AA"),
            (b"9", b"10"),
            (b"az", b"ba"),
            (b"a9", b"b0"),
            (b"99", b"100"),
            (b"zz", b"aaa"),
            (b"aZ9", b"bA0"),
        ];
        for (input, expected) in cases {
            let mut out = [0u8; 8];
            let n = str_increment(input, &mut out);
            assert_eq!(&out[..n], *expected, "input {input:?}");
        }
    }

    #[test]
    fn str_decrement_cases() {
        let cases: &[(&[u8], Option<&[u8]>)] = &[
            (b"b", Some(b"a")),
            (b"a", None),
            (b"A", None),
            (b"1", Some(b"0")),
            (b"aa", Some(b"z")),
            (b"ba", Some(b"az")),
            (b"10", Some(b"9")),
            (b"b0", Some(b"a9")),
            (b"100", Some(b"99")),
        ];
        for (input, expected) in cases {
            let mut out = [0u8; 8];
            let n = str_decrement(input, &mut out);
            assert_eq!(n.map(|n| &out[..n]), *expected, "input {input:?}");
        }
    }

    #[test]
    fn hebrev_cases() {
        // Expected values measured on the C oracle (hebrev with
        // ISO-8859-8 bytes 0xe0..=0xfa as Hebrew letters).
        let cases: &[(&[u8], i64, &[u8])] = &[
            (b"abc", 0, b"abc"),
            (b"\xe0\xe1\xe2", 0, b"\xe2\xe1\xe0"),
            (b"abc \xe0\xe1 def", 0, b"def \xe1\xe0 abc"),
            (b"(\xe0\xe1)", 0, b"(\xe1\xe0("),
        ];
        for (input, max_chars, expected) in cases {
            let mut heb = [0u8; 32];
            let mut out = [0u8; 32];
            hebrev(input, *max_chars, &mut heb, &mut out);
            assert_eq!(&out[..input.len()], *expected, "input {input:?}");
        }
    }
    #[test]
    fn basename_cases() {
        let mut mb = |_rest: &[u8]| 1i32;
        let mut reset = || {};
        let cases: &[(&[u8], Option<&[u8]>, Option<&[u8]>)] = &[
            (b"/a/b/c.txt", None, Some(b"c.txt")),
            (b"/a/b/", None, Some(b"b")),
            (b"a", None, Some(b"a")),
            (b"/", None, None),
            (b"///", None, None),
            (b"", None, None),
            (b"a/b.txt", Some(b".txt"), Some(b"b")),
            (b"b.txt", Some(b"b.txt"), Some(b"b.txt")),
            (b"abc", Some(b""), Some(b"abc")),
            (b"a/b", Some(b"x"), Some(b"b")),
            (b"a//b//", None, Some(b"b")),
        ];
        for (path, suffix, expected) in cases {
            let range = basename_range(path, *suffix, true, &mut mb, &mut reset);
            assert_eq!(range.map(|(a, b)| &path[a..b]), *expected, "path {path:?}");
        }
        // Non-ascii branch: two-byte char swallowing a slash.
        let mut mb2 = |rest: &[u8]| if rest[0] >= 0x80 { 2 } else { 1 };
        let path = b"\x82/a";
        let range = basename_range(path, None, false, &mut mb2, &mut reset);
        assert_eq!(range, Some((0, 3)));
        let path = b"a/b/";
        let range = basename_range(path, None, false, &mut mb, &mut reset);
        assert_eq!(range.map(|(a, b)| &path[a..b]), Some(&b"b"[..]));
        let path = b"///";
        let range = basename_range(path, None, false, &mut mb, &mut reset);
        assert_eq!(range, Some((0, 0)));
    }

    #[test]
    fn dirname_cases() {
        let cases: &[(&[u8], usize, &[u8])] = &[
            (b"", 1, b""),
            (b"/", 1, b"/"),
            (b"a", 1, b"."),
            (b"/a", 1, b"/"),
            (b"a/b", 1, b"a"),
            (b"a//b", 1, b"a"),
            (b"a/b/", 1, b"a"),
            (b"/a/b/c", 2, b"/a"),
            (b"a", 3, b"."),
            (b"a/b", 5, b"."),
            (b"/a", 5, b"/"),
        ];
        for (path, levels, expected) in cases {
            let mut out = [0u8; 32];
            let n = dirname_levels(path, *levels, &mut out);
            assert_eq!(&out[..n], *expected, "path {path:?} levels {levels}");
        }
    }

    #[test]
    fn pathinfo_split_cases() {
        assert_eq!(pathinfo_extension_start(b"c.txt"), Some(2));
        assert_eq!(pathinfo_filename_len(b"c.txt"), 1);
        assert_eq!(pathinfo_extension_start(b"noext"), None);
        assert_eq!(pathinfo_filename_len(b"noext"), 5);
        assert_eq!(pathinfo_extension_start(b".hidden"), Some(1));
        assert_eq!(pathinfo_filename_len(b".hidden"), 0);
        assert_eq!(pathinfo_extension_start(b"a.tar.gz"), Some(6));
        assert_eq!(pathinfo_filename_len(b"a.tar.gz"), 5);
    }

    #[test]
    fn strip_tags_oracle_cases() {
        // Expected values measured on the C oracle.
        let cases: &[(&[u8], Option<&[u8]>, &[u8])] = &[
            (b"<p>Hello <b>World</b></p>", None, b"Hello World"),
            (b"<p>Hello <b>World</b></p>", Some(b"<b>"), b"Hello <b>World</b>"),
            (b"a < b and c > d", None, b"a < b and c > d"),
            (b"<?php echo 1; ?>hi", None, b"hi"),
            (b"<!-- comment -->hi", None, b"hi"),
            (b"<a href=\"x>y\">link</a>", None, b"link"),
            (b"<a href='x>y'>link</a>", Some(b"<a>"), b"<a href='xy'>link</a>"),
            (b"<?xml version=\"1.0\"?>hi", None, b"hi"),
            (b"<!DOCTYPE html>hi", None, b"hi"),
            (b"<br/>hi<br>", None, b"hi"),
            (b"<BR>hi", Some(b"<br>"), b"<BR>hi"),
            (b"< div>hi", None, b"< div>hi"),
            (b"unclosed <b", None, b"unclosed "),
            (b"a>b", None, b"a>b"),
            (b"<<b>>x<</b>>", None, b"x"),
        ];
        for (input, allow, expected) in cases {
            let mut buf = input.to_vec();
            let n = strip_tags(&mut buf, *allow, false);
            assert_eq!(&buf[..n], *expected, "input {input:?} allow {allow:?}");
        }
    }

    #[test]
    fn addslashes_cases() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"plain", b"plain"),
            (b"How's everybody", b"How\\'s everybody"),
            (b"c:\\php\\stripslashes", b"c:\\\\php\\\\stripslashes"),
            (b"hello\0world", b"hello\\0world"),
            (b"aaaaaaaaaaaaaaaa\\p", b"aaaaaaaaaaaaaaaa\\\\p"),
        ];
        for (input, expected) in cases {
            let mut out = vec![0u8; input.len() * 2];
            let offset = addslashes_first_escape(input).unwrap_or(input.len());
            let n = addslashes_write(input, offset, &mut out);
            assert_eq!(&out[..n], *expected, "input {input:?}");
        }
        assert_eq!(addslashes_first_escape(b"plain"), None);
    }

    #[test]
    fn first_byte_cases() {
        // reverse_bytes writes into MaybeUninit slots, which
        // cannot be read back without unsafe (forbidden here);
        // it is covered by the strrev .phpt slice and smoke.
        for b in 0..=255u8 {
            assert_eq!(ucfirst_byte(b), if b.is_ascii_lowercase() { b - 32 } else { b });
            assert_eq!(lcfirst_byte(b), if b.is_ascii_uppercase() { b + 32 } else { b });
        }
    }

    #[test]
    fn quotemeta_ucwords_cases() {
        // Expected values measured on the C oracle.
        let mut out = [0u8; 64];
        let n = write_quotemeta(b"a.b\\c+d*e?f[g^h]i$j(k)l", &mut out);
        assert_eq!(&out[..n], br"a\.b\\c\+d\*e\?f\[g\^h\]i\$j\(k\)l");
        assert_eq!(write_quotemeta(b"", &mut out), 0);
        let mut mask = [0u8; 256];
        for &d in b" \t\r\n\x0c\x0b" {
            mask[d as usize] = 1;
        }
        let mut s = b"hello world\tfoo-bar baz".to_vec();
        ucwords_in_place(&mut s, &mask);
        assert_eq!(s, b"Hello World\tFoo-bar Baz");
        let mut empty: Vec<u8> = Vec::new();
        ucwords_in_place(&mut empty, &mask);
        assert!(empty.is_empty());
    }

    #[test]
    fn explode_cases() {
        // Expected values measured on the C oracle.
        fn pieces<'a>(delim: &[u8], input: &'a [u8], limit: i64) -> Vec<&'a [u8]> {
            explode_ranges(delim, input, limit)
                .into_iter()
                .map(|(a, b)| &input[a..b])
                .collect()
        }
        assert_eq!(pieces(b",", b"a,b,c", i64::MAX), [b"a".as_slice(), b"b", b"c"]);
        assert_eq!(pieces(b",", b"a,b,c", 2), [b"a".as_slice(), b"b,c"]);
        assert_eq!(pieces(b",", b"a,b,c", 3), [b"a".as_slice(), b"b", b"c"]);
        assert_eq!(pieces(b",", b"abc", 5), [b"abc".as_slice()]);
        assert_eq!(pieces(b",", b"a,", 5), [b"a".as_slice(), b""]);
        assert_eq!(pieces(b",", b",a", 5), [b"".as_slice(), b"a"]);
        assert_eq!(pieces(b"::", b"a::b::::c", i64::MAX), [b"a".as_slice(), b"b", b"", b"c"]);
        fn neg<'a>(delim: &[u8], input: &'a [u8], limit: i64) -> Vec<&'a [u8]> {
            explode_negative_ranges(delim, input, limit)
                .into_iter()
                .map(|(a, b)| &input[a..b])
                .collect()
        }
        assert_eq!(neg(b",", b"a,b,c", -1), [b"a".as_slice(), b"b"]);
        assert_eq!(neg(b",", b"a,b,c", -2), [b"a".as_slice()]);
        assert!(neg(b",", b"a,b,c", -3).is_empty());
        assert!(neg(b",", b"abc", -1).is_empty());
        assert_eq!(neg(b"::", b"a::b::c", -1), [b"a".as_slice(), b"b"]);
    }

    #[test]
    fn substr_replace_str_split_cases() {
        // Expected values measured on the C oracle:
        // substr_replace('abcdef','XX',from,length).
        let cases: &[(i64, i64, &[u8])] = &[
            (0, 6, b"XX"),
            (2, 2, b"abXXef"),
            (-2, 1, b"abcdXXf"),
            (-9, 2, b"XXcdef"),
            (9, 2, b"abcdefXX"),
            (2, -1, b"abXXf"),
            (2, -9, b"abXXcdef"),
            (2, 99, b"abXX"),
            (0, 0, b"XXabcdef"),
            (-1, 0, b"abcdeXXf"),
        ];
        for &(from, length, expected) in cases {
            let (f, l) = substr_replace_bounds(6, from, length);
            let mut out = vec![0u8; 6 - l + 2];
            write_substr_replace(b"abcdef", b"XX", f, l, &mut out);
            assert_eq!(out, expected, "from {from} length {length}");
        }
        assert_eq!(str_split_ranges(0, 1), []);
        assert_eq!(str_split_ranges(5, 2), [(0, 2), (2, 4), (4, 5)]);
        assert_eq!(str_split_ranges(4, 2), [(0, 2), (2, 4)]);
        assert_eq!(str_split_ranges(3, 9), [(0, 3)]);
    }

    #[test]
    fn strtok_cases() {
        // Expected values measured on the C oracle.
        assert_eq!(strtok_next(b"a,b,,c", b","), Some((0, 1, 2)));
        assert_eq!(strtok_next(b"b,,c", b","), Some((0, 1, 2)));
        assert_eq!(strtok_next(b",c", b","), Some((1, 2, 3)));
        assert_eq!(strtok_next(b",,", b","), None);
        assert_eq!(strtok_next(b"abc", b""), Some((0, 3, 4)));
        assert_eq!(strtok_next(b"  a b ", b" "), Some((2, 3, 4)));
        assert_eq!(strtok_next(b"b ", b" "), Some((0, 1, 2)));
        assert_eq!(strtok_next(b"", b","), None);
    }

    #[test]
    fn str_replace_cases() {
        // Expected values measured on the C oracle.
        let cases: &[(&[u8], &[u8], &[u8], &[u8])] = &[
            (b"hello world", b"o", b"0", b"hell0 w0rld"),
            (b"aaaa", b"aa", b"b", b"bb"),
            (b"aaa", b"aa", b"b", b"ba"),
            (b"abc", b"abc", b"xyz", b"xyz"),
            (b"abc", b"abcd", b"x", b"abc"),
            (b"abc", b"z", b"longer", b"abc"),
            (b"", b"a", b"b", b""),
            (b"aXbXc", b"X", b"", b"abc"),
            (b"foo bar foo", b"foo", b"bazqux", b"bazqux bar bazqux"),
        ];
        for &(haystack, needle, repl, expected) in cases {
            let mut out = vec![0u8; haystack.len() + repl.len() * 4 + 8];
            let n = write_str_replace(haystack, needle, repl, &mut out);
            assert_eq!(&out[..n], expected, "{haystack:?} {needle:?} {repl:?}");
        }
        let mut buf = b"aXbXcX".to_vec();
        replace_in_place_same_len(&mut buf, b"X", b"Y");
        assert_eq!(buf, b"aYbYcY");
        let mut buf = b"aaaa".to_vec();
        replace_in_place_same_len(&mut buf, b"aa", b"bb");
        assert_eq!(buf, b"bbbb");
    }

    #[test]
    fn strtr_next_match_cases() {
        // Longest match wins, as in strtr with an array.
        let keys: &[&[u8]] = &[b"hello", b"h", b"world"];
        let mut first = [false; 256];
        let mut lengths = vec![false; 16];
        for k in keys {
            first[k[0] as usize] = true;
            lengths[k.len()] = true;
        }
        let lookup = |cand: &[u8]| keys.contains(&cand);
        assert_eq!(
            strtr_next_match(b"say hello world", 0, 1, 5, &first, &lengths, lookup),
            Some((4, 5))
        );
        assert_eq!(
            strtr_next_match(b"say hello world", 9, 1, 5, &first, &lengths, lookup),
            Some((10, 5))
        );
        assert_eq!(
            strtr_next_match(b"xyz", 0, 1, 5, &first, &lengths, lookup),
            None
        );
        assert_eq!(
            strtr_next_match(b"h", 0, 1, 5, &first, &lengths, lookup),
            Some((0, 1))
        );
    }

    #[test]
    fn substr_count_cases() {
        // Expected values measured on the C oracle.
        assert_eq!(substr_count(b"aaaa", b"aa"), 2);
        assert_eq!(substr_count(b"aaa", b"aa"), 1);
        assert_eq!(substr_count(b"hello world", b"o"), 2);
        assert_eq!(substr_count(b"hello", b"z"), 0);
        assert_eq!(substr_count(b"", b"a"), 0);
        assert_eq!(substr_count(b"abcabcabc", b"abc"), 3);
    }

    #[test]
    fn binary_strncmp_limit_cases() {
        // memcmp magnitude, capped lengths; oracle substr_compare
        // returns these exact values for the same inputs.
        assert_eq!(binary_strncmp_limit(b"abc", b"abc", 3), 0);
        assert_eq!(binary_strncmp_limit(b"abc", b"abd", 3), -1);
        assert_eq!(binary_strncmp_limit(b"ab\xff", b"ab\x00", 3), 255);
        assert_eq!(binary_strncmp_limit(b"ab", b"abc", 3), -1);
        assert_eq!(binary_strncmp_limit(b"abc", b"ab", 3), 1);
        assert_eq!(binary_strncmp_limit(b"abc", b"abd", 2), 0);
        assert_eq!(binary_strncmp_limit(b"abc", b"ab", 2), 0);
        assert_eq!(binary_strncmp_limit(b"", b"a", 1), -1);
        assert_eq!(binary_strncmp_limit(b"a", b"", 1), 1);
    }
    #[test]
    fn pad_left_count_cases() {
        assert_eq!(pad_left_count(0, 5), Some(5));
        assert_eq!(pad_left_count(1, 5), Some(0));
        assert_eq!(pad_left_count(2, 5), Some(2));
        assert_eq!(pad_left_count(2, 4), Some(2));
        assert_eq!(pad_left_count(3, 5), None);
        assert_eq!(pad_left_count(-1, 5), None);
    }

}
