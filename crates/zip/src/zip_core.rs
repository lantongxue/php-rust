#![forbid(unsafe_code)]
//! Pure relative-path offset decision for ext/zip, extracted
//! on the pure-Rust line. The adapter owns the raw pointer;
//! this kernel only computes where the relative part starts,
//! preserving the upstream scan exactly (a leading slash is
//! skipped, otherwise the last "/." segment wins).

/// Offset of the relative part of `path`, or `None` for an
/// empty path. The byte one past the end is treated as the
/// NUL terminator the upstream scan reads.
pub fn relative_path_offset(path: &[u8]) -> Option<usize> {
    if path.is_empty() {
        return None;
    }
    if path[0] == b'/' {
        return Some(1);
    }
    let byte_at = |i: usize| -> u8 {
        if i < path.len() {
            path[i]
        } else {
            0
        }
    };
    let mut i = path.len();
    loop {
        while i > 0 && byte_at(i) != b'/' {
            i -= 1;
        }
        if i == 0 {
            return Some(0);
        }
        if i >= 2 && path[i - 1] == b'.' {
            return Some(i + 1);
        }
        i -= 1;
    }
}

/// Zip comment length limit: upstream rejects only above
/// 0xffff bytes (the error text says "less than 65535",
/// but exactly 65535 bytes is accepted).
pub fn comment_len_valid(len: usize) -> bool {
    len <= 0xffff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(relative_path_offset(b""), None);
        assert_eq!(relative_path_offset(b"/a/b"), Some(1));
        assert_eq!(relative_path_offset(b"/"), Some(1));
        assert_eq!(relative_path_offset(b"a/b"), Some(0));
        assert_eq!(relative_path_offset(b"a"), Some(0));
        assert_eq!(relative_path_offset(b"./a"), Some(0));
        assert_eq!(relative_path_offset(b"a/./b"), Some(4));
        assert_eq!(relative_path_offset(b"a/.hidden/b"), Some(0));
        assert_eq!(relative_path_offset(b"a/b/."), Some(0));
        assert_eq!(relative_path_offset(b"../a"), Some(3));
        assert!(comment_len_valid(0));
        assert!(comment_len_valid(65535));
        assert!(!comment_len_valid(65536));
    }
}
