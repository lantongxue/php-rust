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


/// addGlob/addPattern remove_path/add_path option length
/// classification: 1 empty, 2 at or above MAXPATHLEN
/// (error text says less than MAXPATHLEN-1 bytes), else 0.
pub fn path_option_error(len: usize, maxpathlen: usize) -> i32 {
    if len == 0 {
        1
    } else if len >= maxpathlen {
        2
    } else {
        0
    }
}

/// Extraction cleaned path length must stay below MAXPATHLEN.
pub fn extraction_path_len_valid(len: usize, maxpathlen: usize) -> bool {
    len < maxpathlen
}

/// Full extraction path length may equal MAXPATHLEN; only
/// above it warns (upstream uses > here, >= above).
pub fn full_extraction_path_len_valid(len: usize, maxpathlen: usize) -> bool {
    len <= maxpathlen
}

/// ZipArchive index argument must be non-negative.
pub fn index_arg_valid(index: i64) -> bool {
    index >= 0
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
        assert_eq!(path_option_error(0, 4096), 1);
        assert_eq!(path_option_error(1, 4096), 0);
        assert_eq!(path_option_error(4095, 4096), 0);
        assert_eq!(path_option_error(4096, 4096), 2);
        assert!(extraction_path_len_valid(4095, 4096));
        assert!(!extraction_path_len_valid(4096, 4096));
        assert!(full_extraction_path_len_valid(4096, 4096));
        assert!(!full_extraction_path_len_valid(4097, 4096));
        assert!(index_arg_valid(0) && !index_arg_valid(-1));
    }
}
