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
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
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
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sha256_ctx {
    pub H: [uint32_t; 8],
    pub total: [uint32_t; 2],
    pub buflen: uint32_t,
    pub buffer: [::core::ffi::c_char; 128],
}
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
#[no_mangle]
pub unsafe extern "C" fn __php_stpncpy(
    mut dst: *mut ::core::ffi::c_char,
    mut src: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_char {
    let mut n: size_t = strlen(src);
    let mut current_block_1: u64;
    if n > len {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 8258075665625361029;
    }
    match current_block_1 {
        792017965103506125 => {
            n = len;
        }
        _ => {}
    }
    return strncpy(dst, src, len).offset(n as isize);
}
static mut fillbuf: [::core::ffi::c_uchar; 64] = [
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
];
static mut K: [uint32_t; 64] = [
    0x428a2f98 as ::core::ffi::c_int as uint32_t,
    0x71374491 as ::core::ffi::c_int as uint32_t,
    0xb5c0fbcf as ::core::ffi::c_uint,
    0xe9b5dba5 as ::core::ffi::c_uint,
    0x3956c25b as ::core::ffi::c_int as uint32_t,
    0x59f111f1 as ::core::ffi::c_int as uint32_t,
    0x923f82a4 as ::core::ffi::c_uint,
    0xab1c5ed5 as ::core::ffi::c_uint,
    0xd807aa98 as ::core::ffi::c_uint,
    0x12835b01 as ::core::ffi::c_int as uint32_t,
    0x243185be as ::core::ffi::c_int as uint32_t,
    0x550c7dc3 as ::core::ffi::c_int as uint32_t,
    0x72be5d74 as ::core::ffi::c_int as uint32_t,
    0x80deb1fe as ::core::ffi::c_uint,
    0x9bdc06a7 as ::core::ffi::c_uint,
    0xc19bf174 as ::core::ffi::c_uint,
    0xe49b69c1 as ::core::ffi::c_uint,
    0xefbe4786 as ::core::ffi::c_uint,
    0xfc19dc6 as ::core::ffi::c_int as uint32_t,
    0x240ca1cc as ::core::ffi::c_int as uint32_t,
    0x2de92c6f as ::core::ffi::c_int as uint32_t,
    0x4a7484aa as ::core::ffi::c_int as uint32_t,
    0x5cb0a9dc as ::core::ffi::c_int as uint32_t,
    0x76f988da as ::core::ffi::c_int as uint32_t,
    0x983e5152 as ::core::ffi::c_uint,
    0xa831c66d as ::core::ffi::c_uint,
    0xb00327c8 as ::core::ffi::c_uint,
    0xbf597fc7 as ::core::ffi::c_uint,
    0xc6e00bf3 as ::core::ffi::c_uint,
    0xd5a79147 as ::core::ffi::c_uint,
    0x6ca6351 as ::core::ffi::c_int as uint32_t,
    0x14292967 as ::core::ffi::c_int as uint32_t,
    0x27b70a85 as ::core::ffi::c_int as uint32_t,
    0x2e1b2138 as ::core::ffi::c_int as uint32_t,
    0x4d2c6dfc as ::core::ffi::c_int as uint32_t,
    0x53380d13 as ::core::ffi::c_int as uint32_t,
    0x650a7354 as ::core::ffi::c_int as uint32_t,
    0x766a0abb as ::core::ffi::c_int as uint32_t,
    0x81c2c92e as ::core::ffi::c_uint,
    0x92722c85 as ::core::ffi::c_uint,
    0xa2bfe8a1 as ::core::ffi::c_uint,
    0xa81a664b as ::core::ffi::c_uint,
    0xc24b8b70 as ::core::ffi::c_uint,
    0xc76c51a3 as ::core::ffi::c_uint,
    0xd192e819 as ::core::ffi::c_uint,
    0xd6990624 as ::core::ffi::c_uint,
    0xf40e3585 as ::core::ffi::c_uint,
    0x106aa070 as ::core::ffi::c_int as uint32_t,
    0x19a4c116 as ::core::ffi::c_int as uint32_t,
    0x1e376c08 as ::core::ffi::c_int as uint32_t,
    0x2748774c as ::core::ffi::c_int as uint32_t,
    0x34b0bcb5 as ::core::ffi::c_int as uint32_t,
    0x391c0cb3 as ::core::ffi::c_int as uint32_t,
    0x4ed8aa4a as ::core::ffi::c_int as uint32_t,
    0x5b9cca4f as ::core::ffi::c_int as uint32_t,
    0x682e6ff3 as ::core::ffi::c_int as uint32_t,
    0x748f82ee as ::core::ffi::c_int as uint32_t,
    0x78a5636f as ::core::ffi::c_int as uint32_t,
    0x84c87814 as ::core::ffi::c_uint,
    0x8cc70208 as ::core::ffi::c_uint,
    0x90befffa as ::core::ffi::c_uint,
    0xa4506ceb as ::core::ffi::c_uint,
    0xbef9a3f7 as ::core::ffi::c_uint,
    0xc67178f2 as ::core::ffi::c_uint,
];
unsafe extern "C" fn sha256_process_block(
    mut buffer: *const ::core::ffi::c_void,
    mut len: size_t,
    mut ctx: *mut sha256_ctx,
) {
    let mut words: *const uint32_t = buffer as *const uint32_t;
    let mut nwords: size_t = len
        .wrapping_div(::core::mem::size_of::<uint32_t>() as size_t);
    let mut t: ::core::ffi::c_uint = 0;
    let mut a: uint32_t = (*ctx).H[0 as ::core::ffi::c_int as usize];
    let mut b: uint32_t = (*ctx).H[1 as ::core::ffi::c_int as usize];
    let mut c: uint32_t = (*ctx).H[2 as ::core::ffi::c_int as usize];
    let mut d: uint32_t = (*ctx).H[3 as ::core::ffi::c_int as usize];
    let mut e: uint32_t = (*ctx).H[4 as ::core::ffi::c_int as usize];
    let mut f: uint32_t = (*ctx).H[5 as ::core::ffi::c_int as usize];
    let mut g: uint32_t = (*ctx).H[6 as ::core::ffi::c_int as usize];
    let mut h: uint32_t = (*ctx).H[7 as ::core::ffi::c_int as usize];
    (*ctx).total[0 as ::core::ffi::c_int as usize] = (*ctx)
        .total[0 as ::core::ffi::c_int as usize]
        .wrapping_add(len as uint32_t);
    let mut current_block_2: u64;
    if ((*ctx).total[0 as ::core::ffi::c_int as usize] as size_t) < len {
        current_block_2 = 7095457783677275021;
    } else {
        current_block_2 = 4906268039856690917;
    }
    match current_block_2 {
        7095457783677275021 => {
            (*ctx).total[1 as ::core::ffi::c_int as usize] = (*ctx)
                .total[1 as ::core::ffi::c_int as usize]
                .wrapping_add(1);
        }
        _ => {}
    }
    while nwords > 0 as size_t {
        let mut W: [uint32_t; 64] = [0; 64];
        let mut a_save: uint32_t = a;
        let mut b_save: uint32_t = b;
        let mut c_save: uint32_t = c;
        let mut d_save: uint32_t = d;
        let mut e_save: uint32_t = e;
        let mut f_save: uint32_t = f;
        let mut g_save: uint32_t = g;
        let mut h_save: uint32_t = h;
        t = 0 as ::core::ffi::c_uint;
        while t < 16 as ::core::ffi::c_uint {
            W[t as usize] = *words << 24 as ::core::ffi::c_int
                | (*words & 0xff00 as uint32_t) << 8 as ::core::ffi::c_int
                | *words >> 8 as ::core::ffi::c_int & 0xff00 as uint32_t
                | *words >> 24 as ::core::ffi::c_int;
            words = words.offset(1);
            t = t.wrapping_add(1);
        }
        t = 16 as ::core::ffi::c_uint;
        while t < 64 as ::core::ffi::c_uint {
            W[t as usize] = ((W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                >> 17 as ::core::ffi::c_int
                | W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                    << 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int)
                ^ (W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                    >> 19 as ::core::ffi::c_int
                    | W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                        << 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int)
                ^ W[t.wrapping_sub(2 as ::core::ffi::c_uint) as usize]
                    >> 10 as ::core::ffi::c_int)
                .wrapping_add(W[t.wrapping_sub(7 as ::core::ffi::c_uint) as usize])
                .wrapping_add(
                    (W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                        >> 7 as ::core::ffi::c_int
                        | W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                            << 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                        ^ (W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                            >> 18 as ::core::ffi::c_int
                            | W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                                << 32 as ::core::ffi::c_int - 18 as ::core::ffi::c_int)
                        ^ W[t.wrapping_sub(15 as ::core::ffi::c_uint) as usize]
                            >> 3 as ::core::ffi::c_int,
                )
                .wrapping_add(W[t.wrapping_sub(16 as ::core::ffi::c_uint) as usize]);
            t = t.wrapping_add(1);
        }
        t = 0 as ::core::ffi::c_uint;
        while t < 64 as ::core::ffi::c_uint {
            let mut T1: uint32_t = h
                .wrapping_add(
                    (e >> 6 as ::core::ffi::c_int
                        | e << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                        ^ (e >> 11 as ::core::ffi::c_int
                            | e << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                        ^ (e >> 25 as ::core::ffi::c_int
                            | e << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int),
                )
                .wrapping_add(e & f ^ !e & g)
                .wrapping_add(K[t as usize])
                .wrapping_add(W[t as usize]);
            let mut T2: uint32_t = ((a >> 2 as ::core::ffi::c_int
                | a << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (a >> 13 as ::core::ffi::c_int
                    | a << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (a >> 22 as ::core::ffi::c_int
                    | a << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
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
unsafe extern "C" fn sha256_init_ctx(mut ctx: *mut sha256_ctx) {
    (*ctx).H[0 as ::core::ffi::c_int as usize] = 0x6a09e667 as uint32_t;
    (*ctx).H[1 as ::core::ffi::c_int as usize] = 0xbb67ae85 as ::core::ffi::c_uint
        as uint32_t;
    (*ctx).H[2 as ::core::ffi::c_int as usize] = 0x3c6ef372 as uint32_t;
    (*ctx).H[3 as ::core::ffi::c_int as usize] = 0xa54ff53a as ::core::ffi::c_uint
        as uint32_t;
    (*ctx).H[4 as ::core::ffi::c_int as usize] = 0x510e527f as uint32_t;
    (*ctx).H[5 as ::core::ffi::c_int as usize] = 0x9b05688c as ::core::ffi::c_uint
        as uint32_t;
    (*ctx).H[6 as ::core::ffi::c_int as usize] = 0x1f83d9ab as uint32_t;
    (*ctx).H[7 as ::core::ffi::c_int as usize] = 0x5be0cd19 as uint32_t;
    (*ctx).total[1 as ::core::ffi::c_int as usize] = 0 as uint32_t;
    (*ctx).total[0 as ::core::ffi::c_int as usize] = (*ctx)
        .total[1 as ::core::ffi::c_int as usize];
    (*ctx).buflen = 0 as uint32_t;
}
unsafe extern "C" fn sha256_finish_ctx(
    mut ctx: *mut sha256_ctx,
    mut resbuf: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut bytes: uint32_t = (*ctx).buflen;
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
    pad = (if bytes >= 56 as uint32_t {
        ((64 as ::core::ffi::c_int + 56 as ::core::ffi::c_int) as uint32_t)
            .wrapping_sub(bytes)
    } else {
        (56 as uint32_t).wrapping_sub(bytes)
    }) as size_t;
    memcpy(
        (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char).offset(bytes as isize)
            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw const fillbuf as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        pad,
    );
    *((&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
        .offset((bytes as size_t).wrapping_add(pad).wrapping_add(4 as size_t) as isize)
        as *mut ::core::ffi::c_char as *mut uint32_t) = ((*ctx)
        .total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int)
        << 24 as ::core::ffi::c_int
        | ((*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            & 0xff00 as uint32_t) << 8 as ::core::ffi::c_int
        | (*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            >> 8 as ::core::ffi::c_int & 0xff00 as uint32_t
        | (*ctx).total[0 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            >> 24 as ::core::ffi::c_int;
    *((&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
        .offset((bytes as size_t).wrapping_add(pad) as isize) as *mut ::core::ffi::c_char
        as *mut uint32_t) = ((*ctx).total[1 as ::core::ffi::c_int as usize]
        << 3 as ::core::ffi::c_int
        | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 29 as ::core::ffi::c_int)
        << 24 as ::core::ffi::c_int
        | (((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 29 as ::core::ffi::c_int)
            & 0xff00 as uint32_t) << 8 as ::core::ffi::c_int
        | ((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 29 as ::core::ffi::c_int)
            >> 8 as ::core::ffi::c_int & 0xff00 as uint32_t
        | ((*ctx).total[1 as ::core::ffi::c_int as usize] << 3 as ::core::ffi::c_int
            | (*ctx).total[0 as ::core::ffi::c_int as usize] >> 29 as ::core::ffi::c_int)
            >> 24 as ::core::ffi::c_int;
    sha256_process_block(
        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (bytes as size_t).wrapping_add(pad).wrapping_add(8 as size_t),
        ctx,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < 8 as ::core::ffi::c_uint {
        *(resbuf as *mut uint32_t).offset(i as isize) = (*ctx).H[i as usize]
            << 24 as ::core::ffi::c_int
            | ((*ctx).H[i as usize] & 0xff00 as uint32_t) << 8 as ::core::ffi::c_int
            | (*ctx).H[i as usize] >> 8 as ::core::ffi::c_int & 0xff00 as uint32_t
            | (*ctx).H[i as usize] >> 24 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    return resbuf;
}
unsafe extern "C" fn sha256_process_bytes(
    mut buffer: *const ::core::ffi::c_void,
    mut len: size_t,
    mut ctx: *mut sha256_ctx,
) {
    let mut current_block_9: u64;
    if (*ctx).buflen != 0 as uint32_t {
        current_block_9 = 18088007599891946824;
    } else {
        current_block_9 = 10886091980245723256;
    }
    match current_block_9 {
        18088007599891946824 => {
            let mut left_over: size_t = (*ctx).buflen as size_t;
            let mut add: size_t = if (128 as size_t).wrapping_sub(left_over) > len {
                len
            } else {
                (128 as size_t).wrapping_sub(left_over)
            };
            memcpy(
                (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
                    .offset(left_over as isize) as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                buffer,
                add,
            );
            (*ctx).buflen = (*ctx).buflen.wrapping_add(add as uint32_t);
            let mut current_block_5: u64;
            if (*ctx).buflen > 64 as uint32_t {
                current_block_5 = 14155750587950065367;
            } else {
                current_block_5 = 15427931788582360902;
            }
            match current_block_5 {
                14155750587950065367 => {
                    sha256_process_block(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        ((*ctx).buflen & !(63 as ::core::ffi::c_int) as uint32_t)
                            as size_t,
                        ctx,
                    );
                    (*ctx).buflen &= 63 as uint32_t;
                    memcpy(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
                            .offset(
                                (left_over.wrapping_add(add)
                                    & !(63 as ::core::ffi::c_int) as size_t) as isize,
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
    if len >= 64 as size_t {
        current_block_21 = 13513818773234778473;
    } else {
        current_block_21 = 15652330335145281839;
    }
    match current_block_21 {
        13513818773234778473 => {
            let mut current_block_19: u64;
            if (buffer as uintptr_t).wrapping_rem(::core::mem::align_of::<uint32_t>())
                != 0 as uintptr_t
            {
                current_block_19 = 13183875560443969876;
            } else {
                current_block_19 = 1394248824506584008;
            }
            match current_block_19 {
                1394248824506584008 => {
                    sha256_process_block(
                        buffer,
                        len & !(63 as ::core::ffi::c_int) as size_t,
                        ctx,
                    );
                    buffer = (buffer as *const ::core::ffi::c_char)
                        .offset((len & !(63 as ::core::ffi::c_int) as size_t) as isize)
                        as *const ::core::ffi::c_void;
                    len &= 63 as size_t;
                }
                _ => {
                    while len > 64 as size_t {
                        sha256_process_block(
                            memcpy(
                                &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                buffer,
                                64 as size_t,
                            ),
                            64 as size_t,
                            ctx,
                        );
                        buffer = (buffer as *const ::core::ffi::c_char)
                            .offset(64 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void;
                        len = len.wrapping_sub(64 as size_t);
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
            if left_over_0 >= 64 as size_t {
                current_block_28 = 26972500619410423;
            } else {
                current_block_28 = 5634871135123216486;
            }
            match current_block_28 {
                26972500619410423 => {
                    sha256_process_block(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        64 as size_t,
                        ctx,
                    );
                    left_over_0 = left_over_0.wrapping_sub(64 as size_t);
                    memcpy(
                        &raw mut (*ctx).buffer as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*ctx).buffer as *mut ::core::ffi::c_char)
                            .offset(64 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        left_over_0,
                    );
                }
                _ => {}
            }
            (*ctx).buflen = left_over_0 as uint32_t;
        }
        _ => {}
    };
}
static mut sha256_salt_prefix: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"$5$\0")
};
static mut sha256_rounds_prefix: [::core::ffi::c_char; 8] = unsafe {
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
pub unsafe extern "C" fn php_sha256_crypt_r(
    mut key: *const ::core::ffi::c_char,
    mut salt: *const ::core::ffi::c_char,
    mut buffer: *mut ::core::ffi::c_char,
    mut buflen: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut alt_result: [::core::ffi::c_uchar; 32] = [0; 32];
    let mut temp_result: [::core::ffi::c_uchar; 32] = [0; 32];
    let mut ctx: sha256_ctx = sha256_ctx {
        H: [0; 8],
        total: [0; 2],
        buflen: 0,
        buffer: [0; 128],
    };
    let mut alt_ctx: sha256_ctx = sha256_ctx {
        H: [0; 8],
        total: [0; 2],
        buflen: 0,
        buffer: [0; 128],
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
        &raw const sha256_salt_prefix as *const ::core::ffi::c_char,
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
        &raw const sha256_rounds_prefix as *const ::core::ffi::c_char,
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
    if (key as uintptr_t).wrapping_rem(::core::mem::align_of::<uint32_t>())
        != 0 as uintptr_t
    {
        current_block_21 = 2668756484064249700;
    } else {
        current_block_21 = 10043043949733653460;
    }
    match current_block_21 {
        2668756484064249700 => {
            use_heap_key = (key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0;
            tmp_key = (if use_heap_key as ::core::ffi::c_int != 0 {
                if 0 != 0 {
                    if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 8 as size_t
                    {
                        _emalloc_8()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 16 as size_t
                    {
                        _emalloc_16()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 24 as size_t
                    {
                        _emalloc_24()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 32 as size_t
                    {
                        _emalloc_32()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 40 as size_t
                    {
                        _emalloc_40()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 48 as size_t
                    {
                        _emalloc_48()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 56 as size_t
                    {
                        _emalloc_56()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 64 as size_t
                    {
                        _emalloc_64()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 80 as size_t
                    {
                        _emalloc_80()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 96 as size_t
                    {
                        _emalloc_96()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 112 as size_t
                    {
                        _emalloc_112()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 128 as size_t
                    {
                        _emalloc_128()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 160 as size_t
                    {
                        _emalloc_160()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 192 as size_t
                    {
                        _emalloc_192()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 224 as size_t
                    {
                        _emalloc_224()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 256 as size_t
                    {
                        _emalloc_256()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 320 as size_t
                    {
                        _emalloc_320()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 384 as size_t
                    {
                        _emalloc_384()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 448 as size_t
                    {
                        _emalloc_448()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 512 as size_t
                    {
                        _emalloc_512()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 640 as size_t
                    {
                        _emalloc_640()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 768 as size_t
                    {
                        _emalloc_768()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 896 as size_t
                    {
                        _emalloc_896()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1024 as size_t
                    {
                        _emalloc_1024()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1280 as size_t
                    {
                        _emalloc_1280()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1536 as size_t
                    {
                        _emalloc_1536()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1792 as size_t
                    {
                        _emalloc_1792()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 2048 as size_t
                    {
                        _emalloc_2048()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 2560 as size_t
                    {
                        _emalloc_2560()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 3072 as size_t
                    {
                        _emalloc_3072()
                    } else if key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            key_len.wrapping_add(::core::mem::align_of::<uint32_t>()),
                        )
                    } else {
                        _emalloc_huge(
                            key_len.wrapping_add(::core::mem::align_of::<uint32_t>()),
                        )
                    }
                } else {
                    _emalloc(key_len.wrapping_add(::core::mem::align_of::<uint32_t>()))
                }
            } else {
                alloca_allocations
                    .push(
                        ::std::vec::from_elem(
                            0,
                            key_len.wrapping_add(::core::mem::align_of::<uint32_t>())
                                as usize,
                        ),
                    );
                alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
            }) as *mut ::core::ffi::c_char;
            copied_key = memcpy(
                tmp_key
                    .offset(::core::mem::align_of::<uint32_t>() as isize)
                    .offset(
                        -((tmp_key as uintptr_t)
                            .wrapping_rem(::core::mem::align_of::<uint32_t>()) as isize),
                    ) as *mut ::core::ffi::c_void,
                key as *const ::core::ffi::c_void,
                key_len,
            ) as *mut ::core::ffi::c_char;
            key = copied_key;
        }
        _ => {}
    }
    let mut current_block_26: u64;
    if (salt as uintptr_t).wrapping_rem(::core::mem::align_of::<uint32_t>())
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
                .wrapping_add(::core::mem::align_of::<uint32_t>())
                > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0;
            tmp_salt = (if use_heap_salt as ::core::ffi::c_int != 0 {
                if 0 != 0 {
                    if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>()) <= 8 as size_t
                    {
                        _emalloc_8()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 16 as size_t
                    {
                        _emalloc_16()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 24 as size_t
                    {
                        _emalloc_24()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 32 as size_t
                    {
                        _emalloc_32()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 40 as size_t
                    {
                        _emalloc_40()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 48 as size_t
                    {
                        _emalloc_48()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 56 as size_t
                    {
                        _emalloc_56()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 64 as size_t
                    {
                        _emalloc_64()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 80 as size_t
                    {
                        _emalloc_80()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 96 as size_t
                    {
                        _emalloc_96()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 112 as size_t
                    {
                        _emalloc_112()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 128 as size_t
                    {
                        _emalloc_128()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 160 as size_t
                    {
                        _emalloc_160()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 192 as size_t
                    {
                        _emalloc_192()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 224 as size_t
                    {
                        _emalloc_224()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 256 as size_t
                    {
                        _emalloc_256()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 320 as size_t
                    {
                        _emalloc_320()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 384 as size_t
                    {
                        _emalloc_384()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 448 as size_t
                    {
                        _emalloc_448()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 512 as size_t
                    {
                        _emalloc_512()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 640 as size_t
                    {
                        _emalloc_640()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 768 as size_t
                    {
                        _emalloc_768()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 896 as size_t
                    {
                        _emalloc_896()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1024 as size_t
                    {
                        _emalloc_1024()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1280 as size_t
                    {
                        _emalloc_1280()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1536 as size_t
                    {
                        _emalloc_1536()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 1792 as size_t
                    {
                        _emalloc_1792()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 2048 as size_t
                    {
                        _emalloc_2048()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 2560 as size_t
                    {
                        _emalloc_2560()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= 3072 as size_t
                    {
                        _emalloc_3072()
                    } else if salt_len
                        .wrapping_add(1 as size_t)
                        .wrapping_add(::core::mem::align_of::<uint32_t>())
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            salt_len
                                .wrapping_add(1 as size_t)
                                .wrapping_add(::core::mem::align_of::<uint32_t>()),
                        )
                    } else {
                        _emalloc_huge(
                            salt_len
                                .wrapping_add(1 as size_t)
                                .wrapping_add(::core::mem::align_of::<uint32_t>()),
                        )
                    }
                } else {
                    _emalloc(
                        salt_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(::core::mem::align_of::<uint32_t>()),
                    )
                }
            } else {
                alloca_allocations
                    .push(
                        ::std::vec::from_elem(
                            0,
                            salt_len
                                .wrapping_add(1 as size_t)
                                .wrapping_add(::core::mem::align_of::<uint32_t>()) as usize,
                        ),
                    );
                alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
            }) as *mut ::core::ffi::c_char;
            copied_salt = memcpy(
                tmp_salt
                    .offset(::core::mem::align_of::<uint32_t>() as isize)
                    .offset(
                        -((tmp_salt as uintptr_t)
                            .wrapping_rem(::core::mem::align_of::<uint32_t>()) as isize),
                    ) as *mut ::core::ffi::c_void,
                salt as *const ::core::ffi::c_void,
                salt_len,
            ) as *mut ::core::ffi::c_char;
            salt = copied_salt;
            *copied_salt.offset(salt_len as isize) = 0 as ::core::ffi::c_char;
        }
        _ => {}
    }
    sha256_init_ctx(&raw mut ctx);
    sha256_process_bytes(key as *const ::core::ffi::c_void, key_len, &raw mut ctx);
    sha256_process_bytes(salt as *const ::core::ffi::c_void, salt_len, &raw mut ctx);
    sha256_init_ctx(&raw mut alt_ctx);
    sha256_process_bytes(key as *const ::core::ffi::c_void, key_len, &raw mut alt_ctx);
    sha256_process_bytes(salt as *const ::core::ffi::c_void, salt_len, &raw mut alt_ctx);
    sha256_process_bytes(key as *const ::core::ffi::c_void, key_len, &raw mut alt_ctx);
    sha256_finish_ctx(
        &raw mut alt_ctx,
        &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    cnt = key_len;
    while cnt > 32 as size_t {
        sha256_process_bytes(
            &raw mut alt_result as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            32 as size_t,
            &raw mut ctx,
        );
        cnt = cnt.wrapping_sub(32 as size_t);
    }
    sha256_process_bytes(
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
                sha256_process_bytes(
                    key as *const ::core::ffi::c_void,
                    key_len,
                    &raw mut ctx,
                );
            }
            _ => {
                sha256_process_bytes(
                    &raw mut alt_result as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    32 as size_t,
                    &raw mut ctx,
                );
            }
        }
        cnt >>= 1 as ::core::ffi::c_int;
    }
    sha256_finish_ctx(
        &raw mut ctx,
        &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    sha256_init_ctx(&raw mut alt_ctx);
    cnt = 0 as size_t;
    while cnt < key_len {
        sha256_process_bytes(
            key as *const ::core::ffi::c_void,
            key_len,
            &raw mut alt_ctx,
        );
        cnt = cnt.wrapping_add(1);
    }
    sha256_finish_ctx(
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
    while cnt >= 32 as size_t {
        cp = zend_mempcpy(
            cp as *mut ::core::ffi::c_void,
            &raw mut temp_result as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            32 as size_t,
        ) as *mut ::core::ffi::c_char;
        cnt = cnt.wrapping_sub(32 as size_t);
    }
    memcpy(
        cp as *mut ::core::ffi::c_void,
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        cnt,
    );
    sha256_init_ctx(&raw mut alt_ctx);
    cnt = 0 as size_t;
    while cnt
        < (16 as ::core::ffi::c_int
            + alt_result[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            as size_t
    {
        sha256_process_bytes(
            salt as *const ::core::ffi::c_void,
            salt_len,
            &raw mut alt_ctx,
        );
        cnt = cnt.wrapping_add(1);
    }
    sha256_finish_ctx(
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
    while cnt >= 32 as size_t {
        cp = zend_mempcpy(
            cp as *mut ::core::ffi::c_void,
            &raw mut temp_result as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            32 as size_t,
        ) as *mut ::core::ffi::c_char;
        cnt = cnt.wrapping_sub(32 as size_t);
    }
    memcpy(
        cp as *mut ::core::ffi::c_void,
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        cnt,
    );
    cnt = 0 as size_t;
    while cnt < rounds {
        sha256_init_ctx(&raw mut ctx);
        let mut current_block_81: u64;
        if cnt & 1 as size_t != 0 as size_t {
            current_block_81 = 4216521074440650966;
        } else {
            current_block_81 = 10853015579903106591;
        }
        match current_block_81 {
            10853015579903106591 => {
                sha256_process_bytes(
                    &raw mut alt_result as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    32 as size_t,
                    &raw mut ctx,
                );
            }
            _ => {
                sha256_process_bytes(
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
                sha256_process_bytes(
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
                sha256_process_bytes(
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
                sha256_process_bytes(
                    p_bytes as *const ::core::ffi::c_void,
                    key_len,
                    &raw mut ctx,
                );
            }
            _ => {
                sha256_process_bytes(
                    &raw mut alt_result as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    32 as size_t,
                    &raw mut ctx,
                );
            }
        }
        sha256_finish_ctx(
            &raw mut ctx,
            &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
        cnt = cnt.wrapping_add(1);
    }
    cp = __php_stpncpy(
        buffer,
        &raw const sha256_salt_prefix as *const ::core::ffi::c_char,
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
                &raw const sha256_rounds_prefix as *const ::core::ffi::c_char,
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
        -= if (if 0 as ::core::ffi::c_int > buflen {
            0 as ::core::ffi::c_int
        } else {
            buflen
        }) < salt_len as ::core::ffi::c_int
        {
            if 0 as ::core::ffi::c_int > buflen {
                0 as ::core::ffi::c_int
            } else {
                buflen
            }
        } else {
            salt_len as ::core::ffi::c_int
        };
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
        | (alt_result[10 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[20 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
    let mut w_0: ::core::ffi::c_uint = ((alt_result[21 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[11 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
    let mut w_1: ::core::ffi::c_uint = ((alt_result[12 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[22 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
        | (alt_result[13 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[23 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
    let mut w_3: ::core::ffi::c_uint = ((alt_result[24 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[14 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
    let mut w_4: ::core::ffi::c_uint = ((alt_result[15 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[25 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
        | (alt_result[16 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[26 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
    let mut w_6: ::core::ffi::c_uint = ((alt_result[27 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[17 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
    let mut w_7: ::core::ffi::c_uint = ((alt_result[18 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | (alt_result[28 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
        | (alt_result[19 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[29 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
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
    let mut w_9: ::core::ffi::c_uint = ((0 as ::core::ffi::c_int)
        << 16 as ::core::ffi::c_int
        | (alt_result[31 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | alt_result[30 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut n_10: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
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
    let mut current_block_189: u64;
    if buflen <= 0 as ::core::ffi::c_int {
        current_block_189 = 7371321987304394147;
    } else {
        current_block_189 = 15663981557480382173;
    }
    match current_block_189 {
        15663981557480382173 => {
            *cp = '\0' as i32 as ::core::ffi::c_char;
        }
        _ => {
            *__errno_location() = ERANGE;
            buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    sha256_init_ctx(&raw mut ctx);
    sha256_finish_ctx(
        &raw mut ctx,
        &raw mut alt_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    explicit_bzero(
        &raw mut temp_result as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as size_t,
    );
    explicit_bzero(p_bytes as *mut ::core::ffi::c_void, key_len);
    explicit_bzero(s_bytes as *mut ::core::ffi::c_void, salt_len);
    explicit_bzero(
        &raw mut ctx as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<sha256_ctx>() as size_t,
    );
    explicit_bzero(
        &raw mut alt_ctx as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<sha256_ctx>() as size_t,
    );
    let mut current_block_199: u64;
    if !copied_key.is_null() {
        current_block_199 = 17648591037158480576;
    } else {
        current_block_199 = 242220637564940144;
    }
    match current_block_199 {
        17648591037158480576 => {
            explicit_bzero(copied_key as *mut ::core::ffi::c_void, key_len);
        }
        _ => {}
    }
    let mut current_block_202: u64;
    if !copied_salt.is_null() {
        current_block_202 = 4127803603908737533;
    } else {
        current_block_202 = 10996290961880923853;
    }
    match current_block_202 {
        4127803603908737533 => {
            explicit_bzero(copied_salt as *mut ::core::ffi::c_void, salt_len);
        }
        _ => {}
    }
    let mut current_block_208: u64;
    if !tmp_key.is_null() {
        current_block_208 = 18009804086567542307;
    } else {
        current_block_208 = 857031028540284188;
    }
    match current_block_208 {
        18009804086567542307 => {
            let mut current_block_204: u64;
            if use_heap_key as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_204 = 10405920230221879620;
            } else {
                current_block_204 = 7238532450961708898;
            }
            match current_block_204 {
                10405920230221879620 => {
                    _efree(tmp_key as *mut ::core::ffi::c_void);
                }
                _ => {}
            }
        }
        _ => {}
    }
    let mut current_block_214: u64;
    if !tmp_salt.is_null() {
        current_block_214 = 16107425721173356396;
    } else {
        current_block_214 = 8551376836414271792;
    }
    match current_block_214 {
        16107425721173356396 => {
            let mut current_block_210: u64;
            if use_heap_salt as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_210 = 18312853480645871422;
            } else {
                current_block_210 = 8305917028529872889;
            }
            match current_block_210 {
                18312853480645871422 => {
                    _efree(tmp_salt as *mut ::core::ffi::c_void);
                }
                _ => {}
            }
        }
        _ => {}
    }
    let mut current_block_216: u64;
    if use_heap_p_bytes as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_216 = 10710847385228534238;
    } else {
        current_block_216 = 5127850565928544452;
    }
    match current_block_216 {
        10710847385228534238 => {
            _efree(p_bytes as *mut ::core::ffi::c_void);
        }
        _ => {}
    }
    let mut current_block_220: u64;
    if use_heap_s_bytes as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_220 = 12467039471581323981;
    } else {
        current_block_220 = 4877859826192283278;
    }
    match current_block_220 {
        12467039471581323981 => {
            _efree(s_bytes as *mut ::core::ffi::c_void);
        }
        _ => {}
    }
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn php_sha256_crypt(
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
        .wrapping_add(strlen(salt) as ::core::ffi::c_int as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(43 as usize)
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
    return php_sha256_crypt_r(key, salt, buffer, buflen);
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
