#![forbid(unsafe_code)]
//! Pure Xdebug error-type / mode naming helpers.

fn error_kind(type_0: i32) -> u8 {
    // E_* values (zend): ERROR=1 WARNING=2 PARSE=4 NOTICE=8 CORE_ERROR=16
    // CORE_WARNING=32 COMPILE_ERROR=64 COMPILE_WARNING=128 USER_ERROR=256
    // USER_WARNING=512 USER_NOTICE=1024 STRICT=2048 RECOVERABLE=4096
    // DEPRECATED=8192 USER_DEPRECATED=16384.
    match type_0 {
        1 | 16 | 64 | 256 => 0,
        4096 => 1,
        2 | 32 | 128 | 512 => 2,
        4 => 3,
        8 | 1024 => 4,
        2048 => 5,
        8192 | 16384 => 6,
        0 => 7,
        _ => 8,
    }
}

pub fn error_type(type_0: i32) -> &'static [u8] {
    match error_kind(type_0) {
        0 => b"Fatal error\0",
        1 => b"Recoverable fatal error\0",
        2 => b"Warning\0",
        3 => b"Parse error\0",
        4 => b"Notice\0",
        5 => b"Strict standards\0",
        6 => b"Deprecated\0",
        7 => b"Xdebug\0",
        _ => b"Unknown error\0",
    }
}

pub fn error_type_simple(type_0: i32) -> &'static [u8] {
    match error_kind(type_0) {
        0 => b"fatal-error\0",
        1 => b"recoverable-fatal-error\0",
        2 => b"warning\0",
        3 => b"parse-error\0",
        4 => b"notice\0",
        5 => b"strict-standards\0",
        6 => b"deprecated\0",
        7 => b"xdebug\0",
        _ => b"unknown-error\0",
    }
}

/// XDEBUG_MODE_* bit values 1,2,4,8,16,32; anything else is "?" upstream.
pub fn mode_from_value(mode: i32) -> &'static [u8] {
    match mode {
        1 => b"develop\0",
        2 => b"coverage\0",
        4 => b"debug\0",
        8 => b"gcstats\0",
        16 => b"profile\0",
        32 => b"trace\0",
        _ => b"?\0",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdebug_core_vectors() {
        assert_eq!(error_type(1), b"Fatal error\0");
        assert_eq!(error_type(256), b"Fatal error\0");
        assert_eq!(error_type(4096), b"Recoverable fatal error\0");
        assert_eq!(error_type(512), b"Warning\0");
        assert_eq!(error_type(4), b"Parse error\0");
        assert_eq!(error_type(1024), b"Notice\0");
        assert_eq!(error_type(2048), b"Strict standards\0");
        assert_eq!(error_type(16384), b"Deprecated\0");
        assert_eq!(error_type(0), b"Xdebug\0");
        assert_eq!(error_type(99999), b"Unknown error\0");
        assert_eq!(error_type_simple(64), b"fatal-error\0");
        assert_eq!(error_type_simple(0), b"xdebug\0");
        assert_eq!(error_type_simple(-1), b"unknown-error\0");
        assert_eq!(mode_from_value(1), b"develop\0");
        assert_eq!(mode_from_value(4), b"debug\0");
        assert_eq!(mode_from_value(32), b"trace\0");
        assert_eq!(mode_from_value(0), b"?\0");
        assert_eq!(mode_from_value(3), b"?\0");
    }
}
