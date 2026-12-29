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
        if php_zend_type_core::value_is_positive(self.buflen) {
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
        if php_zend_type_core::value_is_positive(self.buflen) {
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
    while php_zend_type_core::value_is_positive(i) {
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
    while php_zend_type_core::value_is_positive(i) {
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


/// bcrypt cost parameter range 4..=31.
pub fn bcrypt_cost_valid(cost: i64) -> bool {
    (4..=31).contains(&cost)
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

    #[test]
    fn blowfish_vectors() {
        // Vectors measured on the C oracle (crypt()).
        assert_eq!(
            blowfish_crypt(b"password", b"$2y$04$abcdefghijklmnopqrstuu").unwrap(),
            b"$2y$04$abcdefghijklmnopqrstuughE8Ev8uGFaUgY2cNEySvxngrb/Jzdm"
        );
        assert_eq!(
            blowfish_crypt(b"", b"$2y$04$abcdefghijklmnopqrstuu").unwrap(),
            b"$2y$04$abcdefghijklmnopqrstuubyCG3zY1GIXMyxfivm.ClDiInHzxjiq"
        );
        assert_eq!(
            blowfish_crypt(b"\xff\xfe\x80", b"$2a$04$abcdefghijklmnopqrstuu").unwrap(),
            b"$2a$04$abcdefghijklmnopqrstuu5FfXk1eFWXC7aN/fIBM3vUuC450abfK"
        );
        assert_eq!(
            blowfish_crypt(b"\xff\xfe\x80", b"$2x$04$abcdefghijklmnopqrstuu").unwrap(),
            b"$2x$04$abcdefghijklmnopqrstuuhR.sOLIGFLn1YE.KAdcFPWxRvkPyMhu"
        );
        assert_eq!(
            blowfish_crypt(b"foo", b"$2y$04$0000000000000000000000").unwrap(),
            b"$2y$04$000000000000000000000u2a2UpVexIt9k3FMJeAVr3c04F5tcI8K".to_vec()
        );
        assert_eq!(
            blowfish_crypt(b"password", b"$2y$03$abcdefghijklmnopqrstuu"),
            None
        );
        assert_eq!(
            blowfish_crypt(b"password", b"$2z$04$abcdefghijklmnopqrstuu"),
            None
        );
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
        if php_zend_type_core::value_is_zero(parsed_count) {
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

// ---- Blowfish crypt (crypt_blowfish.c, Openwall bcrypt) ----

const BF_P_INIT: [u32; 18] = [
    0x243f6a88, 0x85a308d3, 0x13198a2e, 0x03707344, 0xa4093822, 0x299f31d0,
    0x082efa98, 0xec4e6c89, 0x452821e6, 0x38d01377, 0xbe5466cf, 0x34e90c6c,
    0xc0ac29b7, 0xc97c50dd, 0x3f84d5b5, 0xb5470917, 0x9216d5d9, 0x8979fb1b,
];
const BF_S_INIT: [[u32; 256]; 4] = [
    [
    0xd1310ba6, 0x98dfb5ac, 0x2ffd72db, 0xd01adfb7, 0xb8e1afed, 0x6a267e96,
    0xba7c9045, 0xf12c7f99, 0x24a19947, 0xb3916cf7, 0x0801f2e2, 0x858efc16,
    0x636920d8, 0x71574e69, 0xa458fea3, 0xf4933d7e, 0x0d95748f, 0x728eb658,
    0x718bcd58, 0x82154aee, 0x7b54a41d, 0xc25a59b5, 0x9c30d539, 0x2af26013,
    0xc5d1b023, 0x286085f0, 0xca417918, 0xb8db38ef, 0x8e79dcb0, 0x603a180e,
    0x6c9e0e8b, 0xb01e8a3e, 0xd71577c1, 0xbd314b27, 0x78af2fda, 0x55605c60,
    0xe65525f3, 0xaa55ab94, 0x57489862, 0x63e81440, 0x55ca396a, 0x2aab10b6,
    0xb4cc5c34, 0x1141e8ce, 0xa15486af, 0x7c72e993, 0xb3ee1411, 0x636fbc2a,
    0x2ba9c55d, 0x741831f6, 0xce5c3e16, 0x9b87931e, 0xafd6ba33, 0x6c24cf5c,
    0x7a325381, 0x28958677, 0x3b8f4898, 0x6b4bb9af, 0xc4bfe81b, 0x66282193,
    0x61d809cc, 0xfb21a991, 0x487cac60, 0x5dec8032, 0xef845d5d, 0xe98575b1,
    0xdc262302, 0xeb651b88, 0x23893e81, 0xd396acc5, 0x0f6d6ff3, 0x83f44239,
    0x2e0b4482, 0xa4842004, 0x69c8f04a, 0x9e1f9b5e, 0x21c66842, 0xf6e96c9a,
    0x670c9c61, 0xabd388f0, 0x6a51a0d2, 0xd8542f68, 0x960fa728, 0xab5133a3,
    0x6eef0b6c, 0x137a3be4, 0xba3bf050, 0x7efb2a98, 0xa1f1651d, 0x39af0176,
    0x66ca593e, 0x82430e88, 0x8cee8619, 0x456f9fb4, 0x7d84a5c3, 0x3b8b5ebe,
    0xe06f75d8, 0x85c12073, 0x401a449f, 0x56c16aa6, 0x4ed3aa62, 0x363f7706,
    0x1bfedf72, 0x429b023d, 0x37d0d724, 0xd00a1248, 0xdb0fead3, 0x49f1c09b,
    0x075372c9, 0x80991b7b, 0x25d479d8, 0xf6e8def7, 0xe3fe501a, 0xb6794c3b,
    0x976ce0bd, 0x04c006ba, 0xc1a94fb6, 0x409f60c4, 0x5e5c9ec2, 0x196a2463,
    0x68fb6faf, 0x3e6c53b5, 0x1339b2eb, 0x3b52ec6f, 0x6dfc511f, 0x9b30952c,
    0xcc814544, 0xaf5ebd09, 0xbee3d004, 0xde334afd, 0x660f2807, 0x192e4bb3,
    0xc0cba857, 0x45c8740f, 0xd20b5f39, 0xb9d3fbdb, 0x5579c0bd, 0x1a60320a,
    0xd6a100c6, 0x402c7279, 0x679f25fe, 0xfb1fa3cc, 0x8ea5e9f8, 0xdb3222f8,
    0x3c7516df, 0xfd616b15, 0x2f501ec8, 0xad0552ab, 0x323db5fa, 0xfd238760,
    0x53317b48, 0x3e00df82, 0x9e5c57bb, 0xca6f8ca0, 0x1a87562e, 0xdf1769db,
    0xd542a8f6, 0x287effc3, 0xac6732c6, 0x8c4f5573, 0x695b27b0, 0xbbca58c8,
    0xe1ffa35d, 0xb8f011a0, 0x10fa3d98, 0xfd2183b8, 0x4afcb56c, 0x2dd1d35b,
    0x9a53e479, 0xb6f84565, 0xd28e49bc, 0x4bfb9790, 0xe1ddf2da, 0xa4cb7e33,
    0x62fb1341, 0xcee4c6e8, 0xef20cada, 0x36774c01, 0xd07e9efe, 0x2bf11fb4,
    0x95dbda4d, 0xae909198, 0xeaad8e71, 0x6b93d5a0, 0xd08ed1d0, 0xafc725e0,
    0x8e3c5b2f, 0x8e7594b7, 0x8ff6e2fb, 0xf2122b64, 0x8888b812, 0x900df01c,
    0x4fad5ea0, 0x688fc31c, 0xd1cff191, 0xb3a8c1ad, 0x2f2f2218, 0xbe0e1777,
    0xea752dfe, 0x8b021fa1, 0xe5a0cc0f, 0xb56f74e8, 0x18acf3d6, 0xce89e299,
    0xb4a84fe0, 0xfd13e0b7, 0x7cc43b81, 0xd2ada8d9, 0x165fa266, 0x80957705,
    0x93cc7314, 0x211a1477, 0xe6ad2065, 0x77b5fa86, 0xc75442f5, 0xfb9d35cf,
    0xebcdaf0c, 0x7b3e89a0, 0xd6411bd3, 0xae1e7e49, 0x00250e2d, 0x2071b35e,
    0x226800bb, 0x57b8e0af, 0x2464369b, 0xf009b91e, 0x5563911d, 0x59dfa6aa,
    0x78c14389, 0xd95a537f, 0x207d5ba2, 0x02e5b9c5, 0x83260376, 0x6295cfa9,
    0x11c81968, 0x4e734a41, 0xb3472dca, 0x7b14a94a, 0x1b510052, 0x9a532915,
    0xd60f573f, 0xbc9bc6e4, 0x2b60a476, 0x81e67400, 0x08ba6fb5, 0x571be91f,
    0xf296ec6b, 0x2a0dd915, 0xb6636521, 0xe7b9f9b6, 0xff34052e, 0xc5855664,
    0x53b02d5d, 0xa99f8fa1, 0x08ba4799, 0x6e85076a,
    ],
    [
    0x4b7a70e9, 0xb5b32944, 0xdb75092e, 0xc4192623, 0xad6ea6b0, 0x49a7df7d,
    0x9cee60b8, 0x8fedb266, 0xecaa8c71, 0x699a17ff, 0x5664526c, 0xc2b19ee1,
    0x193602a5, 0x75094c29, 0xa0591340, 0xe4183a3e, 0x3f54989a, 0x5b429d65,
    0x6b8fe4d6, 0x99f73fd6, 0xa1d29c07, 0xefe830f5, 0x4d2d38e6, 0xf0255dc1,
    0x4cdd2086, 0x8470eb26, 0x6382e9c6, 0x021ecc5e, 0x09686b3f, 0x3ebaefc9,
    0x3c971814, 0x6b6a70a1, 0x687f3584, 0x52a0e286, 0xb79c5305, 0xaa500737,
    0x3e07841c, 0x7fdeae5c, 0x8e7d44ec, 0x5716f2b8, 0xb03ada37, 0xf0500c0d,
    0xf01c1f04, 0x0200b3ff, 0xae0cf51a, 0x3cb574b2, 0x25837a58, 0xdc0921bd,
    0xd19113f9, 0x7ca92ff6, 0x94324773, 0x22f54701, 0x3ae5e581, 0x37c2dadc,
    0xc8b57634, 0x9af3dda7, 0xa9446146, 0x0fd0030e, 0xecc8c73e, 0xa4751e41,
    0xe238cd99, 0x3bea0e2f, 0x3280bba1, 0x183eb331, 0x4e548b38, 0x4f6db908,
    0x6f420d03, 0xf60a04bf, 0x2cb81290, 0x24977c79, 0x5679b072, 0xbcaf89af,
    0xde9a771f, 0xd9930810, 0xb38bae12, 0xdccf3f2e, 0x5512721f, 0x2e6b7124,
    0x501adde6, 0x9f84cd87, 0x7a584718, 0x7408da17, 0xbc9f9abc, 0xe94b7d8c,
    0xec7aec3a, 0xdb851dfa, 0x63094366, 0xc464c3d2, 0xef1c1847, 0x3215d908,
    0xdd433b37, 0x24c2ba16, 0x12a14d43, 0x2a65c451, 0x50940002, 0x133ae4dd,
    0x71dff89e, 0x10314e55, 0x81ac77d6, 0x5f11199b, 0x043556f1, 0xd7a3c76b,
    0x3c11183b, 0x5924a509, 0xf28fe6ed, 0x97f1fbfa, 0x9ebabf2c, 0x1e153c6e,
    0x86e34570, 0xeae96fb1, 0x860e5e0a, 0x5a3e2ab3, 0x771fe71c, 0x4e3d06fa,
    0x2965dcb9, 0x99e71d0f, 0x803e89d6, 0x5266c825, 0x2e4cc978, 0x9c10b36a,
    0xc6150eba, 0x94e2ea78, 0xa5fc3c53, 0x1e0a2df4, 0xf2f74ea7, 0x361d2b3d,
    0x1939260f, 0x19c27960, 0x5223a708, 0xf71312b6, 0xebadfe6e, 0xeac31f66,
    0xe3bc4595, 0xa67bc883, 0xb17f37d1, 0x018cff28, 0xc332ddef, 0xbe6c5aa5,
    0x65582185, 0x68ab9802, 0xeecea50f, 0xdb2f953b, 0x2aef7dad, 0x5b6e2f84,
    0x1521b628, 0x29076170, 0xecdd4775, 0x619f1510, 0x13cca830, 0xeb61bd96,
    0x0334fe1e, 0xaa0363cf, 0xb5735c90, 0x4c70a239, 0xd59e9e0b, 0xcbaade14,
    0xeecc86bc, 0x60622ca7, 0x9cab5cab, 0xb2f3846e, 0x648b1eaf, 0x19bdf0ca,
    0xa02369b9, 0x655abb50, 0x40685a32, 0x3c2ab4b3, 0x319ee9d5, 0xc021b8f7,
    0x9b540b19, 0x875fa099, 0x95f7997e, 0x623d7da8, 0xf837889a, 0x97e32d77,
    0x11ed935f, 0x16681281, 0x0e358829, 0xc7e61fd6, 0x96dedfa1, 0x7858ba99,
    0x57f584a5, 0x1b227263, 0x9b83c3ff, 0x1ac24696, 0xcdb30aeb, 0x532e3054,
    0x8fd948e4, 0x6dbc3128, 0x58ebf2ef, 0x34c6ffea, 0xfe28ed61, 0xee7c3c73,
    0x5d4a14d9, 0xe864b7e3, 0x42105d14, 0x203e13e0, 0x45eee2b6, 0xa3aaabea,
    0xdb6c4f15, 0xfacb4fd0, 0xc742f442, 0xef6abbb5, 0x654f3b1d, 0x41cd2105,
    0xd81e799e, 0x86854dc7, 0xe44b476a, 0x3d816250, 0xcf62a1f2, 0x5b8d2646,
    0xfc8883a0, 0xc1c7b6a3, 0x7f1524c3, 0x69cb7492, 0x47848a0b, 0x5692b285,
    0x095bbf00, 0xad19489d, 0x1462b174, 0x23820e00, 0x58428d2a, 0x0c55f5ea,
    0x1dadf43e, 0x233f7061, 0x3372f092, 0x8d937e41, 0xd65fecf1, 0x6c223bdb,
    0x7cde3759, 0xcbee7460, 0x4085f2a7, 0xce77326e, 0xa6078084, 0x19f8509e,
    0xe8efd855, 0x61d99735, 0xa969a7aa, 0xc50c06c2, 0x5a04abfc, 0x800bcadc,
    0x9e447a2e, 0xc3453484, 0xfdd56705, 0x0e1e9ec9, 0xdb73dbd3, 0x105588cd,
    0x675fda79, 0xe3674340, 0xc5c43465, 0x713e38d8, 0x3d28f89e, 0xf16dff20,
    0x153e21e7, 0x8fb03d4a, 0xe6e39f2b, 0xdb83adf7,
    ],
    [
    0xe93d5a68, 0x948140f7, 0xf64c261c, 0x94692934, 0x411520f7, 0x7602d4f7,
    0xbcf46b2e, 0xd4a20068, 0xd4082471, 0x3320f46a, 0x43b7d4b7, 0x500061af,
    0x1e39f62e, 0x97244546, 0x14214f74, 0xbf8b8840, 0x4d95fc1d, 0x96b591af,
    0x70f4ddd3, 0x66a02f45, 0xbfbc09ec, 0x03bd9785, 0x7fac6dd0, 0x31cb8504,
    0x96eb27b3, 0x55fd3941, 0xda2547e6, 0xabca0a9a, 0x28507825, 0x530429f4,
    0x0a2c86da, 0xe9b66dfb, 0x68dc1462, 0xd7486900, 0x680ec0a4, 0x27a18dee,
    0x4f3ffea2, 0xe887ad8c, 0xb58ce006, 0x7af4d6b6, 0xaace1e7c, 0xd3375fec,
    0xce78a399, 0x406b2a42, 0x20fe9e35, 0xd9f385b9, 0xee39d7ab, 0x3b124e8b,
    0x1dc9faf7, 0x4b6d1856, 0x26a36631, 0xeae397b2, 0x3a6efa74, 0xdd5b4332,
    0x6841e7f7, 0xca7820fb, 0xfb0af54e, 0xd8feb397, 0x454056ac, 0xba489527,
    0x55533a3a, 0x20838d87, 0xfe6ba9b7, 0xd096954b, 0x55a867bc, 0xa1159a58,
    0xcca92963, 0x99e1db33, 0xa62a4a56, 0x3f3125f9, 0x5ef47e1c, 0x9029317c,
    0xfdf8e802, 0x04272f70, 0x80bb155c, 0x05282ce3, 0x95c11548, 0xe4c66d22,
    0x48c1133f, 0xc70f86dc, 0x07f9c9ee, 0x41041f0f, 0x404779a4, 0x5d886e17,
    0x325f51eb, 0xd59bc0d1, 0xf2bcc18f, 0x41113564, 0x257b7834, 0x602a9c60,
    0xdff8e8a3, 0x1f636c1b, 0x0e12b4c2, 0x02e1329e, 0xaf664fd1, 0xcad18115,
    0x6b2395e0, 0x333e92e1, 0x3b240b62, 0xeebeb922, 0x85b2a20e, 0xe6ba0d99,
    0xde720c8c, 0x2da2f728, 0xd0127845, 0x95b794fd, 0x647d0862, 0xe7ccf5f0,
    0x5449a36f, 0x877d48fa, 0xc39dfd27, 0xf33e8d1e, 0x0a476341, 0x992eff74,
    0x3a6f6eab, 0xf4f8fd37, 0xa812dc60, 0xa1ebddf8, 0x991be14c, 0xdb6e6b0d,
    0xc67b5510, 0x6d672c37, 0x2765d43b, 0xdcd0e804, 0xf1290dc7, 0xcc00ffa3,
    0xb5390f92, 0x690fed0b, 0x667b9ffb, 0xcedb7d9c, 0xa091cf0b, 0xd9155ea3,
    0xbb132f88, 0x515bad24, 0x7b9479bf, 0x763bd6eb, 0x37392eb3, 0xcc115979,
    0x8026e297, 0xf42e312d, 0x6842ada7, 0xc66a2b3b, 0x12754ccc, 0x782ef11c,
    0x6a124237, 0xb79251e7, 0x06a1bbe6, 0x4bfb6350, 0x1a6b1018, 0x11caedfa,
    0x3d25bdd8, 0xe2e1c3c9, 0x44421659, 0x0a121386, 0xd90cec6e, 0xd5abea2a,
    0x64af674e, 0xda86a85f, 0xbebfe988, 0x64e4c3fe, 0x9dbc8057, 0xf0f7c086,
    0x60787bf8, 0x6003604d, 0xd1fd8346, 0xf6381fb0, 0x7745ae04, 0xd736fccc,
    0x83426b33, 0xf01eab71, 0xb0804187, 0x3c005e5f, 0x77a057be, 0xbde8ae24,
    0x55464299, 0xbf582e61, 0x4e58f48f, 0xf2ddfda2, 0xf474ef38, 0x8789bdc2,
    0x5366f9c3, 0xc8b38e74, 0xb475f255, 0x46fcd9b9, 0x7aeb2661, 0x8b1ddf84,
    0x846a0e79, 0x915f95e2, 0x466e598e, 0x20b45770, 0x8cd55591, 0xc902de4c,
    0xb90bace1, 0xbb8205d0, 0x11a86248, 0x7574a99e, 0xb77f19b6, 0xe0a9dc09,
    0x662d09a1, 0xc4324633, 0xe85a1f02, 0x09f0be8c, 0x4a99a025, 0x1d6efe10,
    0x1ab93d1d, 0x0ba5a4df, 0xa186f20f, 0x2868f169, 0xdcb7da83, 0x573906fe,
    0xa1e2ce9b, 0x4fcd7f52, 0x50115e01, 0xa70683fa, 0xa002b5c4, 0x0de6d027,
    0x9af88c27, 0x773f8641, 0xc3604c06, 0x61a806b5, 0xf0177a28, 0xc0f586e0,
    0x006058aa, 0x30dc7d62, 0x11e69ed7, 0x2338ea63, 0x53c2dd94, 0xc2c21634,
    0xbbcbee56, 0x90bcb6de, 0xebfc7da1, 0xce591d76, 0x6f05e409, 0x4b7c0188,
    0x39720a3d, 0x7c927c24, 0x86e3725f, 0x724d9db9, 0x1ac15bb4, 0xd39eb8fc,
    0xed545578, 0x08fca5b5, 0xd83d7cd3, 0x4dad0fc4, 0x1e50ef5e, 0xb161e6f8,
    0xa28514d9, 0x6c51133c, 0x6fd5c7e7, 0x56e14ec4, 0x362abfce, 0xddc6c837,
    0xd79a3234, 0x92638212, 0x670efa8e, 0x406000e0,
    ],
    [
    0x3a39ce37, 0xd3faf5cf, 0xabc27737, 0x5ac52d1b, 0x5cb0679e, 0x4fa33742,
    0xd3822740, 0x99bc9bbe, 0xd5118e9d, 0xbf0f7315, 0xd62d1c7e, 0xc700c47b,
    0xb78c1b6b, 0x21a19045, 0xb26eb1be, 0x6a366eb4, 0x5748ab2f, 0xbc946e79,
    0xc6a376d2, 0x6549c2c8, 0x530ff8ee, 0x468dde7d, 0xd5730a1d, 0x4cd04dc6,
    0x2939bbdb, 0xa9ba4650, 0xac9526e8, 0xbe5ee304, 0xa1fad5f0, 0x6a2d519a,
    0x63ef8ce2, 0x9a86ee22, 0xc089c2b8, 0x43242ef6, 0xa51e03aa, 0x9cf2d0a4,
    0x83c061ba, 0x9be96a4d, 0x8fe51550, 0xba645bd6, 0x2826a2f9, 0xa73a3ae1,
    0x4ba99586, 0xef5562e9, 0xc72fefd3, 0xf752f7da, 0x3f046f69, 0x77fa0a59,
    0x80e4a915, 0x87b08601, 0x9b09e6ad, 0x3b3ee593, 0xe990fd5a, 0x9e34d797,
    0x2cf0b7d9, 0x022b8b51, 0x96d5ac3a, 0x017da67d, 0xd1cf3ed6, 0x7c7d2d28,
    0x1f9f25cf, 0xadf2b89b, 0x5ad6b472, 0x5a88f54c, 0xe029ac71, 0xe019a5e6,
    0x47b0acfd, 0xed93fa9b, 0xe8d3c48d, 0x283b57cc, 0xf8d56629, 0x79132e28,
    0x785f0191, 0xed756055, 0xf7960e44, 0xe3d35e8c, 0x15056dd4, 0x88f46dba,
    0x03a16125, 0x0564f0bd, 0xc3eb9e15, 0x3c9057a2, 0x97271aec, 0xa93a072a,
    0x1b3f6d9b, 0x1e6321f5, 0xf59c66fb, 0x26dcf319, 0x7533d928, 0xb155fdf5,
    0x03563482, 0x8aba3cbb, 0x28517711, 0xc20ad9f8, 0xabcc5167, 0xccad925f,
    0x4de81751, 0x3830dc8e, 0x379d5862, 0x9320f991, 0xea7a90c2, 0xfb3e7bce,
    0x5121ce64, 0x774fbe32, 0xa8b6e37e, 0xc3293d46, 0x48de5369, 0x6413e680,
    0xa2ae0810, 0xdd6db224, 0x69852dfd, 0x09072166, 0xb39a460a, 0x6445c0dd,
    0x586cdecf, 0x1c20c8ae, 0x5bbef7dd, 0x1b588d40, 0xccd2017f, 0x6bb4e3bb,
    0xdda26a7e, 0x3a59ff45, 0x3e350a44, 0xbcb4cdd5, 0x72eacea8, 0xfa6484bb,
    0x8d6612ae, 0xbf3c6f47, 0xd29be463, 0x542f5d9e, 0xaec2771b, 0xf64e6370,
    0x740e0d8d, 0xe75b1357, 0xf8721671, 0xaf537d5d, 0x4040cb08, 0x4eb4e2cc,
    0x34d2466a, 0x0115af84, 0xe1b00428, 0x95983a1d, 0x06b89fb4, 0xce6ea048,
    0x6f3f3b82, 0x3520ab82, 0x011a1d4b, 0x277227f8, 0x611560b1, 0xe7933fdc,
    0xbb3a792b, 0x344525bd, 0xa08839e1, 0x51ce794b, 0x2f32c9b7, 0xa01fbac9,
    0xe01cc87e, 0xbcc7d1f6, 0xcf0111c3, 0xa1e8aac7, 0x1a908749, 0xd44fbd9a,
    0xd0dadecb, 0xd50ada38, 0x0339c32a, 0xc6913667, 0x8df9317c, 0xe0b12b4f,
    0xf79e59b7, 0x43f5bb3a, 0xf2d519ff, 0x27d9459c, 0xbf97222c, 0x15e6fc2a,
    0x0f91fc71, 0x9b941525, 0xfae59361, 0xceb69ceb, 0xc2a86459, 0x12baa8d1,
    0xb6c1075e, 0xe3056a0c, 0x10d25065, 0xcb03a442, 0xe0ec6e0e, 0x1698db3b,
    0x4c98a0be, 0x3278e964, 0x9f1f9532, 0xe0d392df, 0xd3a0342b, 0x8971f21e,
    0x1b0a7441, 0x4ba3348c, 0xc5be7120, 0xc37632d8, 0xdf359f8d, 0x9b992f2e,
    0xe60b6f47, 0x0fe3f11d, 0xe54cda54, 0x1edad891, 0xce6279cf, 0xcd3e7e6f,
    0x1618b166, 0xfd2c1d05, 0x848fd2c5, 0xf6fb2299, 0xf523f357, 0xa6327623,
    0x93a83531, 0x56cccd02, 0xacf08162, 0x5a75ebb5, 0x6e163697, 0x88d273cc,
    0xde966292, 0x81b949d0, 0x4c50901b, 0x71c65614, 0xe6c6c7bd, 0x327a140a,
    0x45e1d006, 0xc3f27b9a, 0xc9aa53fd, 0x62a80f00, 0xbb25bfe2, 0x35bdd2f6,
    0x71126905, 0xb2040222, 0xb6cbcf7c, 0xcd769c2b, 0x53113ec0, 0x1640e3d3,
    0x38abbd60, 0x2547adf0, 0xba38209c, 0xf746ce76, 0x77afa1c5, 0x20756060,
    0x85cbfe4e, 0x8ae88dd8, 0x7aaaf9b0, 0x4cf9aa7e, 0x1948c25c, 0x02fb8a8c,
    0x01c36ae4, 0xd6ebe1f9, 0x90d4f869, 0xa65cdea0, 0x3f09252d, 0xc208e69f,
    0xb74e6132, 0xce77e25b, 0x578fdfe3, 0x3ac372e6,
    ],
];
const BF_ITOA64: &[u8; 64] =
    b"./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

fn bf_atoi64(ch: u8) -> Option<u32> {
    BF_ITOA64.iter().position(|&c| c == ch).map(|p| p as u32)
}

/// BF_decode: 22 salt chars -> 16 bytes; invalid char fails.
fn bf_decode(s: &[u8]) -> Option<[u8; 16]> {
    let mut out = [0u8; 16];
    let mut i = 0usize;
    let mut pos = 0usize;
    while pos < 16 {
        let c1 = bf_atoi64(*s.get(i)?)?;
        let c2 = bf_atoi64(*s.get(i + 1)?)?;
        i += 2;
        out[pos] = ((c1 << 2) | ((c2 & 0x30) >> 4)) as u8;
        pos += 1;
        if pos >= 16 {
            break;
        }
        let c3 = bf_atoi64(*s.get(i)?)?;
        i += 1;
        out[pos] = (((c2 & 0x0f) << 4) | ((c3 & 0x3c) >> 2)) as u8;
        pos += 1;
        if pos >= 16 {
            break;
        }
        let c4 = bf_atoi64(*s.get(i)?)?;
        i += 1;
        out[pos] = (((c3 & 0x03) << 6) | c4) as u8;
        pos += 1;
    }
    Some(out)
}

/// BF_encode: data -> nchars of bcrypt base64 (truncated).
fn bf_encode(data: &[u8], nchars: usize, out: &mut Vec<u8>) {
    let start = out.len();
    let mut i = 0usize;
    while out.len() - start < nchars {
        let mut c1 = data[i] as u32;
        i += 1;
        out.push(BF_ITOA64[(c1 >> 2) as usize]);
        c1 = (c1 & 3) << 4;
        if out.len() - start >= nchars {
            break;
        }
        let c2 = data[i] as u32;
        i += 1;
        c1 |= (c2 >> 4) & 0xf;
        out.push(BF_ITOA64[c1 as usize]);
        c1 = (c2 & 0xf) << 2;
        if out.len() - start >= nchars {
            break;
        }
        let c2 = data[i] as u32;
        i += 1;
        c1 |= (c2 >> 6) & 3;
        out.push(BF_ITOA64[c1 as usize]);
        out.push(BF_ITOA64[(c2 & 0x3f) as usize]);
    }
    out.truncate(start + nchars);
}

struct Blowfish {
    s: [[u32; 256]; 4],
    p: [u32; 18],
}

impl Blowfish {
    fn encipher(&self, mut l: u32, mut r: u32) -> (u32, u32) {
        for i in 0..16 {
            l ^= self.p[i];
            r ^= (self.s[0][(l >> 24) as usize]
                .wrapping_add(self.s[1][((l >> 16) & 0xff) as usize])
                ^ self.s[2][((l >> 8) & 0xff) as usize])
                .wrapping_add(self.s[3][(l & 0xff) as usize]);
            core::mem::swap(&mut l, &mut r);
        }
        core::mem::swap(&mut l, &mut r);
        r ^= self.p[16];
        l ^= self.p[17];
        (l, r)
    }
    /// ExpandKey with salt data XORed into the running block
    /// (continuous salt cycle across P and S replacement).
    fn expand_with_salt(&mut self, salt: &[u32; 4]) {
        let (mut l, mut r) = (0u32, 0u32);
        let mut pair = 0usize;
        for i in (0..18).step_by(2) {
            l ^= salt[(pair & 1) * 2];
            r ^= salt[(pair & 1) * 2 + 1];
            pair += 1;
            (l, r) = self.encipher(l, r);
            self.p[i] = l;
            self.p[i + 1] = r;
        }
        for s in 0..4 {
            for i in (0..256).step_by(2) {
                l ^= salt[(pair & 1) * 2];
                r ^= salt[(pair & 1) * 2 + 1];
                pair += 1;
                (l, r) = self.encipher(l, r);
                self.s[s][i] = l;
                self.s[s][i + 1] = r;
            }
        }
    }
    fn expand_zero(&mut self) {
        let (mut l, mut r) = (0u32, 0u32);
        for i in (0..18).step_by(2) {
            (l, r) = self.encipher(l, r);
            self.p[i] = l;
            self.p[i + 1] = r;
        }
        for s in 0..4 {
            for i in (0..256).step_by(2) {
                (l, r) = self.encipher(l, r);
                self.s[s][i] = l;
                self.s[s][i + 1] = r;
            }
        }

        assert!(bcrypt_cost_valid(4));
        assert!(bcrypt_cost_valid(31));
        assert!(!bcrypt_cost_valid(3));
        assert!(!bcrypt_cost_valid(32));

    }
}

/// php_crypt_blowfish_rn core (min cost 16, i.e. cost >= 4).
/// None mirrors the C NULL return (bad setting / cost / salt).
/// The adapter owns the output buffer size check and the "*0"/"*1"
/// failure magic; the C self-test is subsumed by the unit vectors.
pub fn blowfish_crypt(key: &[u8], setting: &[u8]) -> Option<Vec<u8>> {
    let at = |i: usize| setting.get(i).copied().unwrap_or(0);
    let flags: u32 = match at(2) {
        b'a' => 2,
        b'b' => 4,
        b'x' => 1,
        b'y' => 4,
        _ => 0,
    };
    if at(0) != b'$'
        || at(1) != b'2'
        || !(b'a'..=b'z').contains(&at(2))
        || php_zend_type_core::value_is_zero(flags)
        || at(3) != b'$'
        || !(b'0'..=b'3').contains(&at(4))
        || !at(5).is_ascii_digit()
        || (at(4) == b'3' && at(5) > b'1')
        || at(6) != b'$'
    {
        return None;
    }
    let cost = ((at(4) - b'0') as u32) * 10 + (at(5) - b'0') as u32;
    let count = 1u32 << cost;
    if count < 16 {
        return None;
    }
    let salt_bytes = bf_decode(setting.get(7..29)?)?;
    let mut salt = [0u32; 4];
    for (word, chunk) in salt.iter_mut().zip(salt_bytes.chunks_exact(4)) {
        *word = u32::from_be_bytes(chunk.try_into().unwrap());
    }
    // BF_set_key: key bytes (plus terminating NUL) cycle into the
    // P-array; 2x uses the sign-extended (buggy) packing, 2a flips
    // a safety bit when the key has high bits but no sign diff.
    let bug = (flags & 1) as usize;
    let safety = (flags & 2) << 15;
    let mut expanded = [0u32; 18];
    let mut initial = [0u32; 18];
    let mut diff = 0u32;
    let mut sign = 0u32;
    let mut ptr = 0usize;
    let key_byte = |ptr: usize| key.get(ptr).copied().unwrap_or(0);
    for i in 0..18 {
        let mut tmp = [0u32; 2];
        for j in 0..4 {
            let b = key_byte(ptr);
            tmp[0] = (tmp[0] << 8) | b as u32;
            tmp[1] = (tmp[1] << 8) | (b as i8 as i32) as u32;
            if php_zend_type_core::value_is_zero(j) {
                sign |= tmp[1] & 0x80;
            }
            ptr = if php_zend_type_core::value_is_nonzero(b) { ptr + 1 } else { 0 };
        }
        diff |= tmp[0] ^ tmp[1];
        expanded[i] = tmp[bug];
        initial[i] = BF_P_INIT[i] ^ tmp[bug];
    }
    diff |= diff >> 16;
    diff &= 0xffff;
    diff = diff.wrapping_add(0xffff);
    sign = (sign << 9) & !diff & safety;
    initial[0] ^= sign;

    let mut bf = Blowfish {
        s: BF_S_INIT,
        p: initial,
    };
    bf.expand_with_salt(&salt);
    for _ in 0..count {
        for i in 0..18 {
            bf.p[i] ^= expanded[i];
        }
        bf.expand_zero();
        for i in 0..18 {
            bf.p[i] ^= salt[i & 3];
        }
        bf.expand_zero();
    }
    let magic: [u32; 6] = [
        0x4f727068, 0x65616e42, 0x65686f6c, 0x64657253, 0x63727944, 0x6f756274,
    ];
    let mut out_bytes = [0u8; 24];
    for i in (0..6).step_by(2) {
        let (mut l, mut r) = (magic[i], magic[i + 1]);
        for _ in 0..64 {
            (l, r) = bf.encipher(l, r);
        }
        out_bytes[i * 4..i * 4 + 4].copy_from_slice(&l.to_be_bytes());
        out_bytes[i * 4 + 4..i * 4 + 8].copy_from_slice(&r.to_be_bytes());
    }
    out_bytes[23] = 0;
    // Upstream re-encodes the decoded salt (BF_encode), so a
    // non-canonical final salt char is normalized in output.
    let mut out = setting[..7].to_vec();
    let mut salt_padded = [0u8; 17];
    salt_padded[..16].copy_from_slice(&salt_bytes);
    bf_encode(&salt_padded, 22, &mut out);
    bf_encode(&out_bytes, 31, &mut out);
    Some(out)
}
