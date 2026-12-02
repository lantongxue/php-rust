extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type size_t = usize;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_crypt_extended_data {
    pub initialized: ::core::ffi::c_int,
    pub saltbits: uint32_t,
    pub old_salt: uint32_t,
    pub en_keysl: [uint32_t; 16],
    pub en_keysr: [uint32_t; 16],
    pub de_keysl: [uint32_t; 16],
    pub de_keysr: [uint32_t; 16],
    pub old_rawkey0: uint32_t,
    pub old_rawkey1: uint32_t,
    pub output: [::core::ffi::c_char; 21],
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const _PASSWORD_EFMT1: ::core::ffi::c_int = '_' as i32;
static mut IP: [uint8_t; 64] = [
    58 as ::core::ffi::c_int as uint8_t,
    50 as ::core::ffi::c_int as uint8_t,
    42 as ::core::ffi::c_int as uint8_t,
    34 as ::core::ffi::c_int as uint8_t,
    26 as ::core::ffi::c_int as uint8_t,
    18 as ::core::ffi::c_int as uint8_t,
    10 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    60 as ::core::ffi::c_int as uint8_t,
    52 as ::core::ffi::c_int as uint8_t,
    44 as ::core::ffi::c_int as uint8_t,
    36 as ::core::ffi::c_int as uint8_t,
    28 as ::core::ffi::c_int as uint8_t,
    20 as ::core::ffi::c_int as uint8_t,
    12 as ::core::ffi::c_int as uint8_t,
    4 as ::core::ffi::c_int as uint8_t,
    62 as ::core::ffi::c_int as uint8_t,
    54 as ::core::ffi::c_int as uint8_t,
    46 as ::core::ffi::c_int as uint8_t,
    38 as ::core::ffi::c_int as uint8_t,
    30 as ::core::ffi::c_int as uint8_t,
    22 as ::core::ffi::c_int as uint8_t,
    14 as ::core::ffi::c_int as uint8_t,
    6 as ::core::ffi::c_int as uint8_t,
    64 as ::core::ffi::c_int as uint8_t,
    56 as ::core::ffi::c_int as uint8_t,
    48 as ::core::ffi::c_int as uint8_t,
    40 as ::core::ffi::c_int as uint8_t,
    32 as ::core::ffi::c_int as uint8_t,
    24 as ::core::ffi::c_int as uint8_t,
    16 as ::core::ffi::c_int as uint8_t,
    8 as ::core::ffi::c_int as uint8_t,
    57 as ::core::ffi::c_int as uint8_t,
    49 as ::core::ffi::c_int as uint8_t,
    41 as ::core::ffi::c_int as uint8_t,
    33 as ::core::ffi::c_int as uint8_t,
    25 as ::core::ffi::c_int as uint8_t,
    17 as ::core::ffi::c_int as uint8_t,
    9 as ::core::ffi::c_int as uint8_t,
    1 as ::core::ffi::c_int as uint8_t,
    59 as ::core::ffi::c_int as uint8_t,
    51 as ::core::ffi::c_int as uint8_t,
    43 as ::core::ffi::c_int as uint8_t,
    35 as ::core::ffi::c_int as uint8_t,
    27 as ::core::ffi::c_int as uint8_t,
    19 as ::core::ffi::c_int as uint8_t,
    11 as ::core::ffi::c_int as uint8_t,
    3 as ::core::ffi::c_int as uint8_t,
    61 as ::core::ffi::c_int as uint8_t,
    53 as ::core::ffi::c_int as uint8_t,
    45 as ::core::ffi::c_int as uint8_t,
    37 as ::core::ffi::c_int as uint8_t,
    29 as ::core::ffi::c_int as uint8_t,
    21 as ::core::ffi::c_int as uint8_t,
    13 as ::core::ffi::c_int as uint8_t,
    5 as ::core::ffi::c_int as uint8_t,
    63 as ::core::ffi::c_int as uint8_t,
    55 as ::core::ffi::c_int as uint8_t,
    47 as ::core::ffi::c_int as uint8_t,
    39 as ::core::ffi::c_int as uint8_t,
    31 as ::core::ffi::c_int as uint8_t,
    23 as ::core::ffi::c_int as uint8_t,
    15 as ::core::ffi::c_int as uint8_t,
    7 as ::core::ffi::c_int as uint8_t,
];
static mut key_perm: [uint8_t; 56] = [
    57 as ::core::ffi::c_int as uint8_t,
    49 as ::core::ffi::c_int as uint8_t,
    41 as ::core::ffi::c_int as uint8_t,
    33 as ::core::ffi::c_int as uint8_t,
    25 as ::core::ffi::c_int as uint8_t,
    17 as ::core::ffi::c_int as uint8_t,
    9 as ::core::ffi::c_int as uint8_t,
    1 as ::core::ffi::c_int as uint8_t,
    58 as ::core::ffi::c_int as uint8_t,
    50 as ::core::ffi::c_int as uint8_t,
    42 as ::core::ffi::c_int as uint8_t,
    34 as ::core::ffi::c_int as uint8_t,
    26 as ::core::ffi::c_int as uint8_t,
    18 as ::core::ffi::c_int as uint8_t,
    10 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    59 as ::core::ffi::c_int as uint8_t,
    51 as ::core::ffi::c_int as uint8_t,
    43 as ::core::ffi::c_int as uint8_t,
    35 as ::core::ffi::c_int as uint8_t,
    27 as ::core::ffi::c_int as uint8_t,
    19 as ::core::ffi::c_int as uint8_t,
    11 as ::core::ffi::c_int as uint8_t,
    3 as ::core::ffi::c_int as uint8_t,
    60 as ::core::ffi::c_int as uint8_t,
    52 as ::core::ffi::c_int as uint8_t,
    44 as ::core::ffi::c_int as uint8_t,
    36 as ::core::ffi::c_int as uint8_t,
    63 as ::core::ffi::c_int as uint8_t,
    55 as ::core::ffi::c_int as uint8_t,
    47 as ::core::ffi::c_int as uint8_t,
    39 as ::core::ffi::c_int as uint8_t,
    31 as ::core::ffi::c_int as uint8_t,
    23 as ::core::ffi::c_int as uint8_t,
    15 as ::core::ffi::c_int as uint8_t,
    7 as ::core::ffi::c_int as uint8_t,
    62 as ::core::ffi::c_int as uint8_t,
    54 as ::core::ffi::c_int as uint8_t,
    46 as ::core::ffi::c_int as uint8_t,
    38 as ::core::ffi::c_int as uint8_t,
    30 as ::core::ffi::c_int as uint8_t,
    22 as ::core::ffi::c_int as uint8_t,
    14 as ::core::ffi::c_int as uint8_t,
    6 as ::core::ffi::c_int as uint8_t,
    61 as ::core::ffi::c_int as uint8_t,
    53 as ::core::ffi::c_int as uint8_t,
    45 as ::core::ffi::c_int as uint8_t,
    37 as ::core::ffi::c_int as uint8_t,
    29 as ::core::ffi::c_int as uint8_t,
    21 as ::core::ffi::c_int as uint8_t,
    13 as ::core::ffi::c_int as uint8_t,
    5 as ::core::ffi::c_int as uint8_t,
    28 as ::core::ffi::c_int as uint8_t,
    20 as ::core::ffi::c_int as uint8_t,
    12 as ::core::ffi::c_int as uint8_t,
    4 as ::core::ffi::c_int as uint8_t,
];
static mut key_shifts: [uint8_t; 16] = [
    1 as ::core::ffi::c_int as uint8_t,
    1 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    1 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    1 as ::core::ffi::c_int as uint8_t,
];
static mut comp_perm: [uint8_t; 48] = [
    14 as ::core::ffi::c_int as uint8_t,
    17 as ::core::ffi::c_int as uint8_t,
    11 as ::core::ffi::c_int as uint8_t,
    24 as ::core::ffi::c_int as uint8_t,
    1 as ::core::ffi::c_int as uint8_t,
    5 as ::core::ffi::c_int as uint8_t,
    3 as ::core::ffi::c_int as uint8_t,
    28 as ::core::ffi::c_int as uint8_t,
    15 as ::core::ffi::c_int as uint8_t,
    6 as ::core::ffi::c_int as uint8_t,
    21 as ::core::ffi::c_int as uint8_t,
    10 as ::core::ffi::c_int as uint8_t,
    23 as ::core::ffi::c_int as uint8_t,
    19 as ::core::ffi::c_int as uint8_t,
    12 as ::core::ffi::c_int as uint8_t,
    4 as ::core::ffi::c_int as uint8_t,
    26 as ::core::ffi::c_int as uint8_t,
    8 as ::core::ffi::c_int as uint8_t,
    16 as ::core::ffi::c_int as uint8_t,
    7 as ::core::ffi::c_int as uint8_t,
    27 as ::core::ffi::c_int as uint8_t,
    20 as ::core::ffi::c_int as uint8_t,
    13 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    41 as ::core::ffi::c_int as uint8_t,
    52 as ::core::ffi::c_int as uint8_t,
    31 as ::core::ffi::c_int as uint8_t,
    37 as ::core::ffi::c_int as uint8_t,
    47 as ::core::ffi::c_int as uint8_t,
    55 as ::core::ffi::c_int as uint8_t,
    30 as ::core::ffi::c_int as uint8_t,
    40 as ::core::ffi::c_int as uint8_t,
    51 as ::core::ffi::c_int as uint8_t,
    45 as ::core::ffi::c_int as uint8_t,
    33 as ::core::ffi::c_int as uint8_t,
    48 as ::core::ffi::c_int as uint8_t,
    44 as ::core::ffi::c_int as uint8_t,
    49 as ::core::ffi::c_int as uint8_t,
    39 as ::core::ffi::c_int as uint8_t,
    56 as ::core::ffi::c_int as uint8_t,
    34 as ::core::ffi::c_int as uint8_t,
    53 as ::core::ffi::c_int as uint8_t,
    46 as ::core::ffi::c_int as uint8_t,
    42 as ::core::ffi::c_int as uint8_t,
    50 as ::core::ffi::c_int as uint8_t,
    36 as ::core::ffi::c_int as uint8_t,
    29 as ::core::ffi::c_int as uint8_t,
    32 as ::core::ffi::c_int as uint8_t,
];
static mut sbox: [[uint8_t; 64]; 8] = [
    [
        14 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
    ],
    [
        15 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
    ],
    [
        10 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
    ],
    [
        7 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
    ],
    [
        2 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
    ],
    [
        12 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
    ],
    [
        4 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
    ],
    [
        13 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
    ],
];
static mut pbox: [uint8_t; 32] = [
    16 as ::core::ffi::c_int as uint8_t,
    7 as ::core::ffi::c_int as uint8_t,
    20 as ::core::ffi::c_int as uint8_t,
    21 as ::core::ffi::c_int as uint8_t,
    29 as ::core::ffi::c_int as uint8_t,
    12 as ::core::ffi::c_int as uint8_t,
    28 as ::core::ffi::c_int as uint8_t,
    17 as ::core::ffi::c_int as uint8_t,
    1 as ::core::ffi::c_int as uint8_t,
    15 as ::core::ffi::c_int as uint8_t,
    23 as ::core::ffi::c_int as uint8_t,
    26 as ::core::ffi::c_int as uint8_t,
    5 as ::core::ffi::c_int as uint8_t,
    18 as ::core::ffi::c_int as uint8_t,
    31 as ::core::ffi::c_int as uint8_t,
    10 as ::core::ffi::c_int as uint8_t,
    2 as ::core::ffi::c_int as uint8_t,
    8 as ::core::ffi::c_int as uint8_t,
    24 as ::core::ffi::c_int as uint8_t,
    14 as ::core::ffi::c_int as uint8_t,
    32 as ::core::ffi::c_int as uint8_t,
    27 as ::core::ffi::c_int as uint8_t,
    3 as ::core::ffi::c_int as uint8_t,
    9 as ::core::ffi::c_int as uint8_t,
    19 as ::core::ffi::c_int as uint8_t,
    13 as ::core::ffi::c_int as uint8_t,
    30 as ::core::ffi::c_int as uint8_t,
    6 as ::core::ffi::c_int as uint8_t,
    22 as ::core::ffi::c_int as uint8_t,
    11 as ::core::ffi::c_int as uint8_t,
    4 as ::core::ffi::c_int as uint8_t,
    25 as ::core::ffi::c_int as uint8_t,
];
static mut bits32: [uint32_t; 32] = [
    0x80000000 as ::core::ffi::c_uint,
    0x40000000 as ::core::ffi::c_int as uint32_t,
    0x20000000 as ::core::ffi::c_int as uint32_t,
    0x10000000 as ::core::ffi::c_int as uint32_t,
    0x8000000 as ::core::ffi::c_int as uint32_t,
    0x4000000 as ::core::ffi::c_int as uint32_t,
    0x2000000 as ::core::ffi::c_int as uint32_t,
    0x1000000 as ::core::ffi::c_int as uint32_t,
    0x800000 as ::core::ffi::c_int as uint32_t,
    0x400000 as ::core::ffi::c_int as uint32_t,
    0x200000 as ::core::ffi::c_int as uint32_t,
    0x100000 as ::core::ffi::c_int as uint32_t,
    0x80000 as ::core::ffi::c_int as uint32_t,
    0x40000 as ::core::ffi::c_int as uint32_t,
    0x20000 as ::core::ffi::c_int as uint32_t,
    0x10000 as ::core::ffi::c_int as uint32_t,
    0x8000 as ::core::ffi::c_int as uint32_t,
    0x4000 as ::core::ffi::c_int as uint32_t,
    0x2000 as ::core::ffi::c_int as uint32_t,
    0x1000 as ::core::ffi::c_int as uint32_t,
    0x800 as ::core::ffi::c_int as uint32_t,
    0x400 as ::core::ffi::c_int as uint32_t,
    0x200 as ::core::ffi::c_int as uint32_t,
    0x100 as ::core::ffi::c_int as uint32_t,
    0x80 as ::core::ffi::c_int as uint32_t,
    0x40 as ::core::ffi::c_int as uint32_t,
    0x20 as ::core::ffi::c_int as uint32_t,
    0x10 as ::core::ffi::c_int as uint32_t,
    0x8 as ::core::ffi::c_int as uint32_t,
    0x4 as ::core::ffi::c_int as uint32_t,
    0x2 as ::core::ffi::c_int as uint32_t,
    0x1 as ::core::ffi::c_int as uint32_t,
];
static mut bits8: [uint8_t; 8] = [
    0x80 as ::core::ffi::c_int as uint8_t,
    0x40 as ::core::ffi::c_int as uint8_t,
    0x20 as ::core::ffi::c_int as uint8_t,
    0x10 as ::core::ffi::c_int as uint8_t,
    0x8 as ::core::ffi::c_int as uint8_t,
    0x4 as ::core::ffi::c_int as uint8_t,
    0x2 as ::core::ffi::c_int as uint8_t,
    0x1 as ::core::ffi::c_int as uint8_t,
];
static mut ascii64: [::core::ffi::c_uchar; 65] = unsafe {
    ::core::mem::transmute::<
        [u8; 65],
        [::core::ffi::c_uchar; 65],
    >(*b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz\0")
};
static mut m_sbox: [[uint8_t; 4096]; 4] = [[0; 4096]; 4];
static mut psbox: [[uint32_t; 256]; 4] = [[0; 256]; 4];
static mut ip_maskl: [[uint32_t; 256]; 8] = [[0; 256]; 8];
static mut ip_maskr: [[uint32_t; 256]; 8] = [[0; 256]; 8];
static mut fp_maskr: [[uint32_t; 256]; 8] = [[0; 256]; 8];
static mut fp_maskl: [[uint32_t; 256]; 8] = [[0; 256]; 8];
static mut key_perm_maskl: [[uint32_t; 128]; 8] = [[0; 128]; 8];
static mut key_perm_maskr: [[uint32_t; 128]; 8] = [[0; 128]; 8];
static mut comp_maskl: [[uint32_t; 128]; 8] = [[0; 128]; 8];
static mut comp_maskr: [[uint32_t; 128]; 8] = [[0; 128]; 8];
#[inline]
unsafe extern "C" fn ascii_to_bin(mut ch: ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut sch: ::core::ffi::c_schar = ch as ::core::ffi::c_schar;
    let mut retval: ::core::ffi::c_int = 0;
    retval = sch as ::core::ffi::c_int - '.' as i32;
    let mut current_block_4: u64;
    if sch as ::core::ffi::c_int >= 'A' as i32 {
        current_block_4 = 12237857397564741460;
    } else {
        current_block_4 = 7502529970979898288;
    }
    match current_block_4 {
        12237857397564741460 => {
            retval = sch as ::core::ffi::c_int - ('A' as i32 - 12 as ::core::ffi::c_int);
            let mut current_block_2: u64;
            if sch as ::core::ffi::c_int >= 'a' as i32 {
                current_block_2 = 14155750587950065367;
            } else {
                current_block_2 = 10680521327981672866;
            }
            match current_block_2 {
                14155750587950065367 => {
                    retval = sch as ::core::ffi::c_int
                        - ('a' as i32 - 38 as ::core::ffi::c_int);
                }
                _ => {}
            }
        }
        _ => {}
    }
    retval &= 0x3f as ::core::ffi::c_int;
    return retval;
}
#[inline]
unsafe extern "C" fn ascii_is_unsafe(mut ch: ::core::ffi::c_char) -> ::core::ffi::c_int {
    return (ch == 0 || ch as ::core::ffi::c_int == '\n' as i32
        || ch as ::core::ffi::c_int == ':' as i32) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn _crypt_extended_init() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut inbit: ::core::ffi::c_int = 0;
    let mut obit: ::core::ffi::c_int = 0;
    let mut p: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut il: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut ir: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut fl: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut fr: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut bits28: *const uint32_t = ::core::ptr::null::<uint32_t>();
    let mut bits24: *const uint32_t = ::core::ptr::null::<uint32_t>();
    let mut inv_key_perm: [uint8_t; 64] = [0; 64];
    let mut inv_comp_perm: [uint8_t; 56] = [0; 56];
    let mut init_perm: [uint8_t; 64] = [0; 64];
    let mut final_perm: [uint8_t; 64] = [0; 64];
    let mut u_sbox: [[uint8_t; 64]; 8] = [[0; 64]; 8];
    let mut un_pbox: [uint8_t; 32] = [0; 32];
    bits28 = (&raw const bits32 as *const uint32_t)
        .offset(4 as ::core::ffi::c_int as isize);
    bits24 = bits28.offset(4 as ::core::ffi::c_int as isize);
    i = 0 as ::core::ffi::c_int;
    while i < 8 as ::core::ffi::c_int {
        j = 0 as ::core::ffi::c_int;
        while j < 64 as ::core::ffi::c_int {
            b = j & 0x20 as ::core::ffi::c_int
                | (j & 1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | j >> 1 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int;
            u_sbox[i as usize][j as usize] = sbox[i as usize][b as usize];
            j += 1;
        }
        i += 1;
    }
    b = 0 as ::core::ffi::c_int;
    while b < 4 as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
        while i < 64 as ::core::ffi::c_int {
            j = 0 as ::core::ffi::c_int;
            while j < 64 as ::core::ffi::c_int {
                m_sbox[b as usize][(i << 6 as ::core::ffi::c_int | j) as usize] = ((u_sbox[(b
                    << 1 as ::core::ffi::c_int) as usize][i as usize]
                    as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | u_sbox[((b << 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                        as usize][j as usize] as ::core::ffi::c_int) as uint8_t;
                j += 1;
            }
            i += 1;
        }
        b += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 64 as ::core::ffi::c_int {
        final_perm[i as usize] = (IP[i as usize] as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as uint8_t;
        init_perm[final_perm[i as usize] as usize] = i as uint8_t;
        inv_key_perm[i as usize] = 255 as uint8_t;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 56 as ::core::ffi::c_int {
        inv_key_perm[(key_perm[i as usize] as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as usize] = i as uint8_t;
        inv_comp_perm[i as usize] = 255 as uint8_t;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 48 as ::core::ffi::c_int {
        inv_comp_perm[(comp_perm[i as usize] as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as usize] = i as uint8_t;
        i += 1;
    }
    k = 0 as ::core::ffi::c_int;
    while k < 8 as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
        while i < 256 as ::core::ffi::c_int {
            il = (&raw mut *(&raw mut ip_maskl as *mut [uint32_t; 256])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *il = 0 as uint32_t;
            ir = (&raw mut *(&raw mut ip_maskr as *mut [uint32_t; 256])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *ir = 0 as uint32_t;
            fl = (&raw mut *(&raw mut fp_maskl as *mut [uint32_t; 256])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *fl = 0 as uint32_t;
            fr = (&raw mut *(&raw mut fp_maskr as *mut [uint32_t; 256])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *fr = 0 as uint32_t;
            j = 0 as ::core::ffi::c_int;
            while j < 8 as ::core::ffi::c_int {
                inbit = 8 as ::core::ffi::c_int * k + j;
                let mut current_block_43: u64;
                if i & bits8[j as usize] as ::core::ffi::c_int != 0 {
                    current_block_43 = 4090602189656566074;
                } else {
                    current_block_43 = 721385680381463314;
                }
                match current_block_43 {
                    4090602189656566074 => {
                        let mut current_block_38: u64;
                        obit = init_perm[inbit as usize] as ::core::ffi::c_int;
                        if obit < 32 as ::core::ffi::c_int {
                            current_block_38 = 3123434771885419771;
                        } else {
                            current_block_38 = 7746103178988627676;
                        }
                        match current_block_38 {
                            7746103178988627676 => {
                                *ir |= bits32[(obit - 32 as ::core::ffi::c_int) as usize];
                            }
                            _ => {
                                *il |= bits32[obit as usize];
                            }
                        }
                        let mut current_block_41: u64;
                        obit = final_perm[inbit as usize] as ::core::ffi::c_int;
                        if obit < 32 as ::core::ffi::c_int {
                            current_block_41 = 10891380440665537214;
                        } else {
                            current_block_41 = 572715077006366937;
                        }
                        match current_block_41 {
                            572715077006366937 => {
                                *fr |= bits32[(obit - 32 as ::core::ffi::c_int) as usize];
                            }
                            _ => {
                                *fl |= bits32[obit as usize];
                            }
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < 128 as ::core::ffi::c_int {
            il = (&raw mut *(&raw mut key_perm_maskl as *mut [uint32_t; 128])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *il = 0 as uint32_t;
            ir = (&raw mut *(&raw mut key_perm_maskr as *mut [uint32_t; 128])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *ir = 0 as uint32_t;
            let mut current_block_56: u64;
            j = 0 as ::core::ffi::c_int;
            while j < 7 as ::core::ffi::c_int {
                inbit = 8 as ::core::ffi::c_int * k + j;
                if i
                    & bits8[(j + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    != 0
                {
                    current_block_56 = 5892776923941496671;
                } else {
                    current_block_56 = 14945149239039849694;
                }
                match current_block_56 {
                    5892776923941496671 => {
                        obit = inv_key_perm[inbit as usize] as ::core::ffi::c_int;
                        if obit == 255 as ::core::ffi::c_int {
                            current_block_56 = 14945149239039849694;
                        } else {
                            current_block_56 = 2290177392965769716;
                        }
                        match current_block_56 {
                            14945149239039849694 => {}
                            _ => {
                                let mut current_block_55: u64;
                                if obit < 28 as ::core::ffi::c_int {
                                    current_block_55 = 13281731871476506071;
                                } else {
                                    current_block_55 = 7018308795614528254;
                                }
                                match current_block_55 {
                                    7018308795614528254 => {
                                        *ir
                                            |= *bits28
                                                .offset((obit - 28 as ::core::ffi::c_int) as isize);
                                    }
                                    _ => {
                                        *il |= *bits28.offset(obit as isize);
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            il = (&raw mut *(&raw mut comp_maskl as *mut [uint32_t; 128])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *il = 0 as uint32_t;
            ir = (&raw mut *(&raw mut comp_maskr as *mut [uint32_t; 128])
                .offset(k as isize) as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *ir = 0 as uint32_t;
            let mut current_block_64: u64;
            j = 0 as ::core::ffi::c_int;
            while j < 7 as ::core::ffi::c_int {
                inbit = 7 as ::core::ffi::c_int * k + j;
                if i
                    & bits8[(j + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    != 0
                {
                    current_block_64 = 1623252117315916725;
                } else {
                    current_block_64 = 11441799814184323368;
                }
                match current_block_64 {
                    1623252117315916725 => {
                        obit = inv_comp_perm[inbit as usize] as ::core::ffi::c_int;
                        if obit == 255 as ::core::ffi::c_int {
                            current_block_64 = 11441799814184323368;
                        } else {
                            current_block_64 = 15594603006322722090;
                        }
                        match current_block_64 {
                            11441799814184323368 => {}
                            _ => {
                                let mut current_block_63: u64;
                                if obit < 24 as ::core::ffi::c_int {
                                    current_block_63 = 14001958660280927786;
                                } else {
                                    current_block_63 = 9437013279121998969;
                                }
                                match current_block_63 {
                                    9437013279121998969 => {
                                        *ir
                                            |= *bits24
                                                .offset((obit - 24 as ::core::ffi::c_int) as isize);
                                    }
                                    _ => {
                                        *il |= *bits24.offset(obit as isize);
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            i += 1;
        }
        k += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 32 as ::core::ffi::c_int {
        un_pbox[(pbox[i as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
            as usize] = i as uint8_t;
        i += 1;
    }
    b = 0 as ::core::ffi::c_int;
    while b < 4 as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
        while i < 256 as ::core::ffi::c_int {
            p = (&raw mut *(&raw mut psbox as *mut [uint32_t; 256]).offset(b as isize)
                as *mut uint32_t)
                .offset(i as isize) as *mut uint32_t;
            *p = 0 as uint32_t;
            j = 0 as ::core::ffi::c_int;
            while j < 8 as ::core::ffi::c_int {
                let mut current_block_77: u64;
                if i & bits8[j as usize] as ::core::ffi::c_int != 0 {
                    current_block_77 = 7318352876044315808;
                } else {
                    current_block_77 = 851619935621435220;
                }
                match current_block_77 {
                    7318352876044315808 => {
                        *p
                            |= bits32[un_pbox[(8 as ::core::ffi::c_int * b + j) as usize]
                                as usize];
                    }
                    _ => {}
                }
                j += 1;
            }
            i += 1;
        }
        b += 1;
    }
}
unsafe extern "C" fn des_init_local(mut data: *mut php_crypt_extended_data) {
    (*data).old_rawkey1 = 0 as uint32_t;
    (*data).old_rawkey0 = (*data).old_rawkey1;
    (*data).saltbits = 0 as uint32_t;
    (*data).old_salt = 0 as uint32_t;
    (*data).initialized = 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn setup_salt(
    mut salt: uint32_t,
    mut data: *mut php_crypt_extended_data,
) {
    let mut obit: uint32_t = 0;
    let mut saltbit: uint32_t = 0;
    let mut saltbits: uint32_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut current_block_0: u64;
    if salt == (*data).old_salt {
        current_block_0 = 11174649648027449784;
    } else {
        current_block_0 = 12237857397564741460;
    }
    match current_block_0 {
        12237857397564741460 => {}
        _ => return,
    }
    (*data).old_salt = salt;
    saltbits = 0 as uint32_t;
    saltbit = 1 as uint32_t;
    obit = 0x800000 as uint32_t;
    i = 0 as ::core::ffi::c_int;
    while i < 24 as ::core::ffi::c_int {
        let mut current_block_7: u64;
        if salt & saltbit != 0 {
            current_block_7 = 2473556513754201174;
        } else {
            current_block_7 = 7351195479953500246;
        }
        match current_block_7 {
            2473556513754201174 => {
                saltbits |= obit;
            }
            _ => {}
        }
        saltbit <<= 1 as ::core::ffi::c_int;
        obit >>= 1 as ::core::ffi::c_int;
        i += 1;
    }
    (*data).saltbits = saltbits;
}
unsafe extern "C" fn des_setkey(
    mut key: *const ::core::ffi::c_char,
    mut data: *mut php_crypt_extended_data,
) -> ::core::ffi::c_int {
    let mut k0: uint32_t = 0;
    let mut k1: uint32_t = 0;
    let mut rawkey0: uint32_t = 0;
    let mut rawkey1: uint32_t = 0;
    let mut shifts: ::core::ffi::c_int = 0;
    let mut round: ::core::ffi::c_int = 0;
    rawkey0 = *key.offset(3 as ::core::ffi::c_int as isize) as uint8_t as uint32_t
        | (*key.offset(2 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 8 as ::core::ffi::c_int
        | (*key.offset(1 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 16 as ::core::ffi::c_int
        | (*key.offset(0 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 24 as ::core::ffi::c_int;
    rawkey1 = *key.offset(7 as ::core::ffi::c_int as isize) as uint8_t as uint32_t
        | (*key.offset(6 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 8 as ::core::ffi::c_int
        | (*key.offset(5 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 16 as ::core::ffi::c_int
        | (*key.offset(4 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 24 as ::core::ffi::c_int;
    let mut current_block_3: u64;
    if rawkey0 | rawkey1 != 0 && rawkey0 == (*data).old_rawkey0
        && rawkey1 == (*data).old_rawkey1
    {
        current_block_3 = 8258075665625361029;
    } else {
        current_block_3 = 16658872821858055392;
    }
    match current_block_3 {
        16658872821858055392 => {}
        _ => return 0 as ::core::ffi::c_int,
    }
    (*data).old_rawkey0 = rawkey0;
    (*data).old_rawkey1 = rawkey1;
    k0 = key_perm_maskl[0 as ::core::ffi::c_int
        as usize][(rawkey0 >> 25 as ::core::ffi::c_int) as usize]
        | key_perm_maskl[1 as ::core::ffi::c_int
            as usize][(rawkey0 >> 17 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskl[2 as ::core::ffi::c_int
            as usize][(rawkey0 >> 9 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskl[3 as ::core::ffi::c_int
            as usize][(rawkey0 >> 1 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskl[4 as ::core::ffi::c_int
            as usize][(rawkey1 >> 25 as ::core::ffi::c_int) as usize]
        | key_perm_maskl[5 as ::core::ffi::c_int
            as usize][(rawkey1 >> 17 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskl[6 as ::core::ffi::c_int
            as usize][(rawkey1 >> 9 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskl[7 as ::core::ffi::c_int
            as usize][(rawkey1 >> 1 as ::core::ffi::c_int & 0x7f as uint32_t) as usize];
    k1 = key_perm_maskr[0 as ::core::ffi::c_int
        as usize][(rawkey0 >> 25 as ::core::ffi::c_int) as usize]
        | key_perm_maskr[1 as ::core::ffi::c_int
            as usize][(rawkey0 >> 17 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskr[2 as ::core::ffi::c_int
            as usize][(rawkey0 >> 9 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskr[3 as ::core::ffi::c_int
            as usize][(rawkey0 >> 1 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskr[4 as ::core::ffi::c_int
            as usize][(rawkey1 >> 25 as ::core::ffi::c_int) as usize]
        | key_perm_maskr[5 as ::core::ffi::c_int
            as usize][(rawkey1 >> 17 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskr[6 as ::core::ffi::c_int
            as usize][(rawkey1 >> 9 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
        | key_perm_maskr[7 as ::core::ffi::c_int
            as usize][(rawkey1 >> 1 as ::core::ffi::c_int & 0x7f as uint32_t) as usize];
    shifts = 0 as ::core::ffi::c_int;
    round = 0 as ::core::ffi::c_int;
    while round < 16 as ::core::ffi::c_int {
        let mut t0: uint32_t = 0;
        let mut t1: uint32_t = 0;
        shifts += key_shifts[round as usize] as ::core::ffi::c_int;
        t0 = k0 << shifts | k0 >> 28 as ::core::ffi::c_int - shifts;
        t1 = k1 << shifts | k1 >> 28 as ::core::ffi::c_int - shifts;
        (*data).en_keysl[round as usize] = comp_maskl[0 as ::core::ffi::c_int
            as usize][(t0 >> 21 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskl[1 as ::core::ffi::c_int
                as usize][(t0 >> 14 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskl[2 as ::core::ffi::c_int
                as usize][(t0 >> 7 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskl[3 as ::core::ffi::c_int
                as usize][(t0 & 0x7f as uint32_t) as usize]
            | comp_maskl[4 as ::core::ffi::c_int
                as usize][(t1 >> 21 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskl[5 as ::core::ffi::c_int
                as usize][(t1 >> 14 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskl[6 as ::core::ffi::c_int
                as usize][(t1 >> 7 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskl[7 as ::core::ffi::c_int
                as usize][(t1 & 0x7f as uint32_t) as usize];
        (*data).de_keysl[(15 as ::core::ffi::c_int - round) as usize] = (*data)
            .en_keysl[round as usize];
        (*data).en_keysr[round as usize] = comp_maskr[0 as ::core::ffi::c_int
            as usize][(t0 >> 21 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskr[1 as ::core::ffi::c_int
                as usize][(t0 >> 14 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskr[2 as ::core::ffi::c_int
                as usize][(t0 >> 7 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskr[3 as ::core::ffi::c_int
                as usize][(t0 & 0x7f as uint32_t) as usize]
            | comp_maskr[4 as ::core::ffi::c_int
                as usize][(t1 >> 21 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskr[5 as ::core::ffi::c_int
                as usize][(t1 >> 14 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskr[6 as ::core::ffi::c_int
                as usize][(t1 >> 7 as ::core::ffi::c_int & 0x7f as uint32_t) as usize]
            | comp_maskr[7 as ::core::ffi::c_int
                as usize][(t1 & 0x7f as uint32_t) as usize];
        (*data).de_keysr[(15 as ::core::ffi::c_int - round) as usize] = (*data)
            .en_keysr[round as usize];
        round += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn do_des(
    mut l_in: uint32_t,
    mut r_in: uint32_t,
    mut l_out: *mut uint32_t,
    mut r_out: *mut uint32_t,
    mut count: ::core::ffi::c_int,
    mut data: *mut php_crypt_extended_data,
) -> ::core::ffi::c_int {
    let mut l: uint32_t = 0;
    let mut r: uint32_t = 0;
    let mut kl: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut kr: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut kl1: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut kr1: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut f: uint32_t = 0;
    let mut r48l: uint32_t = 0;
    let mut r48r: uint32_t = 0;
    let mut saltbits: uint32_t = 0;
    let mut round: ::core::ffi::c_int = 0;
    let mut current_block_9: u64;
    if count == 0 as ::core::ffi::c_int {
        current_block_9 = 16668937799742929182;
    } else {
        current_block_9 = 12237857397564741460;
    }
    match current_block_9 {
        16668937799742929182 => return 1 as ::core::ffi::c_int,
        _ => {
            let mut current_block_8: u64;
            if count > 0 as ::core::ffi::c_int {
                current_block_8 = 12517898123489920830;
            } else {
                current_block_8 = 12675440807659640239;
            }
            match current_block_8 {
                12675440807659640239 => {
                    count = -count;
                    kl1 = &raw mut (*data).de_keysl as *mut uint32_t;
                    kr1 = &raw mut (*data).de_keysr as *mut uint32_t;
                }
                _ => {
                    kl1 = &raw mut (*data).en_keysl as *mut uint32_t;
                    kr1 = &raw mut (*data).en_keysr as *mut uint32_t;
                }
            }
        }
    }
    l = ip_maskl[0 as ::core::ffi::c_int
        as usize][(l_in >> 24 as ::core::ffi::c_int) as usize]
        | ip_maskl[1 as ::core::ffi::c_int
            as usize][(l_in >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskl[2 as ::core::ffi::c_int
            as usize][(l_in >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskl[3 as ::core::ffi::c_int as usize][(l_in & 0xff as uint32_t) as usize]
        | ip_maskl[4 as ::core::ffi::c_int
            as usize][(r_in >> 24 as ::core::ffi::c_int) as usize]
        | ip_maskl[5 as ::core::ffi::c_int
            as usize][(r_in >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskl[6 as ::core::ffi::c_int
            as usize][(r_in >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskl[7 as ::core::ffi::c_int as usize][(r_in & 0xff as uint32_t) as usize];
    r = ip_maskr[0 as ::core::ffi::c_int
        as usize][(l_in >> 24 as ::core::ffi::c_int) as usize]
        | ip_maskr[1 as ::core::ffi::c_int
            as usize][(l_in >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskr[2 as ::core::ffi::c_int
            as usize][(l_in >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskr[3 as ::core::ffi::c_int as usize][(l_in & 0xff as uint32_t) as usize]
        | ip_maskr[4 as ::core::ffi::c_int
            as usize][(r_in >> 24 as ::core::ffi::c_int) as usize]
        | ip_maskr[5 as ::core::ffi::c_int
            as usize][(r_in >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskr[6 as ::core::ffi::c_int
            as usize][(r_in >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | ip_maskr[7 as ::core::ffi::c_int as usize][(r_in & 0xff as uint32_t) as usize];
    saltbits = (*data).saltbits;
    loop {
        let fresh14 = count;
        count = count - 1;
        if !(fresh14 != 0) {
            break;
        }
        kl = kl1;
        kr = kr1;
        round = 16 as ::core::ffi::c_int;
        loop {
            let fresh15 = round;
            round = round - 1;
            if !(fresh15 != 0) {
                break;
            }
            r48l = (r & 0x1 as uint32_t) << 23 as ::core::ffi::c_int
                | (r & 0xf8000000 as uint32_t) >> 9 as ::core::ffi::c_int
                | (r & 0x1f800000 as uint32_t) >> 11 as ::core::ffi::c_int
                | (r & 0x1f80000 as uint32_t) >> 13 as ::core::ffi::c_int
                | (r & 0x1f8000 as uint32_t) >> 15 as ::core::ffi::c_int;
            r48r = (r & 0x1f800 as uint32_t) << 7 as ::core::ffi::c_int
                | (r & 0x1f80 as uint32_t) << 5 as ::core::ffi::c_int
                | (r & 0x1f8 as uint32_t) << 3 as ::core::ffi::c_int
                | (r & 0x1f as uint32_t) << 1 as ::core::ffi::c_int
                | (r & 0x80000000 as uint32_t) >> 31 as ::core::ffi::c_int;
            f = (r48l ^ r48r) & saltbits;
            let fresh16 = kl;
            kl = kl.offset(1);
            r48l ^= f ^ *fresh16;
            let fresh17 = kr;
            kr = kr.offset(1);
            r48r ^= f ^ *fresh17;
            f = psbox[0 as ::core::ffi::c_int
                as usize][m_sbox[0 as ::core::ffi::c_int
                as usize][(r48l >> 12 as ::core::ffi::c_int) as usize] as usize]
                | psbox[1 as ::core::ffi::c_int
                    as usize][m_sbox[1 as ::core::ffi::c_int
                    as usize][(r48l & 0xfff as uint32_t) as usize] as usize]
                | psbox[2 as ::core::ffi::c_int
                    as usize][m_sbox[2 as ::core::ffi::c_int
                    as usize][(r48r >> 12 as ::core::ffi::c_int) as usize] as usize]
                | psbox[3 as ::core::ffi::c_int
                    as usize][m_sbox[3 as ::core::ffi::c_int
                    as usize][(r48r & 0xfff as uint32_t) as usize] as usize];
            f ^= l;
            l = r;
            r = f;
        }
        r = l;
        l = f;
    }
    *l_out = fp_maskl[0 as ::core::ffi::c_int
        as usize][(l >> 24 as ::core::ffi::c_int) as usize]
        | fp_maskl[1 as ::core::ffi::c_int
            as usize][(l >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskl[2 as ::core::ffi::c_int
            as usize][(l >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskl[3 as ::core::ffi::c_int as usize][(l & 0xff as uint32_t) as usize]
        | fp_maskl[4 as ::core::ffi::c_int
            as usize][(r >> 24 as ::core::ffi::c_int) as usize]
        | fp_maskl[5 as ::core::ffi::c_int
            as usize][(r >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskl[6 as ::core::ffi::c_int
            as usize][(r >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskl[7 as ::core::ffi::c_int as usize][(r & 0xff as uint32_t) as usize];
    *r_out = fp_maskr[0 as ::core::ffi::c_int
        as usize][(l >> 24 as ::core::ffi::c_int) as usize]
        | fp_maskr[1 as ::core::ffi::c_int
            as usize][(l >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskr[2 as ::core::ffi::c_int
            as usize][(l >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskr[3 as ::core::ffi::c_int as usize][(l & 0xff as uint32_t) as usize]
        | fp_maskr[4 as ::core::ffi::c_int
            as usize][(r >> 24 as ::core::ffi::c_int) as usize]
        | fp_maskr[5 as ::core::ffi::c_int
            as usize][(r >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskr[6 as ::core::ffi::c_int
            as usize][(r >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
        | fp_maskr[7 as ::core::ffi::c_int as usize][(r & 0xff as uint32_t) as usize];
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn des_cipher(
    mut in_0: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_char,
    mut salt: uint32_t,
    mut count: ::core::ffi::c_int,
    mut data: *mut php_crypt_extended_data,
) -> ::core::ffi::c_int {
    let mut l_out: uint32_t = 0 as uint32_t;
    let mut r_out: uint32_t = 0 as uint32_t;
    let mut rawl: uint32_t = 0;
    let mut rawr: uint32_t = 0;
    let mut retval: ::core::ffi::c_int = 0;
    setup_salt(salt, data);
    rawl = *in_0.offset(3 as ::core::ffi::c_int as isize) as uint8_t as uint32_t
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 8 as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 16 as ::core::ffi::c_int
        | (*in_0.offset(0 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 24 as ::core::ffi::c_int;
    rawr = *in_0.offset(7 as ::core::ffi::c_int as isize) as uint8_t as uint32_t
        | (*in_0.offset(6 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 8 as ::core::ffi::c_int
        | (*in_0.offset(5 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 16 as ::core::ffi::c_int
        | (*in_0.offset(4 as ::core::ffi::c_int as isize) as uint8_t as uint32_t)
            << 24 as ::core::ffi::c_int;
    retval = do_des(rawl, rawr, &raw mut l_out, &raw mut r_out, count, data);
    *out.offset(0 as ::core::ffi::c_int as isize) = (l_out >> 24 as ::core::ffi::c_int)
        as ::core::ffi::c_char;
    *out.offset(1 as ::core::ffi::c_int as isize) = (l_out >> 16 as ::core::ffi::c_int)
        as ::core::ffi::c_char;
    *out.offset(2 as ::core::ffi::c_int as isize) = (l_out >> 8 as ::core::ffi::c_int)
        as ::core::ffi::c_char;
    *out.offset(3 as ::core::ffi::c_int as isize) = l_out as ::core::ffi::c_char;
    *out.offset(4 as ::core::ffi::c_int as isize) = (r_out >> 24 as ::core::ffi::c_int)
        as ::core::ffi::c_char;
    *out.offset(5 as ::core::ffi::c_int as isize) = (r_out >> 16 as ::core::ffi::c_int)
        as ::core::ffi::c_char;
    *out.offset(6 as ::core::ffi::c_int as isize) = (r_out >> 8 as ::core::ffi::c_int)
        as ::core::ffi::c_char;
    *out.offset(7 as ::core::ffi::c_int as isize) = r_out as ::core::ffi::c_char;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn _crypt_extended_r(
    mut key: *const ::core::ffi::c_uchar,
    mut setting: *const ::core::ffi::c_char,
    mut data: *mut php_crypt_extended_data,
) -> *mut ::core::ffi::c_char {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: uint32_t = 0;
    let mut salt: uint32_t = 0;
    let mut l: uint32_t = 0;
    let mut r0: uint32_t = 0;
    let mut r1: uint32_t = 0;
    let mut keybuf: [uint32_t; 2] = [0; 2];
    let mut p: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut q: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut current_block_0: u64;
    if (*data).initialized == 0 {
        current_block_0 = 16668937799742929182;
    } else {
        current_block_0 = 8258075665625361029;
    }
    match current_block_0 {
        16668937799742929182 => {
            des_init_local(data);
        }
        _ => {}
    }
    q = &raw mut keybuf as *mut uint32_t as *mut uint8_t;
    while (q.offset_from(&raw mut keybuf as *mut uint32_t as *mut uint8_t)
        as ::core::ffi::c_long as size_t)
        < ::core::mem::size_of::<[uint32_t; 2]>() as usize
    {
        let fresh0 = q;
        q = q.offset(1);
        *fresh0 = ((*key as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t;
        let mut current_block_4: u64;
        if *key != 0 {
            current_block_4 = 820271813250567934;
        } else {
            current_block_4 = 6873731126896040597;
        }
        match current_block_4 {
            820271813250567934 => {
                key = key.offset(1);
            }
            _ => {}
        }
    }
    let mut current_block_8: u64;
    if des_setkey(&raw mut keybuf as *mut uint32_t as *mut ::core::ffi::c_char, data)
        != 0
    {
        current_block_8 = 6937071982253665452;
    } else {
        current_block_8 = 17216689946888361452;
    }
    match current_block_8 {
        17216689946888361452 => {}
        _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
    }
    let mut current_block_44: u64;
    if *setting as ::core::ffi::c_int == _PASSWORD_EFMT1 {
        current_block_44 = 3276175668257526147;
    } else {
        current_block_44 = 13183875560443969876;
    }
    match current_block_44 {
        13183875560443969876 => {
            count = 25 as uint32_t;
            let mut current_block_38: u64;
            if ascii_is_unsafe(*setting.offset(0 as ::core::ffi::c_int as isize)) != 0
                || ascii_is_unsafe(*setting.offset(1 as ::core::ffi::c_int as isize))
                    != 0
            {
                current_block_38 = 18377268871191777778;
            } else {
                current_block_38 = 17500079516916021833;
            }
            match current_block_38 {
                17500079516916021833 => {}
                _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
            }
            salt = (ascii_to_bin(*setting.offset(1 as ::core::ffi::c_int as isize))
                << 6 as ::core::ffi::c_int
                | ascii_to_bin(*setting.offset(0 as ::core::ffi::c_int as isize)))
                as uint32_t;
            (*data).output[0 as ::core::ffi::c_int as usize] = *setting
                .offset(0 as ::core::ffi::c_int as isize);
            (*data).output[1 as ::core::ffi::c_int as usize] = *setting
                .offset(1 as ::core::ffi::c_int as isize);
            p = (&raw mut (*data).output as *mut ::core::ffi::c_char as *mut uint8_t)
                .offset(2 as ::core::ffi::c_int as isize);
        }
        _ => {
            i = 1 as ::core::ffi::c_int;
            count = 0 as uint32_t;
            while i < 5 as ::core::ffi::c_int {
                let mut value: ::core::ffi::c_int = ascii_to_bin(
                    *setting.offset(i as isize),
                );
                let mut current_block_11: u64;
                if ascii64[value as usize] as ::core::ffi::c_int
                    != *setting.offset(i as isize) as ::core::ffi::c_int
                {
                    current_block_11 = 5399440093318478209;
                } else {
                    current_block_11 = 2979737022853876585;
                }
                match current_block_11 {
                    2979737022853876585 => {}
                    _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
                }
                count
                    |= (value << (i - 1 as ::core::ffi::c_int) * 6 as ::core::ffi::c_int)
                        as uint32_t;
                i += 1;
            }
            let mut current_block_16: u64;
            if count == 0 {
                current_block_16 = 9606288038608642794;
            } else {
                current_block_16 = 1054647088692577877;
            }
            match current_block_16 {
                1054647088692577877 => {}
                _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
            }
            i = 5 as ::core::ffi::c_int;
            salt = 0 as uint32_t;
            while i < 9 as ::core::ffi::c_int {
                let mut value_0: ::core::ffi::c_int = ascii_to_bin(
                    *setting.offset(i as isize),
                );
                let mut current_block_19: u64;
                if ascii64[value_0 as usize] as ::core::ffi::c_int
                    != *setting.offset(i as isize) as ::core::ffi::c_int
                {
                    current_block_19 = 2370887241019905314;
                } else {
                    current_block_19 = 12124785117276362961;
                }
                match current_block_19 {
                    12124785117276362961 => {}
                    _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
                }
                salt
                    |= (value_0
                        << (i - 5 as ::core::ffi::c_int) * 6 as ::core::ffi::c_int)
                        as uint32_t;
                i += 1;
            }
            while *key != 0 {
                let mut current_block_24: u64;
                if des_cipher(
                    &raw mut keybuf as *mut uint32_t as *mut ::core::ffi::c_char,
                    &raw mut keybuf as *mut uint32_t as *mut ::core::ffi::c_char,
                    0 as uint32_t,
                    1 as ::core::ffi::c_int,
                    data,
                ) != 0
                {
                    current_block_24 = 14401909646449704462;
                } else {
                    current_block_24 = 11298138898191919651;
                }
                match current_block_24 {
                    11298138898191919651 => {}
                    _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
                }
                q = &raw mut keybuf as *mut uint32_t as *mut uint8_t;
                while (q.offset_from(&raw mut keybuf as *mut uint32_t as *mut uint8_t)
                    as ::core::ffi::c_long as size_t)
                    < ::core::mem::size_of::<[uint32_t; 2]>() as usize
                    && *key as ::core::ffi::c_int != 0
                {
                    let fresh1 = key;
                    key = key.offset(1);
                    let fresh2 = q;
                    q = q.offset(1);
                    *fresh2 = (*fresh2 as ::core::ffi::c_int
                        ^ (*fresh1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        as uint8_t;
                }
                let mut current_block_29: u64;
                if des_setkey(
                    &raw mut keybuf as *mut uint32_t as *mut ::core::ffi::c_char,
                    data,
                ) != 0
                {
                    current_block_29 = 11057878835866523405;
                } else {
                    current_block_29 = 14763689060501151050;
                }
                match current_block_29 {
                    14763689060501151050 => {}
                    _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
                }
            }
            memcpy(
                &raw mut (*data).output as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                setting as *const ::core::ffi::c_void,
                9 as size_t,
            );
            (*data).output[9 as ::core::ffi::c_int as usize] = '\0' as i32
                as ::core::ffi::c_char;
            p = (&raw mut (*data).output as *mut ::core::ffi::c_char as *mut uint8_t)
                .offset(9 as ::core::ffi::c_int as isize);
        }
    }
    setup_salt(salt, data);
    let mut current_block_47: u64;
    if do_des(
        0 as uint32_t,
        0 as uint32_t,
        &raw mut r0,
        &raw mut r1,
        count as ::core::ffi::c_int,
        data,
    ) != 0
    {
        current_block_47 = 5529461102203738653;
    } else {
        current_block_47 = 7746103178988627676;
    }
    match current_block_47 {
        7746103178988627676 => {}
        _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
    }
    l = r0 >> 8 as ::core::ffi::c_int;
    let fresh3 = p;
    p = p.offset(1);
    *fresh3 = ascii64[(l >> 18 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh4 = p;
    p = p.offset(1);
    *fresh4 = ascii64[(l >> 12 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh5 = p;
    p = p.offset(1);
    *fresh5 = ascii64[(l >> 6 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh6 = p;
    p = p.offset(1);
    *fresh6 = ascii64[(l & 0x3f as uint32_t) as usize] as uint8_t;
    l = r0 << 16 as ::core::ffi::c_int
        | r1 >> 16 as ::core::ffi::c_int & 0xffff as uint32_t;
    let fresh7 = p;
    p = p.offset(1);
    *fresh7 = ascii64[(l >> 18 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh8 = p;
    p = p.offset(1);
    *fresh8 = ascii64[(l >> 12 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh9 = p;
    p = p.offset(1);
    *fresh9 = ascii64[(l >> 6 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh10 = p;
    p = p.offset(1);
    *fresh10 = ascii64[(l & 0x3f as uint32_t) as usize] as uint8_t;
    l = r1 << 2 as ::core::ffi::c_int;
    let fresh11 = p;
    p = p.offset(1);
    *fresh11 = ascii64[(l >> 12 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh12 = p;
    p = p.offset(1);
    *fresh12 = ascii64[(l >> 6 as ::core::ffi::c_int & 0x3f as uint32_t) as usize]
        as uint8_t;
    let fresh13 = p;
    p = p.offset(1);
    *fresh13 = ascii64[(l & 0x3f as uint32_t) as usize] as uint8_t;
    *p = 0 as uint8_t;
    return &raw mut (*data).output as *mut ::core::ffi::c_char;
}
