#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_highlight.c. The unsafe adapters
//! own lex_scan, zend_write/zend_printf and token zvals.
//! Token numbers are the scanner's T_* values as they appear
//! in the translated adapter.

/// zend_html_putc escape: Some(replacement) for <, >, &, tab.
pub fn html_escape(c: u8) -> Option<&'static [u8]> {
    match c {
        b'<' => Some(b"&lt;"),
        b'>' => Some(b"&gt;"),
        b'&' => Some(b"&amp;"),
        b'\t' => Some(b"    "),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HighlightClass {
    Html,
    Comment,
    Default,
    String,
    /// T_WHITESPACE: printed with the current color, no change.
    Whitespace,
    /// Decided by token zval type in the adapter:
    /// IS_UNDEF -> keyword, otherwise default.
    KeywordOrDefault,
}

/// zend_highlight token-type to color class.
pub fn highlight_class(token_type: i32) -> HighlightClass {
    match token_type {
        267 => HighlightClass::Html,
        392 | 393 => HighlightClass::Comment,
        394 | 395 | 396 | 346 | 347 | 348 | 350 | 351 | 352 | 353 | 354 | 349 => {
            HighlightClass::Default
        }
        34 | 268 | 269 => HighlightClass::String,
        397 => HighlightClass::Whitespace,
        _ => HighlightClass::KeywordOrDefault,
    }
}

/// Token types whose string zval is not destroyed after
/// printing (shared by zend_highlight and zend_strip).
pub fn keep_token_string(token_type: i32) -> bool {
    matches!(token_type, 394 | 395 | 396 | 397 | 392 | 393)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StripAction {
    /// T_WHITESPACE: emit one space unless previous was space.
    Space,
    /// T_COMMENT / T_DOC_COMMENT: drop.
    Drop,
    /// T_OPEN_TAG_WITH_ECHO handling in the adapter.
    OpenTagEcho,
    /// Print token text.
    Print,
}

/// zend_strip token-type action.
pub fn strip_action(token_type: i32) -> StripAction {
    match token_type {
        397 => StripAction::Space,
        392 | 393 => StripAction::Drop,
        399 => StripAction::OpenTagEcho,
        _ => StripAction::Print,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_kernels() {
        assert_eq!(html_escape(b'<'), Some(&b"&lt;"[..]));
        assert_eq!(html_escape(b'>'), Some(&b"&gt;"[..]));
        assert_eq!(html_escape(b'&'), Some(&b"&amp;"[..]));
        assert_eq!(html_escape(b'\t'), Some(&b"    "[..]));
        assert_eq!(html_escape(b'a'), None);
        assert_eq!(highlight_class(267), HighlightClass::Html);
        assert_eq!(highlight_class(392), HighlightClass::Comment);
        assert_eq!(highlight_class(349), HighlightClass::Default);
        assert_eq!(highlight_class(34), HighlightClass::String);
        assert_eq!(highlight_class(397), HighlightClass::Whitespace);
        assert_eq!(highlight_class(300), HighlightClass::KeywordOrDefault);
        assert!(keep_token_string(397));
        assert!(!keep_token_string(300));
        assert_eq!(strip_action(397), StripAction::Space);
        assert_eq!(strip_action(393), StripAction::Drop);
        assert_eq!(strip_action(399), StripAction::OpenTagEcho);
        assert_eq!(strip_action(300), StripAction::Print);
    }
}
