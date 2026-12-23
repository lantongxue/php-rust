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

    #[test]
    fn des_vectors() {
        // Vectors measured on the C oracle (crypt()).
        assert_eq!(des_crypt(b"password", b"ab").unwrap(), b"abJnggxhB/yWI");
        assert_eq!(des_crypt(b"", b"ab").unwrap(), b"abmF1QH4PEr.E");
        assert_eq!(
            des_crypt(b"longpassword123", b"Qw").unwrap(),
            b"QwFLknTZ5SOeQ"
        );
        assert_eq!(
            des_crypt(b"password", b"_J9..salt").unwrap(),
            b"_J9..saltJW8FtKdEkNM"
        );
        assert_eq!(des_crypt(b"password", b"_....salt"), None);
    }
}

// ---- Traditional / extended DES crypt (crypt_freesec.c) ----

const DES_IP: [u8; 64] = [
    58, 50, 42, 34, 26, 18, 10, 2, 60, 52, 44, 36, 28, 20, 12, 4, 62, 54, 46, 38, 30, 22, 14, 6,
    64, 56, 48, 40, 32, 24, 16, 8, 57, 49, 41, 33, 25, 17, 9, 1, 59, 51, 43, 35, 27, 19, 11, 3, 61,
    53, 45, 37, 29, 21, 13, 5, 63, 55, 47, 39, 31, 23, 15, 7,
];
const DES_FP: [u8; 64] = [
    40, 8, 48, 16, 56, 24, 64, 32, 39, 7, 47, 15, 55, 23, 63, 31, 38, 6, 46, 14, 54, 22, 62, 30,
    37, 5, 45, 13, 53, 21, 61, 29, 36, 4, 44, 12, 52, 20, 60, 28, 35, 3, 43, 11, 51, 19, 59, 27,
    34, 2, 42, 10, 50, 18, 58, 26, 33, 1, 41, 9, 49, 17, 57, 25,
];
const DES_E: [u8; 48] = [
    32, 1, 2, 3, 4, 5, 4, 5, 6, 7, 8, 9, 8, 9, 10, 11, 12, 13, 12, 13, 14, 15, 16, 17, 16, 17,
    18, 19, 20, 21, 20, 21, 22, 23, 24, 25, 24, 25, 26, 27, 28, 29, 28, 29, 30, 31, 32, 1,
];
const DES_P: [u8; 32] = [
    16, 7, 20, 21, 29, 12, 28, 17, 1, 15, 23, 26, 5, 18, 31, 10, 2, 8, 24, 14, 32, 27, 3, 9, 19,
    13, 30, 6, 22, 11, 4, 25,
];
const DES_PC1: [u8; 56] = [
    57, 49, 41, 33, 25, 17, 9, 1, 58, 50, 42, 34, 26, 18, 10, 2, 59, 51, 43, 35, 27, 19, 11, 3,
    60, 52, 44, 36, 63, 55, 47, 39, 31, 23, 15, 7, 62, 54, 46, 38, 30, 22, 14, 6, 61, 53, 45, 37,
    29, 21, 13, 5, 28, 20, 12, 4,
];
const DES_PC2: [u8; 48] = [
    14, 17, 11, 24, 1, 5, 3, 28, 15, 6, 21, 10, 23, 19, 12, 4, 26, 8, 16, 7, 27, 20, 13, 2, 41,
    52, 31, 37, 47, 55, 30, 40, 51, 45, 33, 48, 44, 49, 39, 56, 34, 53, 46, 42, 50, 36, 29, 32,
];
const DES_SHIFTS: [u32; 16] = [1, 1, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1];
const DES_S: [[[u8; 16]; 4]; 8] = [
    [
        [14, 4, 13, 1, 2, 15, 11, 8, 3, 10, 6, 12, 5, 9, 0, 7],
        [0, 15, 7, 4, 14, 2, 13, 1, 10, 6, 12, 11, 9, 5, 3, 8],
        [4, 1, 14, 8, 13, 6, 2, 11, 15, 12, 9, 7, 3, 10, 5, 0],
        [15, 12, 8, 2, 4, 9, 1, 7, 5, 11, 3, 14, 10, 0, 6, 13],
    ],
    [
        [15, 1, 8, 14, 6, 11, 3, 4, 9, 7, 2, 13, 12, 0, 5, 10],
        [3, 13, 4, 7, 15, 2, 8, 14, 12, 0, 1, 10, 6, 9, 11, 5],
        [0, 14, 7, 11, 10, 4, 13, 1, 5, 8, 12, 6, 9, 3, 2, 15],
        [13, 8, 10, 1, 3, 15, 4, 2, 11, 6, 7, 12, 0, 5, 14, 9],
    ],
    [
        [10, 0, 9, 14, 6, 3, 15, 5, 1, 13, 12, 7, 11, 4, 2, 8],
        [13, 7, 0, 9, 3, 4, 6, 10, 2, 8, 5, 14, 12, 11, 15, 1],
        [13, 6, 4, 9, 8, 15, 3, 0, 11, 1, 2, 12, 5, 10, 14, 7],
        [1, 10, 13, 0, 6, 9, 8, 7, 4, 15, 14, 3, 11, 5, 2, 12],
    ],
    [
        [7, 13, 14, 3, 0, 6, 9, 10, 1, 2, 8, 5, 11, 12, 4, 15],
        [13, 8, 11, 5, 6, 15, 0, 3, 4, 7, 2, 12, 1, 10, 14, 9],
        [10, 6, 9, 0, 12, 11, 7, 13, 15, 1, 3, 14, 5, 2, 8, 4],
        [3, 15, 0, 6, 10, 1, 13, 8, 9, 4, 5, 11, 12, 7, 2, 14],
    ],
    [
        [2, 12, 4, 1, 7, 10, 11, 6, 8, 5, 3, 15, 13, 0, 14, 9],
        [14, 11, 2, 12, 4, 7, 13, 1, 5, 0, 15, 10, 3, 9, 8, 6],
        [4, 2, 1, 11, 10, 13, 7, 8, 15, 9, 12, 5, 6, 3, 0, 14],
        [11, 8, 12, 7, 1, 14, 2, 13, 6, 15, 0, 9, 10, 4, 5, 3],
    ],
    [
        [12, 1, 10, 15, 9, 2, 6, 8, 0, 13, 3, 4, 14, 7, 5, 11],
        [10, 15, 4, 2, 7, 12, 9, 5, 6, 1, 13, 14, 0, 11, 3, 8],
        [9, 14, 15, 5, 2, 8, 12, 3, 7, 0, 4, 10, 1, 13, 11, 6],
        [4, 3, 2, 12, 9, 5, 15, 10, 11, 14, 1, 7, 6, 0, 8, 13],
    ],
    [
        [4, 11, 2, 14, 15, 0, 8, 13, 3, 12, 9, 7, 5, 10, 6, 1],
        [13, 0, 11, 7, 4, 9, 1, 10, 14, 3, 5, 12, 2, 15, 8, 6],
        [1, 4, 11, 13, 12, 3, 7, 14, 10, 15, 6, 8, 0, 5, 9, 2],
        [6, 11, 13, 8, 1, 4, 10, 7, 9, 5, 0, 15, 14, 2, 3, 12],
    ],
    [
        [13, 2, 8, 4, 6, 15, 11, 1, 10, 9, 3, 14, 5, 0, 12, 7],
        [1, 15, 13, 8, 10, 3, 7, 4, 12, 5, 6, 11, 0, 14, 9, 2],
        [7, 11, 4, 1, 9, 12, 14, 2, 0, 6, 10, 13, 15, 3, 5, 8],
        [2, 1, 14, 7, 4, 10, 8, 13, 15, 12, 9, 0, 3, 5, 6, 11],
    ],
];

fn des_perm(x: u64, table: &[u8], inbits: u32) -> u64 {
    let mut y = 0u64;
    for &p in table {
        y = (y << 1) | ((x >> (inbits - p as u32)) & 1);
    }
    y
}

fn des_subkeys(key: &[u8; 8]) -> [u64; 16] {
    let k = des_perm(u64::from_be_bytes(*key), &DES_PC1, 64);
    let (mut c, mut d) = ((k >> 28) as u32, (k & 0x0fff_ffff) as u32);
    let mut out = [0u64; 16];
    for (slot, &s) in out.iter_mut().zip(&DES_SHIFTS) {
        c = ((c << s) | (c >> (28 - s))) & 0x0fff_ffff;
        d = ((d << s) | (d >> (28 - s))) & 0x0fff_ffff;
        *slot = des_perm(((c as u64) << 28) | d as u64, &DES_PC2, 56);
    }
    out
}

fn des_block(block: [u8; 8], subkeys: &[u64; 16], salt: u32) -> [u8; 8] {
    let x = des_perm(u64::from_be_bytes(block), &DES_IP, 64);
    let (mut l, mut r) = ((x >> 32) as u32, x as u32);
    // Salt perturbation: swap E-expansion bits i and i+24 wherever
    // salt bit i is set (12 bits traditional, 24 extended).
    let mut e = DES_E;
    for i in 0..24 {
        if (salt >> i) & 1 == 1 {
            e.swap(i, i + 24);
        }
    }
    for &k in subkeys {
        let f = des_perm(r as u64, &e, 32) ^ k;
        let mut y = 0u64;
        for i in 0..8 {
            let chunk = ((f >> (42 - 6 * i)) & 0x3f) as usize;
            let row = (((chunk >> 5) & 1) << 1) | (chunk & 1);
            let col = (chunk >> 1) & 0xf;
            y = (y << 4) | DES_S[i][row][col] as u64;
        }
        let next = l ^ des_perm(y, &DES_P, 32) as u32;
        l = r;
        r = next;
    }
    des_perm(((r as u64) << 32) | l as u64, &DES_FP, 64).to_be_bytes()
}

fn ascii_to_bin(ch: u8) -> u32 {
    let sch = ch as i8 as i32;
    let mut retval = sch - '.' as i32;
    if sch >= 'A' as i32 {
        retval = sch - ('A' as i32 - 12);
        if sch >= 'a' as i32 {
            retval = sch - ('a' as i32 - 38);
        }
    }
    (retval & 0x3f) as u32
}

/// _crypt_extended_r core: key/setting as C strings. None mirrors
/// the C NULL return (unsafe traditional salt chars, malformed or
/// zero-count extended setting).
pub fn des_crypt(key: &[u8], setting: &[u8]) -> Option<Vec<u8>> {
    let at = |i: usize| setting.get(i).copied().unwrap_or(0);
    let mut keybuf = [0u8; 8];
    for (i, slot) in keybuf.iter_mut().enumerate() {
        *slot = key.get(i).copied().unwrap_or(0) << 1;
    }
    let (count, salt, prefix_len);
    let mut subkeys = des_subkeys(&keybuf);
    if at(0) != b'_' {
        if matches!(at(0), 0 | b'\n' | b':') || matches!(at(1), 0 | b'\n' | b':') {
            return None;
        }
        count = 25u32;
        salt = (ascii_to_bin(at(1)) << 6) | ascii_to_bin(at(0));
        prefix_len = 2;
    } else {
        let mut parsed_count = 0u32;
        for i in 1..5 {
            let value = ascii_to_bin(at(i));
            if B64T[value as usize] != at(i) {
                return None;
            }
            parsed_count |= value << ((i - 1) * 6);
        }
        if parsed_count == 0 {
            return None;
        }
        let mut parsed_salt = 0u32;
        for i in 5..9 {
            let value = ascii_to_bin(at(i));
            if B64T[value as usize] != at(i) {
                return None;
            }
            parsed_salt |= value << ((i - 5) * 6);
        }
        count = parsed_count;
        salt = parsed_salt;
        prefix_len = 9;
        // Extended format folds key bytes past the first eight in:
        // cipher the key buffer, XOR the next chunk in, re-key.
        let mut pos = key.len().min(8);
        while pos < key.len() {
            keybuf = des_block(keybuf, &subkeys, 0);
            for slot in keybuf.iter_mut() {
                if pos < key.len() {
                    *slot ^= key[pos] << 1;
                    pos += 1;
                }
            }
            subkeys = des_subkeys(&keybuf);
        }
    }
    let mut block = [0u8; 8];
    for _ in 0..count {
        block = des_block(block, &subkeys, salt);
    }
    let r0 = u32::from_be_bytes(block[..4].try_into().unwrap());
    let r1 = u32::from_be_bytes(block[4..].try_into().unwrap());
    let mut out = setting[..prefix_len].to_vec();
    let l = r0 >> 8;
    for shift in [18, 12, 6, 0] {
        out.push(B64T[((l >> shift) & 0x3f) as usize]);
    }
    let l = (r0 << 16) | ((r1 >> 16) & 0xffff);
    for shift in [18, 12, 6, 0] {
        out.push(B64T[((l >> shift) & 0x3f) as usize]);
    }
    let l = r1 << 2;
    for shift in [12, 6, 0] {
        out.push(B64T[((l >> shift) & 0x3f) as usize]);
    }
    Some(out)
}
