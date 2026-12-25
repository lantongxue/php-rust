#![forbid(unsafe_code)]

//! Bounded file reader for the local, read-only gzip stream backend.
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    mem::MaybeUninit,
};
use zlib_rs::{Inflate, InflateFlush, Status};

const INPUT: usize = 8192;
const OUTPUT: usize = 2 * INPUT;

#[derive(Clone, Copy)]
enum State {
    Look,
    Plain,
    Gzip,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Data,
    Io(Option<i32>),
}

pub(crate) struct Reader {
    file: File,
    start: u64,
    input: Box<[u8; INPUT]>,
    at: usize,
    end: usize,
    source_eof: bool,
    incomplete: bool,
    state: State,
    seen_gzip: bool,
    decoder: Option<Inflate>,
    buffer: Vec<MaybeUninit<u8>>,
    first: usize,
    filled: usize,
    failure: Option<Failure>,
    eof: bool,
    actual: u64,
    position: u64,
}

impl Reader {
    pub(crate) fn new(file: File, start: u64) -> Self {
        Self {
            file, start, input: Box::new([0; INPUT]), at: 0, end: 0, source_eof: false,
            incomplete: false, state: State::Look, seen_gzip: false, decoder: None,
            buffer: Vec::new(), first: 0, filled: 0, failure: None, eof: false,
            actual: 0, position: 0,
        }
    }

    fn fill(&mut self, minimum: usize) -> Result<(), Failure> {
        if self.end - self.at >= minimum || self.source_eof {
            return Ok(());
        }
        self.input.copy_within(self.at..self.end, 0);
        self.end -= self.at;
        self.at = 0;
        // Keep two-byte member detection independent of source read boundaries.
        while self.end < INPUT {
            match self.file.read(&mut self.input[self.end..]) {
                Ok(0) => { self.source_eof = true; break; }
                Ok(n) => self.end += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(Failure::Io(e.raw_os_error())),
            }
        }
        Ok(())
    }

    fn fetch(&mut self, out: &mut [MaybeUninit<u8>]) -> Result<usize, Failure> {
        loop {
            match self.state {
                State::Look => {
                    self.fill(2)?;
                    let remainder = &self.input[self.at..self.end];
                    if remainder.starts_with(b"\x1f\x8b") {
                        self.state = State::Gzip;
                        self.seen_gzip = true;
                        self.decoder = Some(Inflate::new(true, 31));
                    } else if self.seen_gzip || remainder.is_empty() {
                        self.state = State::End;
                    } else {
                        self.state = State::Plain;
                    }
                }
                State::End => return Ok(0),
                State::Plain => {
                    let mut written = 0;
                    while written < out.len() {
                        self.fill(1)?;
                        let n = (out.len() - written).min(self.end - self.at);
                        if php_zend_type_core::value_is_zero(n) { break; }
                        for (slot, byte) in out[written..written+n].iter_mut()
                            .zip(&self.input[self.at..self.at+n])
                        {
                            slot.write(*byte);
                        }
                        self.at += n;
                        written += n;
                    }
                    return Ok(written);
                }
                State::Gzip => {
                    let mut written = 0;
                    while written < out.len() {
                        self.fill(1)?;
                        if self.at == self.end {
                            self.incomplete = true;
                            return Ok(written);
                        }
                        let decoder = self.decoder.as_mut().ok_or(Failure::Data)?;
                        let (before_in, before_out) = (decoder.total_in(), decoder.total_out());
                        let status = decoder.decompress_uninit(
                            &self.input[self.at..self.end], &mut out[written..], InflateFlush::NoFlush,
                        ).map_err(|_| Failure::Data)?;
                        let consumed = (decoder.total_in() - before_in) as usize;
                        let produced = (decoder.total_out() - before_out) as usize;
                        self.at += consumed;
                        written += produced;
                        if status == Status::StreamEnd {
                            self.state = State::Look;
                            self.decoder = None;
                            break;
                        }
                        if php_zend_type_core::value_is_zero(consumed) && php_zend_type_core::value_is_zero(produced) {
                            return Err(Failure::Data);
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(written) { return Ok(written); }
                }
            }
        }
    }

    fn read_inner(&mut self, out: &mut [MaybeUninit<u8>]) -> Result<usize, Failure> {
        let mut written = 0;
        while written < out.len() {
            if self.first < self.filled {
                let n = (self.filled - self.first).min(out.len() - written);
                // MaybeUninit<u8> is Copy, including for the prefetch buffer.
                out[written..written+n].copy_from_slice(&self.buffer[self.first..self.first+n]);
                self.first += n;
                written += n;
            } else if out.len() - written >= OUTPUT {
                let n = self.fetch(&mut out[written..])?;
                if php_zend_type_core::value_is_zero(n) { self.eof = true; break; }
                written += n;
            } else {
                let mut buffer = std::mem::take(&mut self.buffer);
                buffer.resize(OUTPUT, MaybeUninit::uninit());
                let filled = self.fetch(&mut buffer);
                self.buffer = buffer;
                self.first = 0;
                self.filled = filled?;
                if php_zend_type_core::value_is_zero(self.filled) { self.eof = true; break; }
            }
        }
        Ok(written)
    }

    pub(crate) fn read(&mut self, out: &mut [MaybeUninit<u8>]) -> Result<usize, Failure> {
        if let Some(e) = self.failure { return Err(e); }
        if out.is_empty() { return Ok(0); }
        let result = self.read_positioned(out);
        if let Err(e) = result { self.failure = Some(e); }
        result
    }

    fn read_positioned(&mut self, out: &mut [MaybeUninit<u8>]) -> Result<usize, Failure> {
        let mut skip = [MaybeUninit::uninit(); OUTPUT];
        while self.actual < self.position {
            let n = (self.position - self.actual).min(OUTPUT as u64) as usize;
            let got = self.read_inner(&mut skip[..n])?;
            self.actual += got as u64;
            if got < n { return Ok(0); }
        }
        let n = self.read_inner(out)?;
        self.actual = self.actual.checked_add(n as u64).ok_or(Failure::Data)?;
        self.position = self.actual;
        Ok(n)
    }

    pub(crate) fn seek(&mut self, offset: i64, relative: bool) -> Option<i64> {
        if self.failure.is_some() { return None; }
        let target = if relative { self.position.checked_add_signed(offset)? }
            else { u64::try_from(offset).ok()? };
        let result = i64::try_from(target).ok()?;
        if matches!(self.state, State::Plain) || target < self.actual {
            let plain = matches!(self.state, State::Plain);
            let reset = if plain { target } else { 0 };
            self.file.seek(SeekFrom::Start(self.start.checked_add(reset)?)).ok()?;
            self.at = 0;
            self.end = 0;
            self.source_eof = false;
            self.state = if plain { State::Plain } else { State::Look };
            self.decoder = None;
            self.seen_gzip = false;
            self.first = 0;
            self.filled = 0;
            self.incomplete = false;
            self.actual = reset;
        }
        self.eof = false;
        self.position = target;
        Some(result)
    }

    pub(crate) fn eof(&self) -> bool { self.eof }
    pub(crate) fn failed(&self) -> bool { self.failure.is_some() }
    pub(crate) fn into_file(self) -> (File, bool) { (self.file, self.incomplete) }
}
