extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
}
pub type size_t = usize;
pub type BF_key = [BF_word; 18];
pub type BF_word = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BF_ctx {
    pub S: [[BF_word; 256]; 4],
    pub P: BF_key,
}
pub type BF_word_signed = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub s: [::core::ffi::c_char; 30],
    pub o: [::core::ffi::c_char; 63],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub salt: [BF_word; 4],
    pub output: [BF_word; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub ctx: BF_ctx,
    pub expanded_key: BF_key,
    pub binary: C2RustUnnamed_0,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const BF_N: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
static mut BF_magic_w: [BF_word; 6] = [
    0x4f727068 as ::core::ffi::c_int as BF_word,
    0x65616e42 as ::core::ffi::c_int as BF_word,
    0x65686f6c as ::core::ffi::c_int as BF_word,
    0x64657253 as ::core::ffi::c_int as BF_word,
    0x63727944 as ::core::ffi::c_int as BF_word,
    0x6f756274 as ::core::ffi::c_int as BF_word,
];
static mut BF_init_state: BF_ctx = BF_ctx {
    S: [
        [
            0xd1310ba6 as ::core::ffi::c_uint,
            0x98dfb5ac as ::core::ffi::c_uint,
            0x2ffd72db as ::core::ffi::c_int as BF_word,
            0xd01adfb7 as ::core::ffi::c_uint,
            0xb8e1afed as ::core::ffi::c_uint,
            0x6a267e96 as ::core::ffi::c_int as BF_word,
            0xba7c9045 as ::core::ffi::c_uint,
            0xf12c7f99 as ::core::ffi::c_uint,
            0x24a19947 as ::core::ffi::c_int as BF_word,
            0xb3916cf7 as ::core::ffi::c_uint,
            0x801f2e2 as ::core::ffi::c_int as BF_word,
            0x858efc16 as ::core::ffi::c_uint,
            0x636920d8 as ::core::ffi::c_int as BF_word,
            0x71574e69 as ::core::ffi::c_int as BF_word,
            0xa458fea3 as ::core::ffi::c_uint,
            0xf4933d7e as ::core::ffi::c_uint,
            0xd95748f as ::core::ffi::c_int as BF_word,
            0x728eb658 as ::core::ffi::c_int as BF_word,
            0x718bcd58 as ::core::ffi::c_int as BF_word,
            0x82154aee as ::core::ffi::c_uint,
            0x7b54a41d as ::core::ffi::c_int as BF_word,
            0xc25a59b5 as ::core::ffi::c_uint,
            0x9c30d539 as ::core::ffi::c_uint,
            0x2af26013 as ::core::ffi::c_int as BF_word,
            0xc5d1b023 as ::core::ffi::c_uint,
            0x286085f0 as ::core::ffi::c_int as BF_word,
            0xca417918 as ::core::ffi::c_uint,
            0xb8db38ef as ::core::ffi::c_uint,
            0x8e79dcb0 as ::core::ffi::c_uint,
            0x603a180e as ::core::ffi::c_int as BF_word,
            0x6c9e0e8b as ::core::ffi::c_int as BF_word,
            0xb01e8a3e as ::core::ffi::c_uint,
            0xd71577c1 as ::core::ffi::c_uint,
            0xbd314b27 as ::core::ffi::c_uint,
            0x78af2fda as ::core::ffi::c_int as BF_word,
            0x55605c60 as ::core::ffi::c_int as BF_word,
            0xe65525f3 as ::core::ffi::c_uint,
            0xaa55ab94 as ::core::ffi::c_uint,
            0x57489862 as ::core::ffi::c_int as BF_word,
            0x63e81440 as ::core::ffi::c_int as BF_word,
            0x55ca396a as ::core::ffi::c_int as BF_word,
            0x2aab10b6 as ::core::ffi::c_int as BF_word,
            0xb4cc5c34 as ::core::ffi::c_uint,
            0x1141e8ce as ::core::ffi::c_int as BF_word,
            0xa15486af as ::core::ffi::c_uint,
            0x7c72e993 as ::core::ffi::c_int as BF_word,
            0xb3ee1411 as ::core::ffi::c_uint,
            0x636fbc2a as ::core::ffi::c_int as BF_word,
            0x2ba9c55d as ::core::ffi::c_int as BF_word,
            0x741831f6 as ::core::ffi::c_int as BF_word,
            0xce5c3e16 as ::core::ffi::c_uint,
            0x9b87931e as ::core::ffi::c_uint,
            0xafd6ba33 as ::core::ffi::c_uint,
            0x6c24cf5c as ::core::ffi::c_int as BF_word,
            0x7a325381 as ::core::ffi::c_int as BF_word,
            0x28958677 as ::core::ffi::c_int as BF_word,
            0x3b8f4898 as ::core::ffi::c_int as BF_word,
            0x6b4bb9af as ::core::ffi::c_int as BF_word,
            0xc4bfe81b as ::core::ffi::c_uint,
            0x66282193 as ::core::ffi::c_int as BF_word,
            0x61d809cc as ::core::ffi::c_int as BF_word,
            0xfb21a991 as ::core::ffi::c_uint,
            0x487cac60 as ::core::ffi::c_int as BF_word,
            0x5dec8032 as ::core::ffi::c_int as BF_word,
            0xef845d5d as ::core::ffi::c_uint,
            0xe98575b1 as ::core::ffi::c_uint,
            0xdc262302 as ::core::ffi::c_uint,
            0xeb651b88 as ::core::ffi::c_uint,
            0x23893e81 as ::core::ffi::c_int as BF_word,
            0xd396acc5 as ::core::ffi::c_uint,
            0xf6d6ff3 as ::core::ffi::c_int as BF_word,
            0x83f44239 as ::core::ffi::c_uint,
            0x2e0b4482 as ::core::ffi::c_int as BF_word,
            0xa4842004 as ::core::ffi::c_uint,
            0x69c8f04a as ::core::ffi::c_int as BF_word,
            0x9e1f9b5e as ::core::ffi::c_uint,
            0x21c66842 as ::core::ffi::c_int as BF_word,
            0xf6e96c9a as ::core::ffi::c_uint,
            0x670c9c61 as ::core::ffi::c_int as BF_word,
            0xabd388f0 as ::core::ffi::c_uint,
            0x6a51a0d2 as ::core::ffi::c_int as BF_word,
            0xd8542f68 as ::core::ffi::c_uint,
            0x960fa728 as ::core::ffi::c_uint,
            0xab5133a3 as ::core::ffi::c_uint,
            0x6eef0b6c as ::core::ffi::c_int as BF_word,
            0x137a3be4 as ::core::ffi::c_int as BF_word,
            0xba3bf050 as ::core::ffi::c_uint,
            0x7efb2a98 as ::core::ffi::c_int as BF_word,
            0xa1f1651d as ::core::ffi::c_uint,
            0x39af0176 as ::core::ffi::c_int as BF_word,
            0x66ca593e as ::core::ffi::c_int as BF_word,
            0x82430e88 as ::core::ffi::c_uint,
            0x8cee8619 as ::core::ffi::c_uint,
            0x456f9fb4 as ::core::ffi::c_int as BF_word,
            0x7d84a5c3 as ::core::ffi::c_int as BF_word,
            0x3b8b5ebe as ::core::ffi::c_int as BF_word,
            0xe06f75d8 as ::core::ffi::c_uint,
            0x85c12073 as ::core::ffi::c_uint,
            0x401a449f as ::core::ffi::c_int as BF_word,
            0x56c16aa6 as ::core::ffi::c_int as BF_word,
            0x4ed3aa62 as ::core::ffi::c_int as BF_word,
            0x363f7706 as ::core::ffi::c_int as BF_word,
            0x1bfedf72 as ::core::ffi::c_int as BF_word,
            0x429b023d as ::core::ffi::c_int as BF_word,
            0x37d0d724 as ::core::ffi::c_int as BF_word,
            0xd00a1248 as ::core::ffi::c_uint,
            0xdb0fead3 as ::core::ffi::c_uint,
            0x49f1c09b as ::core::ffi::c_int as BF_word,
            0x75372c9 as ::core::ffi::c_int as BF_word,
            0x80991b7b as ::core::ffi::c_uint,
            0x25d479d8 as ::core::ffi::c_int as BF_word,
            0xf6e8def7 as ::core::ffi::c_uint,
            0xe3fe501a as ::core::ffi::c_uint,
            0xb6794c3b as ::core::ffi::c_uint,
            0x976ce0bd as ::core::ffi::c_uint,
            0x4c006ba as ::core::ffi::c_int as BF_word,
            0xc1a94fb6 as ::core::ffi::c_uint,
            0x409f60c4 as ::core::ffi::c_int as BF_word,
            0x5e5c9ec2 as ::core::ffi::c_int as BF_word,
            0x196a2463 as ::core::ffi::c_int as BF_word,
            0x68fb6faf as ::core::ffi::c_int as BF_word,
            0x3e6c53b5 as ::core::ffi::c_int as BF_word,
            0x1339b2eb as ::core::ffi::c_int as BF_word,
            0x3b52ec6f as ::core::ffi::c_int as BF_word,
            0x6dfc511f as ::core::ffi::c_int as BF_word,
            0x9b30952c as ::core::ffi::c_uint,
            0xcc814544 as ::core::ffi::c_uint,
            0xaf5ebd09 as ::core::ffi::c_uint,
            0xbee3d004 as ::core::ffi::c_uint,
            0xde334afd as ::core::ffi::c_uint,
            0x660f2807 as ::core::ffi::c_int as BF_word,
            0x192e4bb3 as ::core::ffi::c_int as BF_word,
            0xc0cba857 as ::core::ffi::c_uint,
            0x45c8740f as ::core::ffi::c_int as BF_word,
            0xd20b5f39 as ::core::ffi::c_uint,
            0xb9d3fbdb as ::core::ffi::c_uint,
            0x5579c0bd as ::core::ffi::c_int as BF_word,
            0x1a60320a as ::core::ffi::c_int as BF_word,
            0xd6a100c6 as ::core::ffi::c_uint,
            0x402c7279 as ::core::ffi::c_int as BF_word,
            0x679f25fe as ::core::ffi::c_int as BF_word,
            0xfb1fa3cc as ::core::ffi::c_uint,
            0x8ea5e9f8 as ::core::ffi::c_uint,
            0xdb3222f8 as ::core::ffi::c_uint,
            0x3c7516df as ::core::ffi::c_int as BF_word,
            0xfd616b15 as ::core::ffi::c_uint,
            0x2f501ec8 as ::core::ffi::c_int as BF_word,
            0xad0552ab as ::core::ffi::c_uint,
            0x323db5fa as ::core::ffi::c_int as BF_word,
            0xfd238760 as ::core::ffi::c_uint,
            0x53317b48 as ::core::ffi::c_int as BF_word,
            0x3e00df82 as ::core::ffi::c_int as BF_word,
            0x9e5c57bb as ::core::ffi::c_uint,
            0xca6f8ca0 as ::core::ffi::c_uint,
            0x1a87562e as ::core::ffi::c_int as BF_word,
            0xdf1769db as ::core::ffi::c_uint,
            0xd542a8f6 as ::core::ffi::c_uint,
            0x287effc3 as ::core::ffi::c_int as BF_word,
            0xac6732c6 as ::core::ffi::c_uint,
            0x8c4f5573 as ::core::ffi::c_uint,
            0x695b27b0 as ::core::ffi::c_int as BF_word,
            0xbbca58c8 as ::core::ffi::c_uint,
            0xe1ffa35d as ::core::ffi::c_uint,
            0xb8f011a0 as ::core::ffi::c_uint,
            0x10fa3d98 as ::core::ffi::c_int as BF_word,
            0xfd2183b8 as ::core::ffi::c_uint,
            0x4afcb56c as ::core::ffi::c_int as BF_word,
            0x2dd1d35b as ::core::ffi::c_int as BF_word,
            0x9a53e479 as ::core::ffi::c_uint,
            0xb6f84565 as ::core::ffi::c_uint,
            0xd28e49bc as ::core::ffi::c_uint,
            0x4bfb9790 as ::core::ffi::c_int as BF_word,
            0xe1ddf2da as ::core::ffi::c_uint,
            0xa4cb7e33 as ::core::ffi::c_uint,
            0x62fb1341 as ::core::ffi::c_int as BF_word,
            0xcee4c6e8 as ::core::ffi::c_uint,
            0xef20cada as ::core::ffi::c_uint,
            0x36774c01 as ::core::ffi::c_int as BF_word,
            0xd07e9efe as ::core::ffi::c_uint,
            0x2bf11fb4 as ::core::ffi::c_int as BF_word,
            0x95dbda4d as ::core::ffi::c_uint,
            0xae909198 as ::core::ffi::c_uint,
            0xeaad8e71 as ::core::ffi::c_uint,
            0x6b93d5a0 as ::core::ffi::c_int as BF_word,
            0xd08ed1d0 as ::core::ffi::c_uint,
            0xafc725e0 as ::core::ffi::c_uint,
            0x8e3c5b2f as ::core::ffi::c_uint,
            0x8e7594b7 as ::core::ffi::c_uint,
            0x8ff6e2fb as ::core::ffi::c_uint,
            0xf2122b64 as ::core::ffi::c_uint,
            0x8888b812 as ::core::ffi::c_uint,
            0x900df01c as ::core::ffi::c_uint,
            0x4fad5ea0 as ::core::ffi::c_int as BF_word,
            0x688fc31c as ::core::ffi::c_int as BF_word,
            0xd1cff191 as ::core::ffi::c_uint,
            0xb3a8c1ad as ::core::ffi::c_uint,
            0x2f2f2218 as ::core::ffi::c_int as BF_word,
            0xbe0e1777 as ::core::ffi::c_uint,
            0xea752dfe as ::core::ffi::c_uint,
            0x8b021fa1 as ::core::ffi::c_uint,
            0xe5a0cc0f as ::core::ffi::c_uint,
            0xb56f74e8 as ::core::ffi::c_uint,
            0x18acf3d6 as ::core::ffi::c_int as BF_word,
            0xce89e299 as ::core::ffi::c_uint,
            0xb4a84fe0 as ::core::ffi::c_uint,
            0xfd13e0b7 as ::core::ffi::c_uint,
            0x7cc43b81 as ::core::ffi::c_int as BF_word,
            0xd2ada8d9 as ::core::ffi::c_uint,
            0x165fa266 as ::core::ffi::c_int as BF_word,
            0x80957705 as ::core::ffi::c_uint,
            0x93cc7314 as ::core::ffi::c_uint,
            0x211a1477 as ::core::ffi::c_int as BF_word,
            0xe6ad2065 as ::core::ffi::c_uint,
            0x77b5fa86 as ::core::ffi::c_int as BF_word,
            0xc75442f5 as ::core::ffi::c_uint,
            0xfb9d35cf as ::core::ffi::c_uint,
            0xebcdaf0c as ::core::ffi::c_uint,
            0x7b3e89a0 as ::core::ffi::c_int as BF_word,
            0xd6411bd3 as ::core::ffi::c_uint,
            0xae1e7e49 as ::core::ffi::c_uint,
            0x250e2d as ::core::ffi::c_int as BF_word,
            0x2071b35e as ::core::ffi::c_int as BF_word,
            0x226800bb as ::core::ffi::c_int as BF_word,
            0x57b8e0af as ::core::ffi::c_int as BF_word,
            0x2464369b as ::core::ffi::c_int as BF_word,
            0xf009b91e as ::core::ffi::c_uint,
            0x5563911d as ::core::ffi::c_int as BF_word,
            0x59dfa6aa as ::core::ffi::c_int as BF_word,
            0x78c14389 as ::core::ffi::c_int as BF_word,
            0xd95a537f as ::core::ffi::c_uint,
            0x207d5ba2 as ::core::ffi::c_int as BF_word,
            0x2e5b9c5 as ::core::ffi::c_int as BF_word,
            0x83260376 as ::core::ffi::c_uint,
            0x6295cfa9 as ::core::ffi::c_int as BF_word,
            0x11c81968 as ::core::ffi::c_int as BF_word,
            0x4e734a41 as ::core::ffi::c_int as BF_word,
            0xb3472dca as ::core::ffi::c_uint,
            0x7b14a94a as ::core::ffi::c_int as BF_word,
            0x1b510052 as ::core::ffi::c_int as BF_word,
            0x9a532915 as ::core::ffi::c_uint,
            0xd60f573f as ::core::ffi::c_uint,
            0xbc9bc6e4 as ::core::ffi::c_uint,
            0x2b60a476 as ::core::ffi::c_int as BF_word,
            0x81e67400 as ::core::ffi::c_uint,
            0x8ba6fb5 as ::core::ffi::c_int as BF_word,
            0x571be91f as ::core::ffi::c_int as BF_word,
            0xf296ec6b as ::core::ffi::c_uint,
            0x2a0dd915 as ::core::ffi::c_int as BF_word,
            0xb6636521 as ::core::ffi::c_uint,
            0xe7b9f9b6 as ::core::ffi::c_uint,
            0xff34052e as ::core::ffi::c_uint,
            0xc5855664 as ::core::ffi::c_uint,
            0x53b02d5d as ::core::ffi::c_int as BF_word,
            0xa99f8fa1 as ::core::ffi::c_uint,
            0x8ba4799 as ::core::ffi::c_int as BF_word,
            0x6e85076a as ::core::ffi::c_int as BF_word,
        ],
        [
            0x4b7a70e9 as ::core::ffi::c_int as BF_word,
            0xb5b32944 as ::core::ffi::c_uint,
            0xdb75092e as ::core::ffi::c_uint,
            0xc4192623 as ::core::ffi::c_uint,
            0xad6ea6b0 as ::core::ffi::c_uint,
            0x49a7df7d as ::core::ffi::c_int as BF_word,
            0x9cee60b8 as ::core::ffi::c_uint,
            0x8fedb266 as ::core::ffi::c_uint,
            0xecaa8c71 as ::core::ffi::c_uint,
            0x699a17ff as ::core::ffi::c_int as BF_word,
            0x5664526c as ::core::ffi::c_int as BF_word,
            0xc2b19ee1 as ::core::ffi::c_uint,
            0x193602a5 as ::core::ffi::c_int as BF_word,
            0x75094c29 as ::core::ffi::c_int as BF_word,
            0xa0591340 as ::core::ffi::c_uint,
            0xe4183a3e as ::core::ffi::c_uint,
            0x3f54989a as ::core::ffi::c_int as BF_word,
            0x5b429d65 as ::core::ffi::c_int as BF_word,
            0x6b8fe4d6 as ::core::ffi::c_int as BF_word,
            0x99f73fd6 as ::core::ffi::c_uint,
            0xa1d29c07 as ::core::ffi::c_uint,
            0xefe830f5 as ::core::ffi::c_uint,
            0x4d2d38e6 as ::core::ffi::c_int as BF_word,
            0xf0255dc1 as ::core::ffi::c_uint,
            0x4cdd2086 as ::core::ffi::c_int as BF_word,
            0x8470eb26 as ::core::ffi::c_uint,
            0x6382e9c6 as ::core::ffi::c_int as BF_word,
            0x21ecc5e as ::core::ffi::c_int as BF_word,
            0x9686b3f as ::core::ffi::c_int as BF_word,
            0x3ebaefc9 as ::core::ffi::c_int as BF_word,
            0x3c971814 as ::core::ffi::c_int as BF_word,
            0x6b6a70a1 as ::core::ffi::c_int as BF_word,
            0x687f3584 as ::core::ffi::c_int as BF_word,
            0x52a0e286 as ::core::ffi::c_int as BF_word,
            0xb79c5305 as ::core::ffi::c_uint,
            0xaa500737 as ::core::ffi::c_uint,
            0x3e07841c as ::core::ffi::c_int as BF_word,
            0x7fdeae5c as ::core::ffi::c_int as BF_word,
            0x8e7d44ec as ::core::ffi::c_uint,
            0x5716f2b8 as ::core::ffi::c_int as BF_word,
            0xb03ada37 as ::core::ffi::c_uint,
            0xf0500c0d as ::core::ffi::c_uint,
            0xf01c1f04 as ::core::ffi::c_uint,
            0x200b3ff as ::core::ffi::c_int as BF_word,
            0xae0cf51a as ::core::ffi::c_uint,
            0x3cb574b2 as ::core::ffi::c_int as BF_word,
            0x25837a58 as ::core::ffi::c_int as BF_word,
            0xdc0921bd as ::core::ffi::c_uint,
            0xd19113f9 as ::core::ffi::c_uint,
            0x7ca92ff6 as ::core::ffi::c_int as BF_word,
            0x94324773 as ::core::ffi::c_uint,
            0x22f54701 as ::core::ffi::c_int as BF_word,
            0x3ae5e581 as ::core::ffi::c_int as BF_word,
            0x37c2dadc as ::core::ffi::c_int as BF_word,
            0xc8b57634 as ::core::ffi::c_uint,
            0x9af3dda7 as ::core::ffi::c_uint,
            0xa9446146 as ::core::ffi::c_uint,
            0xfd0030e as ::core::ffi::c_int as BF_word,
            0xecc8c73e as ::core::ffi::c_uint,
            0xa4751e41 as ::core::ffi::c_uint,
            0xe238cd99 as ::core::ffi::c_uint,
            0x3bea0e2f as ::core::ffi::c_int as BF_word,
            0x3280bba1 as ::core::ffi::c_int as BF_word,
            0x183eb331 as ::core::ffi::c_int as BF_word,
            0x4e548b38 as ::core::ffi::c_int as BF_word,
            0x4f6db908 as ::core::ffi::c_int as BF_word,
            0x6f420d03 as ::core::ffi::c_int as BF_word,
            0xf60a04bf as ::core::ffi::c_uint,
            0x2cb81290 as ::core::ffi::c_int as BF_word,
            0x24977c79 as ::core::ffi::c_int as BF_word,
            0x5679b072 as ::core::ffi::c_int as BF_word,
            0xbcaf89af as ::core::ffi::c_uint,
            0xde9a771f as ::core::ffi::c_uint,
            0xd9930810 as ::core::ffi::c_uint,
            0xb38bae12 as ::core::ffi::c_uint,
            0xdccf3f2e as ::core::ffi::c_uint,
            0x5512721f as ::core::ffi::c_int as BF_word,
            0x2e6b7124 as ::core::ffi::c_int as BF_word,
            0x501adde6 as ::core::ffi::c_int as BF_word,
            0x9f84cd87 as ::core::ffi::c_uint,
            0x7a584718 as ::core::ffi::c_int as BF_word,
            0x7408da17 as ::core::ffi::c_int as BF_word,
            0xbc9f9abc as ::core::ffi::c_uint,
            0xe94b7d8c as ::core::ffi::c_uint,
            0xec7aec3a as ::core::ffi::c_uint,
            0xdb851dfa as ::core::ffi::c_uint,
            0x63094366 as ::core::ffi::c_int as BF_word,
            0xc464c3d2 as ::core::ffi::c_uint,
            0xef1c1847 as ::core::ffi::c_uint,
            0x3215d908 as ::core::ffi::c_int as BF_word,
            0xdd433b37 as ::core::ffi::c_uint,
            0x24c2ba16 as ::core::ffi::c_int as BF_word,
            0x12a14d43 as ::core::ffi::c_int as BF_word,
            0x2a65c451 as ::core::ffi::c_int as BF_word,
            0x50940002 as ::core::ffi::c_int as BF_word,
            0x133ae4dd as ::core::ffi::c_int as BF_word,
            0x71dff89e as ::core::ffi::c_int as BF_word,
            0x10314e55 as ::core::ffi::c_int as BF_word,
            0x81ac77d6 as ::core::ffi::c_uint,
            0x5f11199b as ::core::ffi::c_int as BF_word,
            0x43556f1 as ::core::ffi::c_int as BF_word,
            0xd7a3c76b as ::core::ffi::c_uint,
            0x3c11183b as ::core::ffi::c_int as BF_word,
            0x5924a509 as ::core::ffi::c_int as BF_word,
            0xf28fe6ed as ::core::ffi::c_uint,
            0x97f1fbfa as ::core::ffi::c_uint,
            0x9ebabf2c as ::core::ffi::c_uint,
            0x1e153c6e as ::core::ffi::c_int as BF_word,
            0x86e34570 as ::core::ffi::c_uint,
            0xeae96fb1 as ::core::ffi::c_uint,
            0x860e5e0a as ::core::ffi::c_uint,
            0x5a3e2ab3 as ::core::ffi::c_int as BF_word,
            0x771fe71c as ::core::ffi::c_int as BF_word,
            0x4e3d06fa as ::core::ffi::c_int as BF_word,
            0x2965dcb9 as ::core::ffi::c_int as BF_word,
            0x99e71d0f as ::core::ffi::c_uint,
            0x803e89d6 as ::core::ffi::c_uint,
            0x5266c825 as ::core::ffi::c_int as BF_word,
            0x2e4cc978 as ::core::ffi::c_int as BF_word,
            0x9c10b36a as ::core::ffi::c_uint,
            0xc6150eba as ::core::ffi::c_uint,
            0x94e2ea78 as ::core::ffi::c_uint,
            0xa5fc3c53 as ::core::ffi::c_uint,
            0x1e0a2df4 as ::core::ffi::c_int as BF_word,
            0xf2f74ea7 as ::core::ffi::c_uint,
            0x361d2b3d as ::core::ffi::c_int as BF_word,
            0x1939260f as ::core::ffi::c_int as BF_word,
            0x19c27960 as ::core::ffi::c_int as BF_word,
            0x5223a708 as ::core::ffi::c_int as BF_word,
            0xf71312b6 as ::core::ffi::c_uint,
            0xebadfe6e as ::core::ffi::c_uint,
            0xeac31f66 as ::core::ffi::c_uint,
            0xe3bc4595 as ::core::ffi::c_uint,
            0xa67bc883 as ::core::ffi::c_uint,
            0xb17f37d1 as ::core::ffi::c_uint,
            0x18cff28 as ::core::ffi::c_int as BF_word,
            0xc332ddef as ::core::ffi::c_uint,
            0xbe6c5aa5 as ::core::ffi::c_uint,
            0x65582185 as ::core::ffi::c_int as BF_word,
            0x68ab9802 as ::core::ffi::c_int as BF_word,
            0xeecea50f as ::core::ffi::c_uint,
            0xdb2f953b as ::core::ffi::c_uint,
            0x2aef7dad as ::core::ffi::c_int as BF_word,
            0x5b6e2f84 as ::core::ffi::c_int as BF_word,
            0x1521b628 as ::core::ffi::c_int as BF_word,
            0x29076170 as ::core::ffi::c_int as BF_word,
            0xecdd4775 as ::core::ffi::c_uint,
            0x619f1510 as ::core::ffi::c_int as BF_word,
            0x13cca830 as ::core::ffi::c_int as BF_word,
            0xeb61bd96 as ::core::ffi::c_uint,
            0x334fe1e as ::core::ffi::c_int as BF_word,
            0xaa0363cf as ::core::ffi::c_uint,
            0xb5735c90 as ::core::ffi::c_uint,
            0x4c70a239 as ::core::ffi::c_int as BF_word,
            0xd59e9e0b as ::core::ffi::c_uint,
            0xcbaade14 as ::core::ffi::c_uint,
            0xeecc86bc as ::core::ffi::c_uint,
            0x60622ca7 as ::core::ffi::c_int as BF_word,
            0x9cab5cab as ::core::ffi::c_uint,
            0xb2f3846e as ::core::ffi::c_uint,
            0x648b1eaf as ::core::ffi::c_int as BF_word,
            0x19bdf0ca as ::core::ffi::c_int as BF_word,
            0xa02369b9 as ::core::ffi::c_uint,
            0x655abb50 as ::core::ffi::c_int as BF_word,
            0x40685a32 as ::core::ffi::c_int as BF_word,
            0x3c2ab4b3 as ::core::ffi::c_int as BF_word,
            0x319ee9d5 as ::core::ffi::c_int as BF_word,
            0xc021b8f7 as ::core::ffi::c_uint,
            0x9b540b19 as ::core::ffi::c_uint,
            0x875fa099 as ::core::ffi::c_uint,
            0x95f7997e as ::core::ffi::c_uint,
            0x623d7da8 as ::core::ffi::c_int as BF_word,
            0xf837889a as ::core::ffi::c_uint,
            0x97e32d77 as ::core::ffi::c_uint,
            0x11ed935f as ::core::ffi::c_int as BF_word,
            0x16681281 as ::core::ffi::c_int as BF_word,
            0xe358829 as ::core::ffi::c_int as BF_word,
            0xc7e61fd6 as ::core::ffi::c_uint,
            0x96dedfa1 as ::core::ffi::c_uint,
            0x7858ba99 as ::core::ffi::c_int as BF_word,
            0x57f584a5 as ::core::ffi::c_int as BF_word,
            0x1b227263 as ::core::ffi::c_int as BF_word,
            0x9b83c3ff as ::core::ffi::c_uint,
            0x1ac24696 as ::core::ffi::c_int as BF_word,
            0xcdb30aeb as ::core::ffi::c_uint,
            0x532e3054 as ::core::ffi::c_int as BF_word,
            0x8fd948e4 as ::core::ffi::c_uint,
            0x6dbc3128 as ::core::ffi::c_int as BF_word,
            0x58ebf2ef as ::core::ffi::c_int as BF_word,
            0x34c6ffea as ::core::ffi::c_int as BF_word,
            0xfe28ed61 as ::core::ffi::c_uint,
            0xee7c3c73 as ::core::ffi::c_uint,
            0x5d4a14d9 as ::core::ffi::c_int as BF_word,
            0xe864b7e3 as ::core::ffi::c_uint,
            0x42105d14 as ::core::ffi::c_int as BF_word,
            0x203e13e0 as ::core::ffi::c_int as BF_word,
            0x45eee2b6 as ::core::ffi::c_int as BF_word,
            0xa3aaabea as ::core::ffi::c_uint,
            0xdb6c4f15 as ::core::ffi::c_uint,
            0xfacb4fd0 as ::core::ffi::c_uint,
            0xc742f442 as ::core::ffi::c_uint,
            0xef6abbb5 as ::core::ffi::c_uint,
            0x654f3b1d as ::core::ffi::c_int as BF_word,
            0x41cd2105 as ::core::ffi::c_int as BF_word,
            0xd81e799e as ::core::ffi::c_uint,
            0x86854dc7 as ::core::ffi::c_uint,
            0xe44b476a as ::core::ffi::c_uint,
            0x3d816250 as ::core::ffi::c_int as BF_word,
            0xcf62a1f2 as ::core::ffi::c_uint,
            0x5b8d2646 as ::core::ffi::c_int as BF_word,
            0xfc8883a0 as ::core::ffi::c_uint,
            0xc1c7b6a3 as ::core::ffi::c_uint,
            0x7f1524c3 as ::core::ffi::c_int as BF_word,
            0x69cb7492 as ::core::ffi::c_int as BF_word,
            0x47848a0b as ::core::ffi::c_int as BF_word,
            0x5692b285 as ::core::ffi::c_int as BF_word,
            0x95bbf00 as ::core::ffi::c_int as BF_word,
            0xad19489d as ::core::ffi::c_uint,
            0x1462b174 as ::core::ffi::c_int as BF_word,
            0x23820e00 as ::core::ffi::c_int as BF_word,
            0x58428d2a as ::core::ffi::c_int as BF_word,
            0xc55f5ea as ::core::ffi::c_int as BF_word,
            0x1dadf43e as ::core::ffi::c_int as BF_word,
            0x233f7061 as ::core::ffi::c_int as BF_word,
            0x3372f092 as ::core::ffi::c_int as BF_word,
            0x8d937e41 as ::core::ffi::c_uint,
            0xd65fecf1 as ::core::ffi::c_uint,
            0x6c223bdb as ::core::ffi::c_int as BF_word,
            0x7cde3759 as ::core::ffi::c_int as BF_word,
            0xcbee7460 as ::core::ffi::c_uint,
            0x4085f2a7 as ::core::ffi::c_int as BF_word,
            0xce77326e as ::core::ffi::c_uint,
            0xa6078084 as ::core::ffi::c_uint,
            0x19f8509e as ::core::ffi::c_int as BF_word,
            0xe8efd855 as ::core::ffi::c_uint,
            0x61d99735 as ::core::ffi::c_int as BF_word,
            0xa969a7aa as ::core::ffi::c_uint,
            0xc50c06c2 as ::core::ffi::c_uint,
            0x5a04abfc as ::core::ffi::c_int as BF_word,
            0x800bcadc as ::core::ffi::c_uint,
            0x9e447a2e as ::core::ffi::c_uint,
            0xc3453484 as ::core::ffi::c_uint,
            0xfdd56705 as ::core::ffi::c_uint,
            0xe1e9ec9 as ::core::ffi::c_int as BF_word,
            0xdb73dbd3 as ::core::ffi::c_uint,
            0x105588cd as ::core::ffi::c_int as BF_word,
            0x675fda79 as ::core::ffi::c_int as BF_word,
            0xe3674340 as ::core::ffi::c_uint,
            0xc5c43465 as ::core::ffi::c_uint,
            0x713e38d8 as ::core::ffi::c_int as BF_word,
            0x3d28f89e as ::core::ffi::c_int as BF_word,
            0xf16dff20 as ::core::ffi::c_uint,
            0x153e21e7 as ::core::ffi::c_int as BF_word,
            0x8fb03d4a as ::core::ffi::c_uint,
            0xe6e39f2b as ::core::ffi::c_uint,
            0xdb83adf7 as ::core::ffi::c_uint,
        ],
        [
            0xe93d5a68 as ::core::ffi::c_uint,
            0x948140f7 as ::core::ffi::c_uint,
            0xf64c261c as ::core::ffi::c_uint,
            0x94692934 as ::core::ffi::c_uint,
            0x411520f7 as ::core::ffi::c_int as BF_word,
            0x7602d4f7 as ::core::ffi::c_int as BF_word,
            0xbcf46b2e as ::core::ffi::c_uint,
            0xd4a20068 as ::core::ffi::c_uint,
            0xd4082471 as ::core::ffi::c_uint,
            0x3320f46a as ::core::ffi::c_int as BF_word,
            0x43b7d4b7 as ::core::ffi::c_int as BF_word,
            0x500061af as ::core::ffi::c_int as BF_word,
            0x1e39f62e as ::core::ffi::c_int as BF_word,
            0x97244546 as ::core::ffi::c_uint,
            0x14214f74 as ::core::ffi::c_int as BF_word,
            0xbf8b8840 as ::core::ffi::c_uint,
            0x4d95fc1d as ::core::ffi::c_int as BF_word,
            0x96b591af as ::core::ffi::c_uint,
            0x70f4ddd3 as ::core::ffi::c_int as BF_word,
            0x66a02f45 as ::core::ffi::c_int as BF_word,
            0xbfbc09ec as ::core::ffi::c_uint,
            0x3bd9785 as ::core::ffi::c_int as BF_word,
            0x7fac6dd0 as ::core::ffi::c_int as BF_word,
            0x31cb8504 as ::core::ffi::c_int as BF_word,
            0x96eb27b3 as ::core::ffi::c_uint,
            0x55fd3941 as ::core::ffi::c_int as BF_word,
            0xda2547e6 as ::core::ffi::c_uint,
            0xabca0a9a as ::core::ffi::c_uint,
            0x28507825 as ::core::ffi::c_int as BF_word,
            0x530429f4 as ::core::ffi::c_int as BF_word,
            0xa2c86da as ::core::ffi::c_int as BF_word,
            0xe9b66dfb as ::core::ffi::c_uint,
            0x68dc1462 as ::core::ffi::c_int as BF_word,
            0xd7486900 as ::core::ffi::c_uint,
            0x680ec0a4 as ::core::ffi::c_int as BF_word,
            0x27a18dee as ::core::ffi::c_int as BF_word,
            0x4f3ffea2 as ::core::ffi::c_int as BF_word,
            0xe887ad8c as ::core::ffi::c_uint,
            0xb58ce006 as ::core::ffi::c_uint,
            0x7af4d6b6 as ::core::ffi::c_int as BF_word,
            0xaace1e7c as ::core::ffi::c_uint,
            0xd3375fec as ::core::ffi::c_uint,
            0xce78a399 as ::core::ffi::c_uint,
            0x406b2a42 as ::core::ffi::c_int as BF_word,
            0x20fe9e35 as ::core::ffi::c_int as BF_word,
            0xd9f385b9 as ::core::ffi::c_uint,
            0xee39d7ab as ::core::ffi::c_uint,
            0x3b124e8b as ::core::ffi::c_int as BF_word,
            0x1dc9faf7 as ::core::ffi::c_int as BF_word,
            0x4b6d1856 as ::core::ffi::c_int as BF_word,
            0x26a36631 as ::core::ffi::c_int as BF_word,
            0xeae397b2 as ::core::ffi::c_uint,
            0x3a6efa74 as ::core::ffi::c_int as BF_word,
            0xdd5b4332 as ::core::ffi::c_uint,
            0x6841e7f7 as ::core::ffi::c_int as BF_word,
            0xca7820fb as ::core::ffi::c_uint,
            0xfb0af54e as ::core::ffi::c_uint,
            0xd8feb397 as ::core::ffi::c_uint,
            0x454056ac as ::core::ffi::c_int as BF_word,
            0xba489527 as ::core::ffi::c_uint,
            0x55533a3a as ::core::ffi::c_int as BF_word,
            0x20838d87 as ::core::ffi::c_int as BF_word,
            0xfe6ba9b7 as ::core::ffi::c_uint,
            0xd096954b as ::core::ffi::c_uint,
            0x55a867bc as ::core::ffi::c_int as BF_word,
            0xa1159a58 as ::core::ffi::c_uint,
            0xcca92963 as ::core::ffi::c_uint,
            0x99e1db33 as ::core::ffi::c_uint,
            0xa62a4a56 as ::core::ffi::c_uint,
            0x3f3125f9 as ::core::ffi::c_int as BF_word,
            0x5ef47e1c as ::core::ffi::c_int as BF_word,
            0x9029317c as ::core::ffi::c_uint,
            0xfdf8e802 as ::core::ffi::c_uint,
            0x4272f70 as ::core::ffi::c_int as BF_word,
            0x80bb155c as ::core::ffi::c_uint,
            0x5282ce3 as ::core::ffi::c_int as BF_word,
            0x95c11548 as ::core::ffi::c_uint,
            0xe4c66d22 as ::core::ffi::c_uint,
            0x48c1133f as ::core::ffi::c_int as BF_word,
            0xc70f86dc as ::core::ffi::c_uint,
            0x7f9c9ee as ::core::ffi::c_int as BF_word,
            0x41041f0f as ::core::ffi::c_int as BF_word,
            0x404779a4 as ::core::ffi::c_int as BF_word,
            0x5d886e17 as ::core::ffi::c_int as BF_word,
            0x325f51eb as ::core::ffi::c_int as BF_word,
            0xd59bc0d1 as ::core::ffi::c_uint,
            0xf2bcc18f as ::core::ffi::c_uint,
            0x41113564 as ::core::ffi::c_int as BF_word,
            0x257b7834 as ::core::ffi::c_int as BF_word,
            0x602a9c60 as ::core::ffi::c_int as BF_word,
            0xdff8e8a3 as ::core::ffi::c_uint,
            0x1f636c1b as ::core::ffi::c_int as BF_word,
            0xe12b4c2 as ::core::ffi::c_int as BF_word,
            0x2e1329e as ::core::ffi::c_int as BF_word,
            0xaf664fd1 as ::core::ffi::c_uint,
            0xcad18115 as ::core::ffi::c_uint,
            0x6b2395e0 as ::core::ffi::c_int as BF_word,
            0x333e92e1 as ::core::ffi::c_int as BF_word,
            0x3b240b62 as ::core::ffi::c_int as BF_word,
            0xeebeb922 as ::core::ffi::c_uint,
            0x85b2a20e as ::core::ffi::c_uint,
            0xe6ba0d99 as ::core::ffi::c_uint,
            0xde720c8c as ::core::ffi::c_uint,
            0x2da2f728 as ::core::ffi::c_int as BF_word,
            0xd0127845 as ::core::ffi::c_uint,
            0x95b794fd as ::core::ffi::c_uint,
            0x647d0862 as ::core::ffi::c_int as BF_word,
            0xe7ccf5f0 as ::core::ffi::c_uint,
            0x5449a36f as ::core::ffi::c_int as BF_word,
            0x877d48fa as ::core::ffi::c_uint,
            0xc39dfd27 as ::core::ffi::c_uint,
            0xf33e8d1e as ::core::ffi::c_uint,
            0xa476341 as ::core::ffi::c_int as BF_word,
            0x992eff74 as ::core::ffi::c_uint,
            0x3a6f6eab as ::core::ffi::c_int as BF_word,
            0xf4f8fd37 as ::core::ffi::c_uint,
            0xa812dc60 as ::core::ffi::c_uint,
            0xa1ebddf8 as ::core::ffi::c_uint,
            0x991be14c as ::core::ffi::c_uint,
            0xdb6e6b0d as ::core::ffi::c_uint,
            0xc67b5510 as ::core::ffi::c_uint,
            0x6d672c37 as ::core::ffi::c_int as BF_word,
            0x2765d43b as ::core::ffi::c_int as BF_word,
            0xdcd0e804 as ::core::ffi::c_uint,
            0xf1290dc7 as ::core::ffi::c_uint,
            0xcc00ffa3 as ::core::ffi::c_uint,
            0xb5390f92 as ::core::ffi::c_uint,
            0x690fed0b as ::core::ffi::c_int as BF_word,
            0x667b9ffb as ::core::ffi::c_int as BF_word,
            0xcedb7d9c as ::core::ffi::c_uint,
            0xa091cf0b as ::core::ffi::c_uint,
            0xd9155ea3 as ::core::ffi::c_uint,
            0xbb132f88 as ::core::ffi::c_uint,
            0x515bad24 as ::core::ffi::c_int as BF_word,
            0x7b9479bf as ::core::ffi::c_int as BF_word,
            0x763bd6eb as ::core::ffi::c_int as BF_word,
            0x37392eb3 as ::core::ffi::c_int as BF_word,
            0xcc115979 as ::core::ffi::c_uint,
            0x8026e297 as ::core::ffi::c_uint,
            0xf42e312d as ::core::ffi::c_uint,
            0x6842ada7 as ::core::ffi::c_int as BF_word,
            0xc66a2b3b as ::core::ffi::c_uint,
            0x12754ccc as ::core::ffi::c_int as BF_word,
            0x782ef11c as ::core::ffi::c_int as BF_word,
            0x6a124237 as ::core::ffi::c_int as BF_word,
            0xb79251e7 as ::core::ffi::c_uint,
            0x6a1bbe6 as ::core::ffi::c_int as BF_word,
            0x4bfb6350 as ::core::ffi::c_int as BF_word,
            0x1a6b1018 as ::core::ffi::c_int as BF_word,
            0x11caedfa as ::core::ffi::c_int as BF_word,
            0x3d25bdd8 as ::core::ffi::c_int as BF_word,
            0xe2e1c3c9 as ::core::ffi::c_uint,
            0x44421659 as ::core::ffi::c_int as BF_word,
            0xa121386 as ::core::ffi::c_int as BF_word,
            0xd90cec6e as ::core::ffi::c_uint,
            0xd5abea2a as ::core::ffi::c_uint,
            0x64af674e as ::core::ffi::c_int as BF_word,
            0xda86a85f as ::core::ffi::c_uint,
            0xbebfe988 as ::core::ffi::c_uint,
            0x64e4c3fe as ::core::ffi::c_int as BF_word,
            0x9dbc8057 as ::core::ffi::c_uint,
            0xf0f7c086 as ::core::ffi::c_uint,
            0x60787bf8 as ::core::ffi::c_int as BF_word,
            0x6003604d as ::core::ffi::c_int as BF_word,
            0xd1fd8346 as ::core::ffi::c_uint,
            0xf6381fb0 as ::core::ffi::c_uint,
            0x7745ae04 as ::core::ffi::c_int as BF_word,
            0xd736fccc as ::core::ffi::c_uint,
            0x83426b33 as ::core::ffi::c_uint,
            0xf01eab71 as ::core::ffi::c_uint,
            0xb0804187 as ::core::ffi::c_uint,
            0x3c005e5f as ::core::ffi::c_int as BF_word,
            0x77a057be as ::core::ffi::c_int as BF_word,
            0xbde8ae24 as ::core::ffi::c_uint,
            0x55464299 as ::core::ffi::c_int as BF_word,
            0xbf582e61 as ::core::ffi::c_uint,
            0x4e58f48f as ::core::ffi::c_int as BF_word,
            0xf2ddfda2 as ::core::ffi::c_uint,
            0xf474ef38 as ::core::ffi::c_uint,
            0x8789bdc2 as ::core::ffi::c_uint,
            0x5366f9c3 as ::core::ffi::c_int as BF_word,
            0xc8b38e74 as ::core::ffi::c_uint,
            0xb475f255 as ::core::ffi::c_uint,
            0x46fcd9b9 as ::core::ffi::c_int as BF_word,
            0x7aeb2661 as ::core::ffi::c_int as BF_word,
            0x8b1ddf84 as ::core::ffi::c_uint,
            0x846a0e79 as ::core::ffi::c_uint,
            0x915f95e2 as ::core::ffi::c_uint,
            0x466e598e as ::core::ffi::c_int as BF_word,
            0x20b45770 as ::core::ffi::c_int as BF_word,
            0x8cd55591 as ::core::ffi::c_uint,
            0xc902de4c as ::core::ffi::c_uint,
            0xb90bace1 as ::core::ffi::c_uint,
            0xbb8205d0 as ::core::ffi::c_uint,
            0x11a86248 as ::core::ffi::c_int as BF_word,
            0x7574a99e as ::core::ffi::c_int as BF_word,
            0xb77f19b6 as ::core::ffi::c_uint,
            0xe0a9dc09 as ::core::ffi::c_uint,
            0x662d09a1 as ::core::ffi::c_int as BF_word,
            0xc4324633 as ::core::ffi::c_uint,
            0xe85a1f02 as ::core::ffi::c_uint,
            0x9f0be8c as ::core::ffi::c_int as BF_word,
            0x4a99a025 as ::core::ffi::c_int as BF_word,
            0x1d6efe10 as ::core::ffi::c_int as BF_word,
            0x1ab93d1d as ::core::ffi::c_int as BF_word,
            0xba5a4df as ::core::ffi::c_int as BF_word,
            0xa186f20f as ::core::ffi::c_uint,
            0x2868f169 as ::core::ffi::c_int as BF_word,
            0xdcb7da83 as ::core::ffi::c_uint,
            0x573906fe as ::core::ffi::c_int as BF_word,
            0xa1e2ce9b as ::core::ffi::c_uint,
            0x4fcd7f52 as ::core::ffi::c_int as BF_word,
            0x50115e01 as ::core::ffi::c_int as BF_word,
            0xa70683fa as ::core::ffi::c_uint,
            0xa002b5c4 as ::core::ffi::c_uint,
            0xde6d027 as ::core::ffi::c_int as BF_word,
            0x9af88c27 as ::core::ffi::c_uint,
            0x773f8641 as ::core::ffi::c_int as BF_word,
            0xc3604c06 as ::core::ffi::c_uint,
            0x61a806b5 as ::core::ffi::c_int as BF_word,
            0xf0177a28 as ::core::ffi::c_uint,
            0xc0f586e0 as ::core::ffi::c_uint,
            0x6058aa as ::core::ffi::c_int as BF_word,
            0x30dc7d62 as ::core::ffi::c_int as BF_word,
            0x11e69ed7 as ::core::ffi::c_int as BF_word,
            0x2338ea63 as ::core::ffi::c_int as BF_word,
            0x53c2dd94 as ::core::ffi::c_int as BF_word,
            0xc2c21634 as ::core::ffi::c_uint,
            0xbbcbee56 as ::core::ffi::c_uint,
            0x90bcb6de as ::core::ffi::c_uint,
            0xebfc7da1 as ::core::ffi::c_uint,
            0xce591d76 as ::core::ffi::c_uint,
            0x6f05e409 as ::core::ffi::c_int as BF_word,
            0x4b7c0188 as ::core::ffi::c_int as BF_word,
            0x39720a3d as ::core::ffi::c_int as BF_word,
            0x7c927c24 as ::core::ffi::c_int as BF_word,
            0x86e3725f as ::core::ffi::c_uint,
            0x724d9db9 as ::core::ffi::c_int as BF_word,
            0x1ac15bb4 as ::core::ffi::c_int as BF_word,
            0xd39eb8fc as ::core::ffi::c_uint,
            0xed545578 as ::core::ffi::c_uint,
            0x8fca5b5 as ::core::ffi::c_int as BF_word,
            0xd83d7cd3 as ::core::ffi::c_uint,
            0x4dad0fc4 as ::core::ffi::c_int as BF_word,
            0x1e50ef5e as ::core::ffi::c_int as BF_word,
            0xb161e6f8 as ::core::ffi::c_uint,
            0xa28514d9 as ::core::ffi::c_uint,
            0x6c51133c as ::core::ffi::c_int as BF_word,
            0x6fd5c7e7 as ::core::ffi::c_int as BF_word,
            0x56e14ec4 as ::core::ffi::c_int as BF_word,
            0x362abfce as ::core::ffi::c_int as BF_word,
            0xddc6c837 as ::core::ffi::c_uint,
            0xd79a3234 as ::core::ffi::c_uint,
            0x92638212 as ::core::ffi::c_uint,
            0x670efa8e as ::core::ffi::c_int as BF_word,
            0x406000e0 as ::core::ffi::c_int as BF_word,
        ],
        [
            0x3a39ce37 as ::core::ffi::c_int as BF_word,
            0xd3faf5cf as ::core::ffi::c_uint,
            0xabc27737 as ::core::ffi::c_uint,
            0x5ac52d1b as ::core::ffi::c_int as BF_word,
            0x5cb0679e as ::core::ffi::c_int as BF_word,
            0x4fa33742 as ::core::ffi::c_int as BF_word,
            0xd3822740 as ::core::ffi::c_uint,
            0x99bc9bbe as ::core::ffi::c_uint,
            0xd5118e9d as ::core::ffi::c_uint,
            0xbf0f7315 as ::core::ffi::c_uint,
            0xd62d1c7e as ::core::ffi::c_uint,
            0xc700c47b as ::core::ffi::c_uint,
            0xb78c1b6b as ::core::ffi::c_uint,
            0x21a19045 as ::core::ffi::c_int as BF_word,
            0xb26eb1be as ::core::ffi::c_uint,
            0x6a366eb4 as ::core::ffi::c_int as BF_word,
            0x5748ab2f as ::core::ffi::c_int as BF_word,
            0xbc946e79 as ::core::ffi::c_uint,
            0xc6a376d2 as ::core::ffi::c_uint,
            0x6549c2c8 as ::core::ffi::c_int as BF_word,
            0x530ff8ee as ::core::ffi::c_int as BF_word,
            0x468dde7d as ::core::ffi::c_int as BF_word,
            0xd5730a1d as ::core::ffi::c_uint,
            0x4cd04dc6 as ::core::ffi::c_int as BF_word,
            0x2939bbdb as ::core::ffi::c_int as BF_word,
            0xa9ba4650 as ::core::ffi::c_uint,
            0xac9526e8 as ::core::ffi::c_uint,
            0xbe5ee304 as ::core::ffi::c_uint,
            0xa1fad5f0 as ::core::ffi::c_uint,
            0x6a2d519a as ::core::ffi::c_int as BF_word,
            0x63ef8ce2 as ::core::ffi::c_int as BF_word,
            0x9a86ee22 as ::core::ffi::c_uint,
            0xc089c2b8 as ::core::ffi::c_uint,
            0x43242ef6 as ::core::ffi::c_int as BF_word,
            0xa51e03aa as ::core::ffi::c_uint,
            0x9cf2d0a4 as ::core::ffi::c_uint,
            0x83c061ba as ::core::ffi::c_uint,
            0x9be96a4d as ::core::ffi::c_uint,
            0x8fe51550 as ::core::ffi::c_uint,
            0xba645bd6 as ::core::ffi::c_uint,
            0x2826a2f9 as ::core::ffi::c_int as BF_word,
            0xa73a3ae1 as ::core::ffi::c_uint,
            0x4ba99586 as ::core::ffi::c_int as BF_word,
            0xef5562e9 as ::core::ffi::c_uint,
            0xc72fefd3 as ::core::ffi::c_uint,
            0xf752f7da as ::core::ffi::c_uint,
            0x3f046f69 as ::core::ffi::c_int as BF_word,
            0x77fa0a59 as ::core::ffi::c_int as BF_word,
            0x80e4a915 as ::core::ffi::c_uint,
            0x87b08601 as ::core::ffi::c_uint,
            0x9b09e6ad as ::core::ffi::c_uint,
            0x3b3ee593 as ::core::ffi::c_int as BF_word,
            0xe990fd5a as ::core::ffi::c_uint,
            0x9e34d797 as ::core::ffi::c_uint,
            0x2cf0b7d9 as ::core::ffi::c_int as BF_word,
            0x22b8b51 as ::core::ffi::c_int as BF_word,
            0x96d5ac3a as ::core::ffi::c_uint,
            0x17da67d as ::core::ffi::c_int as BF_word,
            0xd1cf3ed6 as ::core::ffi::c_uint,
            0x7c7d2d28 as ::core::ffi::c_int as BF_word,
            0x1f9f25cf as ::core::ffi::c_int as BF_word,
            0xadf2b89b as ::core::ffi::c_uint,
            0x5ad6b472 as ::core::ffi::c_int as BF_word,
            0x5a88f54c as ::core::ffi::c_int as BF_word,
            0xe029ac71 as ::core::ffi::c_uint,
            0xe019a5e6 as ::core::ffi::c_uint,
            0x47b0acfd as ::core::ffi::c_int as BF_word,
            0xed93fa9b as ::core::ffi::c_uint,
            0xe8d3c48d as ::core::ffi::c_uint,
            0x283b57cc as ::core::ffi::c_int as BF_word,
            0xf8d56629 as ::core::ffi::c_uint,
            0x79132e28 as ::core::ffi::c_int as BF_word,
            0x785f0191 as ::core::ffi::c_int as BF_word,
            0xed756055 as ::core::ffi::c_uint,
            0xf7960e44 as ::core::ffi::c_uint,
            0xe3d35e8c as ::core::ffi::c_uint,
            0x15056dd4 as ::core::ffi::c_int as BF_word,
            0x88f46dba as ::core::ffi::c_uint,
            0x3a16125 as ::core::ffi::c_int as BF_word,
            0x564f0bd as ::core::ffi::c_int as BF_word,
            0xc3eb9e15 as ::core::ffi::c_uint,
            0x3c9057a2 as ::core::ffi::c_int as BF_word,
            0x97271aec as ::core::ffi::c_uint,
            0xa93a072a as ::core::ffi::c_uint,
            0x1b3f6d9b as ::core::ffi::c_int as BF_word,
            0x1e6321f5 as ::core::ffi::c_int as BF_word,
            0xf59c66fb as ::core::ffi::c_uint,
            0x26dcf319 as ::core::ffi::c_int as BF_word,
            0x7533d928 as ::core::ffi::c_int as BF_word,
            0xb155fdf5 as ::core::ffi::c_uint,
            0x3563482 as ::core::ffi::c_int as BF_word,
            0x8aba3cbb as ::core::ffi::c_uint,
            0x28517711 as ::core::ffi::c_int as BF_word,
            0xc20ad9f8 as ::core::ffi::c_uint,
            0xabcc5167 as ::core::ffi::c_uint,
            0xccad925f as ::core::ffi::c_uint,
            0x4de81751 as ::core::ffi::c_int as BF_word,
            0x3830dc8e as ::core::ffi::c_int as BF_word,
            0x379d5862 as ::core::ffi::c_int as BF_word,
            0x9320f991 as ::core::ffi::c_uint,
            0xea7a90c2 as ::core::ffi::c_uint,
            0xfb3e7bce as ::core::ffi::c_uint,
            0x5121ce64 as ::core::ffi::c_int as BF_word,
            0x774fbe32 as ::core::ffi::c_int as BF_word,
            0xa8b6e37e as ::core::ffi::c_uint,
            0xc3293d46 as ::core::ffi::c_uint,
            0x48de5369 as ::core::ffi::c_int as BF_word,
            0x6413e680 as ::core::ffi::c_int as BF_word,
            0xa2ae0810 as ::core::ffi::c_uint,
            0xdd6db224 as ::core::ffi::c_uint,
            0x69852dfd as ::core::ffi::c_int as BF_word,
            0x9072166 as ::core::ffi::c_int as BF_word,
            0xb39a460a as ::core::ffi::c_uint,
            0x6445c0dd as ::core::ffi::c_int as BF_word,
            0x586cdecf as ::core::ffi::c_int as BF_word,
            0x1c20c8ae as ::core::ffi::c_int as BF_word,
            0x5bbef7dd as ::core::ffi::c_int as BF_word,
            0x1b588d40 as ::core::ffi::c_int as BF_word,
            0xccd2017f as ::core::ffi::c_uint,
            0x6bb4e3bb as ::core::ffi::c_int as BF_word,
            0xdda26a7e as ::core::ffi::c_uint,
            0x3a59ff45 as ::core::ffi::c_int as BF_word,
            0x3e350a44 as ::core::ffi::c_int as BF_word,
            0xbcb4cdd5 as ::core::ffi::c_uint,
            0x72eacea8 as ::core::ffi::c_int as BF_word,
            0xfa6484bb as ::core::ffi::c_uint,
            0x8d6612ae as ::core::ffi::c_uint,
            0xbf3c6f47 as ::core::ffi::c_uint,
            0xd29be463 as ::core::ffi::c_uint,
            0x542f5d9e as ::core::ffi::c_int as BF_word,
            0xaec2771b as ::core::ffi::c_uint,
            0xf64e6370 as ::core::ffi::c_uint,
            0x740e0d8d as ::core::ffi::c_int as BF_word,
            0xe75b1357 as ::core::ffi::c_uint,
            0xf8721671 as ::core::ffi::c_uint,
            0xaf537d5d as ::core::ffi::c_uint,
            0x4040cb08 as ::core::ffi::c_int as BF_word,
            0x4eb4e2cc as ::core::ffi::c_int as BF_word,
            0x34d2466a as ::core::ffi::c_int as BF_word,
            0x115af84 as ::core::ffi::c_int as BF_word,
            0xe1b00428 as ::core::ffi::c_uint,
            0x95983a1d as ::core::ffi::c_uint,
            0x6b89fb4 as ::core::ffi::c_int as BF_word,
            0xce6ea048 as ::core::ffi::c_uint,
            0x6f3f3b82 as ::core::ffi::c_int as BF_word,
            0x3520ab82 as ::core::ffi::c_int as BF_word,
            0x11a1d4b as ::core::ffi::c_int as BF_word,
            0x277227f8 as ::core::ffi::c_int as BF_word,
            0x611560b1 as ::core::ffi::c_int as BF_word,
            0xe7933fdc as ::core::ffi::c_uint,
            0xbb3a792b as ::core::ffi::c_uint,
            0x344525bd as ::core::ffi::c_int as BF_word,
            0xa08839e1 as ::core::ffi::c_uint,
            0x51ce794b as ::core::ffi::c_int as BF_word,
            0x2f32c9b7 as ::core::ffi::c_int as BF_word,
            0xa01fbac9 as ::core::ffi::c_uint,
            0xe01cc87e as ::core::ffi::c_uint,
            0xbcc7d1f6 as ::core::ffi::c_uint,
            0xcf0111c3 as ::core::ffi::c_uint,
            0xa1e8aac7 as ::core::ffi::c_uint,
            0x1a908749 as ::core::ffi::c_int as BF_word,
            0xd44fbd9a as ::core::ffi::c_uint,
            0xd0dadecb as ::core::ffi::c_uint,
            0xd50ada38 as ::core::ffi::c_uint,
            0x339c32a as ::core::ffi::c_int as BF_word,
            0xc6913667 as ::core::ffi::c_uint,
            0x8df9317c as ::core::ffi::c_uint,
            0xe0b12b4f as ::core::ffi::c_uint,
            0xf79e59b7 as ::core::ffi::c_uint,
            0x43f5bb3a as ::core::ffi::c_int as BF_word,
            0xf2d519ff as ::core::ffi::c_uint,
            0x27d9459c as ::core::ffi::c_int as BF_word,
            0xbf97222c as ::core::ffi::c_uint,
            0x15e6fc2a as ::core::ffi::c_int as BF_word,
            0xf91fc71 as ::core::ffi::c_int as BF_word,
            0x9b941525 as ::core::ffi::c_uint,
            0xfae59361 as ::core::ffi::c_uint,
            0xceb69ceb as ::core::ffi::c_uint,
            0xc2a86459 as ::core::ffi::c_uint,
            0x12baa8d1 as ::core::ffi::c_int as BF_word,
            0xb6c1075e as ::core::ffi::c_uint,
            0xe3056a0c as ::core::ffi::c_uint,
            0x10d25065 as ::core::ffi::c_int as BF_word,
            0xcb03a442 as ::core::ffi::c_uint,
            0xe0ec6e0e as ::core::ffi::c_uint,
            0x1698db3b as ::core::ffi::c_int as BF_word,
            0x4c98a0be as ::core::ffi::c_int as BF_word,
            0x3278e964 as ::core::ffi::c_int as BF_word,
            0x9f1f9532 as ::core::ffi::c_uint,
            0xe0d392df as ::core::ffi::c_uint,
            0xd3a0342b as ::core::ffi::c_uint,
            0x8971f21e as ::core::ffi::c_uint,
            0x1b0a7441 as ::core::ffi::c_int as BF_word,
            0x4ba3348c as ::core::ffi::c_int as BF_word,
            0xc5be7120 as ::core::ffi::c_uint,
            0xc37632d8 as ::core::ffi::c_uint,
            0xdf359f8d as ::core::ffi::c_uint,
            0x9b992f2e as ::core::ffi::c_uint,
            0xe60b6f47 as ::core::ffi::c_uint,
            0xfe3f11d as ::core::ffi::c_int as BF_word,
            0xe54cda54 as ::core::ffi::c_uint,
            0x1edad891 as ::core::ffi::c_int as BF_word,
            0xce6279cf as ::core::ffi::c_uint,
            0xcd3e7e6f as ::core::ffi::c_uint,
            0x1618b166 as ::core::ffi::c_int as BF_word,
            0xfd2c1d05 as ::core::ffi::c_uint,
            0x848fd2c5 as ::core::ffi::c_uint,
            0xf6fb2299 as ::core::ffi::c_uint,
            0xf523f357 as ::core::ffi::c_uint,
            0xa6327623 as ::core::ffi::c_uint,
            0x93a83531 as ::core::ffi::c_uint,
            0x56cccd02 as ::core::ffi::c_int as BF_word,
            0xacf08162 as ::core::ffi::c_uint,
            0x5a75ebb5 as ::core::ffi::c_int as BF_word,
            0x6e163697 as ::core::ffi::c_int as BF_word,
            0x88d273cc as ::core::ffi::c_uint,
            0xde966292 as ::core::ffi::c_uint,
            0x81b949d0 as ::core::ffi::c_uint,
            0x4c50901b as ::core::ffi::c_int as BF_word,
            0x71c65614 as ::core::ffi::c_int as BF_word,
            0xe6c6c7bd as ::core::ffi::c_uint,
            0x327a140a as ::core::ffi::c_int as BF_word,
            0x45e1d006 as ::core::ffi::c_int as BF_word,
            0xc3f27b9a as ::core::ffi::c_uint,
            0xc9aa53fd as ::core::ffi::c_uint,
            0x62a80f00 as ::core::ffi::c_int as BF_word,
            0xbb25bfe2 as ::core::ffi::c_uint,
            0x35bdd2f6 as ::core::ffi::c_int as BF_word,
            0x71126905 as ::core::ffi::c_int as BF_word,
            0xb2040222 as ::core::ffi::c_uint,
            0xb6cbcf7c as ::core::ffi::c_uint,
            0xcd769c2b as ::core::ffi::c_uint,
            0x53113ec0 as ::core::ffi::c_int as BF_word,
            0x1640e3d3 as ::core::ffi::c_int as BF_word,
            0x38abbd60 as ::core::ffi::c_int as BF_word,
            0x2547adf0 as ::core::ffi::c_int as BF_word,
            0xba38209c as ::core::ffi::c_uint,
            0xf746ce76 as ::core::ffi::c_uint,
            0x77afa1c5 as ::core::ffi::c_int as BF_word,
            0x20756060 as ::core::ffi::c_int as BF_word,
            0x85cbfe4e as ::core::ffi::c_uint,
            0x8ae88dd8 as ::core::ffi::c_uint,
            0x7aaaf9b0 as ::core::ffi::c_int as BF_word,
            0x4cf9aa7e as ::core::ffi::c_int as BF_word,
            0x1948c25c as ::core::ffi::c_int as BF_word,
            0x2fb8a8c as ::core::ffi::c_int as BF_word,
            0x1c36ae4 as ::core::ffi::c_int as BF_word,
            0xd6ebe1f9 as ::core::ffi::c_uint,
            0x90d4f869 as ::core::ffi::c_uint,
            0xa65cdea0 as ::core::ffi::c_uint,
            0x3f09252d as ::core::ffi::c_int as BF_word,
            0xc208e69f as ::core::ffi::c_uint,
            0xb74e6132 as ::core::ffi::c_uint,
            0xce77e25b as ::core::ffi::c_uint,
            0x578fdfe3 as ::core::ffi::c_int as BF_word,
            0x3ac372e6 as ::core::ffi::c_int as BF_word,
        ],
    ],
    P: [
        0x243f6a88 as ::core::ffi::c_int as BF_word,
        0x85a308d3 as ::core::ffi::c_uint,
        0x13198a2e as ::core::ffi::c_int as BF_word,
        0x3707344 as ::core::ffi::c_int as BF_word,
        0xa4093822 as ::core::ffi::c_uint,
        0x299f31d0 as ::core::ffi::c_int as BF_word,
        0x82efa98 as ::core::ffi::c_int as BF_word,
        0xec4e6c89 as ::core::ffi::c_uint,
        0x452821e6 as ::core::ffi::c_int as BF_word,
        0x38d01377 as ::core::ffi::c_int as BF_word,
        0xbe5466cf as ::core::ffi::c_uint,
        0x34e90c6c as ::core::ffi::c_int as BF_word,
        0xc0ac29b7 as ::core::ffi::c_uint,
        0xc97c50dd as ::core::ffi::c_uint,
        0x3f84d5b5 as ::core::ffi::c_int as BF_word,
        0xb5470917 as ::core::ffi::c_uint,
        0x9216d5d9 as ::core::ffi::c_uint,
        0x8979fb1b as ::core::ffi::c_uint,
    ],
};
static mut BF_itoa64: [::core::ffi::c_uchar; 65] = unsafe {
    ::core::mem::transmute::<
        [u8; 65],
        [::core::ffi::c_uchar; 65],
    >(*b"./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789\0")
};
static mut BF_atoi64: [::core::ffi::c_uchar; 96] = [
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
unsafe extern "C" fn BF_decode(
    mut dst: *mut BF_word,
    mut src: *const ::core::ffi::c_char,
    mut size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut dptr: *mut ::core::ffi::c_uchar = dst as *mut ::core::ffi::c_uchar;
    let mut end: *mut ::core::ffi::c_uchar = dptr.offset(size as isize);
    let mut sptr: *const ::core::ffi::c_uchar = src as *const ::core::ffi::c_uchar;
    let mut tmp: ::core::ffi::c_uint = 0;
    let mut c1: ::core::ffi::c_uint = 0;
    let mut c2: ::core::ffi::c_uint = 0;
    let mut c3: ::core::ffi::c_uint = 0;
    let mut c4: ::core::ffi::c_uint = 0;
    loop {
        let fresh10 = sptr;
        sptr = sptr.offset(1);
        tmp = *fresh10 as ::core::ffi::c_uint;
        let mut current_block_1: u64;
        tmp = tmp.wrapping_sub(0x20 as ::core::ffi::c_uint);
        if tmp >= 0x60 as ::core::ffi::c_uint {
            current_block_1 = 16658872821858055392;
        } else {
            current_block_1 = 17778012151635330486;
        }
        match current_block_1 {
            17778012151635330486 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        tmp = BF_atoi64[tmp as usize] as ::core::ffi::c_uint;
        let mut current_block_4: u64;
        if tmp > 63 as ::core::ffi::c_uint {
            current_block_4 = 15240798224410183470;
        } else {
            current_block_4 = 11875828834189669668;
        }
        match current_block_4 {
            11875828834189669668 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        c1 = tmp;
        let fresh11 = sptr;
        sptr = sptr.offset(1);
        tmp = *fresh11 as ::core::ffi::c_uint;
        let mut current_block_10: u64;
        tmp = tmp.wrapping_sub(0x20 as ::core::ffi::c_uint);
        if tmp >= 0x60 as ::core::ffi::c_uint {
            current_block_10 = 13183875560443969876;
        } else {
            current_block_10 = 11812396948646013369;
        }
        match current_block_10 {
            11812396948646013369 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        tmp = BF_atoi64[tmp as usize] as ::core::ffi::c_uint;
        let mut current_block_13: u64;
        if tmp > 63 as ::core::ffi::c_uint {
            current_block_13 = 7746791466490516765;
        } else {
            current_block_13 = 7651349459974463963;
        }
        match current_block_13 {
            7651349459974463963 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        c2 = tmp;
        let fresh12 = dptr;
        dptr = dptr.offset(1);
        *fresh12 = (c1 << 2 as ::core::ffi::c_int
            | (c2 & 0x30 as ::core::ffi::c_uint) >> 4 as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        if dptr >= end {
            break;
        }
        let fresh13 = sptr;
        sptr = sptr.offset(1);
        tmp = *fresh13 as ::core::ffi::c_uint;
        let mut current_block_20: u64;
        tmp = tmp.wrapping_sub(0x20 as ::core::ffi::c_uint);
        if tmp >= 0x60 as ::core::ffi::c_uint {
            current_block_20 = 15976848397966268834;
        } else {
            current_block_20 = 17833034027772472439;
        }
        match current_block_20 {
            17833034027772472439 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        tmp = BF_atoi64[tmp as usize] as ::core::ffi::c_uint;
        let mut current_block_23: u64;
        if tmp > 63 as ::core::ffi::c_uint {
            current_block_23 = 2370887241019905314;
        } else {
            current_block_23 = 12124785117276362961;
        }
        match current_block_23 {
            12124785117276362961 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        c3 = tmp;
        let fresh14 = dptr;
        dptr = dptr.offset(1);
        *fresh14 = ((c2 & 0xf as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int
            | (c3 & 0x3c as ::core::ffi::c_uint) >> 2 as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        if dptr >= end {
            break;
        }
        let fresh15 = sptr;
        sptr = sptr.offset(1);
        tmp = *fresh15 as ::core::ffi::c_uint;
        let mut current_block_30: u64;
        tmp = tmp.wrapping_sub(0x20 as ::core::ffi::c_uint);
        if tmp >= 0x60 as ::core::ffi::c_uint {
            current_block_30 = 17478428563724192186;
        } else {
            current_block_30 = 9828876828309294594;
        }
        match current_block_30 {
            9828876828309294594 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        tmp = BF_atoi64[tmp as usize] as ::core::ffi::c_uint;
        let mut current_block_33: u64;
        if tmp > 63 as ::core::ffi::c_uint {
            current_block_33 = 7056779235015430508;
        } else {
            current_block_33 = 14818589718467733107;
        }
        match current_block_33 {
            14818589718467733107 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        c4 = tmp;
        let fresh16 = dptr;
        dptr = dptr.offset(1);
        *fresh16 = ((c3 & 0x3 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int | c4)
            as ::core::ffi::c_uchar;
        if !(dptr < end) {
            break;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn BF_encode(
    mut dst: *mut ::core::ffi::c_char,
    mut src: *const BF_word,
    mut size: ::core::ffi::c_int,
) {
    let mut sptr: *const ::core::ffi::c_uchar = src as *const ::core::ffi::c_uchar;
    let mut end: *const ::core::ffi::c_uchar = sptr.offset(size as isize);
    let mut dptr: *mut ::core::ffi::c_uchar = dst as *mut ::core::ffi::c_uchar;
    let mut c1: ::core::ffi::c_uint = 0;
    let mut c2: ::core::ffi::c_uint = 0;
    let mut current_block_12: u64;
    loop {
        let fresh0 = sptr;
        sptr = sptr.offset(1);
        c1 = *fresh0 as ::core::ffi::c_uint;
        let fresh1 = dptr;
        dptr = dptr.offset(1);
        *fresh1 = BF_itoa64[(c1 >> 2 as ::core::ffi::c_int) as usize];
        c1 = (c1 & 0x3 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int;
        if sptr >= end {
            current_block_12 = 735147466149431745;
        } else {
            current_block_12 = 11875828834189669668;
        }
        match current_block_12 {
            735147466149431745 => {
                let fresh2 = dptr;
                dptr = dptr.offset(1);
                *fresh2 = BF_itoa64[c1 as usize];
                break;
            }
            _ => {
                let fresh3 = sptr;
                sptr = sptr.offset(1);
                c2 = *fresh3 as ::core::ffi::c_uint;
                c1 |= c2 >> 4 as ::core::ffi::c_int;
                let fresh4 = dptr;
                dptr = dptr.offset(1);
                *fresh4 = BF_itoa64[c1 as usize];
                c1 = (c2 & 0xf as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int;
                if sptr >= end {
                    current_block_12 = 5720623009719927633;
                } else {
                    current_block_12 = 13109137661213826276;
                }
                match current_block_12 {
                    5720623009719927633 => {
                        let fresh5 = dptr;
                        dptr = dptr.offset(1);
                        *fresh5 = BF_itoa64[c1 as usize];
                        break;
                    }
                    _ => {
                        let fresh6 = sptr;
                        sptr = sptr.offset(1);
                        c2 = *fresh6 as ::core::ffi::c_uint;
                        c1 |= c2 >> 6 as ::core::ffi::c_int;
                        let fresh7 = dptr;
                        dptr = dptr.offset(1);
                        *fresh7 = BF_itoa64[c1 as usize];
                        let fresh8 = dptr;
                        dptr = dptr.offset(1);
                        *fresh8 = BF_itoa64[(c2 & 0x3f as ::core::ffi::c_uint) as usize];
                        if !(sptr < end) {
                            break;
                        }
                    }
                }
            }
        }
    };
}
unsafe extern "C" fn BF_swap(mut x: *mut BF_word, mut count: ::core::ffi::c_int) {
    static mut endianness_check: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut is_little_endian: *mut ::core::ffi::c_char = &raw mut endianness_check
        as *mut ::core::ffi::c_char;
    let mut tmp: BF_word = 0;
    let mut current_block_4: u64;
    if *is_little_endian != 0 {
        current_block_4 = 16668937799742929182;
    } else {
        current_block_4 = 15240798224410183470;
    }
    match current_block_4 {
        16668937799742929182 => {
            loop {
                tmp = *x;
                tmp = tmp << 16 as ::core::ffi::c_int | tmp >> 16 as ::core::ffi::c_int;
                let fresh9 = x;
                x = x.offset(1);
                *fresh9 = (tmp & 0xff00ff as ::core::ffi::c_int as BF_word)
                    << 8 as ::core::ffi::c_int
                    | tmp >> 8 as ::core::ffi::c_int
                        & 0xff00ff as ::core::ffi::c_int as BF_word;
                count -= 1;
                if !(count != 0) {
                    break;
                }
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn BF_set_key(
    mut key: *const ::core::ffi::c_char,
    mut expanded: *mut BF_word,
    mut initial: *mut BF_word,
    mut flags: ::core::ffi::c_uchar,
) {
    let mut ptr: *const ::core::ffi::c_char = key;
    let mut bug: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut safety: BF_word = 0;
    let mut sign: BF_word = 0;
    let mut diff: BF_word = 0;
    let mut tmp: [BF_word; 2] = [0; 2];
    bug = flags as ::core::ffi::c_uint & 1 as ::core::ffi::c_uint;
    safety = (flags as BF_word & 2 as BF_word) << 15 as ::core::ffi::c_int;
    diff = 0 as BF_word;
    sign = diff;
    i = 0 as ::core::ffi::c_uint;
    while i < (BF_N + 2 as ::core::ffi::c_int) as ::core::ffi::c_uint {
        tmp[1 as ::core::ffi::c_int as usize] = 0 as BF_word;
        tmp[0 as ::core::ffi::c_int as usize] = tmp[1 as ::core::ffi::c_int as usize];
        j = 0 as ::core::ffi::c_uint;
        while j < 4 as ::core::ffi::c_uint {
            tmp[0 as ::core::ffi::c_int as usize] <<= 8 as ::core::ffi::c_int;
            tmp[0 as ::core::ffi::c_int as usize]
                |= *ptr as ::core::ffi::c_uchar as BF_word;
            tmp[1 as ::core::ffi::c_int as usize] <<= 8 as ::core::ffi::c_int;
            tmp[1 as ::core::ffi::c_int as usize]
                |= *ptr as ::core::ffi::c_schar as BF_word_signed as BF_word;
            let mut current_block_10: u64;
            if j != 0 {
                current_block_10 = 3640593987805443782;
            } else {
                current_block_10 = 2868539653012386629;
            }
            match current_block_10 {
                3640593987805443782 => {
                    sign |= tmp[1 as ::core::ffi::c_int as usize] & 0x80 as BF_word;
                }
                _ => {}
            }
            let mut current_block_13: u64;
            if *ptr == 0 {
                current_block_13 = 7746791466490516765;
            } else {
                current_block_13 = 2968425633554183086;
            }
            match current_block_13 {
                2968425633554183086 => {
                    ptr = ptr.offset(1);
                }
                _ => {
                    ptr = key;
                }
            }
            j = j.wrapping_add(1);
        }
        diff
            |= tmp[0 as ::core::ffi::c_int as usize]
                ^ tmp[1 as ::core::ffi::c_int as usize];
        *expanded.offset(i as isize) = tmp[bug as usize];
        *initial.offset(i as isize) = BF_init_state.P[i as usize] ^ tmp[bug as usize];
        i = i.wrapping_add(1);
    }
    diff |= diff >> 16 as ::core::ffi::c_int;
    diff &= 0xffff as BF_word;
    diff = diff.wrapping_add(0xffff as BF_word);
    sign <<= 9 as ::core::ffi::c_int;
    sign &= !diff & safety;
    *initial.offset(0 as ::core::ffi::c_int as isize) ^= sign;
}
static mut flags_by_subtype: [::core::ffi::c_uchar; 26] = [
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
unsafe extern "C" fn BF_crypt(
    mut key: *const ::core::ffi::c_char,
    mut setting: *const ::core::ffi::c_char,
    mut output: *mut ::core::ffi::c_char,
    mut size: ::core::ffi::c_int,
    mut min: BF_word,
) -> *mut ::core::ffi::c_char {
    let mut data: C2RustUnnamed_1 = C2RustUnnamed_1 {
        ctx: BF_ctx {
            S: [[0; 256]; 4],
            P: [0; 18],
        },
        expanded_key: [0; 18],
        binary: C2RustUnnamed_0 { salt: [0; 4] },
    };
    let mut L: BF_word = 0;
    let mut R: BF_word = 0;
    let mut tmp1: BF_word = 0;
    let mut tmp2: BF_word = 0;
    let mut tmp3: BF_word = 0;
    let mut tmp4: BF_word = 0;
    let mut ptr: *mut BF_word = ::core::ptr::null_mut::<BF_word>();
    let mut count: BF_word = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut current_block_2: u64;
    if size
        < 7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int + 31 as ::core::ffi::c_int
            + 1 as ::core::ffi::c_int
    {
        current_block_2 = 14916268686031723178;
    } else {
        current_block_2 = 715039052867723359;
    }
    match current_block_2 {
        715039052867723359 => {}
        _ => {
            *__errno_location() = 34 as ::core::ffi::c_int;
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    let mut current_block_6: u64;
    if *setting.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '$' as i32
        || *setting.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '2' as i32
        || (*setting.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            < 'a' as i32
        || *setting.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            > 'z' as i32
        || flags_by_subtype[(*setting.offset(2 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_uint)
            .wrapping_sub('a' as i32 as ::core::ffi::c_uint) as usize] == 0
        || *setting.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '$' as i32
        || (*setting.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            < '0' as i32
        || *setting.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            > '3' as i32
        || (*setting.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            < '0' as i32
        || *setting.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            > '9' as i32
        || *setting.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '3' as i32
            && *setting.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                > '1' as i32
        || *setting.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '$' as i32
    {
        current_block_6 = 7095457783677275021;
    } else {
        current_block_6 = 10879442775620481940;
    }
    match current_block_6 {
        10879442775620481940 => {}
        _ => {
            *__errno_location() = 22 as ::core::ffi::c_int;
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    count = (1 as ::core::ffi::c_int as BF_word)
        << (*setting.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            - '0' as i32) * 10 as ::core::ffi::c_int
            + (*setting.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                - '0' as i32);
    let mut current_block_11: u64;
    if count < min
        || BF_decode(
            &raw mut data.binary.salt as *mut BF_word,
            setting.offset(7 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char,
            16 as ::core::ffi::c_int,
        ) != 0
    {
        current_block_11 = 17216689946888361452;
    } else {
        current_block_11 = 1917311967535052937;
    }
    match current_block_11 {
        1917311967535052937 => {}
        _ => {
            *__errno_location() = 22 as ::core::ffi::c_int;
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    BF_swap(&raw mut data.binary.salt as *mut BF_word, 4 as ::core::ffi::c_int);
    BF_set_key(
        key,
        &raw mut data.expanded_key as *mut BF_word,
        &raw mut data.ctx.P as *mut BF_word,
        flags_by_subtype[(*setting.offset(2 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_uint)
            .wrapping_sub('a' as i32 as ::core::ffi::c_uint) as usize],
    );
    memcpy(
        &raw mut data.ctx.S as *mut [BF_word; 256] as *mut ::core::ffi::c_void,
        &raw mut BF_init_state.S as *mut [BF_word; 256] as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[[BF_word; 256]; 4]>() as size_t,
    );
    R = 0 as BF_word;
    L = R;
    i = 0 as ::core::ffi::c_int;
    while i < BF_N + 2 as ::core::ffi::c_int {
        L ^= data.binary.salt[(i & 2 as ::core::ffi::c_int) as usize];
        R
            ^= data
                .binary
                .salt[((i & 2 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                as usize];
        L ^= data.ctx.P[0 as ::core::ffi::c_int as usize];
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(7 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(11 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(12 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(13 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(14 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(15 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp4 = R;
        R = L;
        L = tmp4 ^ data.ctx.P[(BF_N + 1 as ::core::ffi::c_int) as usize];
        data.ctx.P[i as usize] = L;
        data.ctx.P[(i + 1 as ::core::ffi::c_int) as usize] = R;
        i += 2 as ::core::ffi::c_int;
    }
    ptr = &raw mut *(&raw mut data.ctx.S as *mut [BF_word; 256])
        .offset(0 as ::core::ffi::c_int as isize) as *mut BF_word;
    loop {
        ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
        L
            ^= data
                .binary
                .salt[(BF_N + 2 as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                as usize];
        R
            ^= data
                .binary
                .salt[(BF_N + 3 as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                as usize];
        L ^= data.ctx.P[0 as ::core::ffi::c_int as usize];
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(7 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(11 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(12 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(13 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(14 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(15 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp4 = R;
        R = L;
        L = tmp4 ^ data.ctx.P[(BF_N + 1 as ::core::ffi::c_int) as usize];
        *ptr.offset(-(4 as ::core::ffi::c_int as isize)) = L;
        *ptr.offset(-(3 as ::core::ffi::c_int as isize)) = R;
        L
            ^= data
                .binary
                .salt[(BF_N + 4 as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                as usize];
        R
            ^= data
                .binary
                .salt[(BF_N + 5 as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                as usize];
        L ^= data.ctx.P[0 as ::core::ffi::c_int as usize];
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(7 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(11 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(12 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(13 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp1 = L & 0xff as BF_word;
        tmp2 = L >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = L >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = L >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        R ^= data.ctx.P[(14 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        R ^= tmp3;
        tmp1 = R & 0xff as BF_word;
        tmp2 = R >> 8 as ::core::ffi::c_int;
        tmp2 &= 0xff as BF_word;
        tmp3 = R >> 16 as ::core::ffi::c_int;
        tmp3 &= 0xff as BF_word;
        tmp4 = R >> 24 as ::core::ffi::c_int;
        tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
        tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
        tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
        tmp3 = tmp3
            .wrapping_add(data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize]);
        tmp3 ^= tmp2;
        L ^= data.ctx.P[(15 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
        tmp3 = tmp3.wrapping_add(tmp1);
        L ^= tmp3;
        tmp4 = R;
        R = L;
        L = tmp4 ^ data.ctx.P[(BF_N + 1 as ::core::ffi::c_int) as usize];
        *ptr.offset(-(2 as ::core::ffi::c_int as isize)) = L;
        *ptr.offset(-(1 as ::core::ffi::c_int as isize)) = R;
        if !(ptr
            < (&raw mut *(&raw mut data.ctx.S as *mut [BF_word; 256])
                .offset(3 as ::core::ffi::c_int as isize) as *mut BF_word)
                .offset(0xff as ::core::ffi::c_int as isize) as *mut BF_word)
        {
            break;
        }
    }
    loop {
        let mut done: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < BF_N + 2 as ::core::ffi::c_int {
            data.ctx.P[i as usize] ^= data.expanded_key[i as usize];
            data.ctx.P[(i + 1 as ::core::ffi::c_int) as usize]
                ^= data.expanded_key[(i + 1 as ::core::ffi::c_int) as usize];
            i += 2 as ::core::ffi::c_int;
        }
        done = 0 as ::core::ffi::c_int;
        loop {
            R = 0 as BF_word;
            L = R;
            ptr = &raw mut data.ctx.P as *mut BF_word;
            loop {
                ptr = ptr.offset(2 as ::core::ffi::c_int as isize);
                L ^= data.ctx.P[0 as ::core::ffi::c_int as usize];
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(7 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(11 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(12 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(13 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(14 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(15 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp4 = R;
                R = L;
                L = tmp4 ^ data.ctx.P[(BF_N + 1 as ::core::ffi::c_int) as usize];
                *ptr.offset(-(2 as ::core::ffi::c_int as isize)) = L;
                *ptr.offset(-(1 as ::core::ffi::c_int as isize)) = R;
                if !(ptr
                    < (&raw mut data.ctx.P as *mut BF_word)
                        .offset((BF_N + 2 as ::core::ffi::c_int) as isize)
                        as *mut BF_word)
                {
                    break;
                }
            }
            ptr = &raw mut *(&raw mut data.ctx.S as *mut [BF_word; 256])
                .offset(0 as ::core::ffi::c_int as isize) as *mut BF_word;
            loop {
                ptr = ptr.offset(2 as ::core::ffi::c_int as isize);
                L ^= data.ctx.P[0 as ::core::ffi::c_int as usize];
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(7 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(11 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(12 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(13 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp1 = L & 0xff as BF_word;
                tmp2 = L >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = L >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = L >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                R
                    ^= data
                        .ctx
                        .P[(14 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                R ^= tmp3;
                tmp1 = R & 0xff as BF_word;
                tmp2 = R >> 8 as ::core::ffi::c_int;
                tmp2 &= 0xff as BF_word;
                tmp3 = R >> 16 as ::core::ffi::c_int;
                tmp3 &= 0xff as BF_word;
                tmp4 = R >> 24 as ::core::ffi::c_int;
                tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
                tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
                tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
                tmp3 = tmp3
                    .wrapping_add(
                        data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                    );
                tmp3 ^= tmp2;
                L
                    ^= data
                        .ctx
                        .P[(15 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as usize];
                tmp3 = tmp3.wrapping_add(tmp1);
                L ^= tmp3;
                tmp4 = R;
                R = L;
                L = tmp4 ^ data.ctx.P[(BF_N + 1 as ::core::ffi::c_int) as usize];
                *ptr.offset(-(2 as ::core::ffi::c_int as isize)) = L;
                *ptr.offset(-(1 as ::core::ffi::c_int as isize)) = R;
                if !(ptr
                    < (&raw mut *(&raw mut data.ctx.S as *mut [BF_word; 256])
                        .offset(3 as ::core::ffi::c_int as isize) as *mut BF_word)
                        .offset(0xff as ::core::ffi::c_int as isize) as *mut BF_word)
                {
                    break;
                }
            }
            if done != 0 {
                break;
            }
            done = 1 as ::core::ffi::c_int;
            tmp1 = data.binary.salt[0 as ::core::ffi::c_int as usize];
            tmp2 = data.binary.salt[1 as ::core::ffi::c_int as usize];
            tmp3 = data.binary.salt[2 as ::core::ffi::c_int as usize];
            tmp4 = data.binary.salt[3 as ::core::ffi::c_int as usize];
            i = 0 as ::core::ffi::c_int;
            while i < BF_N {
                data.ctx.P[i as usize] ^= tmp1;
                data.ctx.P[(i + 1 as ::core::ffi::c_int) as usize] ^= tmp2;
                data.ctx.P[(i + 2 as ::core::ffi::c_int) as usize] ^= tmp3;
                data.ctx.P[(i + 3 as ::core::ffi::c_int) as usize] ^= tmp4;
                i += 4 as ::core::ffi::c_int;
            }
            data.ctx.P[16 as ::core::ffi::c_int as usize] ^= tmp1;
            data.ctx.P[17 as ::core::ffi::c_int as usize] ^= tmp2;
        }
        count = count.wrapping_sub(1);
        if !(count != 0) {
            break;
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        L = BF_magic_w[i as usize];
        R = BF_magic_w[(i + 1 as ::core::ffi::c_int) as usize];
        count = 64 as BF_word;
        loop {
            L ^= data.ctx.P[0 as ::core::ffi::c_int as usize];
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(7 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(11 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(12 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(13 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp1 = L & 0xff as BF_word;
            tmp2 = L >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = L >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = L >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            R
                ^= data
                    .ctx
                    .P[(14 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            R ^= tmp3;
            tmp1 = R & 0xff as BF_word;
            tmp2 = R >> 8 as ::core::ffi::c_int;
            tmp2 &= 0xff as BF_word;
            tmp3 = R >> 16 as ::core::ffi::c_int;
            tmp3 &= 0xff as BF_word;
            tmp4 = R >> 24 as ::core::ffi::c_int;
            tmp1 = data.ctx.S[3 as ::core::ffi::c_int as usize][tmp1 as usize];
            tmp2 = data.ctx.S[2 as ::core::ffi::c_int as usize][tmp2 as usize];
            tmp3 = data.ctx.S[1 as ::core::ffi::c_int as usize][tmp3 as usize];
            tmp3 = tmp3
                .wrapping_add(
                    data.ctx.S[0 as ::core::ffi::c_int as usize][tmp4 as usize],
                );
            tmp3 ^= tmp2;
            L
                ^= data
                    .ctx
                    .P[(15 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize];
            tmp3 = tmp3.wrapping_add(tmp1);
            L ^= tmp3;
            tmp4 = R;
            R = L;
            L = tmp4 ^ data.ctx.P[(BF_N + 1 as ::core::ffi::c_int) as usize];
            count = count.wrapping_sub(1);
            if !(count != 0) {
                break;
            }
        }
        data.binary.output[i as usize] = L;
        data.binary.output[(i + 1 as ::core::ffi::c_int) as usize] = R;
        i += 2 as ::core::ffi::c_int;
    }
    memcpy(
        output as *mut ::core::ffi::c_void,
        setting as *const ::core::ffi::c_void,
        (7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
            as size_t,
    );
    *output
        .offset(
            (7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int) as isize,
        ) = BF_itoa64[(BF_atoi64[(*setting
        .offset(
            (7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int - 0x20 as ::core::ffi::c_int) as usize]
        as ::core::ffi::c_int & 0x30 as ::core::ffi::c_int) as usize]
        as ::core::ffi::c_char;
    BF_swap(&raw mut data.binary.output as *mut BF_word, 6 as ::core::ffi::c_int);
    BF_encode(
        output.offset((7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int) as isize)
            as *mut ::core::ffi::c_char,
        &raw mut data.binary.output as *mut BF_word,
        23 as ::core::ffi::c_int,
    );
    *output
        .offset(
            (7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int
                + 31 as ::core::ffi::c_int) as isize,
        ) = '\0' as i32 as ::core::ffi::c_char;
    return output;
}
unsafe extern "C" fn _crypt_output_magic(
    mut setting: *const ::core::ffi::c_char,
    mut output: *mut ::core::ffi::c_char,
    mut size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block_0: u64;
    if size < 3 as ::core::ffi::c_int {
        current_block_0 = 18088007599891946824;
    } else {
        current_block_0 = 9386390421034826751;
    }
    match current_block_0 {
        9386390421034826751 => {}
        _ => return -(1 as ::core::ffi::c_int),
    }
    *output.offset(0 as ::core::ffi::c_int as isize) = '*' as i32 as ::core::ffi::c_char;
    *output.offset(1 as ::core::ffi::c_int as isize) = '0' as i32 as ::core::ffi::c_char;
    *output.offset(2 as ::core::ffi::c_int as isize) = '\0' as i32
        as ::core::ffi::c_char;
    let mut current_block_5: u64;
    if *setting.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '*' as i32
        && *setting.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32
    {
        current_block_5 = 16658872821858055392;
    } else {
        current_block_5 = 17179679302217393232;
    }
    match current_block_5 {
        16658872821858055392 => {
            *output.offset(1 as ::core::ffi::c_int as isize) = '1' as i32
                as ::core::ffi::c_char;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_crypt_blowfish_rn(
    mut key: *const ::core::ffi::c_char,
    mut setting: *const ::core::ffi::c_char,
    mut output: *mut ::core::ffi::c_char,
    mut size: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut test_key: *const ::core::ffi::c_char = b"8b \xD0\xC1\xD2\xCF\xCC\xD8\0"
        as *const u8 as *const ::core::ffi::c_char;
    let mut test_setting: *const ::core::ffi::c_char = b"$2a$00$abcdefghijklmnopqrstuu\0"
        as *const u8 as *const ::core::ffi::c_char;
    static mut test_hashes: [*const ::core::ffi::c_char; 2] = [
        b"i1D709vfamulimlGcq0qq3UvuUasvEa\0U\0" as *const u8
            as *const ::core::ffi::c_char,
        b"VUrPmXD6q/nVSSp7pNDhCR9071IfIRe\0U\0" as *const u8
            as *const ::core::ffi::c_char,
    ];
    let mut test_hash: *const ::core::ffi::c_char = test_hashes[0 as ::core::ffi::c_int
        as usize];
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut save_errno: ::core::ffi::c_int = 0;
    let mut ok: ::core::ffi::c_int = 0;
    let mut buf: C2RustUnnamed = C2RustUnnamed {
        s: [0; 30],
        o: [0; 63],
    };
    _crypt_output_magic(setting, output, size);
    retval = BF_crypt(key, setting, output, size, 16 as BF_word);
    save_errno = *__errno_location();
    memcpy(
        &raw mut buf.s as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        test_setting as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t,
    );
    let mut current_block_6: u64;
    if !retval.is_null() {
        current_block_6 = 6873731126896040597;
    } else {
        current_block_6 = 17216689946888361452;
    }
    match current_block_6 {
        6873731126896040597 => {
            let mut flags: ::core::ffi::c_uint = flags_by_subtype[(*setting
                .offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_uint)
                .wrapping_sub('a' as i32 as ::core::ffi::c_uint) as usize]
                as ::core::ffi::c_uint;
            test_hash = test_hashes[(flags & 1 as ::core::ffi::c_uint) as usize];
            buf.s[2 as ::core::ffi::c_int as usize] = *setting
                .offset(2 as ::core::ffi::c_int as isize);
        }
        _ => {}
    }
    memset(
        &raw mut buf.o as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0x55 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 63]>() as size_t,
    );
    buf
        .o[(::core::mem::size_of::<[::core::ffi::c_char; 63]>() as usize)
        .wrapping_sub(1 as usize) as usize] = 0 as ::core::ffi::c_char;
    p = BF_crypt(
        test_key,
        &raw mut buf.s as *mut ::core::ffi::c_char,
        &raw mut buf.o as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 63]>() as usize)
            .wrapping_sub((1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
            as ::core::ffi::c_int,
        1 as BF_word,
    );
    ok = (p == &raw mut buf.o as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        && memcmp(
            p as *const ::core::ffi::c_void,
            &raw mut buf.s as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int) as size_t,
        ) == 0
        && memcmp(
            p.offset((7 as ::core::ffi::c_int + 22 as ::core::ffi::c_int) as isize)
                as *const ::core::ffi::c_void,
            test_hash as *const ::core::ffi::c_void,
            (31 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as size_t,
        ) == 0) as ::core::ffi::c_int;
    let mut k: *const ::core::ffi::c_char = b"\xFF\xA334\xFF\xFF\xFF\xA3345\0"
        as *const u8 as *const ::core::ffi::c_char;
    let mut ae: BF_key = [0; 18];
    let mut ai: BF_key = [0; 18];
    let mut ye: BF_key = [0; 18];
    let mut yi: BF_key = [0; 18];
    BF_set_key(
        k,
        &raw mut ae as *mut BF_word,
        &raw mut ai as *mut BF_word,
        2 as ::core::ffi::c_uchar,
    );
    BF_set_key(
        k,
        &raw mut ye as *mut BF_word,
        &raw mut yi as *mut BF_word,
        4 as ::core::ffi::c_uchar,
    );
    ai[0 as ::core::ffi::c_int as usize] ^= 0x10000 as ::core::ffi::c_int as BF_word;
    ok = (ok != 0
        && ai[0 as ::core::ffi::c_int as usize] == 0xdb9c59bc as ::core::ffi::c_uint
        && ye[17 as ::core::ffi::c_int as usize]
            == 0x33343500 as ::core::ffi::c_int as BF_word
        && memcmp(
            &raw mut ae as *mut BF_word as *const ::core::ffi::c_void,
            &raw mut ye as *mut BF_word as *const ::core::ffi::c_void,
            ::core::mem::size_of::<BF_key>() as size_t,
        ) == 0
        && memcmp(
            &raw mut ai as *mut BF_word as *const ::core::ffi::c_void,
            &raw mut yi as *mut BF_word as *const ::core::ffi::c_void,
            ::core::mem::size_of::<BF_key>() as size_t,
        ) == 0) as ::core::ffi::c_int;
    *__errno_location() = save_errno;
    let mut current_block_18: u64;
    if ok != 0 {
        current_block_18 = 8831408221741692167;
    } else {
        current_block_18 = 5143058163439228106;
    }
    match current_block_18 {
        5143058163439228106 => {}
        _ => return retval,
    }
    _crypt_output_magic(setting, output, size);
    *__errno_location() = 22 as ::core::ffi::c_int;
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
