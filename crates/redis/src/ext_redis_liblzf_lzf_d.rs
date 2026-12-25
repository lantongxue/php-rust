extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn __errno_location() -> *mut ::core::ffi::c_int;
}
pub type size_t = usize;
pub type u8_0 = ::core::ffi::c_uchar;
#[no_mangle]
pub unsafe extern "C" fn lzf_decompress(
    in_data: *const ::core::ffi::c_void,
    mut in_len: ::core::ffi::c_uint,
    mut out_data: *mut ::core::ffi::c_void,
    mut out_len: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut ip: *const u8_0 = in_data as *const u8_0;
    let mut op: *mut u8_0 = out_data as *mut u8_0;
    let in_end: *const u8_0 = ip.offset(in_len as isize);
    let out_end: *mut u8_0 = op.offset(out_len as isize);
    loop {
        let fresh0 = ip;
        ip = ip.offset(1);
        let mut ctrl: ::core::ffi::c_uint = *fresh0 as ::core::ffi::c_uint;
        if ctrl
            < ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            ctrl = ctrl.wrapping_add(1);
            if op.offset(ctrl as isize) > out_end {
                *__errno_location() = 7 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_uint;
            }
            if ip.offset(ctrl as isize) > in_end {
                *__errno_location() = 22 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_uint;
            }
            let mut current_block_40: u64;
            match ctrl {
                32 => {
                    let fresh1 = ip;
                    ip = ip.offset(1);
                    let fresh2 = op;
                    op = op.offset(1);
                    *fresh2 = *fresh1;
                    current_block_40 = 1937070293752908158;
                }
                31 => {
                    current_block_40 = 1937070293752908158;
                }
                30 => {
                    current_block_40 = 11647970138234258413;
                }
                29 => {
                    current_block_40 = 13115476197084112380;
                }
                28 => {
                    current_block_40 = 228484219597365160;
                }
                27 => {
                    current_block_40 = 15465076711589920648;
                }
                26 => {
                    current_block_40 = 12138749565674899520;
                }
                25 => {
                    current_block_40 = 9406002497423400361;
                }
                24 => {
                    current_block_40 = 16806879859191105241;
                }
                23 => {
                    current_block_40 = 14266025350969695276;
                }
                22 => {
                    current_block_40 = 8712270783959480920;
                }
                21 => {
                    current_block_40 = 18124477022519122349;
                }
                20 => {
                    current_block_40 = 14600133156951043000;
                }
                19 => {
                    current_block_40 = 14744258892376797031;
                }
                18 => {
                    current_block_40 = 3118901133425516606;
                }
                17 => {
                    current_block_40 = 2966805021814332265;
                }
                16 => {
                    current_block_40 = 17487429769632745895;
                }
                15 => {
                    current_block_40 = 17123592612869879796;
                }
                14 => {
                    current_block_40 = 8871774344836507656;
                }
                13 => {
                    current_block_40 = 7295796347073542504;
                }
                12 => {
                    current_block_40 = 5351856672558463576;
                }
                11 => {
                    current_block_40 = 1678841039753865640;
                }
                10 => {
                    current_block_40 = 9332010126091029806;
                }
                9 => {
                    current_block_40 = 4428433140869529006;
                }
                8 => {
                    current_block_40 = 17966572639739034653;
                }
                7 => {
                    current_block_40 = 7060192243506437934;
                }
                6 => {
                    current_block_40 = 15280576717888187136;
                }
                5 => {
                    current_block_40 = 10319869968961460719;
                }
                4 => {
                    current_block_40 = 5883015881187059330;
                }
                3 => {
                    current_block_40 = 1232922633126777150;
                }
                2 => {
                    current_block_40 = 16152771998566204523;
                }
                1 => {
                    current_block_40 = 16818959577490016211;
                }
                _ => {
                    current_block_40 = 3222590281903869779;
                }
            }
            match current_block_40 {
                1937070293752908158 => {
                    let fresh3 = ip;
                    ip = ip.offset(1);
                    let fresh4 = op;
                    op = op.offset(1);
                    *fresh4 = *fresh3;
                    current_block_40 = 11647970138234258413;
                }
                _ => {}
            }
            match current_block_40 {
                11647970138234258413 => {
                    let fresh5 = ip;
                    ip = ip.offset(1);
                    let fresh6 = op;
                    op = op.offset(1);
                    *fresh6 = *fresh5;
                    current_block_40 = 13115476197084112380;
                }
                _ => {}
            }
            match current_block_40 {
                13115476197084112380 => {
                    let fresh7 = ip;
                    ip = ip.offset(1);
                    let fresh8 = op;
                    op = op.offset(1);
                    *fresh8 = *fresh7;
                    current_block_40 = 228484219597365160;
                }
                _ => {}
            }
            match current_block_40 {
                228484219597365160 => {
                    let fresh9 = ip;
                    ip = ip.offset(1);
                    let fresh10 = op;
                    op = op.offset(1);
                    *fresh10 = *fresh9;
                    current_block_40 = 15465076711589920648;
                }
                _ => {}
            }
            match current_block_40 {
                15465076711589920648 => {
                    let fresh11 = ip;
                    ip = ip.offset(1);
                    let fresh12 = op;
                    op = op.offset(1);
                    *fresh12 = *fresh11;
                    current_block_40 = 12138749565674899520;
                }
                _ => {}
            }
            match current_block_40 {
                12138749565674899520 => {
                    let fresh13 = ip;
                    ip = ip.offset(1);
                    let fresh14 = op;
                    op = op.offset(1);
                    *fresh14 = *fresh13;
                    current_block_40 = 9406002497423400361;
                }
                _ => {}
            }
            match current_block_40 {
                9406002497423400361 => {
                    let fresh15 = ip;
                    ip = ip.offset(1);
                    let fresh16 = op;
                    op = op.offset(1);
                    *fresh16 = *fresh15;
                    current_block_40 = 16806879859191105241;
                }
                _ => {}
            }
            match current_block_40 {
                16806879859191105241 => {
                    let fresh17 = ip;
                    ip = ip.offset(1);
                    let fresh18 = op;
                    op = op.offset(1);
                    *fresh18 = *fresh17;
                    current_block_40 = 14266025350969695276;
                }
                _ => {}
            }
            match current_block_40 {
                14266025350969695276 => {
                    let fresh19 = ip;
                    ip = ip.offset(1);
                    let fresh20 = op;
                    op = op.offset(1);
                    *fresh20 = *fresh19;
                    current_block_40 = 8712270783959480920;
                }
                _ => {}
            }
            match current_block_40 {
                8712270783959480920 => {
                    let fresh21 = ip;
                    ip = ip.offset(1);
                    let fresh22 = op;
                    op = op.offset(1);
                    *fresh22 = *fresh21;
                    current_block_40 = 18124477022519122349;
                }
                _ => {}
            }
            match current_block_40 {
                18124477022519122349 => {
                    let fresh23 = ip;
                    ip = ip.offset(1);
                    let fresh24 = op;
                    op = op.offset(1);
                    *fresh24 = *fresh23;
                    current_block_40 = 14600133156951043000;
                }
                _ => {}
            }
            match current_block_40 {
                14600133156951043000 => {
                    let fresh25 = ip;
                    ip = ip.offset(1);
                    let fresh26 = op;
                    op = op.offset(1);
                    *fresh26 = *fresh25;
                    current_block_40 = 14744258892376797031;
                }
                _ => {}
            }
            match current_block_40 {
                14744258892376797031 => {
                    let fresh27 = ip;
                    ip = ip.offset(1);
                    let fresh28 = op;
                    op = op.offset(1);
                    *fresh28 = *fresh27;
                    current_block_40 = 3118901133425516606;
                }
                _ => {}
            }
            match current_block_40 {
                3118901133425516606 => {
                    let fresh29 = ip;
                    ip = ip.offset(1);
                    let fresh30 = op;
                    op = op.offset(1);
                    *fresh30 = *fresh29;
                    current_block_40 = 2966805021814332265;
                }
                _ => {}
            }
            match current_block_40 {
                2966805021814332265 => {
                    let fresh31 = ip;
                    ip = ip.offset(1);
                    let fresh32 = op;
                    op = op.offset(1);
                    *fresh32 = *fresh31;
                    current_block_40 = 17487429769632745895;
                }
                _ => {}
            }
            match current_block_40 {
                17487429769632745895 => {
                    let fresh33 = ip;
                    ip = ip.offset(1);
                    let fresh34 = op;
                    op = op.offset(1);
                    *fresh34 = *fresh33;
                    current_block_40 = 17123592612869879796;
                }
                _ => {}
            }
            match current_block_40 {
                17123592612869879796 => {
                    let fresh35 = ip;
                    ip = ip.offset(1);
                    let fresh36 = op;
                    op = op.offset(1);
                    *fresh36 = *fresh35;
                    current_block_40 = 8871774344836507656;
                }
                _ => {}
            }
            match current_block_40 {
                8871774344836507656 => {
                    let fresh37 = ip;
                    ip = ip.offset(1);
                    let fresh38 = op;
                    op = op.offset(1);
                    *fresh38 = *fresh37;
                    current_block_40 = 7295796347073542504;
                }
                _ => {}
            }
            match current_block_40 {
                7295796347073542504 => {
                    let fresh39 = ip;
                    ip = ip.offset(1);
                    let fresh40 = op;
                    op = op.offset(1);
                    *fresh40 = *fresh39;
                    current_block_40 = 5351856672558463576;
                }
                _ => {}
            }
            match current_block_40 {
                5351856672558463576 => {
                    let fresh41 = ip;
                    ip = ip.offset(1);
                    let fresh42 = op;
                    op = op.offset(1);
                    *fresh42 = *fresh41;
                    current_block_40 = 1678841039753865640;
                }
                _ => {}
            }
            match current_block_40 {
                1678841039753865640 => {
                    let fresh43 = ip;
                    ip = ip.offset(1);
                    let fresh44 = op;
                    op = op.offset(1);
                    *fresh44 = *fresh43;
                    current_block_40 = 9332010126091029806;
                }
                _ => {}
            }
            match current_block_40 {
                9332010126091029806 => {
                    let fresh45 = ip;
                    ip = ip.offset(1);
                    let fresh46 = op;
                    op = op.offset(1);
                    *fresh46 = *fresh45;
                    current_block_40 = 4428433140869529006;
                }
                _ => {}
            }
            match current_block_40 {
                4428433140869529006 => {
                    let fresh47 = ip;
                    ip = ip.offset(1);
                    let fresh48 = op;
                    op = op.offset(1);
                    *fresh48 = *fresh47;
                    current_block_40 = 17966572639739034653;
                }
                _ => {}
            }
            match current_block_40 {
                17966572639739034653 => {
                    let fresh49 = ip;
                    ip = ip.offset(1);
                    let fresh50 = op;
                    op = op.offset(1);
                    *fresh50 = *fresh49;
                    current_block_40 = 7060192243506437934;
                }
                _ => {}
            }
            match current_block_40 {
                7060192243506437934 => {
                    let fresh51 = ip;
                    ip = ip.offset(1);
                    let fresh52 = op;
                    op = op.offset(1);
                    *fresh52 = *fresh51;
                    current_block_40 = 15280576717888187136;
                }
                _ => {}
            }
            match current_block_40 {
                15280576717888187136 => {
                    let fresh53 = ip;
                    ip = ip.offset(1);
                    let fresh54 = op;
                    op = op.offset(1);
                    *fresh54 = *fresh53;
                    current_block_40 = 10319869968961460719;
                }
                _ => {}
            }
            match current_block_40 {
                10319869968961460719 => {
                    let fresh55 = ip;
                    ip = ip.offset(1);
                    let fresh56 = op;
                    op = op.offset(1);
                    *fresh56 = *fresh55;
                    current_block_40 = 5883015881187059330;
                }
                _ => {}
            }
            match current_block_40 {
                5883015881187059330 => {
                    let fresh57 = ip;
                    ip = ip.offset(1);
                    let fresh58 = op;
                    op = op.offset(1);
                    *fresh58 = *fresh57;
                    current_block_40 = 1232922633126777150;
                }
                _ => {}
            }
            match current_block_40 {
                1232922633126777150 => {
                    let fresh59 = ip;
                    ip = ip.offset(1);
                    let fresh60 = op;
                    op = op.offset(1);
                    *fresh60 = *fresh59;
                    current_block_40 = 16152771998566204523;
                }
                _ => {}
            }
            match current_block_40 {
                16152771998566204523 => {
                    let fresh61 = ip;
                    ip = ip.offset(1);
                    let fresh62 = op;
                    op = op.offset(1);
                    *fresh62 = *fresh61;
                    current_block_40 = 16818959577490016211;
                }
                _ => {}
            }
            match current_block_40 {
                16818959577490016211 => {
                    let fresh63 = ip;
                    ip = ip.offset(1);
                    let fresh64 = op;
                    op = op.offset(1);
                    *fresh64 = *fresh63;
                }
                _ => {}
            }
        } else {
            let mut len: ::core::ffi::c_uint = ctrl >> 5 as ::core::ffi::c_int;
            let mut ref_0: *mut u8_0 = op
                .offset(
                    -(((ctrl & 0x1f as ::core::ffi::c_uint) << 8 as ::core::ffi::c_int)
                        as isize),
                )
                .offset(-(1 as ::core::ffi::c_int as isize));
            if ip >= in_end {
                *__errno_location() = 22 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_uint;
            }
            if len == 7 as ::core::ffi::c_uint {
                let fresh65 = ip;
                ip = ip.offset(1);
                len = len.wrapping_add(*fresh65 as ::core::ffi::c_uint);
                if ip >= in_end {
                    *__errno_location() = 22 as ::core::ffi::c_int;
                    return 0 as ::core::ffi::c_uint;
                }
            }
            let fresh66 = ip;
            ip = ip.offset(1);
            ref_0 = ref_0.offset(-(*fresh66 as ::core::ffi::c_int as isize));
            if op.offset(len as isize).offset(2 as ::core::ffi::c_int as isize) > out_end
            {
                *__errno_location() = 7 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_uint;
            }
            if ref_0 < out_data as *mut u8_0 {
                *__errno_location() = 22 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_uint;
            }
            let mut current_block_81: u64;
            match len {
                9 => {
                    let fresh69 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh70 = op;
                    op = op.offset(1);
                    *fresh70 = *fresh69;
                    current_block_81 = 14350956540526133222;
                }
                8 => {
                    current_block_81 = 14350956540526133222;
                }
                7 => {
                    current_block_81 = 8539537703548529647;
                }
                6 => {
                    current_block_81 = 12851094283928535317;
                }
                5 => {
                    current_block_81 = 14140290197102118018;
                }
                4 => {
                    current_block_81 = 18160287873342863600;
                }
                3 => {
                    current_block_81 = 8611864516688231645;
                }
                2 => {
                    current_block_81 = 1931646371458085762;
                }
                1 => {
                    current_block_81 = 10836800341551866918;
                }
                0 => {
                    current_block_81 = 3835972088284280399;
                }
                _ => {
                    len = len.wrapping_add(2 as ::core::ffi::c_uint);
                    if op >= ref_0.offset(len as isize) {
                        memcpy(
                            op as *mut ::core::ffi::c_void,
                            ref_0 as *const ::core::ffi::c_void,
                            len as size_t,
                        );
                        op = op.offset(len as isize);
                    } else {
                        loop {
                            let fresh67 = ref_0;
                            ref_0 = ref_0.offset(1);
                            let fresh68 = op;
                            op = op.offset(1);
                            *fresh68 = *fresh67;
                            len = len.wrapping_sub(1);
                            if !(php_zend_type_core::value_is_nonzero(len)) {
                                break;
                            }
                        }
                    }
                    current_block_81 = 10809827304263610514;
                }
            }
            match current_block_81 {
                14350956540526133222 => {
                    let fresh71 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh72 = op;
                    op = op.offset(1);
                    *fresh72 = *fresh71;
                    current_block_81 = 8539537703548529647;
                }
                _ => {}
            }
            match current_block_81 {
                8539537703548529647 => {
                    let fresh73 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh74 = op;
                    op = op.offset(1);
                    *fresh74 = *fresh73;
                    current_block_81 = 12851094283928535317;
                }
                _ => {}
            }
            match current_block_81 {
                12851094283928535317 => {
                    let fresh75 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh76 = op;
                    op = op.offset(1);
                    *fresh76 = *fresh75;
                    current_block_81 = 14140290197102118018;
                }
                _ => {}
            }
            match current_block_81 {
                14140290197102118018 => {
                    let fresh77 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh78 = op;
                    op = op.offset(1);
                    *fresh78 = *fresh77;
                    current_block_81 = 18160287873342863600;
                }
                _ => {}
            }
            match current_block_81 {
                18160287873342863600 => {
                    let fresh79 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh80 = op;
                    op = op.offset(1);
                    *fresh80 = *fresh79;
                    current_block_81 = 8611864516688231645;
                }
                _ => {}
            }
            match current_block_81 {
                8611864516688231645 => {
                    let fresh81 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh82 = op;
                    op = op.offset(1);
                    *fresh82 = *fresh81;
                    current_block_81 = 1931646371458085762;
                }
                _ => {}
            }
            match current_block_81 {
                1931646371458085762 => {
                    let fresh83 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh84 = op;
                    op = op.offset(1);
                    *fresh84 = *fresh83;
                    current_block_81 = 10836800341551866918;
                }
                _ => {}
            }
            match current_block_81 {
                10836800341551866918 => {
                    let fresh85 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh86 = op;
                    op = op.offset(1);
                    *fresh86 = *fresh85;
                    current_block_81 = 3835972088284280399;
                }
                _ => {}
            }
            match current_block_81 {
                3835972088284280399 => {
                    let fresh87 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh88 = op;
                    op = op.offset(1);
                    *fresh88 = *fresh87;
                    let fresh89 = ref_0;
                    ref_0 = ref_0.offset(1);
                    let fresh90 = op;
                    op = op.offset(1);
                    *fresh90 = *fresh89;
                }
                _ => {}
            }
        }
        if !(ip < in_end) {
            break;
        }
    }
    return op.offset_from(out_data as *mut u8_0) as ::core::ffi::c_long
        as ::core::ffi::c_uint;
}
