#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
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
        return (*p.offset(i as isize)).swap_bytes();
    } else {
        return *p.offset(i as isize);
    };
}
static mut kC1: uint32_t = 0xcc9e2d51 as uint32_t;
static mut kC2: uint32_t = 0x1b873593 as uint32_t;
#[no_mangle]
pub unsafe extern "C" fn PMurHash32_Process(
    mut ph1: *mut uint32_t,
    mut pcarry: *mut uint32_t,
    mut key: *const ::core::ffi::c_void,
    mut len: ::core::ffi::c_int,
) {
    let mut h1: uint32_t = *ph1;
    let mut c: uint32_t = *pcarry;
    let mut ptr: *const uint8_t = key as *mut uint8_t;
    let mut end: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut n: ::core::ffi::c_int = (c & 3 as uint32_t) as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 4 as ::core::ffi::c_int - n & 3 as ::core::ffi::c_int;
    if i != 0 && i <= len {
        let mut __cnt: ::core::ffi::c_uint = i as ::core::ffi::c_uint;
        loop {
            let fresh0 = __cnt;
            __cnt = __cnt.wrapping_sub(1);
            if !(fresh0 != 0) {
                break;
            }
            let fresh1 = ptr;
            ptr = ptr.offset(1);
            c = c >> 8 as ::core::ffi::c_int | (*fresh1 as uint32_t) << 24 as ::core::ffi::c_int;
            n += 1;
            len -= 1;
            if n == 4 as ::core::ffi::c_int {
                c = c.wrapping_mul(kC1);
                c = c << 15 as ::core::ffi::c_int
                    | c >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
                c = c.wrapping_mul(kC2);
                h1 ^= c;
                h1 = h1 << 13 as ::core::ffi::c_int
                    | h1 >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
                h1 = h1
                    .wrapping_mul(5 as uint32_t)
                    .wrapping_add(0xe6546b64 as uint32_t);
                n = 0 as ::core::ffi::c_int;
            }
        }
    }
    end = ptr.offset((len & !(3 as ::core::ffi::c_int)) as isize);
    while ptr < end {
        let mut k1: uint32_t = getblock32(ptr as *mut uint32_t, 0 as ::core::ffi::c_int);
        k1 = k1.wrapping_mul(kC1);
        k1 = k1 << 15 as ::core::ffi::c_int
            | k1 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        k1 = k1.wrapping_mul(kC2);
        h1 ^= k1;
        h1 = h1 << 13 as ::core::ffi::c_int
            | h1 >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
        h1 = h1
            .wrapping_mul(5 as uint32_t)
            .wrapping_add(0xe6546b64 as uint32_t);
        ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
    }
    len -= len & !(3 as ::core::ffi::c_int);
    let mut __cnt_0: ::core::ffi::c_uint = len as ::core::ffi::c_uint;
    loop {
        let fresh2 = __cnt_0;
        __cnt_0 = __cnt_0.wrapping_sub(1);
        if !(fresh2 != 0) {
            break;
        }
        let fresh3 = ptr;
        ptr = ptr.offset(1);
        c = c >> 8 as ::core::ffi::c_int | (*fresh3 as uint32_t) << 24 as ::core::ffi::c_int;
        n += 1;
        len -= 1;
        if n == 4 as ::core::ffi::c_int {
            c = c.wrapping_mul(kC1);
            c = c << 15 as ::core::ffi::c_int
                | c >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
            c = c.wrapping_mul(kC2);
            h1 ^= c;
            h1 = h1 << 13 as ::core::ffi::c_int
                | h1 >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
            h1 = h1
                .wrapping_mul(5 as uint32_t)
                .wrapping_add(0xe6546b64 as uint32_t);
            n = 0 as ::core::ffi::c_int;
        }
    }
    *ph1 = h1;
    *pcarry = c & !(0xff as ::core::ffi::c_int) as uint32_t | n as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PMurHash32_Result(
    mut h: uint32_t,
    mut carry: uint32_t,
    mut total_length: uint32_t,
) -> uint32_t {
    let mut k1: uint32_t = 0;
    let mut n: ::core::ffi::c_int = (carry & 3 as uint32_t) as ::core::ffi::c_int;
    if n != 0 {
        k1 = carry >> (4 as ::core::ffi::c_int - n) * 8 as ::core::ffi::c_int;
        k1 = k1.wrapping_mul(kC1);
        k1 = k1 << 15 as ::core::ffi::c_int
            | k1 >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        k1 = k1.wrapping_mul(kC2);
        h ^= k1;
    }
    h ^= total_length;
    h ^= h >> 16 as ::core::ffi::c_int;
    h = (h as ::core::ffi::c_uint).wrapping_mul(0x85ebca6b as ::core::ffi::c_uint) as uint32_t
        as uint32_t;
    h ^= h >> 13 as ::core::ffi::c_int;
    h = (h as ::core::ffi::c_uint).wrapping_mul(0xc2b2ae35 as ::core::ffi::c_uint) as uint32_t
        as uint32_t;
    h ^= h >> 16 as ::core::ffi::c_int;
    return h;
}
