use super::{hex_nibble, MaybeUninit};

#[derive(Clone, Copy, Default)]
enum State {
    #[default]
    Literal,
    Escape,
    LowNibble(u8),
    PendingByte(u8),
    Padding,
    Break(usize),
    Replay { matched: usize, emitted: usize },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeStatus {
    Complete,
    OutputFull,
    InvalidSequence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecodeProgress {
    pub read: usize,
    pub written: usize,
    pub status: DecodeStatus,
}

/// Incremental decoder for PHP's stream filter, distinct from the string APIs.
#[derive(Clone, Copy, Default)]
pub struct StreamDecoder(State);

impl StreamDecoder {
    pub fn is_finished(&self) -> bool {
        matches!(self.0, State::Literal)
    }

    /// Advances the decoder, reporting the consumed input and initialized output
    /// prefixes even when the output buffer fills or an input sequence is rejected.
    /// Supply the same optional line separator throughout the stream.
    pub fn decode(
        &mut self,
        input: &[u8],
        output: &mut [MaybeUninit<u8>],
        separator: Option<&[u8]>,
    ) -> DecodeProgress {
        let capacity = output.len();
        self.decode_with(input, capacity, separator, |i, byte| {
            output[i].write(byte);
        })
    }

    fn decode_with(
        &mut self,
        input: &[u8],
        capacity: usize,
        separator: Option<&[u8]>,
        mut emit: impl FnMut(usize, u8),
    ) -> DecodeProgress {
        let mut read = 0;
        let mut written = 0;
        let status = loop {
            let mut decoded = None;
            let mut consume_literal = false;
            match self.0 {
                State::PendingByte(byte) => decoded = Some((byte, State::Literal)),
                State::Replay { matched, emitted } => {
                    if let Some(&byte) = separator.and_then(|s| s.get(emitted)).filter(|_| emitted < matched) {
                        decoded = Some((byte, State::Replay { matched, emitted: emitted + 1 }));
                    } else {
                        self.0 = State::Literal;
                    }
                }
                state => {
                    let Some(&byte) = input.get(read) else { break DecodeStatus::Complete };
                    match state {
                        State::Literal if byte == b'=' => {
                            self.0 = State::Escape;
                            read += 1;
                        }
                        State::Literal => {
                            decoded = Some((byte, State::Literal));
                            consume_literal = true;
                        }
                        State::Escape => {
                            self.0 = match (byte, separator) {
                                (b' ' | b'\t', _) => State::Padding,
                                (b'\r', None) => State::Break(1),
                                (b'\n', None) => State::Literal,
                                (_, Some(s)) if s.first() == Some(&byte) => State::Break(1),
                                _ => match hex_nibble(byte) {
                                    Some(high) => State::LowNibble(high),
                                    None => break DecodeStatus::InvalidSequence,
                                },
                            };
                            read += 1;
                        }
                        State::LowNibble(high) => {
                            let Some(low) = hex_nibble(byte) else { break DecodeStatus::InvalidSequence };
                            self.0 = State::PendingByte((high << 4) | low);
                            read += 1;
                        }
                        State::Padding => {
                            if separator.and_then(|s| s.first()) == Some(&byte) {
                                self.0 = State::Break(1);
                            } else if !matches!(byte, b' ' | b'\t') {
                                break DecodeStatus::InvalidSequence;
                            }
                            read += 1;
                        }
                        State::Break(matched) => match separator {
                            None => {
                                // The default accepts CRLF as well as bare CR and LF.
                                self.0 = State::Literal;
                                if byte == b'\n' {
                                    read += 1;
                                }
                            }
                            Some(s) if matched == s.len() => {
                                // Completion is observed on the next input byte.
                                self.0 = State::Literal;
                            }
                            Some(s) if s.get(matched) == Some(&byte) => {
                                self.0 = State::Break(matched + 1);
                                read += 1;
                            }
                            Some(_) => self.0 = State::Replay { matched, emitted: 0 },
                        },
                        State::PendingByte(_) | State::Replay { .. } => unreachable!(),
                    }
                }
            }
            if let Some((byte, next)) = decoded {
                if written == capacity {
                    break DecodeStatus::OutputFull;
                }
                emit(written, byte);
                written += 1;
                read += usize::from(consume_literal);
                self.0 = next;
            }
        };
        DecodeProgress { read, written, status }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_tokens_and_output_full() {
        let mut d = StreamDecoder::default();
        let mut output = Vec::new();
        for chunk in [b"caf=".as_slice(), b"C", b"3=A", b"9=\r", b"\nnext=3", b"Ddone"] {
            let mut input = chunk;
            loop {
                let p = d.decode_with(input, 1, None, |_, b| output.push(b));
                input = &input[p.read..];
                match p.status {
                    DecodeStatus::Complete => break,
                    DecodeStatus::OutputFull => continue,
                    DecodeStatus::InvalidSequence => panic!("unexpected decode error"),
                }
            }
        }
        assert!(d.is_finished());
        assert_eq!(output, b"caf\xc3\xa9next=done");
    }

    #[test]
    fn explicit_separator_and_pending_output() {
        let mut d = StreamDecoder::default();
        let mut output = Vec::new();
        let separator = Some(b"||".as_slice());
        assert_eq!(d.decode_with(b"one= \t|", 8, separator, |_, b| output.push(b)).read, 7);
        assert!(!d.is_finished());
        assert_eq!(d.decode_with(b"|two=21", 3, separator, |_, b| output.push(b)).status, DecodeStatus::OutputFull);
        assert_eq!(d.decode_with(b"", 1, separator, |_, b| output.push(b)).status, DecodeStatus::Complete);
        assert!(d.is_finished());
        assert_eq!(output, b"onetwo!");
    }
}
