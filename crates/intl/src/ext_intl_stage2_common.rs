use php_zend_helpers::OffsetFromExt as _;
use php_zend_core::zend_ini::zend_alter_ini_entry;
use php_zend_helpers::sys::{free};
// Round 519 stage 2: shared Zend-inline equivalents for the
// grapheme/idn/locale hand translations (zend_string_alloc /
// release / copy / extend / truncate, array_init, add_assoc_*,
// zend_hash_str_find_deref, ZEND_TRY_ASSIGN_REF_LONG,
// zend_try_array_init, EG(exception) access). Layouts measured
// against php-src headers: zend_string val@24 len@16,
// zend_array nNumUsed@24 nNumOfElements@28 arData@16,
// Bucket 32 bytes (val@0 h@16 key@24), zend_reference val@8
// sources@24, executor_globals exception@960, execute_data
// This@32.

pub type zend_string = php_zend_layout::ZendStringV2;
pub type zend_execute_data = php_zend_layout::ZendExecuteDataV2;
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_value {
    pub lval: i64,
    pub str_0: *mut zend_string,
    pub ptr: *mut ::core::ffi::c_void,
    pub arr: *mut zend_array,
    pub ref_0: *mut zend_reference,
}
pub type zval = php_zend_layout::ZvalV2<zend_value>;
#[repr(C)]
pub struct zend_array {
    _private: [u8; 0],
}
pub type zend_reference = php_zend_layout::ZendReferenceV2;
pub type intl_error = php_zend_layout::IntlErrorV2;

pub type UErrorCode = i32;
pub const U_ZERO_ERROR: UErrorCode = 0;
pub const U_ILLEGAL_ARGUMENT_ERROR: UErrorCode = 1;
pub const U_BUFFER_OVERFLOW_ERROR: UErrorCode = 15;

pub const IS_UNDEF: u32 = 0;
pub const IS_NULL: u32 = 1;
pub const IS_FALSE: u32 = 2;
pub const IS_TRUE: u32 = 3;
pub const IS_LONG: u32 = 4;
pub const IS_STRING: u32 = 6;
pub const IS_ARRAY: u32 = 7;
pub const IS_OBJECT: u32 = 8;
pub const IS_REFERENCE: u32 = 10;
pub const IS_STRING_EX: u32 = IS_STRING | (1 << 8);
pub const IS_ARRAY_EX: u32 = IS_ARRAY | (1 << 8) | (2 << 8); // refcounted|collectable
pub const FAILURE: i32 = -1;
pub const SUCCESS: i32 = 0;

unsafe extern "C" {
    // ext_intl_php_intl.rs
    pub safe fn intl_locale_get_default() -> *const ::core::ffi::c_char;
    pub safe fn intl_error_set_custom_msg(err: *mut intl_error, msg: *const ::core::ffi::c_char);
    pub safe fn intl_error_set_code(err: *mut intl_error, err_code: UErrorCode);
    pub safe fn intl_error_set(err: *mut intl_error, code: UErrorCode, msg: *const ::core::ffi::c_char);
    // ext_intl_intl_error.rs
    pub safe fn intl_error_reset(err: *mut intl_error);
    pub safe fn intl_error_get_code(err: *mut intl_error) -> UErrorCode;
    // ext_intl_intl_convert.rs
    pub safe fn intl_convert_utf8_to_utf16(
        target: *mut *mut u16,
        target_len: *mut i32,
        src: *const ::core::ffi::c_char,
        src_len: usize,
        status: *mut UErrorCode,
    );
    pub safe fn intl_convert_utf16_to_utf8(
        src: *const u16,
        src_len: i32,
        status: *mut UErrorCode,
    ) -> *mut zend_string;
    pub fn zend_parse_parameters(
        num_args: u32,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> i32;
    pub fn zend_parse_method_parameters(
        num_args: u32,
        this_ptr: *mut zval,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> i32;
    pub fn zend_argument_value_error(arg_num: u32, format: *const ::core::ffi::c_char, ...);
    pub fn zend_argument_type_error(arg_num: u32, format: *const ::core::ffi::c_char, ...);
    pub safe fn zend_argument_must_not_be_empty_error(arg_num: u32);
    pub safe fn _efree(ptr: *mut ::core::ffi::c_void);
    pub safe fn _emalloc(size: usize) -> *mut ::core::ffi::c_void;
    pub safe fn _safe_femalloc(
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    pub safe fn _erealloc(ptr: *mut ::core::ffi::c_void, size: usize) -> *mut ::core::ffi::c_void;
    pub safe fn _ecalloc(nmemb: usize, size: usize) -> *mut ::core::ffi::c_void;
    pub safe fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub safe fn _estrndup(s: *const ::core::ffi::c_char, len: usize) -> *mut ::core::ffi::c_char;
    pub safe fn zend_string_init(
        s: *const ::core::ffi::c_char,
        len: usize,
        persistent: bool,
    ) -> *mut zend_string;
    pub safe fn _zend_new_array(size: u32) -> *mut zend_array;
    pub safe fn zend_hash_str_find(
        ht: *const zend_array,
        key: *const ::core::ffi::c_char,
        len: usize,
    ) -> *mut zval;
    pub safe fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        value: *mut zend_string,
    ) -> i32;
    pub safe fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        value: i64,
    ) -> i32;
    pub safe fn add_assoc_bool_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        value: bool,
    ) -> i32;
    pub safe fn add_next_index_stringl(
        arg: *mut zval,
        str_: *const ::core::ffi::c_char,
        len: usize,
    ) -> i32;
    pub safe fn zend_array_destroy(ht: *mut zend_array);
    pub safe fn zval_ptr_dtor(zv: *mut zval);
    pub safe fn zval_ptr_safe_dtor(zv: *mut zval);
    pub safe fn zend_try_assign_typed_ref_long(
        ref_: *mut zend_reference,
        lval: i64,
    ) -> i32;
    pub safe fn zend_try_assign_typed_ref_arr(
        ref_: *mut zend_reference,
        arr: *mut zend_array,
    ) -> i32;
    pub safe fn zend_str_tolower(s: *mut ::core::ffi::c_char, len: usize) -> *mut ::core::ffi::c_char;
    static mut executor_globals: [u8; 4096];
}

pub fn num_args(execute_data: *mut zend_execute_data) -> u32 {
    unsafe {
    *((execute_data as *mut u8).add(32 + 12) as *const u32)
    }
}
pub fn this_ptr(execute_data: *mut zend_execute_data) -> *mut zval {
    let this_zval = (execute_data as *mut u8).wrapping_add(32) as *mut zval;
    if php_zend_helpers::ptr_mut(this_zval).u1 & 0xff == IS_OBJECT {
        this_zval
    } else {
        ::core::ptr::null_mut()
    }
    }
pub fn eg_exception() -> *mut ::core::ffi::c_void {
    unsafe {
    *((&raw mut executor_globals as *mut u8).add(960) as *const *mut ::core::ffi::c_void)
    }
}
/// ZEND_HAS_OOM(): EG(delayed_oom).state != ZEND_OOM_STATE_NONE.
/// delayed_oom offset 1984 measured against php-src headers
/// (exception@960 above matches the same layout); state is the
/// first field of zend_oom_info.
pub fn eg_has_oom() -> bool {
    unsafe {
    *((&raw mut executor_globals as *mut u8).add(1984) as *const u32) != 0
    }
}

pub fn zstr_len(mut s: *const zend_string) -> usize {
    unsafe {
    *((s as *const u8).wrapping_add(16) as *const usize)
    }
}
pub fn zstr_val(s: *mut zend_string) -> *mut ::core::ffi::c_char {
    (s as *mut u8).wrapping_add(24) as *mut ::core::ffi::c_char
}
pub fn zstr_set_len(mut s: *mut zend_string, len: usize) {
    unsafe {
    *((s as *mut u8).wrapping_add(16) as *mut usize) = len;
    }
}

/// zend_string_alloc(len, persistent=false)
pub fn zend_string_alloc(len: usize, _persistent: bool) -> *mut zend_string {
    unsafe {
    let size = (24 + len + 1 + 7) & !7usize;
    let ret = _emalloc(size) as *mut zend_string;
    // gc: refcount=1, type_info=GC_STRING (IS_STRING|GC_NOT_COLLECTABLE)
    *(ret as *mut u32) = 1;
    *((ret as *mut u8).add(4) as *mut u32) = IS_STRING | (1 << 4);
    *((ret as *mut u8).add(8) as *mut u64) = 0; // h
    zstr_set_len(ret, len);
    ret
    }
}
/// zend_string_release_ex(s, false)
pub fn zend_string_release_ex(s: *mut zend_string, _persistent: bool) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(s.is_null()) {
        return;
    }
    let type_info = *((s as *const u8).add(4) as *const u32);
    if type_info & (1 << 6) == 0 {
        // not interned (GC_IMMUTABLE)
        let rc = (s as *mut u32);
        *rc = (*rc).wrapping_sub(1);
        if *rc == 0 {
            _efree(s as *mut ::core::ffi::c_void);
        }
    }
    }
}
/// zend_string_efree
pub fn zend_string_efree(s: *mut zend_string) {
    {
    _efree(s as *mut ::core::ffi::c_void);
    }
}
/// zend_string_copy
pub fn zend_string_copy(s: *mut zend_string) -> *mut zend_string {
    unsafe {
    let type_info = *((s as *const u8).add(4) as *const u32);
    if type_info & (1 << 6) == 0 {
        let rc = s as *mut u32;
        *rc = (*rc).wrapping_add(1);
    }
    s
    }
}
/// zend_string_extend(s, len, false): realloc to len, keep content
pub fn zend_string_extend(s: *mut zend_string, len: usize, _persistent: bool) -> *mut zend_string {
    unsafe {
    if zstr_len(s) >= len {
        return s;
    }
    let size = (24 + len + 1 + 7) & !7usize;
    let ret = _erealloc(s as *mut ::core::ffi::c_void, size) as *mut zend_string;
    zstr_set_len(ret, len);
    ret
    }
}
/// zend_string_realloc(s, len, false)
pub fn zend_string_realloc(s: *mut zend_string, len: usize, _persistent: bool) -> *mut zend_string {
    unsafe {
    let size = (24 + len + 1 + 7) & !7usize;
    let ret = _erealloc(s as *mut ::core::ffi::c_void, size) as *mut zend_string;
    zstr_set_len(ret, len);
    ret
    }
}
/// zend_string_truncate(s, len, false)
#[no_mangle]
pub extern "C" fn zend_string_truncate(s: *mut zend_string, len: usize, _persistent: bool) -> *mut zend_string {
    unsafe {
    zstr_set_len(s, len);
    *zstr_val(s).add(len) = 0;
    s
    }
}

pub fn retval_long(rv: &mut zval, v: i64) {
    (*rv).value.lval = v;
    (*rv).u1 = IS_LONG;
}
pub fn retval_bool(rv: &mut zval, b: bool) {
    (*rv).u1 = if b { IS_TRUE } else { IS_FALSE };
}
pub fn retval_null(rv: &mut zval) {
    (*rv).u1 = IS_NULL;
}
pub fn retval_str(rv: *mut zval, s: *mut zend_string) {
    unsafe {
    (*rv).value.str_0 = s;
    // ZVAL_STR_COPY interned support: IS_INTERNED_STRING_EX = IS_STRING
    let type_info = *((s as *const u8).add(4) as *const u32);
    (*rv).u1 = if type_info & (1 << 6) != 0 {
        IS_STRING
    } else {
        IS_STRING_EX
    };
    }
}
pub fn retval_stringl(rv: *mut zval, s: *const ::core::ffi::c_char, len: usize) {
    unsafe {
    retval_str(rv, zend_string_init(s, len, false));
    }
}
pub fn retval_empty_string(rv: *mut zval) {
    {
    retval_stringl(rv, b"\0".as_ptr() as *const ::core::ffi::c_char, 0);
    }
}
pub fn array_init(rv: *mut zval) {
    {
    php_zend_helpers::ptr_write_c(&raw mut php_zend_helpers::ptr_mut_c(rv).value.arr, _zend_new_array(0));
    php_zend_helpers::ptr_write_c(&raw mut php_zend_helpers::ptr_mut_c(rv).u1, IS_ARRAY_EX);
    }
}
pub fn retval_empty_array(rv: *mut zval) {
    array_init(rv);
    }

/// add_assoc_string(arg, key, str)
pub fn add_assoc_string(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    str_: *const ::core::ffi::c_char,
) {
    {
    let klen = libc_strlen(key);
    let slen = libc_strlen(str_);
    add_assoc_str_ex(arg, key, klen, zend_string_init(str_, slen, false));
    }
}
/// add_assoc_str(arg, key, zend_string*)
pub fn add_assoc_str(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    value: *mut zend_string,
) {
    {
    add_assoc_str_ex(arg, key, libc_strlen(key), value);
    }
}

pub fn libc_strlen(mut s: *const ::core::ffi::c_char) -> usize {
    unsafe {
    let mut n = 0;
    while *s.wrapping_add(n) != 0 {
        n += 1;
    }
    n
    }
}
pub fn libc_strcmp(
    a: *const ::core::ffi::c_char,
    b: *const ::core::ffi::c_char,
) -> i32 {
    unsafe {
    let mut i = 0;
    loop {
        let (x, y) = (*a.add(i) as u8, *b.add(i) as u8);
        if x != y {
            return x as i32 - y as i32;
        }
        if php_zend_type_core::value_is_zero(x) {
            return 0;
        }
        i += 1;
    }
    }
}
pub fn libc_strcasecmp(
    a: *const ::core::ffi::c_char,
    b: *const ::core::ffi::c_char,
) -> i32 {
    unsafe {
    let mut i = 0;
    loop {
        let x = (*a.add(i) as u8).to_ascii_lowercase();
        let y = (*b.add(i) as u8).to_ascii_lowercase();
        if x != y {
            return x as i32 - y as i32;
        }
        if php_zend_type_core::value_is_zero(x) {
            return 0;
        }
        i += 1;
    }
    }
}
pub fn libc_strncmp(
    a: *const ::core::ffi::c_char,
    b: *const ::core::ffi::c_char,
    n: usize,
) -> i32 {
    unsafe {
    for i in 0..n {
        let (x, y) = (*a.add(i) as u8, *b.add(i) as u8);
        if x != y {
            return x as i32 - y as i32;
        }
        if php_zend_type_core::value_is_zero(x) {
            return 0;
        }
    }
    0
    }
}
/// php_memnstr
pub fn php_memnstr(
    haystack: *const ::core::ffi::c_char,
    needle: *const ::core::ffi::c_char,
    needle_len: usize,
    end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    if php_zend_type_core::value_is_zero(needle_len) {
        return haystack;
    }
    let hlen = end.c_offset_from(haystack) as usize;
    if needle_len > hlen {
        return ::core::ptr::null();
    }
    let h = php_zend_helpers::c_slice(haystack as *const u8, hlen);
    let n = php_zend_helpers::c_slice(needle as *const u8, needle_len);
    for i in 0..=(hlen - needle_len) {
        if &h[i..i + needle_len] == n {
            return haystack.add(i);
        }
    }
    ::core::ptr::null()
    }
}

/// ZVAL_DEREF in place (returns pointer to dereferenced zval)
pub fn zval_deref(zv: *mut zval) -> *mut zval {
    unsafe {
    if (*zv).u1 & 0xff == IS_REFERENCE {
        ((*zv).value.ref_0 as *mut u8).add(8) as *mut zval
    } else {
        zv
    }
    }
}
/// zend_hash_num_elements
pub fn zend_hash_num_elements(ht: *const zend_array) -> u32 {
    unsafe {
    *((ht as *const u8).add(28) as *const u32)
    }
}
/// zend_hash_str_find_deref
pub fn zend_hash_str_find_deref(
    ht: *const zend_array,
    key: *const ::core::ffi::c_char,
    len: usize,
) -> *mut zval {
    unsafe {
    let zv = zend_hash_str_find(ht, key, len);
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return zv;
    }
    zval_deref(zv)
    }
}

/// Iterate hash values (ZEND_HASH_FOREACH_VAL): calls f for each
/// non-UNDEF bucket value; packed arrays store zvals directly.
pub fn hash_foreach_val<F: FnMut(*mut zval)>(ht: *const zend_array, mut f: F) {
    unsafe {
    let flags = *((ht as *const u8).add(8) as *const u32);
    let ar_data = *((ht as *const u8).add(16) as *const *mut u8);
    let n_used = *((ht as *const u8).add(24) as *const u32);
    if flags & (1 << 2) != 0 {
        // HASH_FLAG_PACKED
        for i in 0..n_used {
            let zv = ar_data.add(i as usize * 16) as *mut zval;
            if (*zv).u1 & 0xff != IS_UNDEF {
                f(zv);
            }
        }
    } else {
        for i in 0..n_used {
            let zv = ar_data.add(i as usize * 32) as *mut zval;
            if (*zv).u1 & 0xff != IS_UNDEF {
                f(zv);
            }
        }
    }
    }
}

/// ZEND_TRY_ASSIGN_REF_LONG(zv, lval)
pub fn try_assign_ref_long(zv: *mut zval, lval: i64) {
    unsafe {
    if (*zv).u1 & 0xff == IS_REFERENCE {
        let ref_ = (*zv).value.ref_0;
        let sources = *((ref_ as *const u8).add(24) as *const *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(sources.is_null()) {
            zend_try_assign_typed_ref_long(ref_, lval);
            return;
        }
        let target = (ref_ as *mut u8).add(8) as *mut zval;
        zval_ptr_safe_dtor(target);
        retval_long(&mut *(target), lval);
    } else {
        zval_ptr_safe_dtor(zv);
        retval_long(&mut *(zv), lval);
    }
    }
}

/// zend_try_array_init(zv)
pub fn zend_try_array_init(zv: *mut zval) -> *mut zval {
    unsafe {
    let arr = _zend_new_array(0);
    if (*zv).u1 & 0xff == IS_REFERENCE {
        let ref_ = (*zv).value.ref_0;
        let sources = *((ref_ as *const u8).add(24) as *const *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(sources.is_null()) {
            if zend_try_assign_typed_ref_arr(ref_, arr) == FAILURE {
                return ::core::ptr::null_mut();
            }
            return (ref_ as *mut u8).add(8) as *mut zval;
        }
        let target = (ref_ as *mut u8).add(8) as *mut zval;
        zval_ptr_safe_dtor(target);
        (*target).value.arr = arr;
        (*target).u1 = IS_ARRAY_EX;
        return target;
    }
    zval_ptr_safe_dtor(zv);
    (*zv).value.arr = arr;
    (*zv).u1 = IS_ARRAY_EX;
    zv
    }
}

/// INTL_CHECK_LOCALE_LEN: returns true if too long (error set,
/// caller RETURN_NULLs). INTL_MAX_LOCALE_LEN = 156.
pub fn intl_check_locale_len(locale_len: usize) -> bool {
    {
    if locale_len > 156 {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"Locale string too long, should be no longer than 156 characters\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return true;
    }
    false
    }
}

/// zend_string_free (Zend/zend_string.h inline; needed as a real
/// symbol once --export-dynamic stops dead-stripping the
/// intl_convertcpp translation that references it, R519 H6).
pub fn zend_string_free(s: *mut zend_string) {
    unsafe {
    let type_info = *((s as *const u8).add(4) as *const u32);
    if type_info & (1 << 6) == 0 {
        // not interned; pefree(s, GC_FLAGS & IS_STR_PERSISTENT)
        if type_info & (1 << 7) != 0 {
            
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        }
    }
    }
}
