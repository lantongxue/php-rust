#![forbid(unsafe_code)]

//! Safe kernels for ext/standard image.c header parsing
//! (getimagesize dimension decoders). The unsafe adapters in
//! ext_standard_image.rs own stream seek/read and php_gfxinfo
//! allocation, and hand the fixed-size header bytes in here.

/// php_gfxinfo fields as plain values.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GfxInfo {
    pub width: u32,
    pub height: u32,
    pub bits: u32,
    pub channels: u32,
}

fn be32(d: &[u8]) -> u32 {
    ((d[0] as u32) << 24) + ((d[1] as u32) << 16) + ((d[2] as u32) << 8) + d[3] as u32
}

fn le32(d: &[u8]) -> u32 {
    ((d[3] as u32) << 24) + ((d[2] as u32) << 16) + ((d[1] as u32) << 8) + d[0] as u32
}

/// php_handle_gif dimension block (after the 3-byte seek).
pub fn gif_dim(dim: &[u8; 5]) -> GfxInfo {
    GfxInfo {
        width: dim[0] as u32 | (dim[1] as u32) << 8,
        height: dim[2] as u32 | (dim[3] as u32) << 8,
        bits: if dim[4] & 0x80 != 0 {
            (dim[4] as u32 & 0x7) + 1
        } else {
            0
        },
        channels: 3,
    }
}

/// php_handle_psd dimension block (after the 11-byte seek).
pub fn psd_dim(dim: &[u8; 8]) -> GfxInfo {
    GfxInfo {
        height: be32(&dim[0..4]),
        width: be32(&dim[4..8]),
        ..Default::default()
    }
}

/// php_handle_bmp dimension block (after the 11-byte seek);
/// None where C returns NULL for an unrecognised header size.
pub fn bmp_dim(dim: &[u8; 16]) -> Option<GfxInfo> {
    let size = le32(&dim[0..4]) as i32;
    if size == 12 {
        Some(GfxInfo {
            width: ((dim[5] as u32) << 8) + dim[4] as u32,
            height: ((dim[7] as u32) << 8) + dim[6] as u32,
            bits: dim[11] as u32,
            channels: 0,
        })
    } else if size > 12 && (size <= 64 || size == 108 || size == 124) {
        Some(GfxInfo {
            width: le32(&dim[4..8]),
            // C abs() on the signed height; wrapping_abs matches
            // the release-build behaviour for INT_MIN.
            height: (le32(&dim[8..12]) as i32).wrapping_abs() as u32,
            bits: ((dim[15] as u32) << 8) + dim[14] as u32,
            channels: 0,
        })
    } else {
        None
    }
}

/// php_handle_png dimension block (after the 8-byte seek).
pub fn png_dim(dim: &[u8; 9]) -> GfxInfo {
    GfxInfo {
        width: be32(&dim[0..4]),
        height: be32(&dim[4..8]),
        bits: dim[8] as u32,
        channels: 0,
    }
}

/// php_swf_get_bits: `count` bits starting at bit `pos`, MSB first.
pub fn swf_get_bits(buffer: &[u8], pos: u32, count: u32) -> u64 {
    let mut result: u64 = 0;
    let mut i = pos;
    while i < pos.wrapping_add(count) {
        result = result.wrapping_add(
            (((buffer[(i / 8) as usize] as i32 >> (7 - (i % 8))) & 0x1)
                << (count - (i - pos) - 1)) as u64,
        );
        i += 1;
    }
    result
}

/// Shared php_handle_swf/php_handle_swc RECT decode: 5-bit field
/// width, then xmin/xmax/ymin/ymax in twips (divided by 20).
/// `a` must hold at least 17 bytes (5 + 4*31 bits); both callers
/// pass 32/65-byte buffers.
pub fn swf_dim(a: &[u8]) -> GfxInfo {
    let bits = swf_get_bits(a, 0, 5) as i64;
    let width = (swf_get_bits(a, (5 + bits) as u32, bits as u32)
        .wrapping_sub(swf_get_bits(a, 5, bits as u32)))
    .wrapping_div(20) as u32;
    let height = (swf_get_bits(a, (5 + 3 * bits) as u32, bits as u32)
        .wrapping_sub(swf_get_bits(a, (5 + 2 * bits) as u32, bits as u32)))
    .wrapping_div(20) as u32;
    GfxInfo {
        width,
        height,
        bits: 0,
        channels: 0,
    }
}


/// iptcparse scan: find the first 0x1c tag marker (record 1 or 2),
/// then walk dataset blocks. Returns (first, second, value range)
/// per tag in order; the adapter builds the "%d#%03d" keyed array
/// (C names the bytes dataset/recnum in that order) or false when
/// empty. The initial scan reads one byte past a trailing 0x1c in
/// C (the zend_string NUL terminator); that byte is 0 here.
pub fn iptc_parse(src: &[u8]) -> Vec<(u8, u8, usize, usize)> {
    let str_len = src.len();
    let at = |i: usize| -> u8 { src.get(i).copied().unwrap_or(0) };
    let mut inx = 0usize;
    while inx < str_len {
        if src[inx] == 0x1c && (at(inx + 1) == 0x1 || at(inx + 1) == 0x2) {
            break;
        }
        inx += 1;
    }
    let mut tags = Vec::new();
    while inx < str_len {
        if src[inx] != 0x1c {
            break;
        }
        inx += 1;
        if inx + 4 >= str_len {
            break;
        }
        let dataset = src[inx];
        inx += 1;
        let recnum = src[inx];
        inx += 1;
        let len: usize;
        if src[inx] & 0x80 != 0 {
            if inx + 6 >= str_len {
                break;
            }
            len = ((src[inx + 2] as i64) << 24)
                .wrapping_add((src[inx + 3] as i64) << 16)
                .wrapping_add((src[inx + 4] as i64) << 8)
                .wrapping_add(src[inx + 5] as i64) as usize;
            inx += 6;
        } else {
            len = (((src[inx] as u16) << 8) | src[inx + 1] as u16) as usize;
            inx += 2;
        }
        if len > str_len || inx + len > str_len {
            break;
        }
        tags.push((dataset, recnum, inx, inx + len));
        inx += len;
    }
    tags
}


/// Built-in NUL-terminated MIME type for an IMAGETYPE_*
/// value, or None for 0 / unknown types (adapter then tries
/// the registered-handler table for unknown types only;
/// type 0 and handler misses yield octet-stream upstream).
/// Note 9 (JPC) maps straight to octet-stream, and 11/12
/// have no built-in entry.
pub fn image_type_mime(image_type: i32) -> Option<&'static [u8]> {
    Some(match image_type {
        1 => b"image/gif\0",
        2 => b"image/jpeg\0",
        3 => b"image/png\0",
        4 | 13 => b"application/x-shockwave-flash\0",
        5 => b"image/psd\0",
        6 => b"image/bmp\0",
        7 | 8 => b"image/tiff\0",
        14 => b"image/iff\0",
        15 => b"image/vnd.wap.wbmp\0",
        9 => b"application/octet-stream\0",
        10 => b"image/jp2\0",
        16 => b"image/xbm\0",
        17 => b"image/vnd.microsoft.icon\0",
        18 => b"image/webp\0",
        19 => b"image/avif\0",
        20 => b"image/heif\0",
        _ => return None,
    })
}


/// Built-in NUL-terminated extension (with leading dot) for
/// an IMAGETYPE_* value, or None for unknown types (adapter
/// then tries the registered-handler table, including for
/// type 0, unlike the MIME mapping). Note 6 and 15 share
/// ".bmp", and 11/12 do have entries here.
pub fn image_type_extension(image_type: i64) -> Option<&'static [u8]> {
    Some(match image_type {
        1 => b".gif\0",
        2 => b".jpeg\0",
        3 => b".png\0",
        4 | 13 => b".swf\0",
        5 => b".psd\0",
        6 | 15 => b".bmp\0",
        7 | 8 => b".tiff\0",
        14 => b".iff\0",
        9 => b".jpc\0",
        10 => b".jp2\0",
        11 => b".jpx\0",
        12 => b".jb2\0",
        16 => b".xbm\0",
        17 => b".ico\0",
        18 => b".webp\0",
        19 => b".avif\0",
        20 => b".heif\0",
        _ => return None,
    })
}


/// iptcembed spool mode: below 2 returns the JPEG string,
/// 2 and above spools to file (upstream threshold).
pub fn iptc_return_string(spool: i64) -> bool {
    spool < 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dim_rules() {
        // GIF 320x200, global colour table flag + 7 -> 8 bits
        assert_eq!(
            gif_dim(&[64, 1, 200, 0, 0x87]),
            GfxInfo { width: 320, height: 200, bits: 8, channels: 3 }
        );
        assert_eq!(gif_dim(&[1, 0, 1, 0, 0]).bits, 0);
        // PSD height then width, big-endian
        let p = psd_dim(&[0, 0, 1, 0, 0, 0, 2, 0]);
        assert_eq!((p.width, p.height), (512, 256));
        // BMP core header (12) and info header (40, negative height)
        let mut d = [0u8; 16];
        d[0] = 12;
        d[4] = 16;
        d[6] = 32;
        d[11] = 24;
        assert_eq!(
            bmp_dim(&d),
            Some(GfxInfo { width: 16, height: 32, bits: 24, channels: 0 })
        );
        let mut d = [0u8; 16];
        d[0] = 40;
        d[4] = 100;
        d[8..12].copy_from_slice(&(-50i32).to_le_bytes());
        d[14] = 32;
        let b = bmp_dim(&d).unwrap();
        assert_eq!((b.width, b.height, b.bits), (100, 50, 32));
        d[0] = 13;
        assert!(bmp_dim(&d).is_some());
        d[0] = 65;
        assert_eq!(bmp_dim(&d), None);
        d[0] = 108;
        assert!(bmp_dim(&d).is_some());
        // PNG
        let p = png_dim(&[0, 0, 3, 0, 0, 0, 2, 0, 8]);
        assert_eq!((p.width, p.height, p.bits), (768, 512, 8));
        // SWF RECT: nbits=5, xmin=0 xmax=100 ymin=0 ymax=60 twips
        // bits: 00101 00000 001100100 00000 000111100 -> build by hand
        let mut a = [0u8; 32];
        let put = |a: &mut [u8; 32], mut pos: usize, val: u32, count: usize| {
            for i in (0..count).rev() {
                if (val >> i) & 1 != 0 {
                    a[pos / 8] |= 1 << (7 - (pos % 8));
                }
                pos += 1;
            }
        };
        // nbits must cover xmax=2000 twips (100px): 11 bits
        put(&mut a, 0, 11, 5);
        put(&mut a, 5, 0, 11);
        put(&mut a, 16, 2000, 11);
        put(&mut a, 27, 0, 11);
        put(&mut a, 38, 1200, 11);
        let s = swf_dim(&a);
        assert_eq!((s.width, s.height), (100, 60));
        assert_eq!(swf_get_bits(&[0b1010_0000], 0, 4), 0b1010);
    }

    #[test]
    fn iptc_rules() {
        // junk prefix, two tags (one repeated key), extended length
        let mut d = b"junk".to_vec();
        d.extend([0x1c, 2, 5, 0, 3]);
        d.extend(b"abc");
        d.extend([0x1c, 2, 5, 0, 2]);
        d.extend(b"de");
        d.extend([0x1c, 1, 90, 0x80, 0, 0, 0, 0, 4]);
        d.extend(b"wxyz");
        assert_eq!(
            iptc_parse(&d),
            vec![(2, 5, 9, 12), (2, 5, 17, 19), (1, 90, 28, 32)]
        );
        assert!(iptc_parse(b"no tags here").is_empty());
        assert!(iptc_parse(&[0x1c]).is_empty());
        // truncated value breaks the walk, earlier tags kept
        let mut d = vec![0x1c, 2, 0, 0, 1, b'a', 0x1c, 2, 1, 0, 9, b'b'];
        assert_eq!(iptc_parse(&d), vec![(2, 0, 5, 6)]);
        d.truncate(5);
        assert!(iptc_parse(&d).is_empty());
        assert_eq!(image_type_mime(1), Some(&b"image/gif\0"[..]));
        assert_eq!(image_type_mime(4), image_type_mime(13));
        assert_eq!(image_type_mime(7), image_type_mime(8));
        assert_eq!(image_type_mime(9), Some(&b"application/octet-stream\0"[..]));
        assert_eq!(image_type_mime(20), Some(&b"image/heif\0"[..]));
        assert_eq!(image_type_mime(0), None);
        assert_eq!(image_type_mime(11), None);
        assert_eq!(image_type_mime(21), None);
        assert_eq!(image_type_mime(-1), None);
        assert_eq!(image_type_extension(1), Some(&b".gif\0"[..]));
        assert_eq!(image_type_extension(6), image_type_extension(15));
        assert_eq!(image_type_extension(11), Some(&b".jpx\0"[..]));
        assert_eq!(image_type_extension(20), Some(&b".heif\0"[..]));
        assert_eq!(image_type_extension(0), None);
        assert_eq!(image_type_extension(21), None);

        assert!(iptc_return_string(0));
        assert!(iptc_return_string(1));
        assert!(!iptc_return_string(2));
        assert!(!iptc_return_string(3));

    }
}
