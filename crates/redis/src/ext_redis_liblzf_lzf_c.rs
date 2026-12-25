extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type u8_0 = ::core::ffi::c_uchar;
pub type LZF_HSLOT = ::core::ffi::c_uint;
pub type u16_0 = ::core::ffi::c_ushort;
pub type LZF_STATE = [LZF_HSLOT; 65536];
pub const HLOG: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LZF_MAX_OFF: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int;
pub const LZF_MAX_REF: ::core::ffi::c_int = ((1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_int) + ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int);
pub const HSIZE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 16 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn lzf_compress(
    in_data: *const ::core::ffi::c_void,
    mut in_len: ::core::ffi::c_uint,
    mut out_data: *mut ::core::ffi::c_void,
    mut out_len: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut htab: LZF_STATE = [0; 65536];
    let mut ip: *const u8_0 = in_data as *const u8_0;
    let mut op: *mut u8_0 = out_data as *mut u8_0;
    let mut in_end: *const u8_0 = ip.offset(in_len as isize);
    let mut out_end: *mut u8_0 = op.offset(out_len as isize);
    let mut ref_0: *const u8_0 = ::core::ptr::null::<u8_0>();
    let mut off: ::core::ffi::c_ulong = 0;
    let mut hval: ::core::ffi::c_uint = 0;
    let mut lit: ::core::ffi::c_int = 0;
    if php_zend_type_core::value_is_zero(in_len) || php_zend_type_core::value_is_zero(out_len) {
        return 0 as ::core::ffi::c_uint;
    }
    memset(
        &raw mut htab as *mut LZF_HSLOT as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<LZF_STATE>() as size_t,
    );
    lit = 0 as ::core::ffi::c_int;
    op = op.offset(1);
    hval = ((*ip.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << 8 as ::core::ffi::c_int
        | *ip.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    while ip < in_end.offset(-(2 as ::core::ffi::c_int as isize)) {
        let mut hslot: *mut LZF_HSLOT = ::core::ptr::null_mut::<LZF_HSLOT>();
        hval = hval << 8 as ::core::ffi::c_int
            | *ip.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        hslot = (&raw mut htab as *mut LZF_HSLOT)
            .offset(
                (hval.wrapping_mul(0x1e35a7bd as ::core::ffi::c_uint)
                    >> 32 as ::core::ffi::c_int - HLOG - 8 as ::core::ffi::c_int
                    & (HSIZE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint) as isize,
            );
        ref_0 = (in_data as *const u8_0).offset(*hslot as isize);
        *hslot = ip.offset_from(in_data as *const u8_0) as ::core::ffi::c_long
            as LZF_HSLOT;
        if 1 as ::core::ffi::c_int != 0 && ref_0 < ip
            && {
                off = (ip.offset_from(ref_0) as ::core::ffi::c_long
                    - 1 as ::core::ffi::c_long) as ::core::ffi::c_ulong;
                off < LZF_MAX_OFF as ::core::ffi::c_ulong
            } && ref_0 > in_data as *mut u8_0 as *const u8_0
            && *ref_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == *ip.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            && *(ref_0 as *mut u16_0) as ::core::ffi::c_int
                == *(ip as *mut u16_0) as ::core::ffi::c_int
        {
            let mut len: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
            let mut maxlen: ::core::ffi::c_uint = (in_end.offset_from(ip)
                as ::core::ffi::c_long - len as ::core::ffi::c_long)
                as ::core::ffi::c_uint;
            maxlen = if maxlen > LZF_MAX_REF as ::core::ffi::c_uint {
                LZF_MAX_REF as ::core::ffi::c_uint
            } else {
                maxlen
            };
            if ((op
                .offset(3 as ::core::ffi::c_int as isize)
                .offset(1 as ::core::ffi::c_int as isize) >= out_end)
                as ::core::ffi::c_int != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                if op
                    .offset(-((php_zend_type_core::value_is_zero(lit)) as ::core::ffi::c_int as isize))
                    .offset(3 as ::core::ffi::c_int as isize)
                    .offset(1 as ::core::ffi::c_int as isize) >= out_end
                {
                    return 0 as ::core::ffi::c_uint;
                }
            }
            *op.offset((-lit - 1 as ::core::ffi::c_int) as isize) = (lit
                - 1 as ::core::ffi::c_int) as u8_0;
            op = op.offset(-((php_zend_type_core::value_is_zero(lit)) as ::core::ffi::c_int as isize));
            let mut current_block_33: u64;
            if ((maxlen > 16 as ::core::ffi::c_uint) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                len = len.wrapping_add(1);
                if *ref_0.offset(len as isize) as ::core::ffi::c_int
                    != *ip.offset(len as isize) as ::core::ffi::c_int
                {
                    current_block_33 = 10399321362245223758;
                } else {
                    len = len.wrapping_add(1);
                    if *ref_0.offset(len as isize) as ::core::ffi::c_int
                        != *ip.offset(len as isize) as ::core::ffi::c_int
                    {
                        current_block_33 = 10399321362245223758;
                    } else {
                        len = len.wrapping_add(1);
                        if *ref_0.offset(len as isize) as ::core::ffi::c_int
                            != *ip.offset(len as isize) as ::core::ffi::c_int
                        {
                            current_block_33 = 10399321362245223758;
                        } else {
                            len = len.wrapping_add(1);
                            if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                != *ip.offset(len as isize) as ::core::ffi::c_int
                            {
                                current_block_33 = 10399321362245223758;
                            } else {
                                len = len.wrapping_add(1);
                                if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                    != *ip.offset(len as isize) as ::core::ffi::c_int
                                {
                                    current_block_33 = 10399321362245223758;
                                } else {
                                    len = len.wrapping_add(1);
                                    if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                        != *ip.offset(len as isize) as ::core::ffi::c_int
                                    {
                                        current_block_33 = 10399321362245223758;
                                    } else {
                                        len = len.wrapping_add(1);
                                        if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                            != *ip.offset(len as isize) as ::core::ffi::c_int
                                        {
                                            current_block_33 = 10399321362245223758;
                                        } else {
                                            len = len.wrapping_add(1);
                                            if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                != *ip.offset(len as isize) as ::core::ffi::c_int
                                            {
                                                current_block_33 = 10399321362245223758;
                                            } else {
                                                len = len.wrapping_add(1);
                                                if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                    != *ip.offset(len as isize) as ::core::ffi::c_int
                                                {
                                                    current_block_33 = 10399321362245223758;
                                                } else {
                                                    len = len.wrapping_add(1);
                                                    if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                        != *ip.offset(len as isize) as ::core::ffi::c_int
                                                    {
                                                        current_block_33 = 10399321362245223758;
                                                    } else {
                                                        len = len.wrapping_add(1);
                                                        if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                            != *ip.offset(len as isize) as ::core::ffi::c_int
                                                        {
                                                            current_block_33 = 10399321362245223758;
                                                        } else {
                                                            len = len.wrapping_add(1);
                                                            if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                                != *ip.offset(len as isize) as ::core::ffi::c_int
                                                            {
                                                                current_block_33 = 10399321362245223758;
                                                            } else {
                                                                len = len.wrapping_add(1);
                                                                if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                                    != *ip.offset(len as isize) as ::core::ffi::c_int
                                                                {
                                                                    current_block_33 = 10399321362245223758;
                                                                } else {
                                                                    len = len.wrapping_add(1);
                                                                    if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                                        != *ip.offset(len as isize) as ::core::ffi::c_int
                                                                    {
                                                                        current_block_33 = 10399321362245223758;
                                                                    } else {
                                                                        len = len.wrapping_add(1);
                                                                        if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                                            != *ip.offset(len as isize) as ::core::ffi::c_int
                                                                        {
                                                                            current_block_33 = 10399321362245223758;
                                                                        } else {
                                                                            len = len.wrapping_add(1);
                                                                            if *ref_0.offset(len as isize) as ::core::ffi::c_int
                                                                                != *ip.offset(len as isize) as ::core::ffi::c_int
                                                                            {
                                                                                current_block_33 = 10399321362245223758;
                                                                            } else {
                                                                                current_block_33 = 15004371738079956865;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                current_block_33 = 15004371738079956865;
            }
            match current_block_33 {
                15004371738079956865 => {
                    loop {
                        len = len.wrapping_add(1);
                        if !(len < maxlen
                            && *ref_0.offset(len as isize) as ::core::ffi::c_int
                                == *ip.offset(len as isize) as ::core::ffi::c_int)
                        {
                            break;
                        }
                    }
                }
                _ => {}
            }
            len = len.wrapping_sub(2 as ::core::ffi::c_uint);
            ip = ip.offset(1);
            if len < 7 as ::core::ffi::c_uint {
                let fresh0 = op;
                op = op.offset(1);
                *fresh0 = (off >> 8 as ::core::ffi::c_int)
                    .wrapping_add(
                        (len << 5 as ::core::ffi::c_int) as ::core::ffi::c_ulong,
                    ) as u8_0;
            } else {
                let fresh1 = op;
                op = op.offset(1);
                *fresh1 = (off >> 8 as ::core::ffi::c_int)
                    .wrapping_add(
                        ((7 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                            as ::core::ffi::c_ulong,
                    ) as u8_0;
                let fresh2 = op;
                op = op.offset(1);
                *fresh2 = len.wrapping_sub(7 as ::core::ffi::c_uint) as u8_0;
            }
            let fresh3 = op;
            op = op.offset(1);
            *fresh3 = off as u8_0;
            lit = 0 as ::core::ffi::c_int;
            op = op.offset(1);
            ip = ip.offset(len.wrapping_add(1 as ::core::ffi::c_uint) as isize);
            if ((ip >= in_end.offset(-(2 as ::core::ffi::c_int as isize)))
                as ::core::ffi::c_int != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                break;
            }
            ip = ip.offset(-1);
            ip = ip.offset(-1);
            hval = ((*ip.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | *ip.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_uint;
            hval = hval << 8 as ::core::ffi::c_int
                | *ip.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
            htab[(hval.wrapping_mul(0x1e35a7bd as ::core::ffi::c_uint)
                >> 32 as ::core::ffi::c_int - HLOG - 8 as ::core::ffi::c_int
                & (HSIZE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint) as usize] = ip
                .offset_from(in_data as *const u8_0) as ::core::ffi::c_long as LZF_HSLOT;
            ip = ip.offset(1);
            hval = hval << 8 as ::core::ffi::c_int
                | *ip.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
            htab[(hval.wrapping_mul(0x1e35a7bd as ::core::ffi::c_uint)
                >> 32 as ::core::ffi::c_int - HLOG - 8 as ::core::ffi::c_int
                & (HSIZE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint) as usize] = ip
                .offset_from(in_data as *const u8_0) as ::core::ffi::c_long as LZF_HSLOT;
            ip = ip.offset(1);
        } else {
            if ((op >= out_end) as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 0 as ::core::ffi::c_uint;
            }
            lit += 1;
            let fresh4 = ip;
            ip = ip.offset(1);
            let fresh5 = op;
            op = op.offset(1);
            *fresh5 = *fresh4;
            if ((lit == (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as ::core::ffi::c_int != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                *op.offset((-lit - 1 as ::core::ffi::c_int) as isize) = (lit
                    - 1 as ::core::ffi::c_int) as u8_0;
                lit = 0 as ::core::ffi::c_int;
                op = op.offset(1);
            }
        }
    }
    if op.offset(3 as ::core::ffi::c_int as isize) > out_end {
        return 0 as ::core::ffi::c_uint;
    }
    while ip < in_end {
        lit += 1;
        let fresh6 = ip;
        ip = ip.offset(1);
        let fresh7 = op;
        op = op.offset(1);
        *fresh7 = *fresh6;
        if ((lit == (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
            as ::core::ffi::c_int != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            *op.offset((-lit - 1 as ::core::ffi::c_int) as isize) = (lit
                - 1 as ::core::ffi::c_int) as u8_0;
            lit = 0 as ::core::ffi::c_int;
            op = op.offset(1);
        }
    }
    *op.offset((-lit - 1 as ::core::ffi::c_int) as isize) = (lit
        - 1 as ::core::ffi::c_int) as u8_0;
    op = op.offset(-((php_zend_type_core::value_is_zero(lit)) as ::core::ffi::c_int as isize));
    return op.offset_from(out_data as *mut u8_0) as ::core::ffi::c_long
        as ::core::ffi::c_uint;
}
