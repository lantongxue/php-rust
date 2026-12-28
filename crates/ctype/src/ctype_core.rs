#![forbid(unsafe_code)]
//! Pure decision logic for ext/ctype's deprecated non-string
//! argument fallback, extracted on the pure-Rust line. The
//! adapter in ext_ctype.rs owns the zval dereferences, the
//! deprecation warning and the libc `is*` call; this kernel
//! only decides, from the integer value, which character (if
//! any) to classify or which allow-flag decides the result,
//! preserving the upstream range semantics exactly:
//! 0..=255 classify directly, -128..=-1 classify value+256,
//! larger positives fall to allow_digits, smaller negatives
//! to allow_minus.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallback {
    Classify(i32),
    AllowDigits,
    AllowMinus,
    False,
}

pub fn fallback_decision(is_long: bool, lval: i64) -> Fallback {
    if !is_long {
        return Fallback::False;
    }
    if lval <= 255 && lval >= 0 {
        Fallback::Classify(lval as i32)
    } else if lval >= -128 && lval < 0 {
        Fallback::Classify(lval as i32 + 256)
    } else if lval >= 0 {
        Fallback::AllowDigits
    } else {
        Fallback::AllowMinus
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges() {
        assert_eq!(fallback_decision(false, 65), Fallback::False);
        assert_eq!(fallback_decision(true, 0), Fallback::Classify(0));
        assert_eq!(fallback_decision(true, 255), Fallback::Classify(255));
        assert_eq!(fallback_decision(true, 256), Fallback::AllowDigits);
        assert_eq!(fallback_decision(true, -1), Fallback::Classify(255));
        assert_eq!(fallback_decision(true, -128), Fallback::Classify(128));
        assert_eq!(fallback_decision(true, -129), Fallback::AllowMinus);
    }
}
