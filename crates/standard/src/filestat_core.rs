#![forbid(unsafe_code)]
//! Pure filetype classification for ext/standard filestat.c,
//! extracted on the pure-Rust line. The adapter owns the stat
//! call and zend_string creation (including the interned
//! known-string fast path for regular files); this kernel is
//! the exact upstream st_mode switch.

/// filetype() name for a st_mode, or None for an unknown
/// type (adapter emits the notice and returns "unknown").
/// The symlink check (S_IFLNK 0o120000) runs first upstream,
/// before the masked switch; S_IFMT mask is 0o170000.
pub fn file_type_name(st_mode: u32) -> Option<&'static str> {
    if st_mode & 0o170000 == 0o120000 {
        return Some("link");
    }
    Some(match st_mode & 0o170000 {
        4096 => "fifo",
        8192 => "char",
        16384 => "dir",
        24576 => "block",
        32768 => "file",
        49152 => "socket",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(file_type_name(0o120777), Some("link"));
        assert_eq!(file_type_name(0o010644), Some("fifo"));
        assert_eq!(file_type_name(0o020666), Some("char"));
        assert_eq!(file_type_name(0o040755), Some("dir"));
        assert_eq!(file_type_name(0o060660), Some("block"));
        assert_eq!(file_type_name(0o100644), Some("file"));
        assert_eq!(file_type_name(0o140755), Some("socket"));
        assert_eq!(file_type_name(0), None);
        assert_eq!(file_type_name(0o030644), None);
        assert_eq!(file_type_name(0o7777), None);
    }
}
