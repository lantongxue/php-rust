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
        if position == 0 {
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
        if position == 0 {
            break true;
        }
        position -= 1;
    };
    if carry || (out[0] == b'0' && input.len() > 1) {
        if input.len() == 1 {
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
    debug_assert!(len > 0 && heb.len() >= len && out.len() >= len);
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
        while (max_chars == 0 || (max_chars > 0 && char_count < max_chars)) && begin > 0 {
            char_count += 1;
            begin -= 1;
            if is_newline(heb[begin]) {
                while begin > 0 && is_newline(heb[begin - 1]) {
                    begin -= 1;
                    char_count += 1;
                }
                break;
            }
        }
        if max_chars >= 0 && char_count == max_chars {
            // Try to avoid breaking words.
            let mut new_char_count = char_count;
            let mut new_begin = begin;
            while new_char_count > 0 {
                if is_blank(heb[new_begin]) || is_newline(heb[new_begin]) {
                    break;
                }
                new_begin += 1;
                new_char_count -= 1;
            }
            if new_char_count > 0 {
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
        if begin == 0 {
            break;
        }
        begin -= 1;
        end = begin;
    }
    debug_assert_eq!(o, len);
}


/// basename core (php_basename): returns the byte range of the
/// basename inside `path`, or None when the ascii-compatible
/// scan finds only slashes (adapter returns zend_empty_string).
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
        while end > 0 && path[end - 1] == b'/' {
            end -= 1;
        }
        if end == 0 {
            return None;
        }
        start = end;
        while start > 0 && path[start - 1] != b'/' {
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
                        if state == 1 {
                            state = 0;
                            end = pos;
                        }
                    } else if state == 0 {
                        start = pos;
                        state = 1;
                    }
                }
                _ => {
                    if inc_len < 0 {
                        inc_len = 1;
                        mblen_reset();
                    }
                    if state == 0 {
                        start = pos;
                        state = 1;
                    }
                }
            }
            pos += inc_len as usize;
        }
        if state == 1 {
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
    while end > 0 && path[end - 1] == b'/' {
        end -= 1;
    }
    if end == 0 {
        return (1, Some(b'/'));
    }
    while end > 0 && path[end - 1] != b'/' {
        end -= 1;
    }
    if end == 0 {
        return (1, Some(b'.'));
    }
    // end is just past the slash separating the last component;
    // walk back over the slash run itself.
    let mut j = end - 1;
    while path[j] == b'/' {
        if j == 0 {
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
        if !(shrunk && remaining != 0) {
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
                    if state == 0 {
                        state = 1;
                    }
                    let prev = if t == 0 { 0 } else { tag[t - 1] };
                    let next = tag.get(t + 1).copied().unwrap_or(0);
                    if c != b'/' || (prev != b'<' && next != b'>') {
                        norm.push(c);
                    }
                } else if state == 1 {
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
        if idx < 0 {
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
                        if in_q != 0 {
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
                        if depth != 0 {
                            depth -= 1;
                        } else if in_q != 0 {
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
                        if in_q != 0 {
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
                        if depth != 0 {
                            depth -= 1;
                        } else if in_q != 0 {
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
                        if p != 0 && (in_q == 0 || c == in_q) {
                            in_q = if in_q != 0 { 0 } else { c };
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
                        if depth != 0 {
                            depth -= 1;
                        } else if in_q != 0 {
                            // break
                        } else if br == 0 && p >= 1 && lc != b'"' && input[p - 1] == b'?' {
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
                            if p != 0 && (in_q == 0 || c == in_q) {
                                in_q = if in_q != 0 { 0 } else { c };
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
                        if depth != 0 {
                            depth -= 1;
                        } else if in_q != 0 {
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
                        if p != 0 && input[p - 1] != b'\\' && (in_q == 0 || c == in_q) {
                            in_q = if in_q != 0 { 0 } else { c };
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
                    if c == b'>' && in_q == 0 && p >= 2 && input[p - 1] == b'-' && input[p - 2] == b'-' {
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
}
