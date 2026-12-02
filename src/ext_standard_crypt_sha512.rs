extern "C" {
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn explicit_bzero(__s: *mut ::core::ffi::c_void, __n: size_t);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn __php_stpncpy(
        dst: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __uint64_t = u64;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sha512_ctx {
    pub H: [uint64_t; 8],
    pub total: [uint64_t; 2],
    pub buflen: uint64_t,
    pub buffer: [::core::ffi::c_char; 256],
}
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
static mut fillbuf: [::core::ffi::c_uchar; 128] = [
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];
static mut K: [uint64_t; 80] = [
    0x428a2f98d728ae22 as ::core::ffi::c_ulong,
    0x7137449123ef65cd as ::core::ffi::c_ulong,
    0xb5c0fbcfec4d3b2f as ::core::ffi::c_ulong,
    0xe9b5dba58189dbbc as ::core::ffi::c_ulong,
    0x3956c25bf348b538 as ::core::ffi::c_ulong,
    0x59f111f1b605d019 as ::core::ffi::c_ulong,
    0x923f82a4af194f9b as ::core::ffi::c_ulong,
    0xab1c5ed5da6d8118 as ::core::ffi::c_ulong,
    0xd807aa98a3030242 as ::core::ffi::c_ulong,
    0x12835b0145706fbe as ::core::ffi::c_ulong,
    0x243185be4ee4b28c as ::core::ffi::c_ulong,
    0x550c7dc3d5ffb4e2 as ::core::ffi::c_ulong,
    0x72be5d74f27b896f as ::core::ffi::c_ulong,
    0x80deb1fe3b1696b1 as ::core::ffi::c_ulong,
    0x9bdc06a725c71235 as ::core::ffi::c_ulong,
    0xc19bf174cf692694 as ::core::ffi::c_ulong,
    0xe49b69c19ef14ad2 as ::core::ffi::c_ulong,
    0xefbe4786384f25e3 as ::core::ffi::c_ulong,
    0xfc19dc68b8cd5b5 as ::core::ffi::c_ulong,
    0x240ca1cc77ac9c65 as ::core::ffi::c_ulong,
    0x2de92c6f592b0275 as ::core::ffi::c_ulong,
    0x4a7484aa6ea6e483 as ::core::ffi::c_ulong,
    0x5cb0a9dcbd41fbd4 as ::core::ffi::c_ulong,
    0x76f988da831153b5 as ::core::ffi::c_ulong,
    0x983e5152ee66dfab as ::core::ffi::c_ulong,
    0xa831c66d2db43210 as ::core::ffi::c_ulong,
    0xb00327c898fb213f as ::core::ffi::c_ulong,
    0xbf597fc7beef0ee4 as ::core::ffi::c_ulong,
    0xc6e00bf33da88fc2 as ::core::ffi::c_ulong,
    0xd5a79147930aa725 as ::core::ffi::c_ulong,
    0x6ca6351e003826f as ::core::ffi::c_ulong,
    0x142929670a0e6e70 as ::core::ffi::c_ulong,
    0x27b70a8546d22ffc as ::core::ffi::c_ulong,
    0x2e1b21385c26c926 as ::core::ffi::c_ulong,
    0x4d2c6dfc5ac42aed as ::core::ffi::c_ulong,
    0x53380d139d95b3df as ::core::ffi::c_ulong,
    0x650a73548baf63de as ::core::ffi::c_ulong,
    0x766a0abb3c77b2a8 as ::core::ffi::c_ulong,
    0x81c2c92e47edaee6 as ::core::ffi::c_ulong,
    0x92722c851482353b as ::core::ffi::c_ulong,
    0xa2bfe8a14cf10364 as ::core::ffi::c_ulong,
    0xa81a664bbc423001 as ::core::ffi::c_ulong,
    0xc24b8b70d0f89791 as ::core::ffi::c_ulong,
    0xc76c51a30654be30 as ::core::ffi::c_ulong,
    0xd192e819d6ef5218 as ::core::ffi::c_ulong,
    0xd69906245565a910 as ::core::ffi::c_ulong,
    0xf40e35855771202a as ::core::ffi::c_ulong,
    0x106aa07032bbd1b8 as ::core::ffi::c_ulong,
    0x19a4c116b8d2d0c8 as ::core::ffi::c_ulong,
    0x1e376c085141ab53 as ::core::ffi::c_ulong,
    0x2748774cdf8eeb99 as ::core::ffi::c_ulong,
    0x34b0bcb5e19b48a8 as ::core::ffi::c_ulong,
    0x391c0cb3c5c95a63 as ::core::ffi::c_ulong,
    0x4ed8aa4ae3418acb as ::core::ffi::c_ulong,
    0x5b9cca4f7763e373 as ::core::ffi::c_ulong,
    0x682e6ff3d6b2b8a3 as ::core::ffi::c_ulong,
    0x748f82ee5defb2fc as ::core::ffi::c_ulong,
    0x78a5636f43172f60 as ::core::ffi::c_ulong,
    0x84c87814a1f0ab72 as ::core::ffi::c_ulong,
    0x8cc702081a6439ec as ::core::ffi::c_ulong,
    0x90befffa23631e28 as ::core::ffi::c_ulong,
    0xa4506cebde82bde9 as ::core::ffi::c_ulong,
    0xbef9a3f7b2c67915 as ::core::ffi::c_ulong,
    0xc67178f2e372532b as ::core::ffi::c_ulong,
    0xca273eceea26619c as ::core::ffi::c_ulong,
    0xd186b8c721c0c207 as ::core::ffi::c_ulong,
    0xeada7dd6cde0eb1e as ::core::ffi::c_ulong,
    0xf57d4f7fee6ed178 as ::core::ffi::c_ulong,
    0x6f067aa72176fba as ::core::ffi::c_ulong,
    0xa637dc5a2c898a6 as ::core::ffi::c_ulong,
    0x113f9804bef90dae as ::core::ffi::c_ulong,
    0x1b710b35131c471b as ::core::ffi::c_ulong,
    0x28db77f523047d84 as ::core::ffi::c_ulong,
    0x32caab7b40c72493 as ::core::ffi::c_ulong,
    0x3c9ebe0a15c9bebc as ::core::ffi::c_ulong,
    0x431d67c49c100d4c as ::core::ffi::c_ulong,
    0x4cc5d4becb3e42b6 as ::core::ffi::c_ulong,
    0x597f299cfc657e2a as ::core::ffi::c_ulong,
    0x5fcb6fab3ad6faec as ::core::ffi::c_ulong,
    0x6c44198c4a475817 as ::core::ffi::c_ulong,
];
unsafe extern "C" fn sha512_process_block(
    mut buffer: *const ::core::ffi::c_void,
    mut len: size_t,
    mut ctx: *mut sha512_ctx,
) {
    let mut words: *const uint64_t = buffer as *const uint64_t;
    let mut nwords: size_t = len
        .wrapping_div(::core::mem::size_of::<uint64_t>() as size_t);
    let mut a: uint64_t = (*ctx).H[0 as ::core::ffi::c_int as usize];
    let mut b: uint64_t = (*ctx).H[1 as ::core::ffi::c_int as usize];
    let mut c: uint64_t = (*ctx).H[2 as ::core::ffi::c_int as usize];
    let mut d: uint64_t = (*ctx).H[3 as ::core::ffi::c_int as usize];
    let mut e: uint64_t = (*ctx).H[4 as ::core::ffi::c_int as usize];
    let mut f: uint64_t = (*ctx).H[5 as ::core::ffi::c_int as usize];
    let mut g: uint64_t = (*ctx).H[6 as ::core::ffi::c_int as usize];
    let mut h: uint64_t = (*ctx).H[7 as ::core::ffi::c_int as usize];
    (*ctx).total[0 as ::core::ffi::c_int as usize] = ((*ctx)
        .total[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_ulong)
        .wrapping_add(len as ::core::ffi::c_ulong) as uint64_t as uint64_t;
    let mut current_block_2: u64;
    if (*ctx).total[0 as ::core::ffi::c_int as usize] < len as uint64_t {
        current_block_2 = 7502529970979898288;
    } else {
        current_block_2 = 6483416627284290920;
    }
    match current_block_2 {
        7502529970979898288 => {
            (*ctx).total[1 as ::core::ffi::c_int as usize] = (*ctx)
                .total[1 as ::core::ffi::c_int as usize]
                .wrapping_add(1);
        }
        _ => {}
    }
    while nwords > 0 as size_t {
        let mut W: [uint64_t; 80] = [0; 80];
        let mut a_save: uint64_t = a;
        let mut b_save: uint64_t = b;
        let mut c_save: uint64_t = c;
        let mut d_save: uint64_t = d;
        let mut e_save: uint64_t = e;
        let mut f_save: uint64_t = f;
        let mut g_save: uint64_t = g;
        let mut h_save: uint64_t = h;
        let mut t: ::core::ffi::c_uint = 0;
        t = 0 as ::core::ffi::c_uint;
        while t < 16 as ::core::ffi::c_uint {
            W[t as usize] = *words << 56 as ::core::ffi::c_int
                | (*words & 0xff00 as uint64_t) << 40 as ::core::ffi::c_int
                | (*words & 0xff0000 as uint64_t) << 24 as ::core::ffi::c_int
                | (*words & 0xff000000 as uint64_t) << 8 as ::core::ffi::c_int
                | *words >> 8 as ::core::ffi::c_int & 0xff000000 as uint64_t
                | *words >> 24 as ::core::ffi::c_int & 0xff0000 as uint64_t
                | *words >> 40 as ::core::ffi::c_int & 0xff00 as uint64_t
                | *words >> 56 as ::core::ffi::c_int;
            words = words.offset(1);
            t = t.wrapping_add(1);
        }
        t = 16 as ::core::ffi::c_uint;
        while t < 80 as ::core::ffi::c_uint {
            W[t as usize] = ((W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                >> 19 as ::core::ffi::c_int
                | W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                    << 64 as ::core::ffi::c_int - 19 as ::core::ffi::c_int)
                ^ (W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                    >> 61 as ::core::ffi::c_int
                    | W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                        << 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int)
                ^ W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                    >> 6 as ::core::ffi::c_int)
                .wrapping_add(W[t.wrapping_sub(7 as ::core::ffi::c_uint) as usize])
                .wrapping_add(
                    (W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                        >> 1 as ::core::ffi::c_int
                        | W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                            << 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        ^ (W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                            >> 8 as ::core::ffi::c_int
                            | W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                                << 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                        ^ W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                            >> 7 as ::core::ffi::c_int,
                )
                .wrapping_add(W[t.wrapping_sub(16 as ::core::ffi::c_uint) as usize]);
            t = t.wrapping_add(1);
        }
        t = 0 as ::core::ffi::c_uint;
        while t < 80 as ::core::ffi::c_uint {
            let mut T1: uint64_t = h
                .wrapping_add(
                    (e >> 14 as ::core::ffi::c_int
                        | e << 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                        ^ (e >> 18 as ::core::ffi::c_int
                            | e << 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int)
                        ^ (e >> 41 as ::core::ffi::c_int
                            | e << 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int),
                )
                .wrapping_add(e & f ^ !e & g)
                .wrapping_add(K[t as usize])
                .wrapping_add(W[t as usize]);
            let mut T2: uint64_t = ((a >> 28 as ::core::ffi::c_int
                | a << 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int)
                ^ (a >> 34 as ::core::ffi::c_int
                    | a << 64 as ::core::ffi::c_int - 34 as ::core::ffi::c_int)
                ^ (a >> 39 as ::core::ffi::c_int
                    | a << 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int))
                .wrapping_add(a & b ^ a & c ^ b & c);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(T1);
            d = c;
            c = b;
            b = a;
            a = T1.wrapping_add(T2);
            t = t.wrapping_add(1);
        }
        a = a.wrapping_add(a_save);
        b = b.wrapping_add(b_save);
        c = c.wrapping_add(c_save);
        d = d.wrapping_add(d_save);
        e = e.wrapping_add(e_save);
        f = f.wrapping_add(f_save);
        g = g.wrapping_add(g_save);
        h = h.wrapping_add(h_save);
        nwords = nwords.wrapping_sub(16 as size_t);
    }
    (*ctx).H[0 as ::core::ffi::c_int as usize] = a;
    (*ctx).H[1 as ::core::ffi::c_int as usize] = b;
    (*ctx).H[2 as ::core::ffi::c_int as usize] = c;
    (*ctx).H[3 as ::core::ffi::c_int as usize] = d;
    (*ctx).H[4 as ::core::ffi::c_int as usize] = e;
    (*ctx).H[5 as ::core::ffi::c_int as usize] = f;
    (*ctx).H[6 as ::core::ffi::c_int as usize] = g;
    (*ctx).H[7 as ::core::ffi::c_int as usize] = h;
}
unsafe extern "C" fn sha512_init_ctx(mut ctx: *mut sha512_ctx) {
    (*ctx).H[0 as ::core::ffi::c_int as usize] = 0x6a09e667f3bcc908
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).H[1 as ::core::ffi::c_int as usize] = 0xbb67ae8584caa73b
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).H[2 as ::core::ffi::c_int as usize] = 0x3c6ef372fe94f82b
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).H[3 as ::core::ffi::c_int as usize] = 0xa54ff53a5f1d36f1
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).H[4 as ::core::ffi::c_int as usize] = 0x510e527fade682d1
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).H[5 as ::core::ffi::c_int as usize] = 0x9b05688c2b3e6c1f
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).H[6 as ::core::ffi::c_int as usize] = 0x1f83d9abfb41bd6b
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).H[7 as ::core::ffi::c_int as usize] = 0x5be0cd19137e2179
        as ::core::ffi::c_ulong as uint64_t;
    (*ctx).total[1 as ::core::ffi::c_int as usize] = 0 as uint64_t;
    (*ctx).total[0 as ::core::ffi::c_int as usize] = (*ctx)
        .total[1 as ::core::ffi::c_int as usize];
    (*ctx).buflen = 0 as uint64_t;
}
unsafe extern "C" fn sha512_finish_ctx(
    mut ctx: *mut sha512_ctx,
    mut resbuf: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut bytes: uint64_t = (*ctx).buflen;
    let mut pad: size_t = 0;
    let mut i: ::core::ffi::c_uint = 0;
    (*ctx).total[0 as ::core::ffi::c_int as usize] = (*ctx)
        .total[0 as ::core::ffi::c_int as usize]
        .wrapping_add(bytes);
    let mut current_block_2: u64;
    if (*ctx).total[0 as ::core::ffi::c_int as usize] < bytes {
        current_block_2 = 16559507199688588974;
    } else {
        current_block_2 = 10680521327981672866;
    }
    match current_block_2 {
        16559507199688588974 => {
            (*ctx).total[1 as ::core::ffi::c_int as usize] = (*ctx)
                .total[1 as ::core::ffi::c_int as usize]
                .wrapping_add(1);
        }
        _ => {}
    }
    pad = if bytes >= 112 as uint64_t {
        ((128 as ::core::ffi::c_int + 112 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(bytes as size_t)
    } else {
        (112 as size_t).wrapping_sub(bytes as size_t)
    };
    memcpy(
        (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char).offset(bytes as isize)
            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw const fillbuf as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        pad,
    );
    *((&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
        .offset(bytes.wrapping_add(pad as uint64_t).wrapping_add(8 as uint64_t) as isize)
        as *mut ::core::ffi::c_char as *mut uint64_t) = ((*ctx)
        .total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int)
        << 56 as ::core::ffi::c_int
        | ((*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            & 0xff00 as uint64_t) << 40 as ::core::ffi::c_int
        | ((*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            & 0xff0000 as uint64_t) << 24 as ::core::ffi::c_int
        | ((*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            & 0xff000000 as uint64_t) << 8 as ::core::ffi::c_int
        | (*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            >> 8 as ::core::ffi::c_int & 0xff000000 as uint64_t
        | (*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            >> 24 as ::core::ffi::c_int & 0xff0000 as uint64_t
        | (*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            >> 40 as ::core::ffi::c_int & 0xff00 as uint64_t
        | (*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            >> 56 as ::core::ffi::c_int;
    *((&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
        .offset(bytes.wrapping_add(pad as uint64_t) as isize) as *mut ::core::ffi::c_char
        as *mut uint64_t) = ((*ctx).total[1 as ::core::ffi::c_int as usize]
        << 3 as ::core::ffi::c_int
        | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
        << 56 as ::core::ffi::c_int
        | (((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
            & 0xff00 as uint64_t) << 40 as ::core::ffi::c_int
        | (((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
            & 0xff0000 as uint64_t) << 24 as ::core::ffi::c_int
        | (((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
            & 0xff000000 as uint64_t) << 8 as ::core::ffi::c_int
        | ((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
            >> 8 as ::core::ffi::c_int & 0xff000000 as uint64_t
        | ((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
            >> 24 as ::core::ffi::c_int & 0xff0000 as uint64_t
        | ((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
            >> 40 as ::core::ffi::c_int & 0xff00 as uint64_t
        | ((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 61 as ::core::ffi::c_int)
            >> 56 as ::core::ffi::c_int;
    sha512_process_block(
        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        bytes.wrapping_add(pad as uint64_t).wrapping_add(16 as uint64_t) as size_t,
        ctx,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < 8 as ::core::ffi::c_uint {
        *(resbuf as *mut uint64_t).offset(i as isize) = (*ctx).H[i as usize]
            << 56 as ::core::ffi::c_int
            | ((*ctx).H[i as usize] & 0xff00 as uint64_t) << 40 as ::core::ffi::c_int
            | ((*ctx).H[i as usize] & 0xff0000 as uint64_t) << 24 as ::core::ffi::c_int
            | ((*ctx).H[i as usize] & 0xff000000 as uint64_t) << 8 as ::core::ffi::c_int
            | (*ctx).H[i as usize] >> 8 as ::core::ffi::c_int & 0xff000000 as uint64_t
            | (*ctx).H[i as usize] >> 24 as ::core::ffi::c_int & 0xff0000 as uint64_t
            | (*ctx).H[i as usize] >> 40 as ::core::ffi::c_int & 0xff00 as uint64_t
            | (*ctx).H[i as usize] >> 56 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    return resbuf;
}
unsafe extern "C" fn sha512_process_bytes(
    mut buffer: *const ::core::ffi::c_void,
    mut len: size_t,
    mut ctx: *mut sha512_ctx,
) {
    let mut current_block_9: u64;
    if (*ctx).buflen != 0 as uint64_t {
        current_block_9 = 18088007599891946824;
    } else {
        current_block_9 = 10886091980245723256;
    }
    match current_block_9 {
        18088007599891946824 => {
            let mut left_over: size_t = (*ctx).buflen as size_t;
            let mut add: size_t = if (256 as size_t).wrapping_sub(left_over) > len {
                len
            } else {
                (256 as size_t).wrapping_sub(left_over)
            };
            memcpy(
                (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
                    .offset(left_over as isize) as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                buffer,
                add,
            );
            (*ctx).buflen = ((*ctx).buflen as ::core::ffi::c_ulong)
                .wrapping_add(add as ::core::ffi::c_ulong) as uint64_t as uint64_t;
            let mut current_block_5: u64;
            if (*ctx).buflen > 128 as uint64_t {
                current_block_5 = 14155750587950065367;
            } else {
                current_block_5 = 15427931788582360902;
            }
            match current_block_5 {
                14155750587950065367 => {
                    sha512_process_block(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (*ctx).buflen as size_t & !(127 as ::core::ffi::c_int) as size_t,
                        ctx,
                    );
                    (*ctx).buflen &= 127 as uint64_t;
                    memcpy(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
                            .offset(
                                (left_over.wrapping_add(add)
                                    & !(127 as ::core::ffi::c_int) as size_t) as isize,
                            ) as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        (*ctx).buflen as size_t,
                    );
                }
                _ => {}
            }
            buffer = (buffer as *const ::core::ffi::c_char).offset(add as isize)
                as *const ::core::ffi::c_void;
            len = len.wrapping_sub(add);
        }
        _ => {}
    }
    let mut current_block_21: u64;
    if len >= 128 as size_t {
        current_block_21 = 13513818773234778473;
    } else {
        current_block_21 = 15652330335145281839;
    }
    match current_block_21 {
        13513818773234778473 => {
            let mut current_block_19: u64;
            if (buffer as uintptr_t).wrapping_rem(::core::mem::align_of::<uint64_t>())
                != 0 as uintptr_t
            {
                current_block_19 = 13183875560443969876;
            } else {
                current_block_19 = 1394248824506584008;
            }
            match current_block_19 {
                1394248824506584008 => {
                    sha512_process_block(
                        buffer,
                        len & !(127 as ::core::ffi::c_int) as size_t,
                        ctx,
                    );
                    buffer = (buffer as *const ::core::ffi::c_char)
                        .offset((len & !(127 as ::core::ffi::c_int) as size_t) as isize)
                        as *const ::core::ffi::c_void;
                    len &= 127 as size_t;
                }
                _ => {
                    while len > 128 as size_t {
                        sha512_process_block(
                            memcpy(
                                &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                buffer,
                                128 as size_t,
                            ),
                            128 as size_t,
                            ctx,
                        );
                        buffer = (buffer as *const ::core::ffi::c_char)
                            .offset(128 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void;
                        len = len.wrapping_sub(128 as size_t);
                    }
                }
            }
        }
        _ => {}
    }
    let mut current_block_31: u64;
    if len > 0 as size_t {
        current_block_31 = 5689001924483802034;
    } else {
        current_block_31 = 15768484401365413375;
    }
    match current_block_31 {
        5689001924483802034 => {
            let mut left_over_0: size_t = (*ctx).buflen as size_t;
            memcpy(
                (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
                    .offset(left_over_0 as isize) as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                buffer,
                len,
            );
            left_over_0 = left_over_0.wrapping_add(len);
            let mut current_block_28: u64;
            if left_over_0 >= 128 as size_t {
                current_block_28 = 26972500619410423;
            } else {
                current_block_28 = 5634871135123216486;
            }
            match current_block_28 {
                26972500619410423 => {
                    sha512_process_block(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        128 as size_t,
                        ctx,
                    );
                    left_over_0 = left_over_0.wrapping_sub(128 as size_t);
                    memcpy(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
                            .offset(128 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        left_over_0,
                    );
                }
                _ => {}
            }
            (*ctx).buflen = left_over_0 as uint64_t;
        }
        _ => {}
    };
}
static mut sha512_salt_prefix: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"$6$\0")
};
static mut sha512_rounds_prefix: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"rounds=\0")
};
pub const ROUNDS_DEFAULT: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
pub const ROUNDS_MIN: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
pub const ROUNDS_MAX: ::core::ffi::c_int = 999999999 as ::core::ffi::c_int;
static mut b64t: [::core::ffi::c_char; 64] = unsafe {
    ::core::mem::transmute::<
        [u8; 64],
        [::core::ffi::c_char; 64],
    >(*b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz")
};
#[no_mangle]
pub unsafe extern "C" fn php_sha512_crypt_r(
    mut key: *const ::core::ffi::c_char,
    mut salt: *const ::core::ffi::c_char,
    mut buffer: *mut ::core::ffi::c_char,
    mut buflen: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut alt_result: [::core::ffi::c_uchar; 64] = [0; 64];
    let mut temp_result: [::core::ffi::c_uchar; 64] = [0; 64];
    let mut ctx: sha512_ctx = sha512_ctx {
        H: [0; 8],
        total: [0; 2],
        buflen: 0,
        buffer: [0; 256],
    };
    let mut alt_ctx: sha512_ctx = sha512_ctx {
        H: [0; 8],
        total: [0; 2],
        buflen: 0,
        buffer: [0; 256],
    };
    let mut salt_len: size_t = 0;
    let mut key_len: size_t = 0;
    let mut cnt: size_t = 0;
    let mut cp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut copied_key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut copied_salt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p_bytes: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut s_bytes: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut rounds: size_t = ROUNDS_DEFAULT as size_t;
    let mut rounds_custom: bool = 0 as ::core::ffi::c_int != 0;
    let mut current_block_1: u64;
    if strncmp(
        &raw const sha512_salt_prefix as *const ::core::ffi::c_char,
        salt,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        current_block_1 = 6873731126896040597;
    } else {
        current_block_1 = 7351195479953500246;
    }
    match current_block_1 {
        6873731126896040597 => {
            salt = salt
                .offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
        }
        _ => {}
    }
    let mut current_block_11: u64;
    if strncmp(
        salt,
        &raw const sha512_rounds_prefix as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        current_block_11 = 14523784380283086299;
    } else {
        current_block_11 = 1054647088692577877;
    }
    match current_block_11 {
        14523784380283086299 => {
            let mut num: *const ::core::ffi::c_char = salt
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize));
            let mut endp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut srounds: zend_ulong = strtoull(
                num,
                &raw mut endp,
                10 as ::core::ffi::c_int,
            ) as zend_ulong;
            let mut current_block_9: u64;
            if *endp as ::core::ffi::c_int == '$' as i32 {
                current_block_9 = 11812396948646013369;
            } else {
                current_block_9 = 8236137900636309791;
            }
            match current_block_9 {
                11812396948646013369 => {
                    salt = endp.offset(1 as ::core::ffi::c_int as isize);
                    let mut current_block_5: u64;
                    if srounds < ROUNDS_MIN as zend_ulong
                        || srounds > ROUNDS_MAX as zend_ulong
                    {
                        current_block_5 = 17965632435239708295;
                    } else {
                        current_block_5 = 1841672684692190573;
                    }
                    match current_block_5 {
                        1841672684692190573 => {}
                        _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    }
                    rounds = srounds as size_t;
                    rounds_custom = 1 as ::core::ffi::c_int != 0;
                }
                _ => {}
            }
        }
        _ => {}
    }
    salt_len = (if strcspn(salt, b"$\0" as *const u8 as *const ::core::ffi::c_char)
        < 16 as ::core::ffi::c_ulong
    {
        strcspn(salt, b"$\0" as *const u8 as *const ::core::ffi::c_char)
    } else {
        16 as ::core::ffi::c_ulong
    }) as size_t;
    key_len = strlen(key);
    let mut tmp_key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut use_heap_key: bool = false;
    let mut tmp_salt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut use_heap_salt: bool = false;
    use_heap_key = true_0 != 0;
    use_heap_salt = true_0 != 0;
    let mut current_block_21: u64;
    if (key as uintptr_t).wrapping_rem(::core::mem::align_of::<uint64_t>())
        != 0 as uintptr_t
    {
        current_block_21 = 2668756484064249700;
    } else {
        current_block_21 = 10043043949733653460;
    }
    match current_block_21 {
        2668756484064249700 => {
            use_heap_key = (key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0;
            tmp_key = (if use_heap_key as ::core::ffi::c_int != 0 {
                if 0 != 0 {
                    if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 8 as size_t
                    {
                        _emalloc_8()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 16 as size_t
                    {
                        _emalloc_16()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 24 as size_t
                    {
                        _emalloc_24()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 32 as size_t
                    {
                        _emalloc_32()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 40 as size_t
                    {
                        _emalloc_40()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 48 as size_t
                    {
                        _emalloc_48()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 56 as size_t
                    {
                        _emalloc_56()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 64 as size_t
                    {
                        _emalloc_64()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 80 as size_t
                    {
                        _emalloc_80()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 96 as size_t
                    {
                        _emalloc_96()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 112 as size_t
                    {
                        _emalloc_112()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 128 as size_t
                    {
                        _emalloc_128()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 160 as size_t
                    {
                        _emalloc_160()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 192 as size_t
                    {
                        _emalloc_192()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 224 as size_t
                    {
                        _emalloc_224()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 256 as size_t
                    {
                        _emalloc_256()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 320 as size_t
                    {
                        _emalloc_320()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 384 as size_t
                    {
                        _emalloc_384()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 448 as size_t
                    {
                        _emalloc_448()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 512 as size_t
                    {
                        _emalloc_512()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 640 as size_t
                    {
                        _emalloc_640()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 768 as size_t
                    {
                        _emalloc_768()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 896 as size_t
                    {
                        _emalloc_896()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1024 as size_t
                    {
                        _emalloc_1024()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1280 as size_t
                    {
                        _emalloc_1280()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1536 as size_t
                    {
                        _emalloc_1536()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1792 as size_t
                    {
                        _emalloc_1792()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 2048 as size_t
                    {
                        _emalloc_2048()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 2560 as size_t
                    {
                        _emalloc_2560()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 3072 as size_t
                    {
                        _emalloc_3072()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            key_len.wrapping_add(::core::mem::align_of::<uint64_t>()),
                        )
                    } else {
                        _emalloc_huge(
                            key_len.wrapping_add(::core::mem::align_of::<uint64_t>()),
                        )
                    }
                } else {
                    _emalloc(key_len.wrapping_add(::core::mem::align_of::<uint64_t>()))
                }
            } else {
                alloca_allocations
                    .push(
                        ::std::vec::from_elem(
                            0,
                            key_len.wrapping_add(::core::mem::align_of::<uint64_t>())
                                as usize,
                        ),
                    );
                alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
            }) as *mut ::core::ffi::c_char;
            copied_key = memcpy(
                tmp_key
                    .offset(::core::mem::align_of::<uint64_t>() as isize)
                    .offset(
                        -((tmp_key as uintptr_t)
                            .wrapping_rem(::core::mem::align_of::<uint64_t>()) as isize),
                    ) as *mut ::core::ffi::c_void,
                key as *const ::core::ffi::c_void,
                key_len,
            ) as *mut ::core::ffi::c_char;
            key = copied_key;
        }
        _ => {}
    }
    let mut current_block_26: u64;
    if (salt as uintptr_t).wrapping_rem(::core::mem::align_of::<uint64_t>())
        != 0 as uintptr_t
    {
        current_block_26 = 15768484401365413375;
    } else {
        current_block_26 = 13550086250199790493;
    }
    match current_block_26 {
        15768484401365413375 => {
            use_heap_salt = (salt_len
                .wrapping_add(1 as size_t)
                .wrapping_add(::core::mem::align_of::<uint64_t>())
                > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0;
            tmp_salt = (if use_heap_salt as ::core::ffi::c_int != 0 {
                if 0 != 0 {
                    if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>()) <= 8 as size_t
                    {
                        _emalloc_8()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 16 as size_t
                    {
                        _emalloc_16()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 24 as size_t
                    {
                        _emalloc_24()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 32 as size_t
                    {
                        _emalloc_32()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 40 as size_t
                    {
                        _emalloc_40()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 48 as size_t
                    {
                        _emalloc_48()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 56 as size_t
                    {
                        _emalloc_56()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 64 as size_t
                    {
                        _emalloc_64()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 80 as size_t
                    {
                        _emalloc_80()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 96 as size_t
                    {
                        _emalloc_96()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 112 as size_t
                    {
                        _emalloc_112()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 128 as size_t
                    {
                        _emalloc_128()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 160 as size_t
                    {
                        _emalloc_160()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 192 as size_t
                    {
                        _emalloc_192()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 224 as size_t
                    {
                        _emalloc_224()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 256 as size_t
                    {
                        _emalloc_256()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 320 as size_t
                    {
                        _emalloc_320()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 384 as size_t
                    {
                        _emalloc_384()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 448 as size_t
                    {
                        _emalloc_448()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 512 as size_t
                    {
                        _emalloc_512()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 640 as size_t
                    {
                        _emalloc_640()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 768 as size_t
                    {
                        _emalloc_768()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 896 as size_t
                    {
                        _emalloc_896()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1024 as size_t
                    {
                        _emalloc_1024()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1280 as size_t
                    {
                        _emalloc_1280()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1536 as size_t
                    {
                        _emalloc_1536()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 1792 as size_t
                    {
                        _emalloc_1792()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 2048 as size_t
                    {
                        _emalloc_2048()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 2560 as size_t
                    {
                        _emalloc_2560()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= 3072 as size_t
                    {
                        _emalloc_3072()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint64_t>())
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            salt_len
                                .wrapping_add(1 as size_t)
                                .wrapping_add(::core::mem::align_of::<uint64_t>()),
                        )
                    } else {
                        _emalloc_huge(
                            salt_len
                                .wrapping_add(1 as size_t)
                                .wrapping_add(::core::mem::align_of::<uint64_t>()),
                        )
                    }
                } else {
                    _emalloc(
                        salt_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(::core::mem::align_of::<uint64_t>()),
                    )
                }
            } else {
                alloca_allocations
                    .push(
                        ::std::vec::from_elem(
                            0,
                            salt_len
                                .wrapping_add(1 as size_t)
                                .wrapping_add(::core::mem::align_of::<uint64_t>()) as usize,
                        ),
                    );
                alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
            }) as *mut ::core::ffi::c_char;
            copied_salt = memcpy(
                tmp_salt
                    .offset(::core::mem::align_of::<uint64_t>() as isize)
                    .offset(
                        -((tmp_salt as uintptr_t)
                            .wrapping_rem(::core::mem::align_of::<uint64_t>()) as isize),
                    ) as *mut ::core::ffi::c_void,
                salt as *const ::core::ffi::c_void,
                salt_len,
            ) as *mut ::core::ffi::c_char;
            salt = copied_salt;
            *copied_salt.offset(salt_len as isize) = 0 as ::core::ffi::c_char;
        }
        _ => {}
    }
    sha512_init_ctx(&raw mut ctx);
    sha512_process_bytes(key as *const ::core::ffi::c_void, key_len, &raw mut ctx);
    sha512_process_bytes(salt as *const ::core::ffi::c_void, salt_len, &raw mut ctx);
    sha512_init_ctx(&raw mut alt_ctx);
    sha512_process_bytes(key as *const ::core::ffi::c_void, key_len, &raw mut alt_ctx);
    sha512_process_bytes(salt as *const ::core::ffi::c_void, salt_len, &raw mut alt_ctx);
    sha512_process_bytes(key as *const ::core::ffi::c_void, key_len, &raw mut alt_ctx);
    sha512_finish_ctx(
        &raw mut alt_ctx,
        &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    cnt = key_len;
    while cnt > 64 as size_t {
        sha512_process_bytes(
            &raw mut alt_result as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            64 as size_t,
            &raw mut ctx,
        );
        cnt = cnt.wrapping_sub(64 as size_t);
    }
    sha512_process_bytes(
        &raw mut alt_result as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        cnt,
        &raw mut ctx,
    );
    cnt = key_len;
    while cnt > 0 as size_t {
        let mut current_block_45: u64;
        if cnt & 1 as size_t != 0 as size_t {
            current_block_45 = 980989089337379490;
        } else {
            current_block_45 = 9007357115414505193;
        }
        match current_block_45 {
            9007357115414505193 => {
                sha512_process_bytes(
                    key as *const ::core::ffi::c_void,
                    key_len,
                    &raw mut ctx,
                );
            }
            _ => {
                sha512_process_bytes(
                    &raw mut alt_result as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    64 as size_t,
                    &raw mut ctx,
                );
            }
        }
        cnt >>= 1 as ::core::ffi::c_int;
    }
    sha512_finish_ctx(
        &raw mut ctx,
        &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    sha512_init_ctx(&raw mut alt_ctx);
    cnt = 0 as size_t;
    while cnt < key_len {
        sha512_process_bytes(
            key as *const ::core::ffi::c_void,
            key_len,
            &raw mut alt_ctx,
        );
        cnt = cnt.wrapping_add(1);
    }
    sha512_finish_ctx(
        &raw mut alt_ctx,
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    let mut use_heap_p_bytes: bool = false;
    use_heap_p_bytes = (key_len
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0;
    p_bytes = (if use_heap_p_bytes as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if key_len <= 8 as size_t {
                _emalloc_8()
            } else if key_len <= 16 as size_t {
                _emalloc_16()
            } else if key_len <= 24 as size_t {
                _emalloc_24()
            } else if key_len <= 32 as size_t {
                _emalloc_32()
            } else if key_len <= 40 as size_t {
                _emalloc_40()
            } else if key_len <= 48 as size_t {
                _emalloc_48()
            } else if key_len <= 56 as size_t {
                _emalloc_56()
            } else if key_len <= 64 as size_t {
                _emalloc_64()
            } else if key_len <= 80 as size_t {
                _emalloc_80()
            } else if key_len <= 96 as size_t {
                _emalloc_96()
            } else if key_len <= 112 as size_t {
                _emalloc_112()
            } else if key_len <= 128 as size_t {
                _emalloc_128()
            } else if key_len <= 160 as size_t {
                _emalloc_160()
            } else if key_len <= 192 as size_t {
                _emalloc_192()
            } else if key_len <= 224 as size_t {
                _emalloc_224()
            } else if key_len <= 256 as size_t {
                _emalloc_256()
            } else if key_len <= 320 as size_t {
                _emalloc_320()
            } else if key_len <= 384 as size_t {
                _emalloc_384()
            } else if key_len <= 448 as size_t {
                _emalloc_448()
            } else if key_len <= 512 as size_t {
                _emalloc_512()
            } else if key_len <= 640 as size_t {
                _emalloc_640()
            } else if key_len <= 768 as size_t {
                _emalloc_768()
            } else if key_len <= 896 as size_t {
                _emalloc_896()
            } else if key_len <= 1024 as size_t {
                _emalloc_1024()
            } else if key_len <= 1280 as size_t {
                _emalloc_1280()
            } else if key_len <= 1536 as size_t {
                _emalloc_1536()
            } else if key_len <= 1792 as size_t {
                _emalloc_1792()
            } else if key_len <= 2048 as size_t {
                _emalloc_2048()
            } else if key_len <= 2560 as size_t {
                _emalloc_2560()
            } else if key_len <= 3072 as size_t {
                _emalloc_3072()
            } else if key_len <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(key_len)
            } else {
                _emalloc_huge(key_len)
            }
        } else {
            _emalloc(key_len)
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(0, key_len as usize));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_char;
    cp = p_bytes;
    cnt = key_len;
    while cnt >= 64 as size_t {
        cp = zend_mempcpy(
            cp as *mut ::core::ffi::c_void,
            &raw mut temp_result as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            64 as size_t,
        ) as *mut ::core::ffi::c_char;
        cnt = cnt.wrapping_sub(64 as size_t);
    }
    memcpy(
        cp as *mut ::core::ffi::c_void,
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        cnt,
    );
    sha512_init_ctx(&raw mut alt_ctx);
    cnt = 0 as size_t;
    while cnt
        < (16 as ::core::ffi::c_int
            + alt_result[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            as size_t
    {
        sha512_process_bytes(
            salt as *const ::core::ffi::c_void,
            salt_len,
            &raw mut alt_ctx,
        );
        cnt = cnt.wrapping_add(1);
    }
    sha512_finish_ctx(
        &raw mut alt_ctx,
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    let mut use_heap_s_bytes: bool = false;
    use_heap_s_bytes = (salt_len
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0;
    s_bytes = (if use_heap_s_bytes as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if salt_len <= 8 as size_t {
                _emalloc_8()
            } else if salt_len <= 16 as size_t {
                _emalloc_16()
            } else if salt_len <= 24 as size_t {
                _emalloc_24()
            } else if salt_len <= 32 as size_t {
                _emalloc_32()
            } else if salt_len <= 40 as size_t {
                _emalloc_40()
            } else if salt_len <= 48 as size_t {
                _emalloc_48()
            } else if salt_len <= 56 as size_t {
                _emalloc_56()
            } else if salt_len <= 64 as size_t {
                _emalloc_64()
            } else if salt_len <= 80 as size_t {
                _emalloc_80()
            } else if salt_len <= 96 as size_t {
                _emalloc_96()
            } else if salt_len <= 112 as size_t {
                _emalloc_112()
            } else if salt_len <= 128 as size_t {
                _emalloc_128()
            } else if salt_len <= 160 as size_t {
                _emalloc_160()
            } else if salt_len <= 192 as size_t {
                _emalloc_192()
            } else if salt_len <= 224 as size_t {
                _emalloc_224()
            } else if salt_len <= 256 as size_t {
                _emalloc_256()
            } else if salt_len <= 320 as size_t {
                _emalloc_320()
            } else if salt_len <= 384 as size_t {
                _emalloc_384()
            } else if salt_len <= 448 as size_t {
                _emalloc_448()
            } else if salt_len <= 512 as size_t {
                _emalloc_512()
            } else if salt_len <= 640 as size_t {
                _emalloc_640()
            } else if salt_len <= 768 as size_t {
                _emalloc_768()
            } else if salt_len <= 896 as size_t {
                _emalloc_896()
            } else if salt_len <= 1024 as size_t {
                _emalloc_1024()
            } else if salt_len <= 1280 as size_t {
                _emalloc_1280()
            } else if salt_len <= 1536 as size_t {
                _emalloc_1536()
            } else if salt_len <= 1792 as size_t {
                _emalloc_1792()
            } else if salt_len <= 2048 as size_t {
                _emalloc_2048()
            } else if salt_len <= 2560 as size_t {
                _emalloc_2560()
            } else if salt_len <= 3072 as size_t {
                _emalloc_3072()
            } else if salt_len <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(salt_len)
            } else {
                _emalloc_huge(salt_len)
            }
        } else {
            _emalloc(salt_len)
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(0, salt_len as usize));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_char;
    cp = s_bytes;
    cnt = salt_len;
    while cnt >= 64 as size_t {
        cp = zend_mempcpy(
            cp as *mut ::core::ffi::c_void,
            &raw mut temp_result as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            64 as size_t,
        ) as *mut ::core::ffi::c_char;
        cnt = cnt.wrapping_sub(64 as size_t);
    }
    memcpy(
        cp as *mut ::core::ffi::c_void,
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        cnt,
    );
    cnt = 0 as size_t;
    while cnt < rounds {
        sha512_init_ctx(&raw mut ctx);
        let mut current_block_81: u64;
        if cnt & 1 as size_t != 0 as size_t {
            current_block_81 = 4216521074440650966;
        } else {
            current_block_81 = 10853015579903106591;
        }
        match current_block_81 {
            10853015579903106591 => {
                sha512_process_bytes(
                    &raw mut alt_result as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    64 as size_t,
                    &raw mut ctx,
                );
            }
            _ => {
                sha512_process_bytes(
                    p_bytes as *const ::core::ffi::c_void,
                    key_len,
                    &raw mut ctx,
                );
            }
        }
        let mut current_block_84: u64;
        if cnt.wrapping_rem(3 as size_t) != 0 as size_t {
            current_block_84 = 16029476503615101993;
        } else {
            current_block_84 = 17239133558811367971;
        }
        match current_block_84 {
            16029476503615101993 => {
                sha512_process_bytes(
                    s_bytes as *const ::core::ffi::c_void,
                    salt_len,
                    &raw mut ctx,
                );
            }
            _ => {}
        }
        let mut current_block_87: u64;
        if cnt.wrapping_rem(7 as size_t) != 0 as size_t {
            current_block_87 = 2168227384378665163;
        } else {
            current_block_87 = 10809827304263610514;
        }
        match current_block_87 {
            2168227384378665163 => {
                sha512_process_bytes(
                    p_bytes as *const ::core::ffi::c_void,
                    key_len,
                    &raw mut ctx,
                );
            }
            _ => {}
        }
        let mut current_block_92: u64;
        if cnt & 1 as size_t != 0 as size_t {
            current_block_92 = 5793491756164225964;
        } else {
            current_block_92 = 13723035087248630346;
        }
        match current_block_92 {
            13723035087248630346 => {
                sha512_process_bytes(
                    p_bytes as *const ::core::ffi::c_void,
                    key_len,
                    &raw mut ctx,
                );
            }
            _ => {
                sha512_process_bytes(
                    &raw mut alt_result as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    64 as size_t,
                    &raw mut ctx,
                );
            }
        }
        sha512_finish_ctx(
            &raw mut ctx,
            &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
        cnt = cnt.wrapping_add(1);
    }
    cp = __php_stpncpy(
        buffer,
        &raw const sha512_salt_prefix as *const ::core::ffi::c_char,
        (if 0 as ::core::ffi::c_int > buflen { 0 as ::core::ffi::c_int } else { buflen })
            as size_t,
    );
    buflen = (buflen as ::core::ffi::c_ulong)
        .wrapping_sub(
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
        ) as ::core::ffi::c_int as ::core::ffi::c_int;
    let mut current_block_101: u64;
    if rounds_custom {
        current_block_101 = 12027283704867122503;
    } else {
        current_block_101 = 16789764818708874114;
    }
    match current_block_101 {
        12027283704867122503 => {
            let mut n: ::core::ffi::c_int = ap_php_snprintf(
                cp,
                (if 0 as ::core::ffi::c_int > buflen {
                    0 as ::core::ffi::c_int
                } else {
                    buflen
                }) as size_t,
                b"%s%zu$\0" as *const u8 as *const ::core::ffi::c_char,
                &raw const sha512_rounds_prefix as *const ::core::ffi::c_char,
                rounds,
            );
            cp = cp.offset(n as isize);
            buflen -= n;
        }
        _ => {}
    }
    cp = __php_stpncpy(
        cp,
        salt,
        if ((if 0 as ::core::ffi::c_int > buflen {
            0 as ::core::ffi::c_int
        } else {
            buflen
        }) as size_t) < salt_len
        {
            (if 0 as ::core::ffi::c_int > buflen {
                0 as ::core::ffi::c_int
            } else {
                buflen
            }) as size_t
        } else {
            salt_len
        },
    );
    buflen
        -= (if ((if 0 as ::core::ffi::c_int > buflen {
            0 as ::core::ffi::c_int
        } else {
            buflen
        }) as size_t) < salt_len
        {
            (if 0 as ::core::ffi::c_int > buflen {
                0 as ::core::ffi::c_int
            } else {
                buflen
            }) as size_t
        } else {
            salt_len
        }) as ::core::ffi::c_int;
    let mut current_block_107: u64;
    if buflen > 0 as ::core::ffi::c_int {
        current_block_107 = 2750570471926810434;
    } else {
        current_block_107 = 10887629115603254199;
    }
    match current_block_107 {
        2750570471926810434 => {
            let fresh0 = cp;
            cp = cp.offset(1);
            *fresh0 = '$' as i32 as ::core::ffi::c_char;
            buflen -= 1;
        }
        _ => {}
    }
    let mut w: ::core::ffi::c_uint = ((alt_result[0 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[21 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[42 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_0: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh1 = n_0;
        n_0 = n_0 - 1;
        if !(fresh1 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh2 = cp;
        cp = cp.offset(1);
        *fresh2 = b64t[(w & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w >>= 6 as ::core::ffi::c_int;
    }
    let mut w_0: ::core::ffi::c_uint = ((alt_result[22 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[43 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_1: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh3 = n_1;
        n_1 = n_1 - 1;
        if !(fresh3 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh4 = cp;
        cp = cp.offset(1);
        *fresh4 = b64t[(w_0 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_0 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_1: ::core::ffi::c_uint = ((alt_result[44 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[23 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_2: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh5 = n_2;
        n_2 = n_2 - 1;
        if !(fresh5 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh6 = cp;
        cp = cp.offset(1);
        *fresh6 = b64t[(w_1 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_1 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_2: ::core::ffi::c_uint = ((alt_result[3 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[24 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[45 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_3: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh7 = n_3;
        n_3 = n_3 - 1;
        if !(fresh7 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh8 = cp;
        cp = cp.offset(1);
        *fresh8 = b64t[(w_2 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_2 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_3: ::core::ffi::c_uint = ((alt_result[25 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[46 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_4: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh9 = n_4;
        n_4 = n_4 - 1;
        if !(fresh9 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh10 = cp;
        cp = cp.offset(1);
        *fresh10 = b64t[(w_3 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_3 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_4: ::core::ffi::c_uint = ((alt_result[47 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[26 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_5: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh11 = n_5;
        n_5 = n_5 - 1;
        if !(fresh11 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh12 = cp;
        cp = cp.offset(1);
        *fresh12 = b64t[(w_4 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_4 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_5: ::core::ffi::c_uint = ((alt_result[6 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[27 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[48 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_6: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh13 = n_6;
        n_6 = n_6 - 1;
        if !(fresh13 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh14 = cp;
        cp = cp.offset(1);
        *fresh14 = b64t[(w_5 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_5 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_6: ::core::ffi::c_uint = ((alt_result[28 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[49 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_7: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh15 = n_7;
        n_7 = n_7 - 1;
        if !(fresh15 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh16 = cp;
        cp = cp.offset(1);
        *fresh16 = b64t[(w_6 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_6 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_7: ::core::ffi::c_uint = ((alt_result[50 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[29 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_8: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh17 = n_8;
        n_8 = n_8 - 1;
        if !(fresh17 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh18 = cp;
        cp = cp.offset(1);
        *fresh18 = b64t[(w_7 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_7 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_8: ::core::ffi::c_uint = ((alt_result[9 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[30 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[51 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_9: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh19 = n_9;
        n_9 = n_9 - 1;
        if !(fresh19 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh20 = cp;
        cp = cp.offset(1);
        *fresh20 = b64t[(w_8 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_8 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_9: ::core::ffi::c_uint = ((alt_result[31 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[52 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[10 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_10: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh21 = n_10;
        n_10 = n_10 - 1;
        if !(fresh21 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh22 = cp;
        cp = cp.offset(1);
        *fresh22 = b64t[(w_9 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_9 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_10: ::core::ffi::c_uint = ((alt_result[53 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[11 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[32 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_11: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh23 = n_11;
        n_11 = n_11 - 1;
        if !(fresh23 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh24 = cp;
        cp = cp.offset(1);
        *fresh24 = b64t[(w_10 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_10 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_11: ::core::ffi::c_uint = ((alt_result[12 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[33 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[54 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_12: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh25 = n_12;
        n_12 = n_12 - 1;
        if !(fresh25 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh26 = cp;
        cp = cp.offset(1);
        *fresh26 = b64t[(w_11 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_11 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_12: ::core::ffi::c_uint = ((alt_result[34 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[55 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[13 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_13: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh27 = n_13;
        n_13 = n_13 - 1;
        if !(fresh27 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh28 = cp;
        cp = cp.offset(1);
        *fresh28 = b64t[(w_12 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_12 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_13: ::core::ffi::c_uint = ((alt_result[56 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[14 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[35 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_14: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh29 = n_14;
        n_14 = n_14 - 1;
        if !(fresh29 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh30 = cp;
        cp = cp.offset(1);
        *fresh30 = b64t[(w_13 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_13 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_14: ::core::ffi::c_uint = ((alt_result[15 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[36 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[57 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_15: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh31 = n_15;
        n_15 = n_15 - 1;
        if !(fresh31 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh32 = cp;
        cp = cp.offset(1);
        *fresh32 = b64t[(w_14 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_14 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_15: ::core::ffi::c_uint = ((alt_result[37 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[58 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[16 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_16: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh33 = n_16;
        n_16 = n_16 - 1;
        if !(fresh33 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh34 = cp;
        cp = cp.offset(1);
        *fresh34 = b64t[(w_15 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_15 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_16: ::core::ffi::c_uint = ((alt_result[59 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[17 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[38 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_17: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh35 = n_17;
        n_17 = n_17 - 1;
        if !(fresh35 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh36 = cp;
        cp = cp.offset(1);
        *fresh36 = b64t[(w_16 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_16 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_17: ::core::ffi::c_uint = ((alt_result[18 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[39 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[60 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_18: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh37 = n_18;
        n_18 = n_18 - 1;
        if !(fresh37 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh38 = cp;
        cp = cp.offset(1);
        *fresh38 = b64t[(w_17 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_17 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_18: ::core::ffi::c_uint = ((alt_result[40 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[61 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[19 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_19: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh39 = n_19;
        n_19 = n_19 - 1;
        if !(fresh39 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh40 = cp;
        cp = cp.offset(1);
        *fresh40 = b64t[(w_18 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_18 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_19: ::core::ffi::c_uint = ((alt_result[62 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[20 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[41 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_20: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    loop {
        let fresh41 = n_20;
        n_20 = n_20 - 1;
        if !(fresh41 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh42 = cp;
        cp = cp.offset(1);
        *fresh42 = b64t[(w_19 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_19 >>= 6 as ::core::ffi::c_int;
    }
    let mut w_20: ::core::ffi::c_uint = ((0 as ::core::ffi::c_int)
        << 16 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | alt_result[63 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_21: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    loop {
        let fresh43 = n_21;
        n_21 = n_21 - 1;
        if !(fresh43 > 0 as ::core::ffi::c_int && buflen > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh44 = cp;
        cp = cp.offset(1);
        *fresh44 = b64t[(w_20 & 0x3f as ::core::ffi::c_uint) as usize];
        buflen -= 1;
        w_20 >>= 6 as ::core::ffi::c_int;
    }
    let mut current_block_267: u64;
    if buflen <= 0 as ::core::ffi::c_int {
        current_block_267 = 17697686627427283947;
    } else {
        current_block_267 = 8290903746318812978;
    }
    match current_block_267 {
        8290903746318812978 => {
            *cp = '\0' as i32 as ::core::ffi::c_char;
        }
        _ => {
            *__errno_location() = ERANGE;
            buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    sha512_init_ctx(&raw mut ctx);
    sha512_finish_ctx(
        &raw mut ctx,
        &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    explicit_bzero(
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as size_t,
    );
    explicit_bzero(p_bytes as *mut ::core::ffi::c_void, key_len);
    explicit_bzero(s_bytes as *mut ::core::ffi::c_void, salt_len);
    explicit_bzero(
        &raw mut ctx as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<sha512_ctx>() as size_t,
    );
    explicit_bzero(
        &raw mut alt_ctx as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<sha512_ctx>() as size_t,
    );
    let mut current_block_277: u64;
    if !copied_key.is_null() {
        current_block_277 = 18368972393688527475;
    } else {
        current_block_277 = 10029375464402185584;
    }
    match current_block_277 {
        18368972393688527475 => {
            explicit_bzero(copied_key as *mut ::core::ffi::c_void, key_len);
        }
        _ => {}
    }
    let mut current_block_280: u64;
    if !copied_salt.is_null() {
        current_block_280 = 13273562938126804119;
    } else {
        current_block_280 = 15455430299222214173;
    }
    match current_block_280 {
        13273562938126804119 => {
            explicit_bzero(copied_salt as *mut ::core::ffi::c_void, salt_len);
        }
        _ => {}
    }
    let mut current_block_286: u64;
    if !tmp_key.is_null() {
        current_block_286 = 6813271534392596583;
    } else {
        current_block_286 = 2493083811365744214;
    }
    match current_block_286 {
        6813271534392596583 => {
            let mut current_block_282: u64;
            if use_heap_key as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_282 = 651423095317721733;
            } else {
                current_block_282 = 2603304679309198903;
            }
            match current_block_282 {
                651423095317721733 => {
                    _efree(tmp_key as *mut ::core::ffi::c_void);
                }
                _ => {}
            }
        }
        _ => {}
    }
    let mut current_block_292: u64;
    if !tmp_salt.is_null() {
        current_block_292 = 17478354070635831526;
    } else {
        current_block_292 = 8919772728699958341;
    }
    match current_block_292 {
        17478354070635831526 => {
            let mut current_block_288: u64;
            if use_heap_salt as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_288 = 6904192590735624125;
            } else {
                current_block_288 = 5913497314667414582;
            }
            match current_block_288 {
                6904192590735624125 => {
                    _efree(tmp_salt as *mut ::core::ffi::c_void);
                }
                _ => {}
            }
        }
        _ => {}
    }
    let mut current_block_294: u64;
    if use_heap_p_bytes as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_294 = 5570191647560941737;
    } else {
        current_block_294 = 5564518856185825108;
    }
    match current_block_294 {
        5570191647560941737 => {
            _efree(p_bytes as *mut ::core::ffi::c_void);
        }
        _ => {}
    }
    let mut current_block_298: u64;
    if use_heap_s_bytes as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_298 = 17222848433855212006;
    } else {
        current_block_298 = 10453323034968249808;
    }
    match current_block_298 {
        17222848433855212006 => {
            _efree(s_bytes as *mut ::core::ffi::c_void);
        }
        _ => {}
    }
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn php_sha512_crypt(
    mut key: *const ::core::ffi::c_char,
    mut salt: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    static mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >() as *mut ::core::ffi::c_char;
    static mut buflen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut needed: ::core::ffi::c_int = (::core::mem::size_of::<
        [::core::ffi::c_char; 4],
    >() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
        .wrapping_add(9 as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(strlen(salt) as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(86 as usize)
        .wrapping_add(1 as usize) as ::core::ffi::c_int;
    let mut current_block_5: u64;
    if buflen < needed {
        current_block_5 = 16668937799742929182;
    } else {
        current_block_5 = 11875828834189669668;
    }
    match current_block_5 {
        16668937799742929182 => {
            let mut new_buffer: *mut ::core::ffi::c_char = realloc(
                buffer as *mut ::core::ffi::c_void,
                needed as size_t,
            ) as *mut ::core::ffi::c_char;
            let mut current_block_1: u64;
            if new_buffer.is_null() {
                current_block_1 = 4988723283678924448;
            } else {
                current_block_1 = 10680521327981672866;
            }
            match current_block_1 {
                10680521327981672866 => {}
                _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
            }
            buffer = new_buffer;
            buflen = needed;
        }
        _ => {}
    }
    return php_sha512_crypt_r(key, salt, buffer, buflen);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
