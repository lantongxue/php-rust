use php_zend_helpers::sys::{ceil};

pub type __int16_t = i16;
pub type __uint64_t = u64;
pub type int16_t = __int16_t;
pub type uint64_t = __uint64_t;
pub type lexbor_diyfp_t = php_lexbor_layout::LexborDiyfp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_diyfp_cpe_t {
    pub significand: uint64_t,
    pub bin_exp: int16_t,
    pub dec_exp: int16_t,
}
pub const LEXBOR_DECIMAL_EXPONENT_OFF: ::core::ffi::c_int = 348 as ::core::ffi::c_int;
pub const LEXBOR_DECIMAL_EXPONENT_MIN: ::core::ffi::c_int = -(348 as ::core::ffi::c_int);
pub const LEXBOR_DECIMAL_EXPONENT_DIST: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
static lexbor_cached_powers: php_zend_helpers::SyncStatic<[lexbor_diyfp_cpe_t; 87]> = php_zend_helpers::SyncStatic([
        lexbor_diyfp_cpe_t {
            significand: ((0xfa8fd5a0 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x81c0288 as uint64_t),
            bin_exp: -(1220 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(348 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xbaaee17f as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xa23ebf76 as uint64_t),
            bin_exp: -(1193 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(340 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x8b16fb20 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x3055ac76 as uint64_t),
            bin_exp: -(1166 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(332 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xcf42894a as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x5dce35ea as uint64_t),
            bin_exp: -(1140 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(324 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x9a6bb0aa as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x55653b2d as uint64_t),
            bin_exp: -(1113 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(316 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xe61acf03 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x3d1a45df as uint64_t),
            bin_exp: -(1087 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(308 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xab70fe17 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xc79ac6ca as uint64_t),
            bin_exp: -(1060 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(300 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xff77b1fc as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xbebcdc4f as uint64_t),
            bin_exp: -(1034 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(292 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xbe5691ef as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x416bd60c as uint64_t),
            bin_exp: -(1007 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(284 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x8dd01fad as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x907ffc3c as uint64_t),
            bin_exp: -(980 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(276 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xd3515c28 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x31559a83 as uint64_t),
            bin_exp: -(954 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(268 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x9d71ac8f as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xada6c9b5 as uint64_t),
            bin_exp: -(927 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(260 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xea9c2277 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x23ee8bcb as uint64_t),
            bin_exp: -(901 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(252 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xaecc4991 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x4078536d as uint64_t),
            bin_exp: -(874 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(244 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x823c1279 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x5db6ce57 as uint64_t),
            bin_exp: -(847 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(236 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xc2109436 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x4dfb5637 as uint64_t),
            bin_exp: -(821 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(228 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x9096ea6f as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x3848984f as uint64_t),
            bin_exp: -(794 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(220 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xd77485cb as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x25823ac7 as uint64_t),
            bin_exp: -(768 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(212 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xa086cfcd as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x97bf97f4 as uint64_t),
            bin_exp: -(741 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(204 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xef340a98 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x172aace5 as uint64_t),
            bin_exp: -(715 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(196 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xb23867fb as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x2a35b28e as uint64_t),
            bin_exp: -(688 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(188 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x84c8d4df as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xd2c63f3b as uint64_t),
            bin_exp: -(661 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(180 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xc5dd4427 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x1ad3cdba as uint64_t),
            bin_exp: -(635 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(172 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x936b9fce as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xbb25c996 as uint64_t),
            bin_exp: -(608 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(164 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xdbac6c24 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x7d62a584 as uint64_t),
            bin_exp: -(582 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(156 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xa3ab6658 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xd5fdaf6 as uint64_t),
            bin_exp: -(555 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(148 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xf3e2f893 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xdec3f126 as uint64_t),
            bin_exp: -(529 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(140 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xb5b5ada8 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xaaff80b8 as uint64_t),
            bin_exp: -(502 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(132 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x87625f05 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x6c7c4a8b as uint64_t),
            bin_exp: -(475 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(124 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xc9bcff60 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x34c13053 as uint64_t),
            bin_exp: -(449 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(116 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x964e858c as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x91ba2655 as uint64_t),
            bin_exp: -(422 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(108 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xdff97724 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x70297ebd as uint64_t),
            bin_exp: -(396 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(100 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xa6dfbd9f as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xb8e5b88f as uint64_t),
            bin_exp: -(369 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(92 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xf8a95fcf as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x88747d94 as uint64_t),
            bin_exp: -(343 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(84 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xb9447093 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x8fa89bcf as uint64_t),
            bin_exp: -(316 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(76 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x8a08f0f8 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xbf0f156b as uint64_t),
            bin_exp: -(289 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(68 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xcdb02555 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x653131b6 as uint64_t),
            bin_exp: -(263 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(60 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x993fe2c6 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xd07b7fac as uint64_t),
            bin_exp: -(236 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(52 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xe45c10c4 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x2a2b3b06 as uint64_t),
            bin_exp: -(210 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(44 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xaa242499 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x697392d3 as uint64_t),
            bin_exp: -(183 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(36 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xfd87b5f2 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x8300ca0e as uint64_t),
            bin_exp: -(157 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(28 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xbce50864 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x92111aeb as uint64_t),
            bin_exp: -(130 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(20 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x8cbccc09 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x6f5088cc as uint64_t),
            bin_exp: -(103 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(12 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xd1b71758 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xe219652c as uint64_t),
            bin_exp: -(77 as ::core::ffi::c_int) as int16_t,
            dec_exp: -(4 as ::core::ffi::c_int) as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x9c400000 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0 as uint64_t),
            bin_exp: -(50 as ::core::ffi::c_int) as int16_t,
            dec_exp: 4 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xe8d4a510 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0 as uint64_t),
            bin_exp: -(24 as ::core::ffi::c_int) as int16_t,
            dec_exp: 12 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xad78ebc5 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xac620000 as uint64_t),
            bin_exp: 3 as int16_t,
            dec_exp: 20 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x813f3978 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xf8940984 as uint64_t),
            bin_exp: 30 as int16_t,
            dec_exp: 28 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xc097ce7b as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xc90715b3 as uint64_t),
            bin_exp: 56 as int16_t,
            dec_exp: 36 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x8f7e32ce as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x7bea5c70 as uint64_t),
            bin_exp: 83 as int16_t,
            dec_exp: 44 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xd5d238a4 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xabe98068 as uint64_t),
            bin_exp: 109 as int16_t,
            dec_exp: 52 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x9f4f2726 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x179a2245 as uint64_t),
            bin_exp: 136 as int16_t,
            dec_exp: 60 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xed63a231 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xd4c4fb27 as uint64_t),
            bin_exp: 162 as int16_t,
            dec_exp: 68 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xb0de6538 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x8cc8ada8 as uint64_t),
            bin_exp: 189 as int16_t,
            dec_exp: 76 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x83c7088e as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x1aab65db as uint64_t),
            bin_exp: 216 as int16_t,
            dec_exp: 84 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xc45d1df9 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x42711d9a as uint64_t),
            bin_exp: 242 as int16_t,
            dec_exp: 92 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x924d692c as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xa61be758 as uint64_t),
            bin_exp: 269 as int16_t,
            dec_exp: 100 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xda01ee64 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x1a708dea as uint64_t),
            bin_exp: 295 as int16_t,
            dec_exp: 108 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xa26da399 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x9aef774a as uint64_t),
            bin_exp: 322 as int16_t,
            dec_exp: 116 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xf209787b as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xb47d6b85 as uint64_t),
            bin_exp: 348 as int16_t,
            dec_exp: 124 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xb454e4a1 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x79dd1877 as uint64_t),
            bin_exp: 375 as int16_t,
            dec_exp: 132 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x865b8692 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x5b9bc5c2 as uint64_t),
            bin_exp: 402 as int16_t,
            dec_exp: 140 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xc83553c5 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xc8965d3d as uint64_t),
            bin_exp: 428 as int16_t,
            dec_exp: 148 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x952ab45c as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xfa97a0b3 as uint64_t),
            bin_exp: 455 as int16_t,
            dec_exp: 156 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xde469fbd as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x99a05fe3 as uint64_t),
            bin_exp: 481 as int16_t,
            dec_exp: 164 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xa59bc234 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xdb398c25 as uint64_t),
            bin_exp: 508 as int16_t,
            dec_exp: 172 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xf6c69a72 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xa3989f5c as uint64_t),
            bin_exp: 534 as int16_t,
            dec_exp: 180 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xb7dcbf53 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x54e9bece as uint64_t),
            bin_exp: 561 as int16_t,
            dec_exp: 188 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x88fcf317 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xf22241e2 as uint64_t),
            bin_exp: 588 as int16_t,
            dec_exp: 196 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xcc20ce9b as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xd35c78a5 as uint64_t),
            bin_exp: 614 as int16_t,
            dec_exp: 204 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x98165af3 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x7b2153df as uint64_t),
            bin_exp: 641 as int16_t,
            dec_exp: 212 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xe2a0b5dc as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x971f303a as uint64_t),
            bin_exp: 667 as int16_t,
            dec_exp: 220 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xa8d9d153 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x5ce3b396 as uint64_t),
            bin_exp: 694 as int16_t,
            dec_exp: 228 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xfb9b7cd9 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xa4a7443c as uint64_t),
            bin_exp: 720 as int16_t,
            dec_exp: 236 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xbb764c4c as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xa7a44410 as uint64_t),
            bin_exp: 747 as int16_t,
            dec_exp: 244 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x8bab8eef as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xb6409c1a as uint64_t),
            bin_exp: 774 as int16_t,
            dec_exp: 252 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xd01fef10 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xa657842c as uint64_t),
            bin_exp: 800 as int16_t,
            dec_exp: 260 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x9b10a4e5 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xe9913129 as uint64_t),
            bin_exp: 827 as int16_t,
            dec_exp: 268 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xe7109bfb as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xa19c0c9d as uint64_t),
            bin_exp: 853 as int16_t,
            dec_exp: 276 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xac2820d9 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x623bf429 as uint64_t),
            bin_exp: 880 as int16_t,
            dec_exp: 284 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x80444b5e as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x7aa7cf85 as uint64_t),
            bin_exp: 907 as int16_t,
            dec_exp: 292 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xbf21e440 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x3acdd2d as uint64_t),
            bin_exp: 933 as int16_t,
            dec_exp: 300 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x8e679c2f as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x5e44ff8f as uint64_t),
            bin_exp: 960 as int16_t,
            dec_exp: 308 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xd433179d as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x9c8cb841 as uint64_t),
            bin_exp: 986 as int16_t,
            dec_exp: 316 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0x9e19db92 as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xb4e31ba9 as uint64_t),
            bin_exp: 1013 as int16_t,
            dec_exp: 324 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xeb96bf6e as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0xbadf77d9 as uint64_t),
            bin_exp: 1039 as int16_t,
            dec_exp: 332 as int16_t,
        },
        lexbor_diyfp_cpe_t {
            significand: ((0xaf87023b as ::core::ffi::c_uint as uint64_t)
                << 32 as ::core::ffi::c_int)
                .wrapping_add(0x9bf0ee6b as uint64_t),
            bin_exp: 1066 as int16_t,
            dec_exp: 340 as int16_t,
        },
    ]);
pub const LEXBOR_DIYFP_D_1_LOG2_10: ::core::ffi::c_double = 0.30102999566398114f64;
pub fn lexbor_cached_power_dec(
    mut exp: ::core::ffi::c_int,
    mut dec_exp: *mut ::core::ffi::c_int,
) -> lexbor_diyfp_t {
    {
    let mut index: ::core::ffi::c_uint = 0;
    let mut cp: *const lexbor_diyfp_cpe_t = ::core::ptr::null::<lexbor_diyfp_cpe_t>();
    index = ((exp + LEXBOR_DECIMAL_EXPONENT_OFF) / LEXBOR_DECIMAL_EXPONENT_DIST)
        as ::core::ffi::c_uint;
    cp = (&raw const lexbor_cached_powers.0 as *const lexbor_diyfp_cpe_t)
        .wrapping_offset(index as isize) as *const lexbor_diyfp_cpe_t;
    php_zend_helpers::ptr_write_c(dec_exp, php_zend_helpers::ptr_mut_c(cp).dec_exp as ::core::ffi::c_int);
    return lexbor_diyfp_t {
        significand: php_zend_helpers::ptr_mut_c(cp).significand,
        exp: php_zend_helpers::ptr_mut_c(cp).bin_exp as ::core::ffi::c_int,
    };
    }
}
pub fn lexbor_cached_power_bin(
    mut exp: ::core::ffi::c_int,
    mut dec_exp: *mut ::core::ffi::c_int,
) -> lexbor_diyfp_t {
    {
    let mut k: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_uint = 0;
    let mut cp: *const lexbor_diyfp_cpe_t = ::core::ptr::null::<lexbor_diyfp_cpe_t>();
    k = php_zend_helpers::c_ceil(
        (-(61 as ::core::ffi::c_int) - exp) as ::core::ffi::c_double
            * LEXBOR_DIYFP_D_1_LOG2_10,
    ) as ::core::ffi::c_int + LEXBOR_DECIMAL_EXPONENT_OFF - 1 as ::core::ffi::c_int;
    index = ((k >> 3 as ::core::ffi::c_int) as ::core::ffi::c_uint)
        .wrapping_add(1 as ::core::ffi::c_uint);
    cp = (&raw const lexbor_cached_powers.0 as *const lexbor_diyfp_cpe_t)
        .wrapping_offset(index as isize) as *const lexbor_diyfp_cpe_t;
    php_zend_helpers::ptr_write_c(dec_exp, -(LEXBOR_DECIMAL_EXPONENT_MIN
        + (index << 3 as ::core::ffi::c_int) as ::core::ffi::c_int));
    return lexbor_diyfp_t {
        significand: php_zend_helpers::ptr_mut_c(cp).significand,
        exp: php_zend_helpers::ptr_mut_c(cp).bin_exp as ::core::ffi::c_int,
    };
    }
}
fn run_static_initializers() {
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [php_zend_layout::ExternFn0<()>; 1] = [run_static_initializers];
