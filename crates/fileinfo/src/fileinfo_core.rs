#![forbid(unsafe_code)]
//! Pure tar-header recognition for ext/fileinfo libmagic,
//! extracted on the pure-Rust line. The adapter owns the
//! buffer pointer; this kernel classifies the first record
//! exactly as upstream `is_tar`/`from_oct` do.

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// Upstream `from_oct`: skip leading spaces, fold octal
/// digits, reject a non-space non-NUL trailer with -1.
pub fn from_oct(field: &[u8]) -> i32 {
    let mut digs = field.len();
    if digs == 0 {
        return -1;
    }
    let mut i = 0;
    while i < field.len() && is_space(field[i]) {
        i += 1;
        if digs == 0 {
            return -1;
        }
        digs -= 1;
    }
    let mut value: i32 = 0;
    while digs > 0 && i < field.len() && (b'0'..=b'7').contains(&field[i]) {
        value = value.wrapping_shl(3) | (field[i] - b'0') as i32;
        i += 1;
        digs -= 1;
    }
    if digs > 0 && i < field.len() && field[i] != 0 && !is_space(field[i]) {
        return -1;
    }
    value
}

/// Upstream `is_tar`: 0 = not tar, 1 = old tar,
/// 2 = POSIX ustar, 3 = GNU tar. The Gentoo gpkg name
/// suffix and the header checksum gate recognition.
pub fn is_tar(buf: &[u8]) -> i32 {
    if buf.len() < 512 {
        return 0;
    }
    let rec = &buf[..512];
    if let Some(nul) = rec[..100].iter().position(|&b| b == 0) {
        if nul >= 8 && &rec[nul - 7..=nul] == b"/gpkg-1\0" {
            return 0;
        }
    }
    let recsum = from_oct(&rec[148..156]);
    let mut sum: i32 = rec.iter().map(|&b| b as i32).sum();
    sum -= rec[148..156].iter().map(|&b| b as i32).sum::<i32>();
    sum = (sum as u64).wrapping_add(b' ' as u64 * 8) as i32;
    if sum != recsum {
        return 0;
    }
    let magic = &rec[257..265];
    if magic == b"ustar  \0" {
        return 3;
    }
    if &magic[..6] == b"ustar\0" {
        return 2;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(magic: &[u8], name: &[u8]) -> Vec<u8> {
        let mut rec = vec![0u8; 512];
        rec[..name.len()].copy_from_slice(name);
        rec[257..257 + magic.len()].copy_from_slice(magic);
        // checksum field spaces while summing, then octal sum
        for b in &mut rec[148..156] {
            *b = b' ';
        }
        let sum: i32 = rec.iter().map(|&b| b as i32).sum();
        let text = format!("{:06o}\0 ", sum);
        rec[148..156].copy_from_slice(text.as_bytes());
        rec
    }

    #[test]
    fn vectors() {
        assert_eq!(from_oct(b""), -1);
        assert_eq!(from_oct(b"  17\0   "), 15);
        assert_eq!(from_oct(b"8"), -1);
        assert_eq!(from_oct(b"777"), 511);
        assert_eq!(from_oct(b"        "), 0);
        assert_eq!(is_tar(&[0u8; 100]), 0);
        assert_eq!(is_tar(&header(b"", b"file.txt")), 1);
        assert_eq!(is_tar(&header(b"ustar\0", b"file.txt")), 2);
        assert_eq!(is_tar(&header(b"ustar  \0", b"file.txt")), 3);
        assert_eq!(is_tar(&header(b"ustar\0", b"pkg/gpkg-1")), 0);
        let mut bad = header(b"ustar\0", b"file.txt");
        bad[10] ^= 1;
        assert_eq!(is_tar(&bad), 0);
    }
}
