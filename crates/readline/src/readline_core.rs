#![forbid(unsafe_code)]
//! Pure code-completeness state machine for the interactive
//! shell (ext/readline php_cli.c `cli_is_valid_code`),
//! extracted on the pure-Rust line. The adapter in
//! ext_readline_readline_cli.rs owns the raw buffer, the
//! short_tags global and the prompt zend_string allocation;
//! this kernel only scans the code bytes and decides whether
//! the input is complete and which continuation prompt shape
//! applies, preserving the upstream state transitions exactly
//! (reads past the end see the NUL terminator, as upstream).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prompt {
    SingleQuote,
    DoubleQuote,
    CommentBlock,
    Heredoc,
    Outside,
    Paren,
    Brace,
    Greater,
}

const BODY: u32 = 0;
const SSTRING: u32 = 1;
const DSTRING: u32 = 2;
const SSTRING_ESC: u32 = 3;
const DSTRING_ESC: u32 = 4;
const COMMENT_LINE: u32 = 5;
const COMMENT_BLOCK: u32 = 6;
const HEREDOC_START: u32 = 7;
const HEREDOC: u32 = 8;
const OUTSIDE: u32 = 9;

pub fn valid_code(code: &[u8], short_tags: bool) -> (bool, Prompt) {
    let len = code.len();
    let at = |i: usize| -> u8 { code.get(i).copied().unwrap_or(0) };
    let mut valid_end: i32 = 1;
    let mut last_valid_end: i32 = 0;
    let mut brackets_count: i32 = 0;
    let mut brace_count: i32 = 0;
    let mut code_type: u32 = BODY;
    let mut heredoc_tag: Option<usize> = None;
    let mut heredoc_len: usize = 0;
    let mut i: usize = 0;
    while i < len {
        match code_type {
            SSTRING => {
                if at(i) == b'\\' {
                    code_type = SSTRING_ESC;
                } else if at(i) == b'\'' {
                    code_type = BODY;
                }
            }
            SSTRING_ESC => {
                code_type = SSTRING;
            }
            DSTRING => {
                if at(i) == b'\\' {
                    code_type = DSTRING_ESC;
                } else if at(i) == b'"' {
                    code_type = BODY;
                }
            }
            DSTRING_ESC => {
                code_type = DSTRING;
            }
            COMMENT_LINE => {
                if at(i) == b'\n' {
                    code_type = BODY;
                }
            }
            COMMENT_BLOCK => {
                if i >= 1 && at(i - 1) == b'*' && at(i) == b'/' {
                    code_type = BODY;
                    valid_end = last_valid_end;
                }
            }
            HEREDOC_START => {
                match at(i) {
                    b' ' | b'\t' | b'\'' | b'"' => {}
                    b'\r' | b'\n' => {
                        if heredoc_tag.is_some() {
                            code_type = HEREDOC;
                        } else {
                            code_type = BODY;
                        }
                    }
                    _ => {
                        if heredoc_tag.is_none() {
                            heredoc_tag = Some(i);
                        }
                        heredoc_len += 1;
                    }
                }
            }
            HEREDOC => {
                // Upstream: strncmp(code + i - heredoc_len + 1,
                // heredoc_tag, heredoc_len) == 0, i.e. the tag
                // ends at i (inclusive) on this line.
                let tag_start = heredoc_tag.unwrap_or(0);
                let cmp_start = i + 1 - heredoc_len;
                let matches = heredoc_len > 0 && i + 1 >= heredoc_len
                    && (0..heredoc_len).all(|k| at(cmp_start + k) == at(tag_start + k));
                if matches {
                    let c = at(i + 1);
                    if !(c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80) {
                        let mut p = i - heredoc_len;
                        while at(p) == b' ' || at(p) == b'\t' {
                            if p == 0 {
                                break;
                            }
                            p -= 1;
                        }
                        if at(p) == b'\n' {
                            code_type = BODY;
                        }
                    }
                }
            }
            OUTSIDE => {
                if short_tags && i >= 1 && &code[i - 1..=i] == b"<?"
                    || i > 3 && code[i - 4..=i] == *b"<?php"
                {
                    code_type = BODY;
                }
            }
            _ => {
                match at(i) {
                    b'{' => {
                        brackets_count += 1;
                        valid_end = 0;
                    }
                    b'}' => {
                        if brackets_count > 0 {
                            brackets_count -= 1;
                        }
                        valid_end = if brackets_count != 0 { 0 } else { 1 };
                    }
                    b'(' => {
                        brace_count += 1;
                        valid_end = 0;
                    }
                    b')' => {
                        if brace_count > 0 {
                            brace_count -= 1;
                        }
                        valid_end = 0;
                    }
                    b';' => {
                        valid_end = (brace_count == 0 && brackets_count == 0) as i32;
                    }
                    b' ' | b'\r' | b'\n' | b'\t' => {}
                    b'\'' => {
                        code_type = SSTRING;
                    }
                    b'"' => {
                        code_type = DSTRING;
                    }
                    b'#' => {
                        if at(i + 1) == b'[' {
                            valid_end = 0;
                        } else {
                            code_type = COMMENT_LINE;
                        }
                    }
                    b'/' => {
                        if at(i + 1) == b'/' {
                            i += 1;
                            code_type = COMMENT_LINE;
                        } else if at(i + 1) == b'*' {
                            last_valid_end = valid_end;
                            valid_end = 0;
                            code_type = COMMENT_BLOCK;
                            i += 1;
                        } else {
                            valid_end = 0;
                        }
                    }
                    b'?' => {
                        if at(i + 1) == b'>' {
                            i += 1;
                            code_type = OUTSIDE;
                        } else {
                            valid_end = 0;
                        }
                    }
                    b'<' => {
                        valid_end = 0;
                        if i + 2 < len && at(i + 1) == b'<' && at(i + 2) == b'<' {
                            i += 2;
                            code_type = HEREDOC_START;
                            heredoc_tag = None;
                            heredoc_len = 0;
                        }
                    }
                    _ => {
                        valid_end = 0;
                    }
                }
            }
        }
        i += 1;
    }
    let prompt = match code_type {
        SSTRING | SSTRING_ESC => Prompt::SingleQuote,
        DSTRING | DSTRING_ESC => Prompt::DoubleQuote,
        COMMENT_BLOCK => Prompt::CommentBlock,
        HEREDOC => Prompt::Heredoc,
        OUTSIDE => Prompt::Outside,
        _ => {
            if brace_count != 0 {
                Prompt::Paren
            } else if brackets_count != 0 {
                Prompt::Brace
            } else {
                Prompt::Greater
            }
        }
    };
    (valid_end != 0 && brackets_count == 0, prompt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completeness_vectors() {
        assert_eq!(valid_code(b"echo 1;\n", false), (true, Prompt::Greater));
        assert_eq!(valid_code(b"echo 1\n", false).0, false);
        assert_eq!(valid_code(b"if (true) {\n", false), (false, Prompt::Brace));
        assert_eq!(valid_code(b"echo 'x\n", false), (false, Prompt::SingleQuote));
        assert_eq!(valid_code(b"echo \"x\n", false), (false, Prompt::DoubleQuote));
        assert_eq!(valid_code(b"/* x\n", false), (false, Prompt::CommentBlock));
        assert_eq!(valid_code(b"echo <<<EOT\nx\n", false), (false, Prompt::Heredoc));
        assert_eq!(
            valid_code(b"echo <<<EOT\nx\nEOT;\n", false),
            (true, Prompt::Greater)
        );
        assert_eq!(valid_code(b"?>\n", false), (true, Prompt::Outside));
        assert_eq!(valid_code(b"?>\n<?php echo 1;\n", false).0, true);
        assert_eq!(valid_code(b"f(1\n", false), (false, Prompt::Paren));
    }
}
