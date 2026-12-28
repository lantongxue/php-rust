#![forbid(unsafe_code)]
//! Pure OPcache blacklist line parsing.

/// Effective (start, length) of one blacklist file line, or None
/// to skip it. Upstream rules, in order: strip a trailing '\n'
/// and then a trailing '\r' (only when the '\n' was present);
/// strip leading '\r' bytes; strip one pair of surrounding double
/// quotes (a lone '"' makes the length negative upstream, which
/// is then skipped); skip empty lines and ';' comments.
pub fn blacklist_line_range(line: &[u8]) -> Option<(usize, usize)> {
    let mut len = line.len() as i64;
    if len > 0 && line[(len - 1) as usize] == b'\n' {
        len -= 1;
        if len > 0 && line[(len - 1) as usize] == b'\r' {
            len -= 1;
        }
    }
    let mut start = 0usize;
    while start < line.len() && line[start] == b'\r' {
        start += 1;
        len -= 1;
    }
    if len > 0
        && line[start] == b'"'
        && line[start + (len - 1) as usize] == b'"'
    {
        start += 1;
        len -= 2;
    }
    if len <= 0 {
        return None;
    }
    if line[start] == b';' {
        return None;
    }
    Some((start, len as usize))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opcache_core_vectors() {
        assert_eq!(blacklist_line_range(b"/a/b.php\n"), Some((0, 8)));
        assert_eq!(blacklist_line_range(b"/a/b.php\r\n"), Some((0, 8)));
        assert_eq!(blacklist_line_range(b"/a/b.php\r"), Some((0, 9)));
        assert_eq!(blacklist_line_range(b"\r\r/a.php\n"), Some((2, 6)));
        assert_eq!(blacklist_line_range(b"\"/a b.php\"\n"), Some((1, 8)));
        assert_eq!(blacklist_line_range(b"\"\"\n"), None);
        assert_eq!(blacklist_line_range(b"\"\n"), None);
        assert_eq!(blacklist_line_range(b"; comment\n"), None);
        assert_eq!(blacklist_line_range(b"\n"), None);
        assert_eq!(blacklist_line_range(b""), None);
        assert_eq!(blacklist_line_range(b"\";x\"\n"), None);
        assert_eq!(blacklist_line_range(b"\"x;y\"\n"), Some((1, 3)));
    }
}
