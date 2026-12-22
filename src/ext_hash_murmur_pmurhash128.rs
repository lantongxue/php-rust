#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(raw_ref_op)]
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub u8_0: [uint8_t; 2],
    pub u16_0: uint16_t,
}
static mut EndianMix: C2RustUnnamed = C2RustUnnamed {
    u8_0: [
        1 as ::core::ffi::c_int as uint8_t,
        0 as ::core::ffi::c_int as uint8_t,
    ],
};
#[inline(always)]
unsafe extern "C" fn IsBigEndian() -> ::core::ffi::c_int {
    return (EndianMix.u16_0 as ::core::ffi::c_int != 1 as ::core::ffi::c_int)
        as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn getblock32(p: *const uint32_t, i: ::core::ffi::c_int) -> uint32_t {
    if IsBigEndian() != 0 {
        return ::core::ptr::read_unaligned(p.offset(i as isize)).swap_bytes();
    } else {
        return ::core::ptr::read_unaligned(p.offset(i as isize));
    };
}
#[inline(always)]
unsafe extern "C" fn getblock64(p: *const uint64_t, i: ::core::ffi::c_int) -> uint64_t {
    if IsBigEndian() != 0 {
        return ::core::ptr::read_unaligned(p.offset(i as isize)).swap_bytes();
    } else {
        return ::core::ptr::read_unaligned(p.offset(i as isize));
    };
}
#[inline(always)]
unsafe extern "C" fn fmix32(mut h: uint32_t) -> uint32_t {
    h ^= h >> 16 as ::core::ffi::c_int;
    h = (h as ::core::ffi::c_uint).wrapping_mul(0x85ebca6b as ::core::ffi::c_uint) as uint32_t
        as uint32_t;
    h ^= h >> 13 as ::core::ffi::c_int;
    h = (h as ::core::ffi::c_uint).wrapping_mul(0xc2b2ae35 as ::core::ffi::c_uint) as uint32_t
        as uint32_t;
    h ^= h >> 16 as ::core::ffi::c_int;
    return h;
}
#[inline(always)]
unsafe extern "C" fn fmix64(mut k: uint64_t) -> uint64_t {
    k ^= k >> 33 as ::core::ffi::c_int;
    k = (k as ::core::ffi::c_ulonglong).wrapping_mul(0xff51afd7ed558ccd as ::core::ffi::c_ulonglong)
        as uint64_t as uint64_t;
    k ^= k >> 33 as ::core::ffi::c_int;
    k = (k as ::core::ffi::c_ulonglong).wrapping_mul(0xc4ceb9fe1a85ec53 as ::core::ffi::c_ulonglong)
        as uint64_t as uint64_t;
    k ^= k >> 33 as ::core::ffi::c_int;
    return k;
}
static mut kC1: uint32_t = 0x239b961b as uint32_t;
static mut kC2: uint32_t = 0xab0e9789 as uint32_t;
static mut kC3: uint32_t = 0x38b34ae5 as uint32_t;
static mut kC4: uint32_t = 0xa1e38b93 as uint32_t;
#[no_mangle]
pub unsafe extern "C" fn PMurHash128x86_Result(
    mut ph: *const uint32_t,
    mut pcarry: *const uint32_t,
    mut total_length: uint32_t,
    mut out: *mut uint32_t,
) {
    let mut current_block: u64;
    let mut h1: uint32_t = *ph.offset(0 as ::core::ffi::c_int as isize);
    let mut h2: uint32_t = *ph.offset(1 as ::core::ffi::c_int as isize);
    let mut h3: uint32_t = *ph.offset(2 as ::core::ffi::c_int as isize);
    let mut h4: uint32_t = *ph.offset(3 as ::core::ffi::c_int as isize);
    let mut k1: uint32_t = 0;
    let mut k2: uint32_t = 0;
    let mut k3: uint32_t = 0;
    let mut k4: uint32_t = *pcarry.offset(3 as ::core::ffi::c_int as isize);
    let mut n: ::core::ffi::c_int = (k4 & 15 as uint32_t) as ::core::ffi::c_int;
    match n {
        1 | 2 | 3 | 4 => {
            k1 = *pcarry.offset(0 as ::core::ffi::c_int as isize)
                >> (4 as ::core::ffi::c_int - n) * 8 as ::core::ffi::c_int;
            current_block = 13288368684762092535;
        }
        5 | 6 | 7 | 8 => {
            k2 = *pcarry.offset(1 as ::core::ffi::c_int as isize)
                >> (8 as ::core::ffi::c_int - n) * 8 as ::core::ffi::c_int;
            current_block = 12682049008419858408;
        }
        9 | 10 | 11 | 12 => {
            k3 = *pcarry.offset(2 as ::core::ffi::c_int as isize)
                >> (12 as ::core::ffi::c_int - n) * 8 as ::core::ffi::c_int;
            current_block = 99500372666729529;
        }
        13 | 14 | 15 => {
            k4 >>= (16 as ::core::ffi::c_int - n) * 8 as ::core::ffi::c_int;
            k4 = k4.wrapping_mul(kC4);
            k4 = k4 << 18 as ::core::ffi::c_int
                | k4 >> 32 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
            k4 = k4.wrapping_mul(kC1);
            h4 ^= k4;
            k3 = *pcarry.offset(2 as ::core::ffi::c_int as isize);
            current_block = 99500372666729529;
        }
        _ => {
            current_block = 9052352342842809619;
        }
    }
    match current_block {
        99500372666729529 => {
            k3 = k3.wrapping_mul(kC3);
            k3 = k3 << 17 as ::core::ffi::c_int
                | k3 >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
            k3 = k3.wrapping_mul(kC4);
            h3 ^= k3;
            k2 = *pcarry.offset(1 as ::core::ffi::c_int as isize);
            current_block = 12682049008419858408;
        }
        _ => {}
    }
    match current_block {
        12682049008419858408 => {
            k2 = k2.wrapping_mul(kC2);
            k2 = k2 << 16 as ::core::ffi::c_int
                | k2 >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
            k2 = k2.wrapping_mul(kC3);
            h2 ^= k2;
            k1 = *pcarry.offset(0 as ::core::ffi::c_int as isize);
            current_block = 13288368684762092535;
        }
        _ => {}
    }
    match current_block {
        13288368684762092535 => {
            k1 = k1.wrapping_mul(kC1);
            k1 = k1 << 15 as ::core::ffi::c_int
                | k1 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
            k1 = k1.wrapping_mul(kC2);
            h1 ^= k1;
        }
        _ => {}
    }
    h1 ^= total_length;
    h2 ^= total_length;
    h3 ^= total_length;
    h4 ^= total_length;
    h1 = h1.wrapping_add(h2);
    h1 = h1.wrapping_add(h3);
    h1 = h1.wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);
    h1 = fmix32(h1);
    h2 = fmix32(h2);
    h3 = fmix32(h3);
    h4 = fmix32(h4);
    h1 = h1.wrapping_add(h2);
    h1 = h1.wrapping_add(h3);
    h1 = h1.wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);
    *out.offset(0 as ::core::ffi::c_int as isize) = h1;
    *out.offset(1 as ::core::ffi::c_int as isize) = h2;
    *out.offset(2 as ::core::ffi::c_int as isize) = h3;
    *out.offset(3 as ::core::ffi::c_int as isize) = h4;
}
#[no_mangle]
pub unsafe extern "C" fn PMurHash128x86_Process(
    mut ph: *mut uint32_t,
    mut pcarry: *mut uint32_t,
    key: *const ::core::ffi::c_void,
    mut len: ::core::ffi::c_int,
) {
    let mut h1: uint32_t = *ph.offset(0 as ::core::ffi::c_int as isize);
    let mut h2: uint32_t = *ph.offset(1 as ::core::ffi::c_int as isize);
    let mut h3: uint32_t = *ph.offset(2 as ::core::ffi::c_int as isize);
    let mut h4: uint32_t = *ph.offset(3 as ::core::ffi::c_int as isize);
    let mut k1: uint32_t = *pcarry.offset(0 as ::core::ffi::c_int as isize);
    let mut k2: uint32_t = *pcarry.offset(1 as ::core::ffi::c_int as isize);
    let mut k3: uint32_t = *pcarry.offset(2 as ::core::ffi::c_int as isize);
    let mut k4: uint32_t = *pcarry.offset(3 as ::core::ffi::c_int as isize);
    let mut ptr: *const uint8_t = key as *mut uint8_t;
    let mut end: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut n: ::core::ffi::c_int = (k4 & 15 as uint32_t) as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 16 as ::core::ffi::c_int - n & 15 as ::core::ffi::c_int;
    if i != 0 && i <= len {
        let mut __cnt: ::core::ffi::c_uint = i as ::core::ffi::c_uint;
        loop {
            let fresh8 = __cnt;
            __cnt = __cnt.wrapping_sub(1);
            if !(fresh8 != 0) {
                break;
            }
            match n {
                0 | 1 | 2 | 3 => {
                    let fresh9 = ptr;
                    ptr = ptr.offset(1);
                    k1 = k1 >> 8 as ::core::ffi::c_int
                        | (*fresh9 as uint32_t) << 24 as ::core::ffi::c_int;
                    n += 1;
                }
                4 | 5 | 6 | 7 => {
                    let fresh10 = ptr;
                    ptr = ptr.offset(1);
                    k2 = k2 >> 8 as ::core::ffi::c_int
                        | (*fresh10 as uint32_t) << 24 as ::core::ffi::c_int;
                    n += 1;
                }
                8 | 9 | 10 | 11 => {
                    let fresh11 = ptr;
                    ptr = ptr.offset(1);
                    k3 = k3 >> 8 as ::core::ffi::c_int
                        | (*fresh11 as uint32_t) << 24 as ::core::ffi::c_int;
                    n += 1;
                }
                12 | 13 | 14 => {
                    let fresh12 = ptr;
                    ptr = ptr.offset(1);
                    k4 = k4 >> 8 as ::core::ffi::c_int
                        | (*fresh12 as uint32_t) << 24 as ::core::ffi::c_int;
                    n += 1;
                }
                15 => {
                    let fresh13 = ptr;
                    ptr = ptr.offset(1);
                    k4 = k4 >> 8 as ::core::ffi::c_int
                        | (*fresh13 as uint32_t) << 24 as ::core::ffi::c_int;
                    k1 = k1.wrapping_mul(kC1);
                    k1 = k1 << 15 as ::core::ffi::c_int
                        | k1 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
                    k1 = k1.wrapping_mul(kC2);
                    h1 ^= k1;
                    h1 = h1 << 19 as ::core::ffi::c_int
                        | h1 >> 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int;
                    h1 = h1.wrapping_add(h2);
                    h1 = h1
                        .wrapping_mul(5 as uint32_t)
                        .wrapping_add(0x561ccd1b as uint32_t);
                    k2 = k2.wrapping_mul(kC2);
                    k2 = k2 << 16 as ::core::ffi::c_int
                        | k2 >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
                    k2 = k2.wrapping_mul(kC3);
                    h2 ^= k2;
                    h2 = h2 << 17 as ::core::ffi::c_int
                        | h2 >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
                    h2 = h2.wrapping_add(h3);
                    h2 = h2
                        .wrapping_mul(5 as uint32_t)
                        .wrapping_add(0xbcaa747 as uint32_t);
                    k3 = k3.wrapping_mul(kC3);
                    k3 = k3 << 17 as ::core::ffi::c_int
                        | k3 >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
                    k3 = k3.wrapping_mul(kC4);
                    h3 ^= k3;
                    h3 = h3 << 15 as ::core::ffi::c_int
                        | h3 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
                    h3 = h3.wrapping_add(h4);
                    h3 = h3
                        .wrapping_mul(5 as uint32_t)
                        .wrapping_add(0x96cd1c35 as uint32_t);
                    k4 = k4.wrapping_mul(kC4);
                    k4 = k4 << 18 as ::core::ffi::c_int
                        | k4 >> 32 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
                    k4 = k4.wrapping_mul(kC1);
                    h4 ^= k4;
                    h4 = h4 << 13 as ::core::ffi::c_int
                        | h4 >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
                    h4 = h4.wrapping_add(h1);
                    h4 = h4
                        .wrapping_mul(5 as uint32_t)
                        .wrapping_add(0x32ac3b17 as uint32_t);
                    n = 0 as ::core::ffi::c_int;
                }
                _ => {}
            }
            len -= 1;
        }
    }
    end = ptr.offset((len & !(15 as ::core::ffi::c_int)) as isize);
    while ptr < end {
        k1 = getblock32(ptr as *mut uint32_t, 0 as ::core::ffi::c_int);
        k2 = getblock32(ptr as *mut uint32_t, 1 as ::core::ffi::c_int);
        k3 = getblock32(ptr as *mut uint32_t, 2 as ::core::ffi::c_int);
        k4 = getblock32(ptr as *mut uint32_t, 3 as ::core::ffi::c_int);
        k1 = k1.wrapping_mul(kC1);
        k1 = k1 << 15 as ::core::ffi::c_int
            | k1 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        k1 = k1.wrapping_mul(kC2);
        h1 ^= k1;
        h1 = h1 << 19 as ::core::ffi::c_int
            | h1 >> 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int;
        h1 = h1.wrapping_add(h2);
        h1 = h1
            .wrapping_mul(5 as uint32_t)
            .wrapping_add(0x561ccd1b as uint32_t);
        k2 = k2.wrapping_mul(kC2);
        k2 = k2 << 16 as ::core::ffi::c_int
            | k2 >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
        k2 = k2.wrapping_mul(kC3);
        h2 ^= k2;
        h2 = h2 << 17 as ::core::ffi::c_int
            | h2 >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
        h2 = h2.wrapping_add(h3);
        h2 = h2
            .wrapping_mul(5 as uint32_t)
            .wrapping_add(0xbcaa747 as uint32_t);
        k3 = k3.wrapping_mul(kC3);
        k3 = k3 << 17 as ::core::ffi::c_int
            | k3 >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
        k3 = k3.wrapping_mul(kC4);
        h3 ^= k3;
        h3 = h3 << 15 as ::core::ffi::c_int
            | h3 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        h3 = h3.wrapping_add(h4);
        h3 = h3
            .wrapping_mul(5 as uint32_t)
            .wrapping_add(0x96cd1c35 as uint32_t);
        k4 = k4.wrapping_mul(kC4);
        k4 = k4 << 18 as ::core::ffi::c_int
            | k4 >> 32 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        k4 = k4.wrapping_mul(kC1);
        h4 ^= k4;
        h4 = h4 << 13 as ::core::ffi::c_int
            | h4 >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
        h4 = h4.wrapping_add(h1);
        h4 = h4
            .wrapping_mul(5 as uint32_t)
            .wrapping_add(0x32ac3b17 as uint32_t);
        ptr = ptr.offset(16 as ::core::ffi::c_int as isize);
    }
    len -= len & !(15 as ::core::ffi::c_int);
    let mut __cnt_0: ::core::ffi::c_uint = len as ::core::ffi::c_uint;
    loop {
        let fresh14 = __cnt_0;
        __cnt_0 = __cnt_0.wrapping_sub(1);
        if !(fresh14 != 0) {
            break;
        }
        match n {
            0 | 1 | 2 | 3 => {
                let fresh15 = ptr;
                ptr = ptr.offset(1);
                k1 = k1 >> 8 as ::core::ffi::c_int
                    | (*fresh15 as uint32_t) << 24 as ::core::ffi::c_int;
                n += 1;
            }
            4 | 5 | 6 | 7 => {
                let fresh16 = ptr;
                ptr = ptr.offset(1);
                k2 = k2 >> 8 as ::core::ffi::c_int
                    | (*fresh16 as uint32_t) << 24 as ::core::ffi::c_int;
                n += 1;
            }
            8 | 9 | 10 | 11 => {
                let fresh17 = ptr;
                ptr = ptr.offset(1);
                k3 = k3 >> 8 as ::core::ffi::c_int
                    | (*fresh17 as uint32_t) << 24 as ::core::ffi::c_int;
                n += 1;
            }
            12 | 13 | 14 => {
                let fresh18 = ptr;
                ptr = ptr.offset(1);
                k4 = k4 >> 8 as ::core::ffi::c_int
                    | (*fresh18 as uint32_t) << 24 as ::core::ffi::c_int;
                n += 1;
            }
            15 => {
                let fresh19 = ptr;
                ptr = ptr.offset(1);
                k4 = k4 >> 8 as ::core::ffi::c_int
                    | (*fresh19 as uint32_t) << 24 as ::core::ffi::c_int;
                k1 = k1.wrapping_mul(kC1);
                k1 = k1 << 15 as ::core::ffi::c_int
                    | k1 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
                k1 = k1.wrapping_mul(kC2);
                h1 ^= k1;
                h1 = h1 << 19 as ::core::ffi::c_int
                    | h1 >> 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int;
                h1 = h1.wrapping_add(h2);
                h1 = h1
                    .wrapping_mul(5 as uint32_t)
                    .wrapping_add(0x561ccd1b as uint32_t);
                k2 = k2.wrapping_mul(kC2);
                k2 = k2 << 16 as ::core::ffi::c_int
                    | k2 >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
                k2 = k2.wrapping_mul(kC3);
                h2 ^= k2;
                h2 = h2 << 17 as ::core::ffi::c_int
                    | h2 >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
                h2 = h2.wrapping_add(h3);
                h2 = h2
                    .wrapping_mul(5 as uint32_t)
                    .wrapping_add(0xbcaa747 as uint32_t);
                k3 = k3.wrapping_mul(kC3);
                k3 = k3 << 17 as ::core::ffi::c_int
                    | k3 >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
                k3 = k3.wrapping_mul(kC4);
                h3 ^= k3;
                h3 = h3 << 15 as ::core::ffi::c_int
                    | h3 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
                h3 = h3.wrapping_add(h4);
                h3 = h3
                    .wrapping_mul(5 as uint32_t)
                    .wrapping_add(0x96cd1c35 as uint32_t);
                k4 = k4.wrapping_mul(kC4);
                k4 = k4 << 18 as ::core::ffi::c_int
                    | k4 >> 32 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
                k4 = k4.wrapping_mul(kC1);
                h4 ^= k4;
                h4 = h4 << 13 as ::core::ffi::c_int
                    | h4 >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
                h4 = h4.wrapping_add(h1);
                h4 = h4
                    .wrapping_mul(5 as uint32_t)
                    .wrapping_add(0x32ac3b17 as uint32_t);
                n = 0 as ::core::ffi::c_int;
            }
            _ => {}
        }
        len -= 1;
    }
    *ph.offset(0 as ::core::ffi::c_int as isize) = h1;
    *ph.offset(1 as ::core::ffi::c_int as isize) = h2;
    *ph.offset(2 as ::core::ffi::c_int as isize) = h3;
    *ph.offset(3 as ::core::ffi::c_int as isize) = h4;
    *pcarry.offset(0 as ::core::ffi::c_int as isize) = k1;
    *pcarry.offset(1 as ::core::ffi::c_int as isize) = k2;
    *pcarry.offset(2 as ::core::ffi::c_int as isize) = k3;
    *pcarry.offset(3 as ::core::ffi::c_int as isize) =
        k4 & !(0xff as ::core::ffi::c_int) as uint32_t | n as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PMurHash128x86(
    mut key: *const ::core::ffi::c_void,
    len: ::core::ffi::c_int,
    mut seed: uint32_t,
    mut out: *mut ::core::ffi::c_void,
) {
    let mut carry: [uint32_t; 4] = [
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
    ];
    let mut h: [uint32_t; 4] = [seed, seed, seed, seed];
    PMurHash128x86_Process(
        &raw mut h as *mut uint32_t,
        &raw mut carry as *mut uint32_t,
        key,
        len,
    );
    PMurHash128x86_Result(
        &raw mut h as *mut uint32_t as *const uint32_t,
        &raw mut carry as *mut uint32_t as *const uint32_t,
        len as uint32_t,
        out as *mut uint32_t,
    );
}
static mut kC1L: uint64_t = 0x87c37b91114253d5 as uint64_t;
static mut kC2L: uint64_t = 0x4cf5ad432745937f as uint64_t;
#[no_mangle]
pub unsafe extern "C" fn PMurHash128x64_Result(
    mut ph: *const uint64_t,
    mut pcarry: *const uint64_t,
    total_length: uint32_t,
    mut out: *mut uint64_t,
) {
    let mut h1: uint64_t = *ph.offset(0 as ::core::ffi::c_int as isize);
    let mut h2: uint64_t = *ph.offset(1 as ::core::ffi::c_int as isize);
    let mut k1: uint64_t = 0;
    let mut k2: uint64_t = *pcarry.offset(1 as ::core::ffi::c_int as isize);
    let mut n: ::core::ffi::c_int = (k2 & 15 as uint64_t) as ::core::ffi::c_int;
    if n != 0 {
        k1 = *pcarry.offset(0 as ::core::ffi::c_int as isize);
        if n > 8 as ::core::ffi::c_int {
            k2 >>= (16 as ::core::ffi::c_int - n) * 8 as ::core::ffi::c_int;
            k2 = k2.wrapping_mul(kC2L);
            k2 = k2 << 33 as ::core::ffi::c_int
                | k2 >> 64 as ::core::ffi::c_int - 33 as ::core::ffi::c_int;
            k2 = k2.wrapping_mul(kC1L);
            h2 ^= k2;
        } else {
            k1 >>= (8 as ::core::ffi::c_int - n) * 8 as ::core::ffi::c_int;
        }
        k1 = k1.wrapping_mul(kC1L);
        k1 = k1 << 31 as ::core::ffi::c_int
            | k1 >> 64 as ::core::ffi::c_int - 31 as ::core::ffi::c_int;
        k1 = k1.wrapping_mul(kC2L);
        h1 ^= k1;
    }
    h1 ^= total_length as uint64_t;
    h2 ^= total_length as uint64_t;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix64(h1);
    h2 = fmix64(h2);
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    *out.offset(0 as ::core::ffi::c_int as isize) = h1;
    *out.offset(1 as ::core::ffi::c_int as isize) = h2;
}
#[no_mangle]
pub unsafe extern "C" fn PMurHash128x64_Process(
    mut ph: *mut uint64_t,
    mut pcarry: *mut uint64_t,
    key: *const ::core::ffi::c_void,
    mut len: ::core::ffi::c_int,
) {
    let mut h1: uint64_t = *ph.offset(0 as ::core::ffi::c_int as isize);
    let mut h2: uint64_t = *ph.offset(1 as ::core::ffi::c_int as isize);
    let mut k1: uint64_t = *pcarry.offset(0 as ::core::ffi::c_int as isize);
    let mut k2: uint64_t = *pcarry.offset(1 as ::core::ffi::c_int as isize);
    let mut ptr: *const uint8_t = key as *mut uint8_t;
    let mut end: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut n: ::core::ffi::c_int = (k2 & 15 as uint64_t) as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 16 as ::core::ffi::c_int - n & 15 as ::core::ffi::c_int;
    if i != 0 && i <= len {
        let mut __cnt: ::core::ffi::c_uint = i as ::core::ffi::c_uint;
        loop {
            let fresh0 = __cnt;
            __cnt = __cnt.wrapping_sub(1);
            if !(fresh0 != 0) {
                break;
            }
            match n {
                0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 => {
                    let fresh1 = ptr;
                    ptr = ptr.offset(1);
                    k1 = k1 >> 8 as ::core::ffi::c_int
                        | (*fresh1 as uint64_t) << 56 as ::core::ffi::c_int;
                    n += 1;
                }
                8 | 9 | 10 | 11 | 12 | 13 | 14 => {
                    let fresh2 = ptr;
                    ptr = ptr.offset(1);
                    k2 = k2 >> 8 as ::core::ffi::c_int
                        | (*fresh2 as uint64_t) << 56 as ::core::ffi::c_int;
                    n += 1;
                }
                15 => {
                    let fresh3 = ptr;
                    ptr = ptr.offset(1);
                    k2 = k2 >> 8 as ::core::ffi::c_int
                        | (*fresh3 as uint64_t) << 56 as ::core::ffi::c_int;
                    k1 = k1.wrapping_mul(kC1L);
                    k1 = k1 << 31 as ::core::ffi::c_int
                        | k1 >> 64 as ::core::ffi::c_int - 31 as ::core::ffi::c_int;
                    k1 = k1.wrapping_mul(kC2L);
                    h1 ^= k1;
                    h1 = h1 << 27 as ::core::ffi::c_int
                        | h1 >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
                    h1 = h1.wrapping_add(h2);
                    h1 = h1
                        .wrapping_mul(5 as uint64_t)
                        .wrapping_add(0x52dce729 as uint64_t);
                    k2 = k2.wrapping_mul(kC2L);
                    k2 = k2 << 33 as ::core::ffi::c_int
                        | k2 >> 64 as ::core::ffi::c_int - 33 as ::core::ffi::c_int;
                    k2 = k2.wrapping_mul(kC1L);
                    h2 ^= k2;
                    h2 = h2 << 31 as ::core::ffi::c_int
                        | h2 >> 64 as ::core::ffi::c_int - 31 as ::core::ffi::c_int;
                    h2 = h2.wrapping_add(h1);
                    h2 = h2
                        .wrapping_mul(5 as uint64_t)
                        .wrapping_add(0x38495ab5 as uint64_t);
                    n = 0 as ::core::ffi::c_int;
                }
                _ => {}
            }
            len -= 1;
        }
    }
    end = ptr.offset((len & !(15 as ::core::ffi::c_int)) as isize);
    while ptr < end {
        k1 = getblock64(ptr as *mut uint64_t, 0 as ::core::ffi::c_int);
        k2 = getblock64(ptr as *mut uint64_t, 1 as ::core::ffi::c_int);
        k1 = k1.wrapping_mul(kC1L);
        k1 = k1 << 31 as ::core::ffi::c_int
            | k1 >> 64 as ::core::ffi::c_int - 31 as ::core::ffi::c_int;
        k1 = k1.wrapping_mul(kC2L);
        h1 ^= k1;
        h1 = h1 << 27 as ::core::ffi::c_int
            | h1 >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        h1 = h1.wrapping_add(h2);
        h1 = h1
            .wrapping_mul(5 as uint64_t)
            .wrapping_add(0x52dce729 as uint64_t);
        k2 = k2.wrapping_mul(kC2L);
        k2 = k2 << 33 as ::core::ffi::c_int
            | k2 >> 64 as ::core::ffi::c_int - 33 as ::core::ffi::c_int;
        k2 = k2.wrapping_mul(kC1L);
        h2 ^= k2;
        h2 = h2 << 31 as ::core::ffi::c_int
            | h2 >> 64 as ::core::ffi::c_int - 31 as ::core::ffi::c_int;
        h2 = h2.wrapping_add(h1);
        h2 = h2
            .wrapping_mul(5 as uint64_t)
            .wrapping_add(0x38495ab5 as uint64_t);
        ptr = ptr.offset(16 as ::core::ffi::c_int as isize);
    }
    len -= len & !(15 as ::core::ffi::c_int);
    let mut __cnt_0: ::core::ffi::c_uint = len as ::core::ffi::c_uint;
    loop {
        let fresh4 = __cnt_0;
        __cnt_0 = __cnt_0.wrapping_sub(1);
        if !(fresh4 != 0) {
            break;
        }
        match n {
            0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 => {
                let fresh5 = ptr;
                ptr = ptr.offset(1);
                k1 = k1 >> 8 as ::core::ffi::c_int
                    | (*fresh5 as uint64_t) << 56 as ::core::ffi::c_int;
                n += 1;
            }
            8 | 9 | 10 | 11 | 12 | 13 | 14 => {
                let fresh6 = ptr;
                ptr = ptr.offset(1);
                k2 = k2 >> 8 as ::core::ffi::c_int
                    | (*fresh6 as uint64_t) << 56 as ::core::ffi::c_int;
                n += 1;
            }
            15 => {
                let fresh7 = ptr;
                ptr = ptr.offset(1);
                k2 = k2 >> 8 as ::core::ffi::c_int
                    | (*fresh7 as uint64_t) << 56 as ::core::ffi::c_int;
                k1 = k1.wrapping_mul(kC1L);
                k1 = k1 << 31 as ::core::ffi::c_int
                    | k1 >> 64 as ::core::ffi::c_int - 31 as ::core::ffi::c_int;
                k1 = k1.wrapping_mul(kC2L);
                h1 ^= k1;
                h1 = h1 << 27 as ::core::ffi::c_int
                    | h1 >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
                h1 = h1.wrapping_add(h2);
                h1 = h1
                    .wrapping_mul(5 as uint64_t)
                    .wrapping_add(0x52dce729 as uint64_t);
                k2 = k2.wrapping_mul(kC2L);
                k2 = k2 << 33 as ::core::ffi::c_int
                    | k2 >> 64 as ::core::ffi::c_int - 33 as ::core::ffi::c_int;
                k2 = k2.wrapping_mul(kC1L);
                h2 ^= k2;
                h2 = h2 << 31 as ::core::ffi::c_int
                    | h2 >> 64 as ::core::ffi::c_int - 31 as ::core::ffi::c_int;
                h2 = h2.wrapping_add(h1);
                h2 = h2
                    .wrapping_mul(5 as uint64_t)
                    .wrapping_add(0x38495ab5 as uint64_t);
                n = 0 as ::core::ffi::c_int;
            }
            _ => {}
        }
        len -= 1;
    }
    *ph.offset(0 as ::core::ffi::c_int as isize) = h1;
    *ph.offset(1 as ::core::ffi::c_int as isize) = h2;
    *pcarry.offset(0 as ::core::ffi::c_int as isize) = k1;
    *pcarry.offset(1 as ::core::ffi::c_int as isize) =
        k2 & !(0xff as ::core::ffi::c_int) as uint64_t | n as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn PMurHash128x64(
    mut key: *const ::core::ffi::c_void,
    len: ::core::ffi::c_int,
    mut seed: uint32_t,
    mut out: *mut ::core::ffi::c_void,
) {
    let mut carry: [uint64_t; 2] = [
        0 as ::core::ffi::c_int as uint64_t,
        0 as ::core::ffi::c_int as uint64_t,
    ];
    let mut h: [uint64_t; 2] = [seed as uint64_t, seed as uint64_t];
    PMurHash128x64_Process(
        &raw mut h as *mut uint64_t,
        &raw mut carry as *mut uint64_t,
        key,
        len,
    );
    PMurHash128x64_Result(
        &raw mut h as *mut uint64_t as *const uint64_t,
        &raw mut carry as *mut uint64_t as *const uint64_t,
        len as uint32_t,
        out as *mut uint64_t,
    );
}
