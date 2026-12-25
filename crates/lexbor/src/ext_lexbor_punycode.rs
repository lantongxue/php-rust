extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lxb_encoding_encode_utf_8_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_utf_8_length(cp: lxb_codepoint_t) -> int8_t;
    fn lxb_encoding_decode_valid_utf_8_single(
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_utf_8_length(data: lxb_char_t) -> uint8_t;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type int8_t = __int8_t;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type intptr_t = isize;
pub type lxb_codepoint_t = uint32_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
pub type lexbor_serialize_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lexbor_serialize_cb_cp_f = Option<
    unsafe extern "C" fn(
        *const lxb_codepoint_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_serialize_ctx_t {
    pub cb: lexbor_serialize_cb_f,
    pub ctx: *mut ::core::ffi::c_void,
    pub opt: intptr_t,
    pub count: size_t,
}
pub type lxb_punycode_encode_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
        bool,
    ) -> lxb_status_t,
>;
pub const LXB_PUNYCODE_SKEW: C2RustUnnamed_2 = 38;
pub const LXB_PUNYCODE_TMIN: C2RustUnnamed_2 = 1;
pub const LXB_PUNYCODE_BASE: C2RustUnnamed_2 = 36;
pub const LXB_PUNYCODE_TMAX: C2RustUnnamed_2 = 26;
pub const LXB_PUNYCODE_DAMP: C2RustUnnamed_2 = 700;
pub const LXB_PUNYCODE_DELIMITER: C2RustUnnamed_2 = 45;
pub const LXB_PUNYCODE_INITIAL_BIAS: C2RustUnnamed_2 = 72;
pub const LXB_PUNYCODE_INITIAL_N: C2RustUnnamed_2 = 128;
pub const LXB_ENCODING_DECODE_ERROR: C2RustUnnamed_1 = 2097151;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_encode_t {
    pub encoding_data: *const lxb_encoding_data_t,
    pub buffer_out: *mut lxb_char_t,
    pub buffer_length: size_t,
    pub buffer_used: size_t,
    pub replace_to: *const lxb_char_t,
    pub replace_len: size_t,
    pub state: ::core::ffi::c_uint,
}
pub type lxb_encoding_data_t = lxb_encoding_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_data {
    pub encoding: lxb_encoding_t,
    pub encode: lxb_encoding_encode_f,
    pub decode: lxb_encoding_decode_f,
    pub encode_single: lxb_encoding_encode_single_f,
    pub decode_single: lxb_encoding_decode_single_f,
    pub name: *mut lxb_char_t,
}
pub type lxb_encoding_decode_single_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_decode_t,
        *mut *const lxb_char_t,
        *const lxb_char_t,
    ) -> lxb_codepoint_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_decode_t {
    pub encoding_data: *const lxb_encoding_data_t,
    pub buffer_out: *mut lxb_codepoint_t,
    pub buffer_length: size_t,
    pub buffer_used: size_t,
    pub replace_to: *const lxb_codepoint_t,
    pub replace_len: size_t,
    pub codepoint: lxb_codepoint_t,
    pub second_codepoint: lxb_codepoint_t,
    pub prepend: bool,
    pub have_error: bool,
    pub status: lxb_status_t,
    pub u: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub utf_8: lxb_encoding_ctx_utf_8_t,
    pub gb18030: lxb_encoding_ctx_gb18030_t,
    pub lead: ::core::ffi::c_uint,
    pub euc_jp: lxb_encoding_ctx_euc_jp_t,
    pub iso_2022_jp: lxb_encoding_ctx_2022_jp_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_2022_jp_t {
    pub lead: lxb_char_t,
    pub prepand: lxb_char_t,
    pub state: ::core::ffi::c_uint,
    pub out_state: ::core::ffi::c_uint,
    pub out_flag: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_euc_jp_t {
    pub lead: lxb_char_t,
    pub is_jis0212: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_gb18030_t {
    pub first: lxb_char_t,
    pub second: lxb_char_t,
    pub third: lxb_char_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_utf_8_t {
    pub need: ::core::ffi::c_uint,
    pub lower: lxb_char_t,
    pub upper: lxb_char_t,
}
pub type lxb_encoding_encode_single_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_encode_t,
        *mut *mut lxb_char_t,
        *const lxb_char_t,
        lxb_codepoint_t,
    ) -> int8_t,
>;
pub type lxb_encoding_decode_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_decode_t,
        *mut *const lxb_char_t,
        *const lxb_char_t,
    ) -> lxb_status_t,
>;
pub type lxb_encoding_encode_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_encode_t,
        *mut *const lxb_codepoint_t,
        *const lxb_codepoint_t,
    ) -> lxb_status_t,
>;
pub type lxb_encoding_t = ::core::ffi::c_uint;
pub const LXB_ENCODING_LAST_ENTRY: lxb_encoding_t = 43;
pub const LXB_ENCODING_X_USER_DEFINED: lxb_encoding_t = 42;
pub const LXB_ENCODING_X_MAC_CYRILLIC: lxb_encoding_t = 41;
pub const LXB_ENCODING_WINDOWS_874: lxb_encoding_t = 40;
pub const LXB_ENCODING_WINDOWS_1258: lxb_encoding_t = 39;
pub const LXB_ENCODING_WINDOWS_1257: lxb_encoding_t = 38;
pub const LXB_ENCODING_WINDOWS_1256: lxb_encoding_t = 37;
pub const LXB_ENCODING_WINDOWS_1255: lxb_encoding_t = 36;
pub const LXB_ENCODING_WINDOWS_1254: lxb_encoding_t = 35;
pub const LXB_ENCODING_WINDOWS_1253: lxb_encoding_t = 34;
pub const LXB_ENCODING_WINDOWS_1252: lxb_encoding_t = 33;
pub const LXB_ENCODING_WINDOWS_1251: lxb_encoding_t = 32;
pub const LXB_ENCODING_WINDOWS_1250: lxb_encoding_t = 31;
pub const LXB_ENCODING_REPLACEMENT: lxb_encoding_t = 30;
pub const LXB_ENCODING_MACINTOSH: lxb_encoding_t = 29;
pub const LXB_ENCODING_GB18030: lxb_encoding_t = 28;
pub const LXB_ENCODING_UTF_8: lxb_encoding_t = 27;
pub const LXB_ENCODING_UTF_16LE: lxb_encoding_t = 26;
pub const LXB_ENCODING_UTF_16BE: lxb_encoding_t = 25;
pub const LXB_ENCODING_SHIFT_JIS: lxb_encoding_t = 24;
pub const LXB_ENCODING_KOI8_U: lxb_encoding_t = 23;
pub const LXB_ENCODING_KOI8_R: lxb_encoding_t = 22;
pub const LXB_ENCODING_ISO_8859_8_I: lxb_encoding_t = 21;
pub const LXB_ENCODING_ISO_8859_8: lxb_encoding_t = 20;
pub const LXB_ENCODING_ISO_8859_7: lxb_encoding_t = 19;
pub const LXB_ENCODING_ISO_8859_6: lxb_encoding_t = 18;
pub const LXB_ENCODING_ISO_8859_5: lxb_encoding_t = 17;
pub const LXB_ENCODING_ISO_8859_4: lxb_encoding_t = 16;
pub const LXB_ENCODING_ISO_8859_3: lxb_encoding_t = 15;
pub const LXB_ENCODING_ISO_8859_2: lxb_encoding_t = 14;
pub const LXB_ENCODING_ISO_8859_16: lxb_encoding_t = 13;
pub const LXB_ENCODING_ISO_8859_15: lxb_encoding_t = 12;
pub const LXB_ENCODING_ISO_8859_14: lxb_encoding_t = 11;
pub const LXB_ENCODING_ISO_8859_13: lxb_encoding_t = 10;
pub const LXB_ENCODING_ISO_8859_10: lxb_encoding_t = 9;
pub const LXB_ENCODING_ISO_2022_JP: lxb_encoding_t = 8;
pub const LXB_ENCODING_IBM866: lxb_encoding_t = 7;
pub const LXB_ENCODING_GBK: lxb_encoding_t = 6;
pub const LXB_ENCODING_EUC_KR: lxb_encoding_t = 5;
pub const LXB_ENCODING_EUC_JP: lxb_encoding_t = 4;
pub const LXB_ENCODING_BIG5: lxb_encoding_t = 3;
pub const LXB_ENCODING_UNDEFINED: lxb_encoding_t = 2;
pub const LXB_ENCODING_AUTO: lxb_encoding_t = 1;
pub const LXB_ENCODING_DEFAULT: lxb_encoding_t = 0;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_CONTINUE: C2RustUnnamed_1 = 3145727;
pub const LXB_ENCODING_DECODE_MAX_CODEPOINT: C2RustUnnamed_1 = 1114111;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn lxb_punycode_encode_realloc(
    mut p: *mut lxb_char_t,
    mut buf: *mut *mut lxb_char_t,
    mut end: *mut *const lxb_char_t,
    mut buffer: *const lxb_char_t,
) -> *mut lxb_char_t {
    let mut cur_size: size_t = (*end).offset_from(*buf) as ::core::ffi::c_long as size_t;
    let mut nsize: size_t = cur_size.wrapping_mul(2 as size_t);
    let mut tmp: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if *buf == buffer as *mut lxb_char_t {
        tmp = lexbor_malloc(nsize) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        memcpy(
            tmp as *mut ::core::ffi::c_void,
            *buf as *const ::core::ffi::c_void,
            cur_size,
        );
    } else {
        tmp = lexbor_realloc(*buf as *mut ::core::ffi::c_void, nsize) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return lexbor_free(*buf as *mut ::core::ffi::c_void) as *mut lxb_char_t;
        }
    }
    *buf = tmp;
    *end = tmp.offset(nsize as isize);
    return tmp.offset(cur_size as isize);
}
#[inline]
unsafe extern "C" fn lxb_punycode_decode_realloc(
    mut p: *mut lxb_codepoint_t,
    mut buf: *mut *mut lxb_codepoint_t,
    mut end: *mut *const lxb_codepoint_t,
    mut buffer: *const lxb_codepoint_t,
) -> *mut lxb_codepoint_t {
    let mut cur_size: size_t = (*end).offset_from(*buf) as ::core::ffi::c_long as size_t;
    let mut nsize: size_t = cur_size.wrapping_mul(2 as size_t);
    let mut tmp: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    if *buf == buffer as *mut lxb_codepoint_t {
        tmp = lexbor_malloc(
            nsize.wrapping_mul(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
        ) as *mut lxb_codepoint_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_codepoint_t>();
        }
        memcpy(
            tmp as *mut ::core::ffi::c_void,
            *buf as *const ::core::ffi::c_void,
            cur_size.wrapping_mul(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
        );
    } else {
        tmp = lexbor_realloc(
            *buf as *mut ::core::ffi::c_void,
            nsize.wrapping_mul(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
        ) as *mut lxb_codepoint_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return lexbor_free(*buf as *mut ::core::ffi::c_void) as *mut lxb_codepoint_t;
        }
    }
    *buf = tmp;
    *end = tmp.offset(nsize as isize);
    return tmp.offset(cur_size as isize);
}
unsafe extern "C" fn lxb_punycode_encode_digit(mut d: size_t) -> ::core::ffi::c_char {
    return d
        .wrapping_add(22 as size_t)
        .wrapping_add(
            (75 as ::core::ffi::c_int * (d < 26 as size_t) as ::core::ffi::c_int)
                as size_t,
        ) as ::core::ffi::c_char;
}
unsafe extern "C" fn lxb_punycode_decode_digit(mut cp: lxb_codepoint_t) -> size_t {
    return (if cp.wrapping_sub(48 as lxb_codepoint_t) < 10 as lxb_codepoint_t {
        cp.wrapping_sub(22 as lxb_codepoint_t)
    } else if cp.wrapping_sub(65 as lxb_codepoint_t) < 26 as lxb_codepoint_t {
        cp.wrapping_sub(65 as lxb_codepoint_t)
    } else if cp.wrapping_sub(97 as lxb_codepoint_t) < 26 as lxb_codepoint_t {
        cp.wrapping_sub(97 as lxb_codepoint_t)
    } else {
        LXB_PUNYCODE_BASE as ::core::ffi::c_int as lxb_codepoint_t
    }) as size_t;
}
unsafe extern "C" fn lxb_punycode_adapt(
    mut delta: size_t,
    mut numpoints: size_t,
    mut firsttime: bool,
) -> size_t {
    let mut k: size_t = 0;
    delta = if php_zend_type_core::value_is_nonzero(firsttime as ::core::ffi::c_int) {
        delta.wrapping_div(LXB_PUNYCODE_DAMP as ::core::ffi::c_int as size_t)
    } else {
        delta >> 1 as ::core::ffi::c_int
    };
    delta = delta.wrapping_add(delta.wrapping_div(numpoints));
    k = 0 as size_t;
    while delta
        > ((LXB_PUNYCODE_BASE as ::core::ffi::c_int
            - LXB_PUNYCODE_TMIN as ::core::ffi::c_int)
            * LXB_PUNYCODE_TMAX as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as size_t
    {
        delta = delta
            .wrapping_div(
                (LXB_PUNYCODE_BASE as ::core::ffi::c_int
                    - LXB_PUNYCODE_TMIN as ::core::ffi::c_int) as size_t,
            );
        k = k.wrapping_add(LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t);
    }
    return k
        .wrapping_add(
            ((LXB_PUNYCODE_BASE as ::core::ffi::c_int
                - LXB_PUNYCODE_TMIN as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                as size_t)
                .wrapping_mul(delta)
                .wrapping_div(
                    delta.wrapping_add(LXB_PUNYCODE_SKEW as ::core::ffi::c_int as size_t),
                ),
        );
}
unsafe extern "C" fn lxb_punycode_encode_body(
    mut cps: *const lxb_codepoint_t,
    mut cps_end: *const lxb_codepoint_t,
    mut p: *mut lxb_char_t,
    mut buf: *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut buffer: *const lxb_char_t,
    mut cb: lxb_punycode_encode_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut unchanged: bool = false;
    let mut h: size_t = 0;
    let mut b: size_t = 0;
    let mut n: size_t = 0;
    let mut q: size_t = 0;
    let mut k: size_t = 0;
    let mut t: size_t = 0;
    let mut delta: size_t = 0;
    let mut bias: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut m: lxb_codepoint_t = 0;
    let mut cps_t: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut cps_p: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    n = LXB_PUNYCODE_INITIAL_N as ::core::ffi::c_int as size_t;
    bias = LXB_PUNYCODE_INITIAL_BIAS as ::core::ffi::c_int as size_t;
    delta = 0 as size_t;
    b = p.offset_from(buf) as ::core::ffi::c_long as size_t;
    cps_p = cps.offset(b as isize);
    if cps_p >= cps_end {
        unchanged = true_0 != 0;
        current_block = 7945625382187170743;
    } else {
        if p > buf {
            if p >= end as *mut lxb_char_t {
                p = lxb_punycode_encode_realloc(p, &raw mut buf, &raw mut end, buffer);
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
            }
            let fresh2 = p;
            p = p.offset(1);
            *fresh2 = LXB_PUNYCODE_DELIMITER as ::core::ffi::c_int as lxb_char_t;
        }
        unchanged = false_0 != 0;
        's_73: loop {
            if !(cps_p < cps_end) {
                current_block = 7945625382187170743;
                break;
            }
            m = UINT32_MAX as lxb_codepoint_t;
            cps_t = cps;
            while cps_t < cps_end {
                let fresh3 = cps_t;
                cps_t = cps_t.offset(1);
                cp = *fresh3;
                if cp as size_t >= n && cp < m {
                    m = cp;
                }
            }
            h = (cps_p.offset_from(cps) as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as size_t;
            if (m as size_t).wrapping_sub(n)
                > (UINT32_MAX as size_t).wrapping_sub(delta).wrapping_div(h)
            {
                status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int as lxb_status_t;
                current_block = 16776913357129292104;
                break;
            } else {
                delta = delta
                    .wrapping_add((m as size_t).wrapping_sub(n).wrapping_mul(h));
                n = m as size_t;
                cps_t = cps;
                while cps_t < cps_end {
                    let fresh4 = cps_t;
                    cps_t = cps_t.offset(1);
                    cp = *fresh4;
                    if (cp as size_t) < n {
                        delta = delta.wrapping_add(1);
                        if php_zend_type_core::value_is_zero(delta) {
                            status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                                as lxb_status_t;
                            current_block = 16776913357129292104;
                            break 's_73;
                        }
                    }
                    if cp as size_t == n {
                        q = delta;
                        k = LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t;
                        loop {
                            t = if k <= bias {
                                LXB_PUNYCODE_TMIN as ::core::ffi::c_int as size_t
                            } else if k
                                >= bias
                                    .wrapping_add(
                                        LXB_PUNYCODE_TMAX as ::core::ffi::c_int as size_t,
                                    )
                            {
                                LXB_PUNYCODE_TMAX as ::core::ffi::c_int as size_t
                            } else {
                                k.wrapping_sub(bias)
                            };
                            if q < t {
                                break;
                            }
                            if p >= end as *mut lxb_char_t {
                                p = lxb_punycode_encode_realloc(
                                    p,
                                    &raw mut buf,
                                    &raw mut end,
                                    buffer,
                                );
                                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION
                                        as ::core::ffi::c_int as lxb_status_t;
                                }
                            }
                            let fresh5 = p;
                            p = p.offset(1);
                            *fresh5 = lxb_punycode_encode_digit(
                                t
                                    .wrapping_add(
                                        q
                                            .wrapping_sub(t)
                                            .wrapping_rem(
                                                (LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t)
                                                    .wrapping_sub(t),
                                            ),
                                    ),
                            ) as lxb_char_t;
                            q = q
                                .wrapping_sub(t)
                                .wrapping_div(
                                    (LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t)
                                        .wrapping_sub(t),
                                );
                            k = k
                                .wrapping_add(
                                    LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t,
                                );
                        }
                        h = cps_p.offset_from(cps) as ::core::ffi::c_long as size_t;
                        if p >= end as *mut lxb_char_t {
                            p = lxb_punycode_encode_realloc(
                                p,
                                &raw mut buf,
                                &raw mut end,
                                buffer,
                            );
                            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                                return LXB_STATUS_ERROR_MEMORY_ALLOCATION
                                    as ::core::ffi::c_int as lxb_status_t;
                            }
                        }
                        let fresh6 = p;
                        p = p.offset(1);
                        *fresh6 = lxb_punycode_encode_digit(q) as lxb_char_t;
                        bias = lxb_punycode_adapt(
                            delta,
                            h.wrapping_add(1 as size_t),
                            h == b,
                        );
                        delta = 0 as size_t;
                        cps_p = cps_p.offset(1 as ::core::ffi::c_int as isize);
                    }
                }
                delta = delta.wrapping_add(1 as size_t);
                n = n.wrapping_add(1 as size_t);
            }
        }
    }
    match current_block {
        7945625382187170743 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                buf,
                p.offset_from(buf) as ::core::ffi::c_long as size_t,
                ctx,
                unchanged,
            );
        }
        _ => {}
    }
    if buf != buffer as *mut lxb_char_t {
        lexbor_free(buf as *mut ::core::ffi::c_void);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_punycode_encode(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lxb_punycode_encode_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut cp_length: size_t = 0;
    let mut len: uint8_t = 0;
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buf: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut cps: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut cps_p: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut data_p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut data_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut cps_end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut buffer: [lxb_char_t; 4096] = [0; 4096];
    let mut input: [lxb_codepoint_t; 4096] = [0; 4096];
    input[0 as ::core::ffi::c_int as usize] = 0 as lxb_codepoint_t;
    p = &raw mut buffer as *mut lxb_char_t;
    buf = &raw mut buffer as *mut lxb_char_t;
    end = (&raw mut buffer as *mut lxb_char_t)
        .offset(::core::mem::size_of::<[lxb_char_t; 4096]>() as usize as isize);
    data_p = data;
    data_end = data.offset(length as isize);
    cp_length = 0 as size_t;
    while data_p < data_end {
        len = lxb_encoding_decode_utf_8_length(*data_p);
        if php_zend_type_core::value_is_zero(len as ::core::ffi::c_int) {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        data_p = data_p.offset(len as ::core::ffi::c_int as isize);
        cp_length = cp_length.wrapping_add(1 as size_t);
    }
    if cp_length
        <= (::core::mem::size_of::<[lxb_codepoint_t; 4096]>() as usize)
            .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize)
    {
        cps = &raw mut input as *mut lxb_codepoint_t;
    } else {
        cps = lexbor_malloc(
            cp_length.wrapping_mul(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
        ) as *mut lxb_codepoint_t;
        if php_zend_type_core::ptr_is_absent(cps.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    data_p = data;
    cps_p = cps;
    cps_end = cps.offset(cp_length as isize);
    loop {
        if !(data_p < data_end) {
            current_block = 2891135413264362348;
            break;
        }
        cp = lxb_encoding_decode_valid_utf_8_single(&raw mut data_p, data_end);
        if cp == LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t {
            status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
            current_block = 12906628529023513253;
            break;
        } else {
            let fresh0 = cps_p;
            cps_p = cps_p.offset(1);
            *fresh0 = cp;
            if !(cp < 0x80 as lxb_codepoint_t) {
                continue;
            }
            if p >= end as *mut lxb_char_t {
                p = lxb_punycode_encode_realloc(
                    p,
                    &raw mut buf,
                    &raw mut end,
                    &raw mut buffer as *mut lxb_char_t,
                );
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                    current_block = 12906628529023513253;
                    break;
                }
            }
            let fresh1 = p;
            p = p.offset(1);
            *fresh1 = cp as lxb_char_t;
        }
    }
    match current_block {
        2891135413264362348 => {
            status = lxb_punycode_encode_body(
                cps,
                cps_end,
                p,
                buf,
                end,
                &raw mut buffer as *mut lxb_char_t,
                cb,
                ctx,
            );
        }
        _ => {}
    }
    if cps != &raw mut input as *mut lxb_codepoint_t {
        lexbor_free(cps as *mut ::core::ffi::c_void);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_punycode_encode_cp(
    mut cps: *const lxb_codepoint_t,
    mut length: size_t,
    mut cb: lxb_punycode_encode_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buf: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut cp: lxb_codepoint_t = 0;
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut cps_p: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut cps_end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut buffer: [lxb_char_t; 4096] = [0; 4096];
    p = &raw mut buffer as *mut lxb_char_t;
    buf = &raw mut buffer as *mut lxb_char_t;
    end = (&raw mut buffer as *mut lxb_char_t)
        .offset(::core::mem::size_of::<[lxb_char_t; 4096]>() as usize as isize);
    cps_p = cps;
    cps_end = cps.offset(length as isize);
    while cps_p < cps_end {
        let fresh7 = cps_p;
        cps_p = cps_p.offset(1);
        cp = *fresh7;
        if cp < 0x80 as lxb_codepoint_t {
            if p >= end as *mut lxb_char_t {
                p = lxb_punycode_encode_realloc(
                    p,
                    &raw mut buf,
                    &raw mut end,
                    &raw mut buffer as *mut lxb_char_t,
                );
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
            }
            let fresh8 = p;
            p = p.offset(1);
            *fresh8 = cp as lxb_char_t;
        }
    }
    return lxb_punycode_encode_body(
        cps,
        cps_end,
        p,
        buf,
        end,
        &raw mut buffer as *mut lxb_char_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_punycode_decode(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut nctx: lexbor_serialize_ctx_t = lexbor_serialize_ctx_t {
        cb: cb,
        ctx: ctx,
        opt: 0,
        count: 0,
    };
    return lxb_punycode_decode_cb_cp(
        data,
        length,
        Some(
            lxb_punycode_callback_cp
                as unsafe extern "C" fn(
                    *const lxb_codepoint_t,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        &raw mut nctx as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn lxb_punycode_callback_cp(
    mut cps: *const lxb_codepoint_t,
    mut len: size_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut i: uint8_t = 0;
    let mut length: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut cps_p: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut cps_end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut nctx: *mut lexbor_serialize_ctx_t = ctx as *mut lexbor_serialize_ctx_t;
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buf: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut end: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buffer: [lxb_char_t; 4096] = [0; 4096];
    buffer[0 as ::core::ffi::c_int as usize] = 0 as lxb_char_t;
    cps_p = cps;
    cps_end = cps_p.offset(len as isize);
    length = 0 as size_t;
    while cps_p < cps_end {
        let fresh9 = cps_p;
        cps_p = cps_p.offset(1);
        i = lxb_encoding_encode_utf_8_length(*fresh9) as uint8_t;
        if php_zend_type_core::value_is_zero(i as ::core::ffi::c_int) {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        length = length.wrapping_add(i as size_t);
    }
    buf = &raw mut buffer as *mut lxb_char_t;
    end = (&raw mut buffer as *mut lxb_char_t)
        .offset(::core::mem::size_of::<[lxb_char_t; 4096]>() as usize as isize);
    if buf.offset(length as isize) > end {
        buf = lexbor_malloc(length) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        end = buf.offset(length as isize);
    }
    p = buf;
    cps_p = cps;
    while cps_p < cps_end {
        let fresh10 = cps_p;
        cps_p = cps_p.offset(1);
        lxb_encoding_encode_utf_8_single(
            ::core::ptr::null_mut::<lxb_encoding_encode_t>(),
            &raw mut p,
            end,
            *fresh10,
        );
    }
    status = (*nctx)
        .cb
        .expect(
            "non-null function pointer",
        )(buf, p.offset_from(buf) as ::core::ffi::c_long as size_t, (*nctx).ctx);
    if buf != &raw mut buffer as *mut lxb_char_t {
        lexbor_free(buf as *mut ::core::ffi::c_void);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_punycode_decode_cp(
    mut data: *const lxb_codepoint_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_cp_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut buf_len: size_t = 0;
    let mut digit: size_t = 0;
    let mut oldi: size_t = 0;
    let mut bias: size_t = 0;
    let mut w: size_t = 0;
    let mut k: size_t = 0;
    let mut t: size_t = 0;
    let mut i: size_t = 0;
    let mut h: size_t = 0;
    let mut in_0: size_t = 0;
    let mut delimiter: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut data_p: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut data_end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut n: lxb_codepoint_t = 0;
    let mut p: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut buf: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut buffer: [lxb_codepoint_t; 4096] = [0; 4096];
    p = &raw mut buffer as *mut lxb_codepoint_t;
    buf = &raw mut buffer as *mut lxb_codepoint_t;
    buf_len = (::core::mem::size_of::<[lxb_codepoint_t; 4096]>() as usize)
        .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize) as size_t;
    end = (&raw mut buffer as *mut lxb_codepoint_t).offset(buf_len as isize);
    data_p = data;
    data_end = data.offset(length as isize);
    delimiter = data_end;
    while delimiter != data {
        delimiter = delimiter.offset(-(1 as ::core::ffi::c_int as isize));
        if *delimiter == LXB_PUNYCODE_DELIMITER as ::core::ffi::c_int as lxb_codepoint_t
        {
            break;
        }
    }
    loop {
        if !(data_p < delimiter) {
            current_block = 2838571290723028321;
            break;
        }
        let fresh15 = data_p;
        data_p = data_p.offset(1);
        cp = *fresh15;
        if cp >= 0x80 as lxb_codepoint_t {
            status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
            current_block = 3790816954267094583;
            break;
        } else {
            if p >= end as *mut lxb_codepoint_t {
                p = lxb_punycode_decode_realloc(
                    p,
                    &raw mut buf,
                    &raw mut end,
                    &raw mut buffer as *mut lxb_codepoint_t,
                );
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
            }
            let fresh16 = p;
            p = p.offset(1);
            *fresh16 = cp;
        }
    }
    match current_block {
        2838571290723028321 => {
            i = 0 as size_t;
            n = LXB_PUNYCODE_INITIAL_N as ::core::ffi::c_int as lxb_codepoint_t;
            bias = LXB_PUNYCODE_INITIAL_BIAS as ::core::ffi::c_int as size_t;
            data_p = if delimiter != data {
                delimiter.offset(1 as ::core::ffi::c_int as isize)
            } else {
                data
            };
            in_0 = data_p.offset_from(data) as ::core::ffi::c_long as size_t;
            's_117: loop {
                if !(in_0 < length) {
                    current_block = 3689906465960840878;
                    break;
                }
                oldi = i;
                w = 1 as size_t;
                k = LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t;
                loop {
                    if in_0 >= length {
                        status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                            as lxb_status_t;
                        current_block = 3790816954267094583;
                        break 's_117;
                    } else {
                        let fresh17 = in_0;
                        in_0 = in_0.wrapping_add(1);
                        cp = *data.offset(fresh17 as isize);
                        digit = lxb_punycode_decode_digit(cp);
                        if digit >= LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t {
                            status = LXB_STATUS_ERROR_UNEXPECTED_DATA
                                as ::core::ffi::c_int as lxb_status_t;
                            current_block = 3790816954267094583;
                            break 's_117;
                        } else if digit
                            > (UINT32_MAX as size_t).wrapping_sub(i).wrapping_div(w)
                        {
                            status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                                as lxb_status_t;
                            current_block = 3790816954267094583;
                            break 's_117;
                        } else {
                            i = i.wrapping_add(digit.wrapping_mul(w));
                            t = if k <= bias {
                                LXB_PUNYCODE_TMIN as ::core::ffi::c_int as size_t
                            } else if k
                                >= bias
                                    .wrapping_add(
                                        LXB_PUNYCODE_TMAX as ::core::ffi::c_int as size_t,
                                    )
                            {
                                LXB_PUNYCODE_TMAX as ::core::ffi::c_int as size_t
                            } else {
                                k.wrapping_sub(bias)
                            };
                            if digit < t {
                                break;
                            }
                            if w
                                > (UINT32_MAX as size_t)
                                    .wrapping_div(
                                        (LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t)
                                            .wrapping_sub(t),
                                    )
                            {
                                status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                                    as lxb_status_t;
                                current_block = 3790816954267094583;
                                break 's_117;
                            } else {
                                w = w
                                    .wrapping_mul(
                                        (LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t)
                                            .wrapping_sub(t),
                                    );
                                k = k
                                    .wrapping_add(
                                        LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t,
                                    );
                            }
                        }
                    }
                }
                h = (p.offset_from(buf) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long) as size_t;
                bias = lxb_punycode_adapt(i.wrapping_sub(oldi), h, php_zend_type_core::value_is_zero(oldi));
                if i.wrapping_div(h)
                    > (UINT32_MAX as lxb_codepoint_t).wrapping_sub(n) as size_t
                {
                    status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                        as lxb_status_t;
                    current_block = 3790816954267094583;
                    break;
                } else {
                    n = (n as size_t).wrapping_add(i.wrapping_div(h)) as lxb_codepoint_t
                        as lxb_codepoint_t;
                    i = i.wrapping_rem(h);
                    if p >= end as *mut lxb_codepoint_t {
                        p = lxb_punycode_decode_realloc(
                            p,
                            &raw mut buf,
                            &raw mut end,
                            &raw mut buffer as *mut lxb_codepoint_t,
                        );
                        if php_zend_type_core::ptr_is_absent(p.is_null()) {
                            return LXB_STATUS_ERROR_MEMORY_ALLOCATION
                                as ::core::ffi::c_int as lxb_status_t;
                        }
                    }
                    memmove(
                        buf.offset(i as isize).offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        buf.offset(i as isize) as *const ::core::ffi::c_void,
                        h
                            .wrapping_sub(1 as size_t)
                            .wrapping_sub(i)
                            .wrapping_mul(
                                ::core::mem::size_of::<lxb_codepoint_t>() as size_t,
                            ),
                    );
                    let fresh18 = i;
                    i = i.wrapping_add(1);
                    *buf.offset(fresh18 as isize) = n;
                    p = p.offset(1);
                }
            }
            match current_block {
                3790816954267094583 => {}
                _ => {
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(buf, p.offset_from(buf) as ::core::ffi::c_long as size_t, ctx);
                }
            }
        }
        _ => {}
    }
    if &raw mut buffer as *mut lxb_codepoint_t != buf {
        lexbor_free(buf as *mut ::core::ffi::c_void);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_punycode_decode_cb_cp(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_cp_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut buf_len: size_t = 0;
    let mut digit: size_t = 0;
    let mut oldi: size_t = 0;
    let mut bias: size_t = 0;
    let mut w: size_t = 0;
    let mut k: size_t = 0;
    let mut t: size_t = 0;
    let mut i: size_t = 0;
    let mut h: size_t = 0;
    let mut in_0: size_t = 0;
    let mut delimiter: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut data_p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut data_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut n: lxb_codepoint_t = 0;
    let mut p: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut buf: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut buffer: [lxb_codepoint_t; 4096] = [0; 4096];
    p = &raw mut buffer as *mut lxb_codepoint_t;
    buf = &raw mut buffer as *mut lxb_codepoint_t;
    buf_len = (::core::mem::size_of::<[lxb_codepoint_t; 4096]>() as usize)
        .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize) as size_t;
    end = (&raw mut buffer as *mut lxb_codepoint_t).offset(buf_len as isize);
    data_p = data;
    data_end = data.offset(length as isize);
    delimiter = data_end;
    while delimiter != data {
        delimiter = delimiter.offset(-(1 as ::core::ffi::c_int as isize));
        if *delimiter as ::core::ffi::c_int
            == LXB_PUNYCODE_DELIMITER as ::core::ffi::c_int
        {
            break;
        }
    }
    loop {
        if !(data_p < delimiter) {
            current_block = 2838571290723028321;
            break;
        }
        let fresh11 = data_p;
        data_p = data_p.offset(1);
        cp = *fresh11 as lxb_codepoint_t;
        if cp >= 0x80 as lxb_codepoint_t {
            status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
            current_block = 4865849887290651110;
            break;
        } else {
            if p >= end as *mut lxb_codepoint_t {
                p = lxb_punycode_decode_realloc(
                    p,
                    &raw mut buf,
                    &raw mut end,
                    &raw mut buffer as *mut lxb_codepoint_t,
                );
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
            }
            let fresh12 = p;
            p = p.offset(1);
            *fresh12 = cp;
        }
    }
    match current_block {
        2838571290723028321 => {
            i = 0 as size_t;
            n = LXB_PUNYCODE_INITIAL_N as ::core::ffi::c_int as lxb_codepoint_t;
            bias = LXB_PUNYCODE_INITIAL_BIAS as ::core::ffi::c_int as size_t;
            data_p = if delimiter != data {
                delimiter.offset(1 as ::core::ffi::c_int as isize)
            } else {
                data
            };
            in_0 = data_p.offset_from(data) as ::core::ffi::c_long as size_t;
            's_117: loop {
                if !(in_0 < length) {
                    current_block = 3689906465960840878;
                    break;
                }
                oldi = i;
                w = 1 as size_t;
                k = LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t;
                loop {
                    if in_0 >= length {
                        status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                            as lxb_status_t;
                        current_block = 4865849887290651110;
                        break 's_117;
                    } else {
                        let fresh13 = in_0;
                        in_0 = in_0.wrapping_add(1);
                        cp = *data.offset(fresh13 as isize) as lxb_codepoint_t;
                        digit = lxb_punycode_decode_digit(cp);
                        if digit >= LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t {
                            status = LXB_STATUS_ERROR_UNEXPECTED_DATA
                                as ::core::ffi::c_int as lxb_status_t;
                            current_block = 4865849887290651110;
                            break 's_117;
                        } else if digit
                            > (UINT32_MAX as size_t).wrapping_sub(i).wrapping_div(w)
                        {
                            status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                                as lxb_status_t;
                            current_block = 4865849887290651110;
                            break 's_117;
                        } else {
                            i = i.wrapping_add(digit.wrapping_mul(w));
                            t = if k <= bias {
                                LXB_PUNYCODE_TMIN as ::core::ffi::c_int as size_t
                            } else if k
                                >= bias
                                    .wrapping_add(
                                        LXB_PUNYCODE_TMAX as ::core::ffi::c_int as size_t,
                                    )
                            {
                                LXB_PUNYCODE_TMAX as ::core::ffi::c_int as size_t
                            } else {
                                k.wrapping_sub(bias)
                            };
                            if digit < t {
                                break;
                            }
                            if w
                                > (UINT32_MAX as size_t)
                                    .wrapping_div(
                                        (LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t)
                                            .wrapping_sub(t),
                                    )
                            {
                                status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                                    as lxb_status_t;
                                current_block = 4865849887290651110;
                                break 's_117;
                            } else {
                                w = w
                                    .wrapping_mul(
                                        (LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t)
                                            .wrapping_sub(t),
                                    );
                                k = k
                                    .wrapping_add(
                                        LXB_PUNYCODE_BASE as ::core::ffi::c_int as size_t,
                                    );
                            }
                        }
                    }
                }
                h = (p.offset_from(buf) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long) as size_t;
                bias = lxb_punycode_adapt(i.wrapping_sub(oldi), h, php_zend_type_core::value_is_zero(oldi));
                if i.wrapping_div(h)
                    > (UINT32_MAX as lxb_codepoint_t).wrapping_sub(n) as size_t
                {
                    status = LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                        as lxb_status_t;
                    current_block = 4865849887290651110;
                    break;
                } else {
                    n = (n as size_t).wrapping_add(i.wrapping_div(h)) as lxb_codepoint_t
                        as lxb_codepoint_t;
                    i = i.wrapping_rem(h);
                    if p >= end as *mut lxb_codepoint_t {
                        p = lxb_punycode_decode_realloc(
                            p,
                            &raw mut buf,
                            &raw mut end,
                            &raw mut buffer as *mut lxb_codepoint_t,
                        );
                        if php_zend_type_core::ptr_is_absent(p.is_null()) {
                            return LXB_STATUS_ERROR_MEMORY_ALLOCATION
                                as ::core::ffi::c_int as lxb_status_t;
                        }
                    }
                    memmove(
                        buf.offset(i as isize).offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        buf.offset(i as isize) as *const ::core::ffi::c_void,
                        h
                            .wrapping_sub(1 as size_t)
                            .wrapping_sub(i)
                            .wrapping_mul(
                                ::core::mem::size_of::<lxb_codepoint_t>() as size_t,
                            ),
                    );
                    let fresh14 = i;
                    i = i.wrapping_add(1);
                    *buf.offset(fresh14 as isize) = n;
                    p = p.offset(1);
                }
            }
            match current_block {
                4865849887290651110 => {}
                _ => {
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(buf, p.offset_from(buf) as ::core::ffi::c_long as size_t, ctx);
                }
            }
        }
        _ => {}
    }
    if &raw mut buffer as *mut lxb_codepoint_t != buf {
        lexbor_free(buf as *mut ::core::ffi::c_void);
    }
    return status;
}
