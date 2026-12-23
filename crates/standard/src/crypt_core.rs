#![forbid(unsafe_code)]

//! Safe kernels for ext/standard crypt_sha256.c / crypt_sha512.c
//! (the Drepper SHA-crypt scheme). The unsafe adapters in
//! ext_standard_crypt_sha256.rs / ext_standard_crypt_sha512.rs own
//! the C string / output buffer handling and hand plain slices in
//! here. Compression comes from php-hash-algorithms (also forbid).

use php_hash_algorithms::sha256;
use php_hash_algorithms::sha512;

const B64T: &[u8; 64] = b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const ROUNDS_DEFAULT: u64 = 5000;
const ROUNDS_MIN: u64 = 1000;
const ROUNDS_MAX: u64 = 999_999_999;

struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buflen: usize,
    total: u64,
}

impl Sha256 {
    fn new() -> Self {
        Sha256 {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0; 64],
            buflen: 0,
            total: 0,
        }
    }
    fn update(&mut self, mut data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u64);
        if self.buflen > 0 {
            let take = (64 - self.buflen).min(data.len());
            self.buf[self.buflen..self.buflen + take].copy_from_slice(&data[..take]);
            self.buflen += take;
            data = &data[take..];
            if self.buflen == 64 {
                let block = self.buf;
                sha256::compress(&mut self.state, &block);
                self.buflen = 0;
            }
        }
        while data.len() >= 64 {
            let (block, rest) = data.split_at(64);
            sha256::compress(&mut self.state, block.try_into().unwrap());
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buflen = data.len();
        }
    }
    fn finish(mut self) -> [u8; 32] {
        let bits = self.total.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buflen != 56 {
            self.update(&[0]);
        }
        // Append length without counting it in total (update already
        // bumped total, but bits was captured before padding).
        let len_block = bits.to_be_bytes();
        self.buf[56..64].copy_from_slice(&len_block);
        let block = self.buf;
        sha256::compress(&mut self.state, &block);
        let mut out = [0u8; 32];
        for (chunk, word) in out.chunks_exact_mut(4).zip(self.state) {
            chunk.copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

struct Sha512 {
    state: [u64; 8],
    buf: [u8; 128],
    buflen: usize,
    total: u128,
}

impl Sha512 {
    fn new() -> Self {
        Sha512 {
            state: sha512::SHA512_IV,
            buf: [0; 128],
            buflen: 0,
            total: 0,
        }
    }
    fn update(&mut self, mut data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u128);
        if self.buflen > 0 {
            let take = (128 - self.buflen).min(data.len());
            self.buf[self.buflen..self.buflen + take].copy_from_slice(&data[..take]);
            self.buflen += take;
            data = &data[take..];
            if self.buflen == 128 {
                let block = self.buf;
                let mut words = [0u64; 80];
                sha512::compress(&mut self.state, &block, &mut words);
                self.buflen = 0;
            }
        }
        while data.len() >= 128 {
            let (block, rest) = data.split_at(128);
            let mut words = [0u64; 80];
            sha512::compress(&mut self.state, block.try_into().unwrap(), &mut words);
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buflen = data.len();
        }
    }
    fn finish(mut self) -> [u8; 64] {
        let bits = self.total.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buflen != 112 {
            self.update(&[0]);
        }
        self.buf[112..128].copy_from_slice(&bits.to_be_bytes());
        let block = self.buf;
        let mut words = [0u64; 80];
        sha512::compress(&mut self.state, &block, &mut words);
        let mut out = [0u8; 64];
        for (chunk, word) in out.chunks_exact_mut(8).zip(self.state) {
            chunk.copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

/// strtoull(s, &endp, 10) semantics as the C code relies on them:
/// leading locale whitespace skipped, optional sign, digits;
/// overflow saturates, a minus sign wraps. Returns (value, bytes
/// consumed up to endp). No digits: value 0, consumed 0 (endp = s).
fn strtoull10(s: &[u8]) -> (u64, usize) {
    let mut i = 0;
    while i < s.len() && matches!(s[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let digits_start = i;
    let mut value: u64 = 0;
    let mut overflow = false;
    while i < s.len() && s[i].is_ascii_digit() {
        let d = (s[i] - b'0') as u64;
        match value.checked_mul(10).and_then(|v| v.checked_add(d)) {
            Some(v) => value = v,
            None => {
                overflow = true;
                value = u64::MAX;
            }
        }
        i += 1;
    }
    if i == digits_start {
        return (0, 0);
    }
    if overflow {
        value = u64::MAX;
    } else if neg {
        value = value.wrapping_neg();
    }
    (value, i)
}

/// Parse the salt argument shared by both schemes: optional "$5$"/"$6$"
/// prefix, optional "rounds=N$" (only when strtoull stops exactly at
/// '$'; out-of-range rounds fail the whole call), then the salt proper
/// truncated at the first '$' or 16 bytes. Returns
/// (rounds, rounds_custom, salt) or None on out-of-range rounds.
fn parse_salt<'a>(salt: &'a [u8], prefix: &[u8]) -> Option<(u64, bool, &'a [u8])> {
    let mut salt = salt;
    if salt.starts_with(prefix) {
        salt = &salt[prefix.len()..];
    }
    let mut rounds = ROUNDS_DEFAULT;
    let mut rounds_custom = false;
    if salt.starts_with(b"rounds=") {
        let num = &salt[b"rounds=".len()..];
        let (srounds, consumed) = strtoull10(num);
        if consumed < num.len() && num[consumed] == b'$' {
            if !(ROUNDS_MIN..=ROUNDS_MAX).contains(&srounds) {
                return None;
            }
            rounds = srounds;
            rounds_custom = true;
            salt = &num[consumed + 1..];
        }
    }
    let salt_len = salt.iter().position(|&c| c == b'$').unwrap_or(salt.len()).min(16);
    Some((rounds, rounds_custom, &salt[..salt_len]))
}

fn b64_24(out: &mut Vec<u8>, b2: u8, b1: u8, b0: u8, n: usize) {
    let mut w = ((b2 as u32) << 16) | ((b1 as u32) << 8) | b0 as u32;
    for _ in 0..n {
        out.push(B64T[(w & 0x3f) as usize]);
        w >>= 6;
    }
}

/// php_sha256_crypt_r core: key and salt as C strings (adapter took
/// strlen slices). None mirrors the C NULL return (rounds out of
/// range); the adapter also maps an undersized output buffer to NULL.
pub fn sha256_crypt(key: &[u8], salt: &[u8]) -> Option<Vec<u8>> {
    let (rounds, rounds_custom, salt) = parse_salt(salt, b"$5$")?;

    let mut alt = Sha256::new();
    alt.update(key);
    alt.update(salt);
    alt.update(key);
    let alt_result = alt.finish();

    let mut ctx = Sha256::new();
    ctx.update(key);
    ctx.update(salt);
    let mut cnt = key.len();
    while cnt > 32 {
        ctx.update(&alt_result);
        cnt -= 32;
    }
    ctx.update(&alt_result[..cnt]);
    let mut i = key.len();
    while i > 0 {
        if i % 2 == 1 {
            ctx.update(&alt_result);
        } else {
            ctx.update(key);
        }
        i >>= 1;
    }
    let mut result = ctx.finish();

    let mut p_ctx = Sha256::new();
    for _ in 0..key.len() {
        p_ctx.update(key);
    }
    let p_digest = p_ctx.finish();
    let mut p_bytes = Vec::with_capacity(key.len());
    while p_bytes.len() < key.len() {
        let take = (key.len() - p_bytes.len()).min(32);
        p_bytes.extend_from_slice(&p_digest[..take]);
    }

    let mut s_ctx = Sha256::new();
    for _ in 0..(16 + result[0] as usize) {
        s_ctx.update(salt);
    }
    let s_digest = s_ctx.finish();
    let mut s_bytes = Vec::with_capacity(salt.len());
    while s_bytes.len() < salt.len() {
        let take = (salt.len() - s_bytes.len()).min(32);
        s_bytes.extend_from_slice(&s_digest[..take]);
    }

    for cnt in 0..rounds {
        let mut ctx = Sha256::new();
        if cnt % 2 == 1 {
            ctx.update(&p_bytes);
        } else {
            ctx.update(&result);
        }
        if cnt % 3 != 0 {
            ctx.update(&s_bytes);
        }
        if cnt % 7 != 0 {
            ctx.update(&p_bytes);
        }
        if cnt % 2 == 1 {
            ctx.update(&result);
        } else {
            ctx.update(&p_bytes);
        }
        result = ctx.finish();
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"$5$");
    if rounds_custom {
        out.extend_from_slice(format!("rounds={rounds}$").as_bytes());
    }
    out.extend_from_slice(salt);
    out.push(b'$');
    for (a, b, c) in [
        (0, 10, 20),
        (21, 1, 11),
        (12, 22, 2),
        (3, 13, 23),
        (24, 4, 14),
        (15, 25, 5),
        (6, 16, 26),
        (27, 7, 17),
        (18, 28, 8),
        (9, 19, 29),
    ] {
        b64_24(&mut out, result[a], result[b], result[c], 4);
    }
    b64_24(&mut out, 0, result[31], result[30], 3);
    Some(out)
}

/// php_sha512_crypt_r core, same contract as sha256_crypt.
pub fn sha512_crypt(key: &[u8], salt: &[u8]) -> Option<Vec<u8>> {
    let (rounds, rounds_custom, salt) = parse_salt(salt, b"$6$")?;

    let mut alt = Sha512::new();
    alt.update(key);
    alt.update(salt);
    alt.update(key);
    let alt_result = alt.finish();

    let mut ctx = Sha512::new();
    ctx.update(key);
    ctx.update(salt);
    let mut cnt = key.len();
    while cnt > 64 {
        ctx.update(&alt_result);
        cnt -= 64;
    }
    ctx.update(&alt_result[..cnt]);
    let mut i = key.len();
    while i > 0 {
        if i % 2 == 1 {
            ctx.update(&alt_result);
        } else {
            ctx.update(key);
        }
        i >>= 1;
    }
    let mut result = ctx.finish();

    let mut p_ctx = Sha512::new();
    for _ in 0..key.len() {
        p_ctx.update(key);
    }
    let p_digest = p_ctx.finish();
    let mut p_bytes = Vec::with_capacity(key.len());
    while p_bytes.len() < key.len() {
        let take = (key.len() - p_bytes.len()).min(64);
        p_bytes.extend_from_slice(&p_digest[..take]);
    }

    let mut s_ctx = Sha512::new();
    for _ in 0..(16 + result[0] as usize) {
        s_ctx.update(salt);
    }
    let s_digest = s_ctx.finish();
    let mut s_bytes = Vec::with_capacity(salt.len());
    while s_bytes.len() < salt.len() {
        let take = (salt.len() - s_bytes.len()).min(64);
        s_bytes.extend_from_slice(&s_digest[..take]);
    }

    for cnt in 0..rounds {
        let mut ctx = Sha512::new();
        if cnt % 2 == 1 {
            ctx.update(&p_bytes);
        } else {
            ctx.update(&result);
        }
        if cnt % 3 != 0 {
            ctx.update(&s_bytes);
        }
        if cnt % 7 != 0 {
            ctx.update(&p_bytes);
        }
        if cnt % 2 == 1 {
            ctx.update(&result);
        } else {
            ctx.update(&p_bytes);
        }
        result = ctx.finish();
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"$6$");
    if rounds_custom {
        out.extend_from_slice(format!("rounds={rounds}$").as_bytes());
    }
    out.extend_from_slice(salt);
    out.push(b'$');
    for (a, b, c) in [
        (0, 21, 42),
        (22, 43, 1),
        (44, 2, 23),
        (3, 24, 45),
        (25, 46, 4),
        (47, 5, 26),
        (6, 27, 48),
        (28, 49, 7),
        (50, 8, 29),
        (9, 30, 51),
        (31, 52, 10),
        (53, 11, 32),
        (12, 33, 54),
        (34, 55, 13),
        (56, 14, 35),
        (15, 36, 57),
        (37, 58, 16),
        (59, 17, 38),
        (18, 39, 60),
        (40, 61, 19),
        (62, 20, 41),
    ] {
        b64_24(&mut out, result[a], result[b], result[c], 4);
    }
    b64_24(&mut out, 0, 0, result[63], 2);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Vectors measured on the C oracle (crypt()).
    #[test]
    fn sha256_vectors() {
        assert_eq!(
            sha256_crypt(b"Hello world!", b"$5$saltstring").unwrap(),
            b"$5$saltstring$5B8vYYiY.CVt1RlTTf8KbXBH3hsxY/GNooZaBBGWEc5"
        );
        assert_eq!(
            sha256_crypt(b"Hello world!", b"$5$rounds=10000$saltstringsaltstring").unwrap(),
            b"$5$rounds=10000$saltstringsaltst$3xv.VbSHBb41AL9AvLeujZkZRBAwqFMz2.opqey6IcA"
        );
        assert_eq!(sha256_crypt(b"password", b"$5$rounds=1$abc"), None);
        assert_eq!(
            sha256_crypt(b"password", b"$5$rounds=abc$abc").unwrap(),
            b"$5$rounds=abc$mDdXCR5PU9DSEgEK8OqqN3cknIlwNGxAHGI3p/n6yyC"
        );
    }

    #[test]
    fn sha512_vectors() {
        assert_eq!(
            sha512_crypt(b"Hello world!", b"$6$saltstring").unwrap(),
            b"$6$saltstring$svn8UoSVapNtMuq1ukKS4tPQd8iKwSMHWjl/O817G3uBnIFNjnQJuesI68u4OTLiBFdcbYEdFCoEOfaS35inz1"
        );
        assert_eq!(sha512_crypt(b"password", b"$6$rounds=1$abc"), None);
    }
}
