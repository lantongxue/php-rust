#![forbid(unsafe_code)]
//! Pure MLSD response-line parsing for ext/ftp, extracted on
//! the pure-Rust line. The adapter owns the hash table and
//! warnings; this kernel only splits the line into the
//! pathname and fact key/value ranges, preserving the
//! upstream partial-parse behaviour (facts parsed before a
//! malformed one are still returned).

#[derive(Debug, PartialEq, Eq)]
pub enum MlsdError {
    MissingPathname,
    MalformedFact,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MlsdParse {
    pub name: Option<(usize, usize)>,
    pub facts: Vec<((usize, usize), (usize, usize))>,
    pub error: Option<MlsdError>,
}

/// Split an MLSD line: facts (`key=value;` repeated), one
/// space, then the pathname (which may itself contain
/// spaces).
pub fn parse_mlsd_line(input: &[u8]) -> MlsdParse {
    let sp = match input.iter().position(|&b| b == b' ') {
        Some(sp) => sp,
        None => {
            return MlsdParse {
                name: None,
                facts: Vec::new(),
                error: Some(MlsdError::MissingPathname),
            }
        }
    };
    let mut facts = Vec::new();
    let mut pos = 0usize;
    while pos < sp {
        let semi = match input[pos..sp].iter().position(|&b| b == b';') {
            Some(off) => pos + off,
            None => {
                return MlsdParse {
                    name: Some((sp + 1, input.len())),
                    facts,
                    error: Some(MlsdError::MalformedFact),
                }
            }
        };
        let eq = match input[pos..semi].iter().position(|&b| b == b'=') {
            Some(off) => pos + off,
            None => {
                return MlsdParse {
                    name: Some((sp + 1, input.len())),
                    facts,
                    error: Some(MlsdError::MalformedFact),
                }
            }
        };
        facts.push(((pos, eq), (eq + 1, semi)));
        pos = semi + 1;
    }
    MlsdParse {
        name: Some((sp + 1, input.len())),
        facts,
        error: None,
    }
}

/// Upstream transfer-mode check: FTP_ASCII (1) or
/// FTP_BINARY (2) only.
pub fn mode_valid(mode: i64) -> bool {
    matches!(mode, 1 | 2)
}

/// PHP_FTP_TIMEOUT_SEC_MAX: ULLONG_MAX / 1e6 through a
/// double cast, as upstream defines it.
pub const TIMEOUT_SEC_MAX: u64 = 18446744073709;

#[derive(Debug, PartialEq, Eq)]
pub enum TimeoutError {
    NonPositive,
    TooLarge,
}

/// Upstream timeout validation, in upstream order: the
/// non-positive check runs first (a negative value cast to
/// u64 would also trip the upper bound), then the
/// TIMEOUT_SEC_MAX upper bound.
pub fn timeout_error(timeout_sec: i64) -> Option<TimeoutError> {
    if timeout_sec <= 0 {
        Some(TimeoutError::NonPositive)
    } else if timeout_sec as u64 >= TIMEOUT_SEC_MAX {
        Some(TimeoutError::TooLarge)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        let line = b"type=file;size=12;modify=20260101; my file.txt";
        let p = parse_mlsd_line(line);
        assert_eq!(p.error, None);
        assert_eq!(p.name, Some((35, line.len())));
        assert_eq!(p.facts.len(), 3);
        assert_eq!(&line[p.facts[0].0 .0..p.facts[0].0 .1], b"type");
        assert_eq!(&line[p.facts[0].1 .0..p.facts[0].1 .1], b"file");
        assert_eq!(&line[p.facts[1].1 .0..p.facts[1].1 .1], b"12");
        // No space: missing pathname.
        let p = parse_mlsd_line(b"type=file;");
        assert_eq!(p.error, Some(MlsdError::MissingPathname));
        assert_eq!(p.name, None);
        // Malformed second fact keeps the first.
        let p = parse_mlsd_line(b"type=file;badfact name");
        assert_eq!(p.error, Some(MlsdError::MalformedFact));
        assert_eq!(p.facts.len(), 1);
        assert!(p.name.is_some());
        // Fact without '='.
        let p = parse_mlsd_line(b"typefile; name");
        assert_eq!(p.error, Some(MlsdError::MalformedFact));
        assert_eq!(p.facts.len(), 0);
        // Empty facts, empty name.
        let p = parse_mlsd_line(b" ");
        assert_eq!(p.error, None);
        assert_eq!(p.name, Some((1, 1)));
        // Empty value.
        let p = parse_mlsd_line(b"perm=; name");
        assert_eq!(p.error, None);
        assert_eq!(p.facts[0].1, (5, 5));
        assert!(mode_valid(1));
        assert!(mode_valid(2));
        assert!(!mode_valid(0));
        assert!(!mode_valid(3));
        assert!(!mode_valid(-1));
        assert_eq!(timeout_error(0), Some(TimeoutError::NonPositive));
        assert_eq!(timeout_error(-5), Some(TimeoutError::NonPositive));
        assert_eq!(timeout_error(1), None);
        assert_eq!(timeout_error(90), None);
        assert_eq!(
            timeout_error(TIMEOUT_SEC_MAX as i64 - 1),
            None
        );
        assert_eq!(
            timeout_error(TIMEOUT_SEC_MAX as i64),
            Some(TimeoutError::TooLarge)
        );
        assert_eq!(timeout_error(i64::MAX), Some(TimeoutError::TooLarge));
    }
}
