extern "C" {
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
}
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
#[no_mangle]
pub unsafe extern "C" fn xdebug_stripcslashes(
    mut str: *mut ::core::ffi::c_char,
    mut len: *mut ::core::ffi::c_int,
) {
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut nlen: ::core::ffi::c_int = *len;
    let mut i: ::core::ffi::c_int = 0;
    let mut numtmp: [::core::ffi::c_char; 4] = [0; 4];
    source = str;
    end = str.offset(nlen as isize);
    target = str;
    while source < end {
        if *source as ::core::ffi::c_int == '\\' as i32
            && source.offset(1 as ::core::ffi::c_int as isize) < end
        {
            source = source.offset(1);
            let mut current_block_40: u64;
            match *source as ::core::ffi::c_int {
                110 => {
                    let fresh0 = target;
                    target = target.offset(1);
                    *fresh0 = '\n' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                114 => {
                    let fresh1 = target;
                    target = target.offset(1);
                    *fresh1 = '\r' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                97 => {
                    let fresh2 = target;
                    target = target.offset(1);
                    *fresh2 = '\u{7}' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                116 => {
                    let fresh3 = target;
                    target = target.offset(1);
                    *fresh3 = '\t' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                118 => {
                    let fresh4 = target;
                    target = target.offset(1);
                    *fresh4 = '\u{b}' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                98 => {
                    let fresh5 = target;
                    target = target.offset(1);
                    *fresh5 = '\u{8}' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                102 => {
                    let fresh6 = target;
                    target = target.offset(1);
                    *fresh6 = '\u{c}' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                92 => {
                    let fresh7 = target;
                    target = target.offset(1);
                    *fresh7 = '\\' as i32 as ::core::ffi::c_char;
                    nlen -= 1;
                    current_block_40 = 6450597802325118133;
                }
                120 => {
                    if source.offset(1 as ::core::ffi::c_int as isize) < end
                        && *(*__ctype_b_loc())
                            .offset(
                                *source.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                            & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int != 0
                    {
                        source = source.offset(1);
                        numtmp[0 as ::core::ffi::c_int as usize] = *source;
                        if source.offset(1 as ::core::ffi::c_int as isize) < end
                            && *(*__ctype_b_loc())
                                .offset(
                                    *source.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int as isize,
                                ) as ::core::ffi::c_int
                                & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int != 0
                        {
                            source = source.offset(1);
                            numtmp[1 as ::core::ffi::c_int as usize] = *source;
                            numtmp[2 as ::core::ffi::c_int as usize] = '\0' as i32
                                as ::core::ffi::c_char;
                            nlen -= 3 as ::core::ffi::c_int;
                        } else {
                            numtmp[1 as ::core::ffi::c_int as usize] = '\0' as i32
                                as ::core::ffi::c_char;
                            nlen -= 2 as ::core::ffi::c_int;
                        }
                        let fresh8 = target;
                        target = target.offset(1);
                        *fresh8 = strtol(
                            &raw mut numtmp as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            16 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_char;
                        current_block_40 = 6450597802325118133;
                    } else {
                        current_block_40 = 17406587929201030021;
                    }
                }
                _ => {
                    current_block_40 = 17406587929201030021;
                }
            }
            match current_block_40 {
                17406587929201030021 => {
                    i = 0 as ::core::ffi::c_int;
                    while source < end && *source as ::core::ffi::c_int >= '0' as i32
                        && *source as ::core::ffi::c_int <= '7' as i32
                        && i < 3 as ::core::ffi::c_int
                    {
                        let fresh9 = source;
                        source = source.offset(1);
                        let fresh10 = i;
                        i = i + 1;
                        numtmp[fresh10 as usize] = *fresh9;
                    }
                    if php_zend_type_core::value_is_nonzero(i) {
                        numtmp[i as usize] = '\0' as i32 as ::core::ffi::c_char;
                        let fresh11 = target;
                        target = target.offset(1);
                        *fresh11 = strtol(
                            &raw mut numtmp as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            8 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_char;
                        nlen -= i;
                        source = source.offset(-1);
                    } else {
                        let fresh12 = target;
                        target = target.offset(1);
                        *fresh12 = *source;
                        nlen -= 1;
                    }
                }
                _ => {}
            }
        } else {
            let fresh13 = target;
            target = target.offset(1);
            *fresh13 = *source;
        }
        source = source.offset(1);
    }
    if nlen != 0 as ::core::ffi::c_int {
        *target = '\0' as i32 as ::core::ffi::c_char;
    }
    *len = nlen;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
