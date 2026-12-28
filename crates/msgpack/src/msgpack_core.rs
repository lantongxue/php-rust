#![forbid(unsafe_code)]
//! Pure integer-encoding logic for PECL msgpack, extracted on
//! the pure-Rust line. The adapter owns the smart_str append;
//! this kernel only encodes, preserving upstream range
//! boundaries exactly.

/// msgpack_pack_long(): encode a signed long into the shortest
/// upstream form. Returns the 9-byte buffer and used length.
pub fn pack_long(d: i64) -> ([u8; 9], usize) {
    let mut buf = [0u8; 9];
    if d < -(1i64 << 5) {
        if d < -(1i64 << 15) {
            if d < -(1i64 << 31) {
                buf[0] = 0xd3;
                buf[1..9].copy_from_slice(&d.to_be_bytes());
                (buf, 9)
            } else {
                buf[0] = 0xd2;
                buf[1..5].copy_from_slice(&(d as i32).to_be_bytes());
                (buf, 5)
            }
        } else if d < -(1i64 << 7) {
            buf[0] = 0xd1;
            buf[1..3].copy_from_slice(&(d as i16).to_be_bytes());
            (buf, 3)
        } else {
            buf[0] = 0xd0;
            buf[1] = d as u8;
            (buf, 2)
        }
    } else if d < (1i64 << 7) {
        buf[0] = d as u8;
        (buf, 1)
    } else if d < (1i64 << 16) {
        if d < (1i64 << 8) {
            buf[0] = 0xcc;
            buf[1] = d as u8;
            (buf, 2)
        } else {
            buf[0] = 0xcd;
            buf[1..3].copy_from_slice(&(d as u16).to_be_bytes());
            (buf, 3)
        }
    } else if d < (1i64 << 32) {
        buf[0] = 0xce;
        buf[1..5].copy_from_slice(&(d as u32).to_be_bytes());
        (buf, 5)
    } else {
        buf[0] = 0xcf;
        buf[1..9].copy_from_slice(&(d as u64).to_be_bytes());
        (buf, 9)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(d: i64) -> Vec<u8> {
        let (buf, len) = pack_long(d);
        buf[..len].to_vec()
    }

    #[test]
    fn vectors() {
        assert_eq!(enc(0), [0x00]);
        assert_eq!(enc(127), [0x7f]);
        assert_eq!(enc(-1), [0xff]);
        assert_eq!(enc(-32), [0xe0]);
        assert_eq!(enc(-33), [0xd0, 0xdf]);
        assert_eq!(enc(-128), [0xd0, 0x80]);
        assert_eq!(enc(-129), [0xd1, 0xff, 0x7f]);
        assert_eq!(enc(-32768), [0xd1, 0x80, 0x00]);
        assert_eq!(enc(-32769), [0xd2, 0xff, 0xff, 0x7f, 0xff]);
        assert_eq!(enc(128), [0xcc, 0x80]);
        assert_eq!(enc(255), [0xcc, 0xff]);
        assert_eq!(enc(256), [0xcd, 0x01, 0x00]);
        assert_eq!(enc(65535), [0xcd, 0xff, 0xff]);
        assert_eq!(enc(65536), [0xce, 0x00, 0x01, 0x00, 0x00]);
        assert_eq!(
            enc(4294967296),
            [0xcf, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            enc(-2147483649),
            [0xd3, 0xff, 0xff, 0xff, 0xff, 0x7f, 0xff, 0xff, 0xff]
        );
    }
}
