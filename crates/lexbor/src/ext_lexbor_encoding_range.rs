pub type __uint32_t = u32;
pub type uint32_t = __uint32_t;
pub type lxb_codepoint_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_range_index_t {
    pub index: ::core::ffi::c_uint,
    pub codepoint: lxb_codepoint_t,
}
#[no_mangle]
pub static mut lxb_encoding_range_index_gb18030: [lxb_encoding_range_index_t; 207] = [
    lxb_encoding_range_index_t {
        index: 0 as ::core::ffi::c_uint,
        codepoint: 0x80 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 36 as ::core::ffi::c_uint,
        codepoint: 0xa5 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38 as ::core::ffi::c_uint,
        codepoint: 0xa9 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 45 as ::core::ffi::c_uint,
        codepoint: 0xb2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 50 as ::core::ffi::c_uint,
        codepoint: 0xb8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 81 as ::core::ffi::c_uint,
        codepoint: 0xd8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 89 as ::core::ffi::c_uint,
        codepoint: 0xe2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 95 as ::core::ffi::c_uint,
        codepoint: 0xeb as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 96 as ::core::ffi::c_uint,
        codepoint: 0xee as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 100 as ::core::ffi::c_uint,
        codepoint: 0xf4 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 103 as ::core::ffi::c_uint,
        codepoint: 0xf8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 104 as ::core::ffi::c_uint,
        codepoint: 0xfb as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 105 as ::core::ffi::c_uint,
        codepoint: 0xfd as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 109 as ::core::ffi::c_uint,
        codepoint: 0x102 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 126 as ::core::ffi::c_uint,
        codepoint: 0x114 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 133 as ::core::ffi::c_uint,
        codepoint: 0x11c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 148 as ::core::ffi::c_uint,
        codepoint: 0x12c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 172 as ::core::ffi::c_uint,
        codepoint: 0x145 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 175 as ::core::ffi::c_uint,
        codepoint: 0x149 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 179 as ::core::ffi::c_uint,
        codepoint: 0x14e as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 208 as ::core::ffi::c_uint,
        codepoint: 0x16c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 306 as ::core::ffi::c_uint,
        codepoint: 0x1cf as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 307 as ::core::ffi::c_uint,
        codepoint: 0x1d1 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 308 as ::core::ffi::c_uint,
        codepoint: 0x1d3 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 309 as ::core::ffi::c_uint,
        codepoint: 0x1d5 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 310 as ::core::ffi::c_uint,
        codepoint: 0x1d7 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 311 as ::core::ffi::c_uint,
        codepoint: 0x1d9 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 312 as ::core::ffi::c_uint,
        codepoint: 0x1db as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 313 as ::core::ffi::c_uint,
        codepoint: 0x1dd as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 341 as ::core::ffi::c_uint,
        codepoint: 0x1fa as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 428 as ::core::ffi::c_uint,
        codepoint: 0x252 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 443 as ::core::ffi::c_uint,
        codepoint: 0x262 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 544 as ::core::ffi::c_uint,
        codepoint: 0x2c8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 545 as ::core::ffi::c_uint,
        codepoint: 0x2cc as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 558 as ::core::ffi::c_uint,
        codepoint: 0x2da as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 741 as ::core::ffi::c_uint,
        codepoint: 0x3a2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 742 as ::core::ffi::c_uint,
        codepoint: 0x3aa as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 749 as ::core::ffi::c_uint,
        codepoint: 0x3c2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 750 as ::core::ffi::c_uint,
        codepoint: 0x3ca as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 805 as ::core::ffi::c_uint,
        codepoint: 0x402 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 819 as ::core::ffi::c_uint,
        codepoint: 0x450 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 820 as ::core::ffi::c_uint,
        codepoint: 0x452 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7922 as ::core::ffi::c_uint,
        codepoint: 0x2011 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7924 as ::core::ffi::c_uint,
        codepoint: 0x2017 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7925 as ::core::ffi::c_uint,
        codepoint: 0x201a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7927 as ::core::ffi::c_uint,
        codepoint: 0x201e as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7934 as ::core::ffi::c_uint,
        codepoint: 0x2027 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7943 as ::core::ffi::c_uint,
        codepoint: 0x2031 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7944 as ::core::ffi::c_uint,
        codepoint: 0x2034 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7945 as ::core::ffi::c_uint,
        codepoint: 0x2036 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 7950 as ::core::ffi::c_uint,
        codepoint: 0x203c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8062 as ::core::ffi::c_uint,
        codepoint: 0x20ad as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8148 as ::core::ffi::c_uint,
        codepoint: 0x2104 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8149 as ::core::ffi::c_uint,
        codepoint: 0x2106 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8152 as ::core::ffi::c_uint,
        codepoint: 0x210a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8164 as ::core::ffi::c_uint,
        codepoint: 0x2117 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8174 as ::core::ffi::c_uint,
        codepoint: 0x2122 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8236 as ::core::ffi::c_uint,
        codepoint: 0x216c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8240 as ::core::ffi::c_uint,
        codepoint: 0x217a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8262 as ::core::ffi::c_uint,
        codepoint: 0x2194 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8264 as ::core::ffi::c_uint,
        codepoint: 0x219a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8374 as ::core::ffi::c_uint,
        codepoint: 0x2209 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8380 as ::core::ffi::c_uint,
        codepoint: 0x2210 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8381 as ::core::ffi::c_uint,
        codepoint: 0x2212 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8384 as ::core::ffi::c_uint,
        codepoint: 0x2216 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8388 as ::core::ffi::c_uint,
        codepoint: 0x221b as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8390 as ::core::ffi::c_uint,
        codepoint: 0x2221 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8392 as ::core::ffi::c_uint,
        codepoint: 0x2224 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8393 as ::core::ffi::c_uint,
        codepoint: 0x2226 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8394 as ::core::ffi::c_uint,
        codepoint: 0x222c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8396 as ::core::ffi::c_uint,
        codepoint: 0x222f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8401 as ::core::ffi::c_uint,
        codepoint: 0x2238 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8406 as ::core::ffi::c_uint,
        codepoint: 0x223e as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8416 as ::core::ffi::c_uint,
        codepoint: 0x2249 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8419 as ::core::ffi::c_uint,
        codepoint: 0x224d as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8424 as ::core::ffi::c_uint,
        codepoint: 0x2253 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8437 as ::core::ffi::c_uint,
        codepoint: 0x2262 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8439 as ::core::ffi::c_uint,
        codepoint: 0x2268 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8445 as ::core::ffi::c_uint,
        codepoint: 0x2270 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8482 as ::core::ffi::c_uint,
        codepoint: 0x2296 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8485 as ::core::ffi::c_uint,
        codepoint: 0x229a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8496 as ::core::ffi::c_uint,
        codepoint: 0x22a6 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8521 as ::core::ffi::c_uint,
        codepoint: 0x22c0 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8603 as ::core::ffi::c_uint,
        codepoint: 0x2313 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8936 as ::core::ffi::c_uint,
        codepoint: 0x246a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 8946 as ::core::ffi::c_uint,
        codepoint: 0x249c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9046 as ::core::ffi::c_uint,
        codepoint: 0x254c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9050 as ::core::ffi::c_uint,
        codepoint: 0x2574 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9063 as ::core::ffi::c_uint,
        codepoint: 0x2590 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9066 as ::core::ffi::c_uint,
        codepoint: 0x2596 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9076 as ::core::ffi::c_uint,
        codepoint: 0x25a2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9092 as ::core::ffi::c_uint,
        codepoint: 0x25b4 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9100 as ::core::ffi::c_uint,
        codepoint: 0x25be as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9108 as ::core::ffi::c_uint,
        codepoint: 0x25c8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9111 as ::core::ffi::c_uint,
        codepoint: 0x25cc as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9113 as ::core::ffi::c_uint,
        codepoint: 0x25d0 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9131 as ::core::ffi::c_uint,
        codepoint: 0x25e6 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9162 as ::core::ffi::c_uint,
        codepoint: 0x2607 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9164 as ::core::ffi::c_uint,
        codepoint: 0x260a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9218 as ::core::ffi::c_uint,
        codepoint: 0x2641 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 9219 as ::core::ffi::c_uint,
        codepoint: 0x2643 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11329 as ::core::ffi::c_uint,
        codepoint: 0x2e82 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11331 as ::core::ffi::c_uint,
        codepoint: 0x2e85 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11334 as ::core::ffi::c_uint,
        codepoint: 0x2e89 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11336 as ::core::ffi::c_uint,
        codepoint: 0x2e8d as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11346 as ::core::ffi::c_uint,
        codepoint: 0x2e98 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11361 as ::core::ffi::c_uint,
        codepoint: 0x2ea8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11363 as ::core::ffi::c_uint,
        codepoint: 0x2eab as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11366 as ::core::ffi::c_uint,
        codepoint: 0x2eaf as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11370 as ::core::ffi::c_uint,
        codepoint: 0x2eb4 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11372 as ::core::ffi::c_uint,
        codepoint: 0x2eb8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11375 as ::core::ffi::c_uint,
        codepoint: 0x2ebc as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11389 as ::core::ffi::c_uint,
        codepoint: 0x2ecb as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11682 as ::core::ffi::c_uint,
        codepoint: 0x2ffc as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11686 as ::core::ffi::c_uint,
        codepoint: 0x3004 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11687 as ::core::ffi::c_uint,
        codepoint: 0x3018 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11692 as ::core::ffi::c_uint,
        codepoint: 0x301f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11694 as ::core::ffi::c_uint,
        codepoint: 0x302a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11714 as ::core::ffi::c_uint,
        codepoint: 0x303f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11716 as ::core::ffi::c_uint,
        codepoint: 0x3094 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11723 as ::core::ffi::c_uint,
        codepoint: 0x309f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11725 as ::core::ffi::c_uint,
        codepoint: 0x30f7 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11730 as ::core::ffi::c_uint,
        codepoint: 0x30ff as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11736 as ::core::ffi::c_uint,
        codepoint: 0x312a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11982 as ::core::ffi::c_uint,
        codepoint: 0x322a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 11989 as ::core::ffi::c_uint,
        codepoint: 0x3232 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12102 as ::core::ffi::c_uint,
        codepoint: 0x32a4 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12336 as ::core::ffi::c_uint,
        codepoint: 0x3390 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12348 as ::core::ffi::c_uint,
        codepoint: 0x339f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12350 as ::core::ffi::c_uint,
        codepoint: 0x33a2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12384 as ::core::ffi::c_uint,
        codepoint: 0x33c5 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12393 as ::core::ffi::c_uint,
        codepoint: 0x33cf as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12395 as ::core::ffi::c_uint,
        codepoint: 0x33d3 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12397 as ::core::ffi::c_uint,
        codepoint: 0x33d6 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12510 as ::core::ffi::c_uint,
        codepoint: 0x3448 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12553 as ::core::ffi::c_uint,
        codepoint: 0x3474 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12851 as ::core::ffi::c_uint,
        codepoint: 0x359f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12962 as ::core::ffi::c_uint,
        codepoint: 0x360f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 12973 as ::core::ffi::c_uint,
        codepoint: 0x361b as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 13738 as ::core::ffi::c_uint,
        codepoint: 0x3919 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 13823 as ::core::ffi::c_uint,
        codepoint: 0x396f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 13919 as ::core::ffi::c_uint,
        codepoint: 0x39d1 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 13933 as ::core::ffi::c_uint,
        codepoint: 0x39e0 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 14080 as ::core::ffi::c_uint,
        codepoint: 0x3a74 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 14298 as ::core::ffi::c_uint,
        codepoint: 0x3b4f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 14585 as ::core::ffi::c_uint,
        codepoint: 0x3c6f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 14698 as ::core::ffi::c_uint,
        codepoint: 0x3ce1 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 15583 as ::core::ffi::c_uint,
        codepoint: 0x4057 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 15847 as ::core::ffi::c_uint,
        codepoint: 0x4160 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 16318 as ::core::ffi::c_uint,
        codepoint: 0x4338 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 16434 as ::core::ffi::c_uint,
        codepoint: 0x43ad as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 16438 as ::core::ffi::c_uint,
        codepoint: 0x43b2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 16481 as ::core::ffi::c_uint,
        codepoint: 0x43de as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 16729 as ::core::ffi::c_uint,
        codepoint: 0x44d7 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17102 as ::core::ffi::c_uint,
        codepoint: 0x464d as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17122 as ::core::ffi::c_uint,
        codepoint: 0x4662 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17315 as ::core::ffi::c_uint,
        codepoint: 0x4724 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17320 as ::core::ffi::c_uint,
        codepoint: 0x472a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17402 as ::core::ffi::c_uint,
        codepoint: 0x477d as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17418 as ::core::ffi::c_uint,
        codepoint: 0x478e as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17859 as ::core::ffi::c_uint,
        codepoint: 0x4948 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17909 as ::core::ffi::c_uint,
        codepoint: 0x497b as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17911 as ::core::ffi::c_uint,
        codepoint: 0x497e as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17915 as ::core::ffi::c_uint,
        codepoint: 0x4984 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17916 as ::core::ffi::c_uint,
        codepoint: 0x4987 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17936 as ::core::ffi::c_uint,
        codepoint: 0x499c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17939 as ::core::ffi::c_uint,
        codepoint: 0x49a0 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 17961 as ::core::ffi::c_uint,
        codepoint: 0x49b8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 18664 as ::core::ffi::c_uint,
        codepoint: 0x4c78 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 18703 as ::core::ffi::c_uint,
        codepoint: 0x4ca4 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 18814 as ::core::ffi::c_uint,
        codepoint: 0x4d1a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 18962 as ::core::ffi::c_uint,
        codepoint: 0x4daf as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 19043 as ::core::ffi::c_uint,
        codepoint: 0x9fa6 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33469 as ::core::ffi::c_uint,
        codepoint: 0xe76c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33470 as ::core::ffi::c_uint,
        codepoint: 0xe7c8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33471 as ::core::ffi::c_uint,
        codepoint: 0xe7e7 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33484 as ::core::ffi::c_uint,
        codepoint: 0xe815 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33485 as ::core::ffi::c_uint,
        codepoint: 0xe819 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33490 as ::core::ffi::c_uint,
        codepoint: 0xe81f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33497 as ::core::ffi::c_uint,
        codepoint: 0xe827 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33501 as ::core::ffi::c_uint,
        codepoint: 0xe82d as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33505 as ::core::ffi::c_uint,
        codepoint: 0xe833 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33513 as ::core::ffi::c_uint,
        codepoint: 0xe83c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33520 as ::core::ffi::c_uint,
        codepoint: 0xe844 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33536 as ::core::ffi::c_uint,
        codepoint: 0xe856 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 33550 as ::core::ffi::c_uint,
        codepoint: 0xe865 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 37845 as ::core::ffi::c_uint,
        codepoint: 0xf92d as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 37921 as ::core::ffi::c_uint,
        codepoint: 0xf97a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 37948 as ::core::ffi::c_uint,
        codepoint: 0xf996 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38029 as ::core::ffi::c_uint,
        codepoint: 0xf9e8 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38038 as ::core::ffi::c_uint,
        codepoint: 0xf9f2 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38064 as ::core::ffi::c_uint,
        codepoint: 0xfa10 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38065 as ::core::ffi::c_uint,
        codepoint: 0xfa12 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38066 as ::core::ffi::c_uint,
        codepoint: 0xfa15 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38069 as ::core::ffi::c_uint,
        codepoint: 0xfa19 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38075 as ::core::ffi::c_uint,
        codepoint: 0xfa22 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38076 as ::core::ffi::c_uint,
        codepoint: 0xfa25 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 38078 as ::core::ffi::c_uint,
        codepoint: 0xfa2a as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39108 as ::core::ffi::c_uint,
        codepoint: 0xfe32 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39109 as ::core::ffi::c_uint,
        codepoint: 0xfe45 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39113 as ::core::ffi::c_uint,
        codepoint: 0xfe53 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39114 as ::core::ffi::c_uint,
        codepoint: 0xfe58 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39115 as ::core::ffi::c_uint,
        codepoint: 0xfe67 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39116 as ::core::ffi::c_uint,
        codepoint: 0xfe6c as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39265 as ::core::ffi::c_uint,
        codepoint: 0xff5f as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 39394 as ::core::ffi::c_uint,
        codepoint: 0xffe6 as lxb_codepoint_t,
    },
    lxb_encoding_range_index_t {
        index: 189000 as ::core::ffi::c_int as ::core::ffi::c_uint,
        codepoint: 0x10000 as lxb_codepoint_t,
    },
];
