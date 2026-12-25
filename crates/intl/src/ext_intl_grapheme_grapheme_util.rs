// Round 519 stage 2: hand translation of
// ext/intl/grapheme/grapheme_util.c (C; translated in the same
// faithful style as the stage-1 C++ parts, binding ICU 74 via
// its C API — ubrk_*/usearch_*/ucol_*_74 — never compiling
// ext/intl C/C++ as-is). Structure and error paths mirror
// upstream, including the global break-iterator clone.

#[repr(C)]
pub struct zend_string {
    _private: [u8; 0],
}
#[repr(C)]
pub struct zend_execute_data {
    _private: [u8; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_value {
    pub lval: i64,
    pub str_0: *mut zend_string,
    pub ptr: *mut ::core::ffi::c_void,
    pub arr: *mut zend_array,
    pub ref_0: *mut zend_reference,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zval {
    pub value: zend_value,
    pub u1: u32,
    pub u2: u32,
}
#[repr(C)]
pub struct zend_array {
    _private: [u8; 0],
}
#[repr(C)]
pub struct zend_reference {
    _private: [u8; 0],
}
#[repr(C)]
pub struct intl_error {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UBreakIterator {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UCollator {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UStringSearch {
    _private: [u8; 0],
}

pub type UErrorCode = i32;
pub const U_ZERO_ERROR: UErrorCode = 0;
const UBRK_CHARACTER: i32 = 0;
const UBRK_DONE: i32 = -1;
const USEARCH_DONE: i32 = -1;
const UCOL_NUMERIC_COLLATION: i32 = 7; // UCOL_STRENGTH + 2
const UCOL_STRENGTH: i32 = 5;
const UCOL_SECONDARY: i32 = 1;
const UCOL_OFF: i32 = 16;

extern "C" {
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_argument_value_error(arg_num: u32, format: *const ::core::ffi::c_char, ...);
    // ext_intl_intl_convert.rs (c2rust of intl_convert.c)
    fn intl_convert_utf8_to_utf16(
        target: *mut *mut u16,
        target_len: *mut i32,
        src: *const ::core::ffi::c_char,
        src_len: usize,
        status: *mut UErrorCode,
    );
    // ext_intl_intl_error.rs (c2rust of intl_error.c)
    fn intl_error_set_code(err: *mut intl_error, err_code: UErrorCode);
    fn intl_error_set_custom_msg(err: *mut intl_error, msg: *const ::core::ffi::c_char);
    // ext_intl_php_intl.rs: INTL_G(grapheme_iterator) lives at a
    // fixed offset in zend_intl_globals { current_collator,
    // default_locale, compare_func, grapheme_iterator, ... };
    // access it through the exported intl_globals symbol.
    static mut intl_globals: [usize; 8];
    // ICU C API (libicuuc/libicui18n, versioned symbols)
    #[link_name = "ubrk_open_74"]
    fn ubrk_open(
        type_0: i32,
        locale: *const ::core::ffi::c_char,
        text: *const u16,
        text_length: i32,
        status: *mut UErrorCode,
    ) -> *mut UBreakIterator;
    #[link_name = "ubrk_clone_74"]
    fn ubrk_clone(bi: *const UBreakIterator, status: *mut UErrorCode) -> *mut UBreakIterator;
    #[link_name = "ubrk_close_74"]
    fn ubrk_close(bi: *mut UBreakIterator);
    #[link_name = "ubrk_setText_74"]
    fn ubrk_setText(
        bi: *mut UBreakIterator,
        text: *const u16,
        text_length: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "ubrk_next_74"]
    fn ubrk_next(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_previous_74"]
    fn ubrk_previous(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_first_74"]
    fn ubrk_first(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_last_74"]
    fn ubrk_last(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_following_74"]
    fn ubrk_following(bi: *mut UBreakIterator, offset: i32) -> i32;
    #[link_name = "ubrk_isBoundary_74"]
    fn ubrk_isBoundary(bi: *mut UBreakIterator, offset: i32) -> i8;
    #[link_name = "ucol_open_74"]
    fn ucol_open(
        loc: *const ::core::ffi::c_char,
        status: *mut UErrorCode,
    ) -> *mut UCollator;
    #[link_name = "ucol_close_74"]
    fn ucol_close(coll: *mut UCollator);
    #[link_name = "ucol_setAttribute_74"]
    fn ucol_setAttribute(
        coll: *mut UCollator,
        attr: i32,
        value: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "usearch_openFromCollator_74"]
    fn usearch_openFromCollator(
        pattern: *const u16,
        pattern_length: i32,
        text: *const u16,
        text_length: i32,
        collator: *const UCollator,
        breakiter: *mut UBreakIterator,
        status: *mut UErrorCode,
    ) -> *mut UStringSearch;
    #[link_name = "usearch_close_74"]
    fn usearch_close(search: *mut UStringSearch);
    #[link_name = "usearch_next_74"]
    fn usearch_next(search: *mut UStringSearch, status: *mut UErrorCode) -> i32;
    #[link_name = "usearch_last_74"]
    fn usearch_last(search: *mut UStringSearch, status: *mut UErrorCode) -> i32;
    #[link_name = "usearch_setOffset_74"]
    fn usearch_setOffset(
        search: *mut UStringSearch,
        position: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "u_countChar32_74"]
    fn u_countChar32(s: *const u16, length: i32) -> i32;
}

// INTL_G(grapheme_iterator): 4th pointer-sized field.
unsafe fn grapheme_iterator_slot() -> *mut *mut UBreakIterator {
    (&raw mut intl_globals as *mut *mut UBreakIterator).add(3)
}

/// grapheme_close_global_iterator - clean up
#[no_mangle]
pub unsafe extern "C" fn grapheme_close_global_iterator() {
    let slot = grapheme_iterator_slot();
    if php_zend_type_core::ptr_is_present((*slot).is_null()) {
        ubrk_close(*slot);
        *slot = ::core::ptr::null_mut();
    }
}

/// grapheme_get_break_iterator: clone of the global character
/// break iterator (ICU >= 69 path: ubrk_clone).
#[no_mangle]
pub unsafe extern "C" fn grapheme_get_break_iterator(
    _stack_buffer: *mut ::core::ffi::c_void,
    status: *mut UErrorCode,
) -> *mut UBreakIterator {
    let slot = grapheme_iterator_slot();
    if php_zend_type_core::ptr_is_absent((*slot).is_null()) {
        *slot = ubrk_open(
            UBRK_CHARACTER,
            ::core::ptr::null(),
            ::core::ptr::null(),
            0,
            status,
        );
    }
    ubrk_clone(*slot, status)
}

/// grapheme_substr_ascii f='from', l='length'
#[no_mangle]
pub unsafe extern "C" fn grapheme_substr_ascii(
    str_: *mut ::core::ffi::c_char,
    str_len: usize,
    mut f: i32,
    mut l: i32,
    sub_str: *mut *mut ::core::ffi::c_char,
    sub_str_len: *mut i32,
) {
    let str_len2 = str_len as i32;
    *sub_str = ::core::ptr::null_mut();
    if str_len > i32::MAX as usize {
        return;
    }
    if php_zend_type_core::value_is_negative(f) {
        f = str_len2 + f;
        if php_zend_type_core::value_is_negative(f) {
            f = 0;
        }
    } else if f > str_len2 {
        f = str_len2;
    }
    if php_zend_type_core::value_is_negative(l) {
        l = (str_len2 - f) + l;
        if php_zend_type_core::value_is_negative(l) {
            l = 0;
        }
    } else if l > str_len2 - f {
        l = str_len2 - f;
    }
    *sub_str = str_.add(f as usize);
    *sub_str_len = l;
}

/// grapheme_ascii_check
#[no_mangle]
pub unsafe extern "C" fn grapheme_ascii_check(day: *const u8, mut len: usize) -> i64 {
    let ret_len = len as i64;
    // Upstream reads *(day) after incrementing in the CRLF test;
    // the byte past the end is the string's NUL terminator in
    // every caller (zend_string / estrndup buffers), and for the
    // last byte *day == '\0' != '\n', so no over-read effect.
    let mut p = day;
    while php_zend_type_core::value_is_nonzero(len) {
        len -= 1;
        let cur = *p;
        p = p.add(1);
        if cur > 0x7f || (*p == b'\n' && cur == b'\r') {
            return -1;
        }
    }
    ret_len
}

/// grapheme_split_string
#[no_mangle]
pub unsafe extern "C" fn grapheme_split_string(
    text: *const u16,
    text_length: i32,
    boundary_array: *mut i32,
    boundary_array_len: i32,
) -> i32 {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let bi = grapheme_get_break_iterator(::core::ptr::null_mut(), &raw mut status);
    if status > U_ZERO_ERROR {
        return -1;
    }
    ubrk_setText(bi, text, text_length, &raw mut status);
    let mut pos = 0;
    let mut ret_len = 0;
    while pos != UBRK_DONE {
        pos = ubrk_next(bi);
        if pos != UBRK_DONE {
            if php_zend_type_core::ptr_is_present(boundary_array.is_null()) && ret_len < boundary_array_len {
                *boundary_array.add(ret_len as usize) = pos;
            }
            ret_len += 1;
        }
    }
    ubrk_close(bi);
    ret_len
}

/// grapheme_count_graphemes
#[no_mangle]
pub unsafe extern "C" fn grapheme_count_graphemes(
    bi: *mut UBreakIterator,
    string: *mut u16,
    string_len: i32,
) -> i32 {
    let mut ret_len = 0;
    let mut pos = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    ubrk_setText(bi, string, string_len, &raw mut status);
    loop {
        pos = ubrk_next(bi);
        if UBRK_DONE != pos {
            ret_len += 1;
        }
        if UBRK_DONE == pos {
            break;
        }
    }
    ret_len
}

/// grapheme_get_haystack_offset
#[no_mangle]
pub unsafe extern "C" fn grapheme_get_haystack_offset(
    bi: *mut UBreakIterator,
    mut offset: i32,
) -> i32 {
    if php_zend_type_core::value_is_zero(offset) {
        return 0;
    }
    let iter_incr;
    let previous = php_zend_type_core::value_is_negative(offset);
    if previous {
        ubrk_last(bi);
        iter_incr = 1;
    } else {
        iter_incr = -1;
    }
    let mut pos = 0;
    while pos != UBRK_DONE && php_zend_type_core::value_is_nonzero(offset) {
        pos = if previous {
            ubrk_previous(bi)
        } else {
            ubrk_next(bi)
        };
        if UBRK_DONE != pos {
            offset += iter_incr;
        }
    }
    if php_zend_type_core::value_is_nonzero(offset) {
        return -1;
    }
    pos
}

/// grapheme_strrpos_ascii: borrowed from ext/standard/string.c
#[no_mangle]
pub unsafe extern "C" fn grapheme_strrpos_ascii(
    haystack: *mut ::core::ffi::c_char,
    haystack_len: usize,
    needle: *mut ::core::ffi::c_char,
    needle_len: usize,
    offset: i32,
) -> i64 {
    let (p, mut e): (isize, isize);
    if php_zend_type_core::value_is_nonnegative(offset) {
        p = offset as isize;
        e = haystack_len as isize - needle_len as isize;
    } else {
        p = 0;
        if needle_len > (-(offset as i64)) as usize {
            e = haystack_len as isize - needle_len as isize;
        } else {
            e = haystack_len as isize + offset as isize;
        }
    }
    if php_zend_type_core::value_is_one(needle_len) {
        while e >= p {
            if *haystack.offset(e) == *needle {
                return (e - p + if php_zend_type_core::value_is_positive(offset) { offset as isize } else { 0 }) as i64;
            }
            e -= 1;
        }
        return -1;
    }
    while e >= p {
        if ::core::slice::from_raw_parts(haystack.offset(e) as *const u8, needle_len)
            == ::core::slice::from_raw_parts(needle as *const u8, needle_len)
        {
            return (e - p + if php_zend_type_core::value_is_positive(offset) { offset as isize } else { 0 }) as i64;
        }
        e -= 1;
    }
    -1
}

// Find the next match that starts at or after "from" (upstream
// grapheme_usearch_next_from, contraction handling).
unsafe fn grapheme_usearch_next_from(
    src: *mut UStringSearch,
    bi: *mut UBreakIterator,
    from: i32,
    status: *mut UErrorCode,
) -> i32 {
    let mut pos = usearch_next(src, status);
    let mut boundary = from;
    while *status <= U_ZERO_ERROR && pos != USEARCH_DONE && pos < from {
        boundary = ubrk_following(bi, boundary);
        if boundary == UBRK_DONE {
            return USEARCH_DONE;
        }
        usearch_setOffset(src, boundary, status);
        pos = usearch_next(src, status);
    }
    pos
}

/// grapheme_strpos_utf16
#[no_mangle]
pub unsafe extern "C" fn grapheme_strpos_utf16(
    haystack: *mut ::core::ffi::c_char,
    haystack_len: usize,
    needle: *mut ::core::ffi::c_char,
    needle_len: usize,
    offset: i32,
    puchar_pos: *mut i32,
    f_ignore_case: i32,
    last: i32,
    locale: *const ::core::ffi::c_char,
) -> i32 {
    let mut uhaystack: *mut u16 = ::core::ptr::null_mut();
    let mut uneedle: *mut u16 = ::core::ptr::null_mut();
    let mut uhaystack_len: i32 = 0;
    let mut uneedle_len: i32 = 0;
    let mut offset_pos: i32 = 0;
    let mut bi: *mut UBreakIterator = ::core::ptr::null_mut();
    let mut src: *mut UStringSearch = ::core::ptr::null_mut();
    let mut coll: *mut UCollator = ::core::ptr::null_mut();
    let mut status: UErrorCode;
    let ret_pos: i32;

    if php_zend_type_core::ptr_is_present(puchar_pos.is_null()) {
        *puchar_pos = -1;
    }
    if php_zend_type_core::value_is_zero(haystack_len) && php_zend_type_core::value_is_positive(needle_len) {
        return -1;
    }

    macro_rules! check_status {
        ($msg:expr) => {
            if status > U_ZERO_ERROR {
                intl_error_set_code(::core::ptr::null_mut(), status);
                intl_error_set_custom_msg(
                    ::core::ptr::null_mut(),
                    $msg.as_ptr() as *const ::core::ffi::c_char,
                );
                ret_pos = -1;
                return finish(ret_pos, uhaystack, uneedle, bi, src, coll);
            }
        };
    }
    unsafe fn finish(
        ret_pos: i32,
        uhaystack: *mut u16,
        uneedle: *mut u16,
        bi: *mut UBreakIterator,
        src: *mut UStringSearch,
        coll: *mut UCollator,
    ) -> i32 {
        if php_zend_type_core::ptr_is_present(uhaystack.is_null()) {
            _efree(uhaystack as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(uneedle.is_null()) {
            _efree(uneedle as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(bi.is_null()) {
            ubrk_close(bi);
        }
        if php_zend_type_core::ptr_is_present(src.is_null()) {
            usearch_close(src);
        }
        if php_zend_type_core::ptr_is_present(coll.is_null()) {
            ucol_close(coll);
        }
        ret_pos
    }

    status = U_ZERO_ERROR;
    intl_convert_utf8_to_utf16(
        &raw mut uhaystack,
        &raw mut uhaystack_len,
        haystack,
        haystack_len,
        &raw mut status,
    );
    check_status!(b"Error converting input string to UTF-16\0");

    status = U_ZERO_ERROR;
    intl_convert_utf8_to_utf16(
        &raw mut uneedle,
        &raw mut uneedle_len,
        needle,
        needle_len,
        &raw mut status,
    );
    check_status!(b"Error converting needle string to UTF-16\0");

    status = U_ZERO_ERROR;
    bi = grapheme_get_break_iterator(::core::ptr::null_mut(), &raw mut status);
    check_status!(b"Failed to get iterator\0");
    status = U_ZERO_ERROR;
    ubrk_setText(bi, uhaystack, uhaystack_len, &raw mut status);
    check_status!(b"Failed to set up iterator\0");

    if php_zend_type_core::value_is_zero(uneedle_len) {
        offset_pos = grapheme_get_haystack_offset(bi, offset);
        if offset_pos == -1 {
            zend_argument_value_error(
                3,
                b"must be contained in argument #1 ($haystack)\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            ret_pos = -1;
            return finish(ret_pos, uhaystack, uneedle, bi, src, coll);
        }
        if php_zend_type_core::value_is_nonzero(last) && php_zend_type_core::value_is_nonnegative(offset) {
            ret_pos = grapheme_count_graphemes(bi, uhaystack, uhaystack_len);
        } else {
            ret_pos = grapheme_count_graphemes(bi, uhaystack, offset_pos);
        }
        return finish(ret_pos, uhaystack, uneedle, bi, src, coll);
    }

    status = U_ZERO_ERROR;
    coll = ucol_open(locale, &raw mut status);
    check_status!(b"Error creating search object\0");

    // ICU string search does not support numeric collation.
    ucol_setAttribute(coll, UCOL_NUMERIC_COLLATION, UCOL_OFF, &raw mut status);
    check_status!(b"Error creating search object\0");

    if php_zend_type_core::value_is_nonzero(f_ignore_case) {
        ucol_setAttribute(coll, UCOL_STRENGTH, UCOL_SECONDARY, &raw mut status);
        check_status!(b"Error setting collation strength\0");
    }

    src = usearch_openFromCollator(
        uneedle,
        uneedle_len,
        uhaystack,
        uhaystack_len,
        coll,
        bi,
        &raw mut status,
    );
    check_status!(b"Error creating search object\0");

    if php_zend_type_core::value_is_nonzero(offset) {
        offset_pos = grapheme_get_haystack_offset(bi, offset);
        if offset_pos == -1 {
            zend_argument_value_error(
                3,
                b"must be contained in argument #1 ($haystack)\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            ret_pos = -1;
            return finish(ret_pos, uhaystack, uneedle, bi, src, coll);
        }
        status = U_ZERO_ERROR;
        usearch_setOffset(src, if php_zend_type_core::value_is_nonzero(last) { 0 } else { offset_pos }, &raw mut status);
        check_status!(b"Invalid search offset\0");
    }

    let char_pos: i32;
    if php_zend_type_core::value_is_nonzero(last) {
        if php_zend_type_core::value_is_nonnegative(offset) {
            let mut cp = usearch_last(src, &raw mut status);
            if cp < offset_pos {
                cp = USEARCH_DONE;
            }
            char_pos = cp;
        } else {
            // searching backwards is broken upstream; search forwards
            let mut prev_pos = USEARCH_DONE;
            let mut next_pos = 0;
            let cp;
            loop {
                let mut cur = grapheme_usearch_next_from(src, bi, next_pos, &raw mut status);
                if cur == USEARCH_DONE || cur > offset_pos {
                    cur = prev_pos;
                    cp = cur;
                    break;
                }
                prev_pos = cur;
                next_pos = ubrk_following(bi, cur);
                if next_pos == UBRK_DONE {
                    cp = cur;
                    break;
                }
                usearch_setOffset(src, next_pos, &raw mut status);
                check_status!(b"Invalid search offset\0");
            }
            char_pos = cp;
        }
    } else {
        char_pos = grapheme_usearch_next_from(src, bi, offset_pos, &raw mut status);
    }
    check_status!(b"Error looking up string\0");
    if char_pos != USEARCH_DONE && ubrk_isBoundary(bi, char_pos) != 0 {
        ret_pos = grapheme_count_graphemes(bi, uhaystack, char_pos);
        if php_zend_type_core::ptr_is_present(puchar_pos.is_null()) {
            *puchar_pos = u_countChar32(uhaystack, char_pos);
        }
    } else {
        ret_pos = -1;
    }
    finish(ret_pos, uhaystack, uneedle, bi, src, coll)
}
