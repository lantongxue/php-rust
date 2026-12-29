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


/// flock operation masked to LOCK_SH|LOCK_EX|LOCK_UN bits
/// must be 1..=3 (LOCK_NB bit stripped by the adapter mask).
pub fn flock_action_valid(act: i32) -> bool {
    (1..=3).contains(&act)
}

/// stream_copy_to_stream maxlen must be greater than or
/// equal to 0 when given.
pub fn copy_maxlen_valid(value: i64) -> bool {
    value >= 0
}

/// fgets/fread length must be greater than 0.
pub fn read_length_valid(value: i64) -> bool {
    value > 0
}

/// ftruncate size must be greater than or equal to 0.
pub fn truncate_size_valid(value: i64) -> bool {
    value >= 0
}

/// fgetcsv escape must be at most one character (empty
/// allowed, unlike delimiter/enclosure).
pub fn csv_escape_len_valid(len: u64) -> bool {
    len <= 1
}

/// fgetcsv/fputcsv delimiter and enclosure must be a
/// single character.
pub fn csv_delimiter_len_valid(len: u64) -> bool {
    len == 1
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

        assert!(flock_action_valid(1));
        assert!(flock_action_valid(3));
        assert!(!flock_action_valid(0));
        assert!(!flock_action_valid(4));
        assert!(copy_maxlen_valid(0));
        assert!(!copy_maxlen_valid(-1));
        assert!(read_length_valid(1));
        assert!(!read_length_valid(0));
        assert!(truncate_size_valid(0));
        assert!(!truncate_size_valid(-1));
        assert!(csv_escape_len_valid(0));
        assert!(csv_escape_len_valid(1));
        assert!(!csv_escape_len_valid(2));
        assert!(csv_delimiter_len_valid(1));
        assert!(!csv_delimiter_len_valid(0));
        assert!(!csv_delimiter_len_valid(2));

    }
}
