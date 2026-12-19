#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_add_epi8, _mm_and_si128, _mm_cmpeq_epi8, _mm_cmpestrm, _mm_cmpgt_epi8,
    _mm_cmplt_epi8, _mm_cvtsi128_si32, _mm_load_si128, _mm_loadu_si128, _mm_movemask_epi8,
    _mm_or_si128, _mm_set1_epi8, _mm_set_epi8, _mm_setzero_si128, _mm_storeu_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, _mm_add_epi8, _mm_and_si128, _mm_cmpeq_epi8, _mm_cmpestrm, _mm_cmpgt_epi8,
    _mm_cmplt_epi8, _mm_cvtsi128_si32, _mm_load_si128, _mm_loadu_si128, _mm_movemask_epi8,
    _mm_or_si128, _mm_set1_epi8, _mm_set_epi8, _mm_setzero_si128, _mm_storeu_si128,
};
// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct php_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct php_serialize_data {
    _private: [u8; 0],
}

// c2rust skipped the __m128i_u typedef (unsupported Vector
// type); it is the unaligned __m128i variant from <immintrin.h>,
// layout-identical to __m128i (same 16-byte vector).
pub type __m128i_u = __m128i;

extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn mblen(__s: *const ::core::ffi::c_char, __n: size_t) -> ::core::ffi::c_int;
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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcoll(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_dirname(path: *mut ::core::ffi::c_char, len: size_t) -> size_t;
    fn zend_wrong_param_count();
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_index_str(arg: *mut zval, index: zend_ulong, str: *mut zend_string);
    fn add_index_stringl(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_long(ref_0: *mut zend_reference, lval: zend_long) -> zend_result;
    fn zend_try_assign_typed_ref_double(
        ref_0: *mut zend_reference,
        dval: ::core::ffi::c_double,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_wrong_parameter_type_error(
        num: uint32_t,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_type_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_packed(ht: *mut HashTable);
    fn zend_hash_packed_grow(ht: *mut HashTable);
    fn zend_hash_real_finit(ht: *mut HashTable, packed: bool, fallible: bool) -> zend_result;
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert_new(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_get_current_data_ex(ht: *const HashTable, pos: *const HashPosition) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _zend_fnew_array_0() -> *mut HashTable;
    fn _zend_fnew_array(size: uint32_t) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_string_only_has_ascii_alphanumeric(str: *const zend_string) -> bool;
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn zend_memnrstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static zend_tolower_map: [::core::ffi::c_uchar; 256];
    static zend_toupper_map: [::core::ffi::c_uchar; 256];
    fn zend_str_tolower_dup_ex(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_string_toupper_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_binary_strncmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
        length: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_binary_strncasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
        length: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_update_current_locale();
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_random_default_algo() -> *const php_random_algo;
    fn php_random_default_status() -> *mut ::core::ffi::c_void;
    fn strnatcmp_ex(
        a: *const ::core::ffi::c_char,
        a_len: size_t,
        b: *const ::core::ffi::c_char,
        b_len: size_t,
        is_case_insensitive: bool,
    ) -> ::core::ffi::c_int;
    fn setlocale(
        __category: ::core::ffi::c_int,
        __locale: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn localeconv() -> *mut lconv;
    static mut sapi_module: sapi_module_struct;
    fn nl_langinfo(__item: nl_item) -> *mut ::core::ffi::c_char;
    fn php_sscanf_internal(
        string: *mut ::core::ffi::c_char,
        format: *mut ::core::ffi::c_char,
        argCount: ::core::ffi::c_int,
        args: *mut zval,
        varStart: ::core::ffi::c_int,
        return_value: *mut zval,
    ) -> ::core::ffi::c_int;
    static mut basic_globals: php_basic_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_bc_fgetcsv_empty_line() -> *mut HashTable;
    fn php_csv_handle_escape_argument(
        escape_str: *const zend_string,
        arg_num: uint32_t,
    ) -> ::core::ffi::c_int;
    fn php_fgetcsv(
        stream: *mut php_stream,
        delimiter: ::core::ffi::c_char,
        enclosure: ::core::ffi::c_char,
        escape_char: ::core::ffi::c_int,
        buf_len: size_t,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut HashTable;
    fn php_next_utf8_char(
        str: *const ::core::ffi::c_uchar,
        str_len: size_t,
        cursor: *mut size_t,
        status: *mut zend_result,
    ) -> ::core::ffi::c_uint;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type ssize_t = __ssize_t;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type ptrdiff_t = isize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si128 {
    pub __v: __m128i_u,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si128 {
    pub __v: __m128i_u,
}
pub type zend_uchar = ::core::ffi::c_uchar;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_handlers {
    pub offset: ::core::ffi::c_int,
    pub free_obj: zend_object_free_obj_t,
    pub dtor_obj: zend_object_dtor_obj_t,
    pub clone_obj: zend_object_clone_obj_t,
    pub clone_obj_with: zend_object_clone_obj_with_t,
    pub read_property: zend_object_read_property_t,
    pub write_property: zend_object_write_property_t,
    pub read_dimension: zend_object_read_dimension_t,
    pub write_dimension: zend_object_write_dimension_t,
    pub get_property_ptr_ptr: zend_object_get_property_ptr_ptr_t,
    pub has_property: zend_object_has_property_t,
    pub unset_property: zend_object_unset_property_t,
    pub has_dimension: zend_object_has_dimension_t,
    pub unset_dimension: zend_object_unset_dimension_t,
    pub get_properties: zend_object_get_properties_t,
    pub get_method: zend_object_get_method_t,
    pub get_constructor: zend_object_get_constructor_t,
    pub get_class_name: zend_object_get_class_name_t,
    pub cast_object: zend_object_cast_t,
    pub count_elements: zend_object_count_elements_t,
    pub get_debug_info: zend_object_get_debug_info_t,
    pub get_closure: zend_object_get_closure_t,
    pub get_gc: zend_object_get_gc_t,
    pub do_operation: zend_object_do_operation_t,
    pub compare: zend_object_compare_t,
    pub get_properties_for: zend_object_get_properties_for_t,
}
pub type zend_object_get_properties_for_t =
    Option<unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = _zend_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object {
    pub gc: zend_refcounted_h,
    pub handle: uint32_t,
    pub extra_flags: uint32_t,
    pub ce: *mut zend_class_entry,
    pub handlers: *const zend_object_handlers,
    pub properties: *mut HashTable,
    pub properties_table: [zval; 1],
}
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub next: uint32_t,
    pub cache_slot: uint32_t,
    pub opline_num: uint32_t,
    pub lineno: uint32_t,
    pub num_args: uint32_t,
    pub fe_pos: uint32_t,
    pub fe_iter_idx: uint32_t,
    pub guard: uint32_t,
    pub constant_flags: uint32_t,
    pub extra: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub extra: uint16_t,
}
pub type zend_value = _zend_value;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_value {
    pub lval: zend_long,
    pub dval: ::core::ffi::c_double,
    pub counted: *mut zend_refcounted,
    pub str_0: *mut zend_string,
    pub arr: *mut zend_array,
    pub obj: *mut zend_object,
    pub res: *mut zend_resource,
    pub ref_0: *mut zend_reference,
    pub ast: *mut zend_ast_ref,
    pub zv: *mut zval,
    pub ptr: *mut ::core::ffi::c_void,
    pub ce: *mut zend_class_entry,
    pub func: *mut zend_function,
    pub ww: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_14,
    pub op_array: zend_op_array,
    pub internal_function: zend_internal_function,
}
pub type zend_internal_function = _zend_internal_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_internal_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub handler: zif_handler,
    pub module: *mut _zend_module_entry,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_frameless_function_info {
    pub handler: *mut ::core::ffi::c_void,
    pub num_args: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_entry {
    pub size: ::core::ffi::c_ushort,
    pub zend_api: ::core::ffi::c_uint,
    pub zend_debug: ::core::ffi::c_uchar,
    pub zts: ::core::ffi::c_uchar,
    pub ini_entry: *const _zend_ini_entry,
    pub deps: *const _zend_module_dep,
    pub name: *const ::core::ffi::c_char,
    pub functions: *const _zend_function_entry,
    pub module_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub module_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub info_func: Option<unsafe extern "C" fn(*mut zend_module_entry) -> ()>,
    pub version: *const ::core::ffi::c_char,
    pub globals_size: size_t,
    pub globals_ptr: *mut ::core::ffi::c_void,
    pub globals_ctor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub globals_dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub post_deactivate_func: Option<unsafe extern "C" fn() -> zend_result>,
    pub module_started: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_uchar,
    pub handle: *mut ::core::ffi::c_void,
    pub module_number: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_module_entry = _zend_module_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_function_entry {
    pub fname: *const ::core::ffi::c_char,
    pub handler: zif_handler,
    pub arg_info: *const _zend_internal_arg_info,
    pub num_args: uint32_t,
    pub flags: uint32_t,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub doc_comment: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
}
pub type zif_handler = Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ()>;
pub type zend_execute_data = _zend_execute_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_execute_data {
    pub opline: *const zend_op,
    pub call: *mut zend_execute_data,
    pub return_value: *mut zval,
    pub func: *mut zend_function,
    pub This: zval,
    pub prev_execute_data: *mut zend_execute_data,
    pub symbol_table: *mut zend_array,
    pub run_time_cache: *mut *mut ::core::ffi::c_void,
    pub extra_named_params: *mut zend_array,
}
pub type zend_array = _zend_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_array {
    pub gc: zend_refcounted_h,
    pub u: C2RustUnnamed_6,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_4,
    pub nNumUsed: uint32_t,
    pub nNumOfElements: uint32_t,
    pub nTableSize: uint32_t,
    pub nInternalPointer: uint32_t,
    pub nNextFreeElement: zend_long,
    pub pDestructor: dtor_func_t,
}
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub arHash: *mut uint32_t,
    pub arData: *mut Bucket,
    pub arPacked: *mut zval,
}
pub type Bucket = _Bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Bucket {
    pub val: zval,
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub v: C2RustUnnamed_7,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub flags: uint8_t,
    pub _unused: uint8_t,
    pub nIteratorsCount: uint8_t,
    pub _unused2: uint8_t,
}
pub type zend_op = _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op {
    pub handler: zend_vm_opcode_handler_t,
    pub op1: znode_op,
    pub op2: znode_op,
    pub result: znode_op,
    pub extended_value: uint32_t,
    pub lineno: uint32_t,
    pub opcode: uint8_t,
    pub op1_type: uint8_t,
    pub op2_type: uint8_t,
    pub result_type: uint8_t,
}
pub type znode_op = _znode_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _znode_op {
    pub constant: uint32_t,
    pub var: uint32_t,
    pub num: uint32_t,
    pub opline_num: uint32_t,
    pub jmp_offset: uint32_t,
}
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry {
    pub name: *mut zend_string,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *mut zend_string,
    pub orig_value: *mut zend_string,
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
    pub module_number: ::core::ffi::c_int,
    pub modifiable: uint8_t,
    pub orig_modifiable: uint8_t,
    pub modified: uint8_t,
    pub def: *const zend_ini_entry_def,
}
pub type zend_ini_entry_def = _zend_ini_entry_def;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry_def {
    pub name: *const ::core::ffi::c_char,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *const ::core::ffi::c_char,
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
    pub value_length: uint32_t,
    pub name_length: uint16_t,
    pub modifiable: uint8_t,
}
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_property_info {
    pub offset: uint32_t,
    pub flags: uint32_t,
    pub name: *mut zend_string,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
    pub prototype: *const zend_property_info,
    pub hooks: *mut *mut zend_function,
}
pub type zend_class_entry = _zend_class_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_entry {
    pub type_0: ::core::ffi::c_char,
    pub name: *mut zend_string,
    pub c2rust_unnamed: C2RustUnnamed_13,
    pub refcount: ::core::ffi::c_int,
    pub ce_flags: uint32_t,
    pub default_properties_count: ::core::ffi::c_int,
    pub default_static_members_count: ::core::ffi::c_int,
    pub default_properties_table: *mut zval,
    pub default_static_members_table: *mut zval,
    pub static_members_table__ptr: *mut zval,
    pub function_table: HashTable,
    pub properties_info: HashTable,
    pub constants_table: HashTable,
    pub mutable_data__ptr: *mut zend_class_mutable_data,
    pub inheritance_cache: *mut zend_inheritance_cache_entry,
    pub properties_info_table: *mut *mut _zend_property_info,
    pub constructor: *mut zend_function,
    pub destructor: *mut zend_function,
    pub clone: *mut zend_function,
    pub __get: *mut zend_function,
    pub __set: *mut zend_function,
    pub __unset: *mut zend_function,
    pub __isset: *mut zend_function,
    pub __call: *mut zend_function,
    pub __callstatic: *mut zend_function,
    pub __tostring: *mut zend_function,
    pub __debugInfo: *mut zend_function,
    pub __serialize: *mut zend_function,
    pub __unserialize: *mut zend_function,
    pub default_object_handlers: *const zend_object_handlers,
    pub iterator_funcs_ptr: *mut zend_class_iterator_funcs,
    pub arrayaccess_funcs_ptr: *mut zend_class_arrayaccess_funcs,
    pub c2rust_unnamed_0: C2RustUnnamed_12,
    pub get_iterator: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zval,
            ::core::ffi::c_int,
        ) -> *mut zend_object_iterator,
    >,
    pub get_static_method:
        Option<unsafe extern "C" fn(*mut zend_class_entry, *mut zend_string) -> *mut zend_function>,
    pub serialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut ::core::ffi::c_uchar,
            *mut size_t,
            *mut zend_serialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut zend_class_entry,
            *const ::core::ffi::c_uchar,
            size_t,
            *mut zend_unserialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub num_interfaces: uint32_t,
    pub num_traits: uint32_t,
    pub num_hooked_props: uint32_t,
    pub num_hooked_prop_variance_checks: uint32_t,
    pub c2rust_unnamed_1: C2RustUnnamed_11,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub user: C2RustUnnamed_10,
    pub internal: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
}
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_precedence {
    pub trait_method: zend_trait_method_reference,
    pub num_excludes: uint32_t,
    pub exclude_class_names: [*mut zend_string; 1],
}
pub type zend_trait_method_reference = _zend_trait_method_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_method_reference {
    pub method_name: *mut zend_string,
    pub class_name: *mut zend_string,
}
pub type zend_trait_alias = _zend_trait_alias;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_alias {
    pub trait_method: zend_trait_method_reference,
    pub alias: *mut zend_string,
    pub modifiers: uint32_t,
}
pub type zend_class_name = _zend_class_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_name {
    pub name: *mut zend_string,
    pub lc_name: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_11 {
    pub interfaces: *mut *mut zend_class_entry,
    pub interface_names: *mut zend_class_name,
}
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator {
    pub std: zend_object,
    pub data: zval,
    pub funcs: *const zend_object_iterator_funcs,
    pub index: zend_ulong,
}
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator_funcs {
    pub dtor: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub valid: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result>,
    pub get_current_data: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval>,
    pub get_current_key: Option<unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> ()>,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub get_gc: Option<
        unsafe extern "C" fn(
            *mut zend_object_iterator,
            *mut *mut zval,
            *mut ::core::ffi::c_int,
        ) -> *mut HashTable,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub create_object: Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(*mut zend_class_entry, *mut zend_class_entry) -> ::core::ffi::c_int,
    >,
}
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_arrayaccess_funcs {
    pub zf_offsetget: *mut zend_function,
    pub zf_offsetexists: *mut zend_function,
    pub zf_offsetset: *mut zend_function,
    pub zf_offsetunset: *mut zend_function,
}
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_iterator_funcs {
    pub zf_new_iterator: *mut zend_function,
    pub zf_valid: *mut zend_function,
    pub zf_current: *mut zend_function,
    pub zf_key: *mut zend_function,
    pub zf_next: *mut zend_function,
    pub zf_rewind: *mut zend_function,
}
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_inheritance_cache_entry {
    pub next: *mut zend_inheritance_cache_entry,
    pub ce: *mut zend_class_entry,
    pub parent: *mut zend_class_entry,
    pub dependencies: *mut zend_class_dependency,
    pub dependencies_count: uint32_t,
    pub num_warnings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub traits_and_interfaces: [*mut zend_class_entry; 1],
}
pub type zend_error_info = _zend_error_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_error_info {
    pub type_0: ::core::ffi::c_int,
    pub lineno: uint32_t,
    pub filename: *mut zend_string,
    pub message: *mut zend_string,
}
pub type zend_class_dependency = _zend_class_dependency;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_dependency {
    pub name: *mut zend_string,
    pub ce: *mut zend_class_entry,
}
pub type zend_class_mutable_data = _zend_class_mutable_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_mutable_data {
    pub default_properties_table: *mut zval,
    pub constants_table: *mut HashTable,
    pub ce_flags: uint32_t,
    pub backed_enum_table: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_13 {
    pub parent: *mut zend_class_entry,
    pub parent_name: *mut zend_string,
}
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op_array {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub cache_size: ::core::ffi::c_int,
    pub last_var: ::core::ffi::c_int,
    pub last: uint32_t,
    pub opcodes: *mut zend_op,
    pub static_variables_ptr__ptr: *mut HashTable,
    pub static_variables: *mut HashTable,
    pub vars: *mut *mut zend_string,
    pub refcount: *mut uint32_t,
    pub last_live_range: ::core::ffi::c_int,
    pub last_try_catch: ::core::ffi::c_int,
    pub live_range: *mut zend_live_range,
    pub try_catch_array: *mut zend_try_catch_element,
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
    pub last_literal: ::core::ffi::c_int,
    pub num_dynamic_func_defs: uint32_t,
    pub literals: *mut zval,
    pub dynamic_func_defs: *mut *mut zend_op_array,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_try_catch_element = _zend_try_catch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_try_catch_element {
    pub try_op: uint32_t,
    pub catch_op: uint32_t,
    pub finally_op: uint32_t,
    pub finally_end: uint32_t,
}
pub type zend_live_range = _zend_live_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_live_range {
    pub var: uint32_t,
    pub start: uint32_t,
    pub end: uint32_t,
}
pub type zend_arg_info = _zend_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arg_info {
    pub name: *mut zend_string,
    pub type_0: zend_type,
    pub default_value: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
}
pub type zend_ast_ref = _zend_ast_ref;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_ref {
    pub gc: zend_refcounted_h,
}
pub type zend_reference = _zend_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_reference {
    pub gc: zend_refcounted_h,
    pub val: zval,
    pub sources: zend_property_info_source_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_property_info_source_list {
    pub ptr: *mut _zend_property_info,
    pub list: uintptr_t,
}
pub type zend_resource = _zend_resource;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_resource {
    pub gc: zend_refcounted_h,
    pub handle: zend_long,
    pub type_0: ::core::ffi::c_int,
    pub ptr: *mut ::core::ffi::c_void,
}
pub type zend_refcounted = _zend_refcounted;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted {
    pub gc: zend_refcounted_h,
}
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_object_get_gc_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zval,
        *mut ::core::ffi::c_int,
    ) -> *mut HashTable,
>;
pub type zend_object_get_closure_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zend_class_entry,
        *mut *mut zend_function,
        *mut *mut zend_object,
        bool,
    ) -> zend_result,
>;
pub type zend_object_get_debug_info_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable>;
pub type zend_object_count_elements_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result>;
pub type zend_object_cast_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result>;
pub type zend_object_get_class_name_t =
    Option<unsafe extern "C" fn(*const zend_object) -> *mut zend_string>;
pub type zend_object_get_constructor_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_function>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_string, *mut *mut ::core::ffi::c_void) -> (),
>;
pub type zend_object_has_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_get_property_ptr_ptr_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int, *mut zval) -> *mut zval,
>;
pub type zend_object_write_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_read_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_clone_obj_with_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *const zend_class_entry,
        *const HashTable,
    ) -> *mut zend_object,
>;
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_info = _zend_oom_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist {
    pub head: *mut zend_llist_element,
    pub tail: *mut zend_llist_element,
    pub count: size_t,
    pub size: size_t,
    pub dtor: llist_dtor_func_t,
    pub persistent: ::core::ffi::c_uchar,
    pub traverse_ptr: *mut zend_llist_element,
}
pub type zend_llist = _zend_llist;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_executor_globals {
    pub uninitialized_zval: zval,
    pub error_zval: zval,
    pub symtable_cache: [*mut zend_array; 32],
    pub symtable_cache_limit: *mut *mut zend_array,
    pub symtable_cache_ptr: *mut *mut zend_array,
    pub symbol_table: zend_array,
    pub included_files: HashTable,
    pub bailout: *mut sigjmp_buf,
    pub error_reporting: ::core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: zval,
    pub exit_status: ::core::ffi::c_int,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub zend_constants: *mut HashTable,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack: zend_vm_stack,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut _zend_execute_data,
    pub fake_scope: *const zend_class_entry,
    pub jit_trace_num: uint32_t,
    pub current_observed_frame: *mut zend_execute_data,
    pub ticks_count: ::core::ffi::c_int,
    pub precision: zend_long,
    pub persistent_constants_count: uint32_t,
    pub persistent_functions_count: uint32_t,
    pub persistent_classes_count: uint32_t,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: zend_atomic_bool,
    pub timed_out: zend_atomic_bool,
    pub in_autoload: *mut HashTable,
    pub hard_timeout: zend_long,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
    pub regular_list: HashTable,
    pub persistent_list: HashTable,
    pub user_error_handler_error_reporting: ::core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: zval,
    pub user_exception_handler: zval,
    pub user_error_handlers_error_reporting: zend_stack,
    pub user_error_handlers: zend_stack,
    pub user_exception_handlers: zend_stack,
    pub exception_class: *mut zend_class_entry,
    pub error_handling: zend_error_handling_t,
    pub capture_warnings_during_sccp: ::core::ffi::c_int,
    pub timeout_seconds: zend_long,
    pub ini_directives: *mut HashTable,
    pub modified_ini_directives: *mut HashTable,
    pub error_reporting_ini_entry: *mut zend_ini_entry,
    pub objects_store: zend_objects_store,
    pub lazy_objects_store: zend_lazy_objects_store,
    pub exception: *mut zend_object,
    pub prev_exception: *mut zend_object,
    pub opline_before_exception: *const zend_op,
    pub exception_op: [zend_op; 3],
    pub current_module: *mut _zend_module_entry,
    pub active: bool,
    pub flags: uint8_t,
    pub assertions: zend_long,
    pub ht_iterators_count: uint32_t,
    pub ht_iterators_used: uint32_t,
    pub ht_iterators: *mut HashTableIterator,
    pub ht_iterators_slots: [HashTableIterator; 16],
    pub saved_fpu_cw_ptr: *mut ::core::ffi::c_void,
    pub trampoline: zend_function,
    pub call_trampoline_op: zend_op,
    pub weakrefs: HashTable,
    pub exception_string_param_max_len: zend_long,
    pub get_gc_buffer: zend_get_gc_buffer,
    pub main_fiber_context: *mut zend_fiber_context,
    pub current_fiber_context: *mut zend_fiber_context,
    pub active_fiber: *mut zend_fiber,
    pub fiber_stack_size: size_t,
    pub record_errors: bool,
    pub num_errors: uint32_t,
    pub errors: *mut *mut zend_error_info,
    pub filename_override: *mut zend_string,
    pub lineno_override: zend_long,
    pub call_stack: zend_call_stack,
    pub max_allowed_stack_size: zend_long,
    pub reserved_stack_size: zend_ulong,
    pub strtod_state: zend_strtod_state,
    pub reserved: [*mut ::core::ffi::c_void; 6],
    pub delayed_oom: zend_oom_info,
}
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type zend_function_entry = _zend_function_entry;
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error:
        [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(*mut php_stream_wrapper, *mut php_stream) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(*mut php_stream, *const ::core::ffi::c_char, size_t) -> ssize_t,
    >,
    pub read:
        Option<unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t>,
    pub close:
        Option<unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(*mut php_stream, *mut php_stream_statbuf) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_result {
    pub result: uint64_t,
    pub size: size_t,
}
pub type php_random_result = _php_random_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo {
    pub state_size: size_t,
    pub generate: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> php_random_result>,
    pub range:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, zend_long, zend_long) -> zend_long>,
    pub serialize: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool>,
    pub unserialize: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool>,
}
pub type php_random_algo = _php_random_algo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo_with_state {
    pub algo: *const php_random_algo,
    pub state: *mut ::core::ffi::c_void,
}
pub type php_random_algo_with_state = _php_random_algo_with_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lconv {
    pub decimal_point: *mut ::core::ffi::c_char,
    pub thousands_sep: *mut ::core::ffi::c_char,
    pub grouping: *mut ::core::ffi::c_char,
    pub int_curr_symbol: *mut ::core::ffi::c_char,
    pub currency_symbol: *mut ::core::ffi::c_char,
    pub mon_decimal_point: *mut ::core::ffi::c_char,
    pub mon_thousands_sep: *mut ::core::ffi::c_char,
    pub mon_grouping: *mut ::core::ffi::c_char,
    pub positive_sign: *mut ::core::ffi::c_char,
    pub negative_sign: *mut ::core::ffi::c_char,
    pub int_frac_digits: ::core::ffi::c_char,
    pub frac_digits: ::core::ffi::c_char,
    pub p_cs_precedes: ::core::ffi::c_char,
    pub p_sep_by_space: ::core::ffi::c_char,
    pub n_cs_precedes: ::core::ffi::c_char,
    pub n_sep_by_space: ::core::ffi::c_char,
    pub p_sign_posn: ::core::ffi::c_char,
    pub n_sign_posn: ::core::ffi::c_char,
    pub int_p_cs_precedes: ::core::ffi::c_char,
    pub int_p_sep_by_space: ::core::ffi::c_char,
    pub int_n_cs_precedes: ::core::ffi::c_char,
    pub int_n_sep_by_space: ::core::ffi::c_char,
    pub int_p_sign_posn: ::core::ffi::c_char,
    pub int_n_sign_posn: ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub str_0: *mut zend_string,
    pub lval: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub shutdown: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> ()>,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int>,
    pub send_header:
        Option<unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> ()>,
    pub read_post: Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t>,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ()>,
    pub get_request_time: Option<unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result>,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, *mut zval) -> ()>,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type sapi_module_struct = _sapi_module_struct;
pub type nl_item = ::core::ffi::c_int;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const _NL_NUM: C2RustUnnamed_17 = 786449;
pub const _NL_NUM_LC_IDENTIFICATION: C2RustUnnamed_17 = 786448;
pub const _NL_IDENTIFICATION_CODESET: C2RustUnnamed_17 = 786447;
pub const _NL_IDENTIFICATION_CATEGORY: C2RustUnnamed_17 = 786446;
pub const _NL_IDENTIFICATION_DATE: C2RustUnnamed_17 = 786445;
pub const _NL_IDENTIFICATION_REVISION: C2RustUnnamed_17 = 786444;
pub const _NL_IDENTIFICATION_ABBREVIATION: C2RustUnnamed_17 = 786443;
pub const _NL_IDENTIFICATION_APPLICATION: C2RustUnnamed_17 = 786442;
pub const _NL_IDENTIFICATION_AUDIENCE: C2RustUnnamed_17 = 786441;
pub const _NL_IDENTIFICATION_TERRITORY: C2RustUnnamed_17 = 786440;
pub const _NL_IDENTIFICATION_LANGUAGE: C2RustUnnamed_17 = 786439;
pub const _NL_IDENTIFICATION_FAX: C2RustUnnamed_17 = 786438;
pub const _NL_IDENTIFICATION_TEL: C2RustUnnamed_17 = 786437;
pub const _NL_IDENTIFICATION_EMAIL: C2RustUnnamed_17 = 786436;
pub const _NL_IDENTIFICATION_CONTACT: C2RustUnnamed_17 = 786435;
pub const _NL_IDENTIFICATION_ADDRESS: C2RustUnnamed_17 = 786434;
pub const _NL_IDENTIFICATION_SOURCE: C2RustUnnamed_17 = 786433;
pub const _NL_IDENTIFICATION_TITLE: C2RustUnnamed_17 = 786432;
pub const _NL_NUM_LC_MEASUREMENT: C2RustUnnamed_17 = 720898;
pub const _NL_MEASUREMENT_CODESET: C2RustUnnamed_17 = 720897;
pub const _NL_MEASUREMENT_MEASUREMENT: C2RustUnnamed_17 = 720896;
pub const _NL_NUM_LC_TELEPHONE: C2RustUnnamed_17 = 655365;
pub const _NL_TELEPHONE_CODESET: C2RustUnnamed_17 = 655364;
pub const _NL_TELEPHONE_INT_PREFIX: C2RustUnnamed_17 = 655363;
pub const _NL_TELEPHONE_INT_SELECT: C2RustUnnamed_17 = 655362;
pub const _NL_TELEPHONE_TEL_DOM_FMT: C2RustUnnamed_17 = 655361;
pub const _NL_TELEPHONE_TEL_INT_FMT: C2RustUnnamed_17 = 655360;
pub const _NL_NUM_LC_ADDRESS: C2RustUnnamed_17 = 589837;
pub const _NL_ADDRESS_CODESET: C2RustUnnamed_17 = 589836;
pub const _NL_ADDRESS_LANG_LIB: C2RustUnnamed_17 = 589835;
pub const _NL_ADDRESS_LANG_TERM: C2RustUnnamed_17 = 589834;
pub const _NL_ADDRESS_LANG_AB: C2RustUnnamed_17 = 589833;
pub const _NL_ADDRESS_LANG_NAME: C2RustUnnamed_17 = 589832;
pub const _NL_ADDRESS_COUNTRY_ISBN: C2RustUnnamed_17 = 589831;
pub const _NL_ADDRESS_COUNTRY_NUM: C2RustUnnamed_17 = 589830;
pub const _NL_ADDRESS_COUNTRY_CAR: C2RustUnnamed_17 = 589829;
pub const _NL_ADDRESS_COUNTRY_AB3: C2RustUnnamed_17 = 589828;
pub const _NL_ADDRESS_COUNTRY_AB2: C2RustUnnamed_17 = 589827;
pub const _NL_ADDRESS_COUNTRY_POST: C2RustUnnamed_17 = 589826;
pub const _NL_ADDRESS_COUNTRY_NAME: C2RustUnnamed_17 = 589825;
pub const _NL_ADDRESS_POSTAL_FMT: C2RustUnnamed_17 = 589824;
pub const _NL_NUM_LC_NAME: C2RustUnnamed_17 = 524295;
pub const _NL_NAME_CODESET: C2RustUnnamed_17 = 524294;
pub const _NL_NAME_NAME_MS: C2RustUnnamed_17 = 524293;
pub const _NL_NAME_NAME_MISS: C2RustUnnamed_17 = 524292;
pub const _NL_NAME_NAME_MRS: C2RustUnnamed_17 = 524291;
pub const _NL_NAME_NAME_MR: C2RustUnnamed_17 = 524290;
pub const _NL_NAME_NAME_GEN: C2RustUnnamed_17 = 524289;
pub const _NL_NAME_NAME_FMT: C2RustUnnamed_17 = 524288;
pub const _NL_NUM_LC_PAPER: C2RustUnnamed_17 = 458755;
pub const _NL_PAPER_CODESET: C2RustUnnamed_17 = 458754;
pub const _NL_PAPER_WIDTH: C2RustUnnamed_17 = 458753;
pub const _NL_PAPER_HEIGHT: C2RustUnnamed_17 = 458752;
pub const _NL_NUM_LC_MESSAGES: C2RustUnnamed_17 = 327685;
pub const _NL_MESSAGES_CODESET: C2RustUnnamed_17 = 327684;
pub const __NOSTR: C2RustUnnamed_17 = 327683;
pub const __YESSTR: C2RustUnnamed_17 = 327682;
pub const __NOEXPR: C2RustUnnamed_17 = 327681;
pub const __YESEXPR: C2RustUnnamed_17 = 327680;
pub const _NL_NUM_LC_NUMERIC: C2RustUnnamed_17 = 65542;
pub const _NL_NUMERIC_CODESET: C2RustUnnamed_17 = 65541;
pub const _NL_NUMERIC_THOUSANDS_SEP_WC: C2RustUnnamed_17 = 65540;
pub const _NL_NUMERIC_DECIMAL_POINT_WC: C2RustUnnamed_17 = 65539;
pub const __GROUPING: C2RustUnnamed_17 = 65538;
pub const THOUSEP: C2RustUnnamed_17 = 65537;
pub const __THOUSANDS_SEP: C2RustUnnamed_17 = 65537;
pub const RADIXCHAR: C2RustUnnamed_17 = 65536;
pub const __DECIMAL_POINT: C2RustUnnamed_17 = 65536;
pub const _NL_NUM_LC_MONETARY: C2RustUnnamed_17 = 262190;
pub const _NL_MONETARY_CODESET: C2RustUnnamed_17 = 262189;
pub const _NL_MONETARY_THOUSANDS_SEP_WC: C2RustUnnamed_17 = 262188;
pub const _NL_MONETARY_DECIMAL_POINT_WC: C2RustUnnamed_17 = 262187;
pub const _NL_MONETARY_CONVERSION_RATE: C2RustUnnamed_17 = 262186;
pub const _NL_MONETARY_DUO_VALID_TO: C2RustUnnamed_17 = 262185;
pub const _NL_MONETARY_DUO_VALID_FROM: C2RustUnnamed_17 = 262184;
pub const _NL_MONETARY_UNO_VALID_TO: C2RustUnnamed_17 = 262183;
pub const _NL_MONETARY_UNO_VALID_FROM: C2RustUnnamed_17 = 262182;
pub const _NL_MONETARY_DUO_INT_N_SIGN_POSN: C2RustUnnamed_17 = 262181;
pub const _NL_MONETARY_DUO_INT_P_SIGN_POSN: C2RustUnnamed_17 = 262180;
pub const _NL_MONETARY_DUO_N_SIGN_POSN: C2RustUnnamed_17 = 262179;
pub const _NL_MONETARY_DUO_P_SIGN_POSN: C2RustUnnamed_17 = 262178;
pub const _NL_MONETARY_DUO_INT_N_SEP_BY_SPACE: C2RustUnnamed_17 = 262177;
pub const _NL_MONETARY_DUO_INT_N_CS_PRECEDES: C2RustUnnamed_17 = 262176;
pub const _NL_MONETARY_DUO_INT_P_SEP_BY_SPACE: C2RustUnnamed_17 = 262175;
pub const _NL_MONETARY_DUO_INT_P_CS_PRECEDES: C2RustUnnamed_17 = 262174;
pub const _NL_MONETARY_DUO_N_SEP_BY_SPACE: C2RustUnnamed_17 = 262173;
pub const _NL_MONETARY_DUO_N_CS_PRECEDES: C2RustUnnamed_17 = 262172;
pub const _NL_MONETARY_DUO_P_SEP_BY_SPACE: C2RustUnnamed_17 = 262171;
pub const _NL_MONETARY_DUO_P_CS_PRECEDES: C2RustUnnamed_17 = 262170;
pub const _NL_MONETARY_DUO_FRAC_DIGITS: C2RustUnnamed_17 = 262169;
pub const _NL_MONETARY_DUO_INT_FRAC_DIGITS: C2RustUnnamed_17 = 262168;
pub const _NL_MONETARY_DUO_CURRENCY_SYMBOL: C2RustUnnamed_17 = 262167;
pub const _NL_MONETARY_DUO_INT_CURR_SYMBOL: C2RustUnnamed_17 = 262166;
pub const __INT_N_SIGN_POSN: C2RustUnnamed_17 = 262165;
pub const __INT_P_SIGN_POSN: C2RustUnnamed_17 = 262164;
pub const __INT_N_SEP_BY_SPACE: C2RustUnnamed_17 = 262163;
pub const __INT_N_CS_PRECEDES: C2RustUnnamed_17 = 262162;
pub const __INT_P_SEP_BY_SPACE: C2RustUnnamed_17 = 262161;
pub const __INT_P_CS_PRECEDES: C2RustUnnamed_17 = 262160;
pub const _NL_MONETARY_CRNCYSTR: C2RustUnnamed_17 = 262159;
pub const __N_SIGN_POSN: C2RustUnnamed_17 = 262158;
pub const __P_SIGN_POSN: C2RustUnnamed_17 = 262157;
pub const __N_SEP_BY_SPACE: C2RustUnnamed_17 = 262156;
pub const __N_CS_PRECEDES: C2RustUnnamed_17 = 262155;
pub const __P_SEP_BY_SPACE: C2RustUnnamed_17 = 262154;
pub const __P_CS_PRECEDES: C2RustUnnamed_17 = 262153;
pub const __FRAC_DIGITS: C2RustUnnamed_17 = 262152;
pub const __INT_FRAC_DIGITS: C2RustUnnamed_17 = 262151;
pub const __NEGATIVE_SIGN: C2RustUnnamed_17 = 262150;
pub const __POSITIVE_SIGN: C2RustUnnamed_17 = 262149;
pub const __MON_GROUPING: C2RustUnnamed_17 = 262148;
pub const __MON_THOUSANDS_SEP: C2RustUnnamed_17 = 262147;
pub const __MON_DECIMAL_POINT: C2RustUnnamed_17 = 262146;
pub const __CURRENCY_SYMBOL: C2RustUnnamed_17 = 262145;
pub const __INT_CURR_SYMBOL: C2RustUnnamed_17 = 262144;
pub const _NL_NUM_LC_CTYPE: C2RustUnnamed_17 = 86;
pub const _NL_CTYPE_EXTRA_MAP_14: C2RustUnnamed_17 = 85;
pub const _NL_CTYPE_EXTRA_MAP_13: C2RustUnnamed_17 = 84;
pub const _NL_CTYPE_EXTRA_MAP_12: C2RustUnnamed_17 = 83;
pub const _NL_CTYPE_EXTRA_MAP_11: C2RustUnnamed_17 = 82;
pub const _NL_CTYPE_EXTRA_MAP_10: C2RustUnnamed_17 = 81;
pub const _NL_CTYPE_EXTRA_MAP_9: C2RustUnnamed_17 = 80;
pub const _NL_CTYPE_EXTRA_MAP_8: C2RustUnnamed_17 = 79;
pub const _NL_CTYPE_EXTRA_MAP_7: C2RustUnnamed_17 = 78;
pub const _NL_CTYPE_EXTRA_MAP_6: C2RustUnnamed_17 = 77;
pub const _NL_CTYPE_EXTRA_MAP_5: C2RustUnnamed_17 = 76;
pub const _NL_CTYPE_EXTRA_MAP_4: C2RustUnnamed_17 = 75;
pub const _NL_CTYPE_EXTRA_MAP_3: C2RustUnnamed_17 = 74;
pub const _NL_CTYPE_EXTRA_MAP_2: C2RustUnnamed_17 = 73;
pub const _NL_CTYPE_EXTRA_MAP_1: C2RustUnnamed_17 = 72;
pub const _NL_CTYPE_NONASCII_CASE: C2RustUnnamed_17 = 71;
pub const _NL_CTYPE_MAP_TO_NONASCII: C2RustUnnamed_17 = 70;
pub const _NL_CTYPE_TRANSLIT_IGNORE: C2RustUnnamed_17 = 69;
pub const _NL_CTYPE_TRANSLIT_IGNORE_LEN: C2RustUnnamed_17 = 68;
pub const _NL_CTYPE_TRANSLIT_DEFAULT_MISSING: C2RustUnnamed_17 = 67;
pub const _NL_CTYPE_TRANSLIT_DEFAULT_MISSING_LEN: C2RustUnnamed_17 = 66;
pub const _NL_CTYPE_TRANSLIT_TO_TBL: C2RustUnnamed_17 = 65;
pub const _NL_CTYPE_TRANSLIT_TO_IDX: C2RustUnnamed_17 = 64;
pub const _NL_CTYPE_TRANSLIT_FROM_TBL: C2RustUnnamed_17 = 63;
pub const _NL_CTYPE_TRANSLIT_FROM_IDX: C2RustUnnamed_17 = 62;
pub const _NL_CTYPE_TRANSLIT_TAB_SIZE: C2RustUnnamed_17 = 61;
pub const _NL_CTYPE_OUTDIGIT9_WC: C2RustUnnamed_17 = 60;
pub const _NL_CTYPE_OUTDIGIT8_WC: C2RustUnnamed_17 = 59;
pub const _NL_CTYPE_OUTDIGIT7_WC: C2RustUnnamed_17 = 58;
pub const _NL_CTYPE_OUTDIGIT6_WC: C2RustUnnamed_17 = 57;
pub const _NL_CTYPE_OUTDIGIT5_WC: C2RustUnnamed_17 = 56;
pub const _NL_CTYPE_OUTDIGIT4_WC: C2RustUnnamed_17 = 55;
pub const _NL_CTYPE_OUTDIGIT3_WC: C2RustUnnamed_17 = 54;
pub const _NL_CTYPE_OUTDIGIT2_WC: C2RustUnnamed_17 = 53;
pub const _NL_CTYPE_OUTDIGIT1_WC: C2RustUnnamed_17 = 52;
pub const _NL_CTYPE_OUTDIGIT0_WC: C2RustUnnamed_17 = 51;
pub const _NL_CTYPE_OUTDIGIT9_MB: C2RustUnnamed_17 = 50;
pub const _NL_CTYPE_OUTDIGIT8_MB: C2RustUnnamed_17 = 49;
pub const _NL_CTYPE_OUTDIGIT7_MB: C2RustUnnamed_17 = 48;
pub const _NL_CTYPE_OUTDIGIT6_MB: C2RustUnnamed_17 = 47;
pub const _NL_CTYPE_OUTDIGIT5_MB: C2RustUnnamed_17 = 46;
pub const _NL_CTYPE_OUTDIGIT4_MB: C2RustUnnamed_17 = 45;
pub const _NL_CTYPE_OUTDIGIT3_MB: C2RustUnnamed_17 = 44;
pub const _NL_CTYPE_OUTDIGIT2_MB: C2RustUnnamed_17 = 43;
pub const _NL_CTYPE_OUTDIGIT1_MB: C2RustUnnamed_17 = 42;
pub const _NL_CTYPE_OUTDIGIT0_MB: C2RustUnnamed_17 = 41;
pub const _NL_CTYPE_INDIGITS9_WC: C2RustUnnamed_17 = 40;
pub const _NL_CTYPE_INDIGITS8_WC: C2RustUnnamed_17 = 39;
pub const _NL_CTYPE_INDIGITS7_WC: C2RustUnnamed_17 = 38;
pub const _NL_CTYPE_INDIGITS6_WC: C2RustUnnamed_17 = 37;
pub const _NL_CTYPE_INDIGITS5_WC: C2RustUnnamed_17 = 36;
pub const _NL_CTYPE_INDIGITS4_WC: C2RustUnnamed_17 = 35;
pub const _NL_CTYPE_INDIGITS3_WC: C2RustUnnamed_17 = 34;
pub const _NL_CTYPE_INDIGITS2_WC: C2RustUnnamed_17 = 33;
pub const _NL_CTYPE_INDIGITS1_WC: C2RustUnnamed_17 = 32;
pub const _NL_CTYPE_INDIGITS0_WC: C2RustUnnamed_17 = 31;
pub const _NL_CTYPE_INDIGITS_WC_LEN: C2RustUnnamed_17 = 30;
pub const _NL_CTYPE_INDIGITS9_MB: C2RustUnnamed_17 = 29;
pub const _NL_CTYPE_INDIGITS8_MB: C2RustUnnamed_17 = 28;
pub const _NL_CTYPE_INDIGITS7_MB: C2RustUnnamed_17 = 27;
pub const _NL_CTYPE_INDIGITS6_MB: C2RustUnnamed_17 = 26;
pub const _NL_CTYPE_INDIGITS5_MB: C2RustUnnamed_17 = 25;
pub const _NL_CTYPE_INDIGITS4_MB: C2RustUnnamed_17 = 24;
pub const _NL_CTYPE_INDIGITS3_MB: C2RustUnnamed_17 = 23;
pub const _NL_CTYPE_INDIGITS2_MB: C2RustUnnamed_17 = 22;
pub const _NL_CTYPE_INDIGITS1_MB: C2RustUnnamed_17 = 21;
pub const _NL_CTYPE_INDIGITS0_MB: C2RustUnnamed_17 = 20;
pub const _NL_CTYPE_INDIGITS_MB_LEN: C2RustUnnamed_17 = 19;
pub const _NL_CTYPE_MAP_OFFSET: C2RustUnnamed_17 = 18;
pub const _NL_CTYPE_CLASS_OFFSET: C2RustUnnamed_17 = 17;
pub const _NL_CTYPE_TOLOWER32: C2RustUnnamed_17 = 16;
pub const _NL_CTYPE_TOUPPER32: C2RustUnnamed_17 = 15;
pub const CODESET: C2RustUnnamed_17 = 14;
pub const _NL_CTYPE_CODESET_NAME: C2RustUnnamed_17 = 14;
pub const _NL_CTYPE_MB_CUR_MAX: C2RustUnnamed_17 = 13;
pub const _NL_CTYPE_WIDTH: C2RustUnnamed_17 = 12;
pub const _NL_CTYPE_MAP_NAMES: C2RustUnnamed_17 = 11;
pub const _NL_CTYPE_CLASS_NAMES: C2RustUnnamed_17 = 10;
pub const _NL_CTYPE_GAP6: C2RustUnnamed_17 = 9;
pub const _NL_CTYPE_GAP5: C2RustUnnamed_17 = 8;
pub const _NL_CTYPE_GAP4: C2RustUnnamed_17 = 7;
pub const _NL_CTYPE_GAP3: C2RustUnnamed_17 = 6;
pub const _NL_CTYPE_CLASS32: C2RustUnnamed_17 = 5;
pub const _NL_CTYPE_GAP2: C2RustUnnamed_17 = 4;
pub const _NL_CTYPE_TOLOWER: C2RustUnnamed_17 = 3;
pub const _NL_CTYPE_GAP1: C2RustUnnamed_17 = 2;
pub const _NL_CTYPE_TOUPPER: C2RustUnnamed_17 = 1;
pub const _NL_CTYPE_CLASS: C2RustUnnamed_17 = 0;
pub const _NL_NUM_LC_COLLATE: C2RustUnnamed_17 = 196627;
pub const _NL_COLLATE_CODESET: C2RustUnnamed_17 = 196626;
pub const _NL_COLLATE_COLLSEQWC: C2RustUnnamed_17 = 196625;
pub const _NL_COLLATE_COLLSEQMB: C2RustUnnamed_17 = 196624;
pub const _NL_COLLATE_SYMB_EXTRAMB: C2RustUnnamed_17 = 196623;
pub const _NL_COLLATE_SYMB_TABLEMB: C2RustUnnamed_17 = 196622;
pub const _NL_COLLATE_SYMB_HASH_SIZEMB: C2RustUnnamed_17 = 196621;
pub const _NL_COLLATE_INDIRECTWC: C2RustUnnamed_17 = 196620;
pub const _NL_COLLATE_EXTRAWC: C2RustUnnamed_17 = 196619;
pub const _NL_COLLATE_WEIGHTWC: C2RustUnnamed_17 = 196618;
pub const _NL_COLLATE_TABLEWC: C2RustUnnamed_17 = 196617;
pub const _NL_COLLATE_GAP3: C2RustUnnamed_17 = 196616;
pub const _NL_COLLATE_GAP2: C2RustUnnamed_17 = 196615;
pub const _NL_COLLATE_GAP1: C2RustUnnamed_17 = 196614;
pub const _NL_COLLATE_INDIRECTMB: C2RustUnnamed_17 = 196613;
pub const _NL_COLLATE_EXTRAMB: C2RustUnnamed_17 = 196612;
pub const _NL_COLLATE_WEIGHTMB: C2RustUnnamed_17 = 196611;
pub const _NL_COLLATE_TABLEMB: C2RustUnnamed_17 = 196610;
pub const _NL_COLLATE_RULESETS: C2RustUnnamed_17 = 196609;
pub const _NL_COLLATE_NRULES: C2RustUnnamed_17 = 196608;
pub const _NL_NUM_LC_TIME: C2RustUnnamed_17 = 131231;
pub const _NL_WABALTMON_12: C2RustUnnamed_17 = 131230;
pub const _NL_WABALTMON_11: C2RustUnnamed_17 = 131229;
pub const _NL_WABALTMON_10: C2RustUnnamed_17 = 131228;
pub const _NL_WABALTMON_9: C2RustUnnamed_17 = 131227;
pub const _NL_WABALTMON_8: C2RustUnnamed_17 = 131226;
pub const _NL_WABALTMON_7: C2RustUnnamed_17 = 131225;
pub const _NL_WABALTMON_6: C2RustUnnamed_17 = 131224;
pub const _NL_WABALTMON_5: C2RustUnnamed_17 = 131223;
pub const _NL_WABALTMON_4: C2RustUnnamed_17 = 131222;
pub const _NL_WABALTMON_3: C2RustUnnamed_17 = 131221;
pub const _NL_WABALTMON_2: C2RustUnnamed_17 = 131220;
pub const _NL_WABALTMON_1: C2RustUnnamed_17 = 131219;
pub const _NL_ABALTMON_12: C2RustUnnamed_17 = 131218;
pub const _NL_ABALTMON_11: C2RustUnnamed_17 = 131217;
pub const _NL_ABALTMON_10: C2RustUnnamed_17 = 131216;
pub const _NL_ABALTMON_9: C2RustUnnamed_17 = 131215;
pub const _NL_ABALTMON_8: C2RustUnnamed_17 = 131214;
pub const _NL_ABALTMON_7: C2RustUnnamed_17 = 131213;
pub const _NL_ABALTMON_6: C2RustUnnamed_17 = 131212;
pub const _NL_ABALTMON_5: C2RustUnnamed_17 = 131211;
pub const _NL_ABALTMON_4: C2RustUnnamed_17 = 131210;
pub const _NL_ABALTMON_3: C2RustUnnamed_17 = 131209;
pub const _NL_ABALTMON_2: C2RustUnnamed_17 = 131208;
pub const _NL_ABALTMON_1: C2RustUnnamed_17 = 131207;
pub const _NL_WALTMON_12: C2RustUnnamed_17 = 131206;
pub const _NL_WALTMON_11: C2RustUnnamed_17 = 131205;
pub const _NL_WALTMON_10: C2RustUnnamed_17 = 131204;
pub const _NL_WALTMON_9: C2RustUnnamed_17 = 131203;
pub const _NL_WALTMON_8: C2RustUnnamed_17 = 131202;
pub const _NL_WALTMON_7: C2RustUnnamed_17 = 131201;
pub const _NL_WALTMON_6: C2RustUnnamed_17 = 131200;
pub const _NL_WALTMON_5: C2RustUnnamed_17 = 131199;
pub const _NL_WALTMON_4: C2RustUnnamed_17 = 131198;
pub const _NL_WALTMON_3: C2RustUnnamed_17 = 131197;
pub const _NL_WALTMON_2: C2RustUnnamed_17 = 131196;
pub const _NL_WALTMON_1: C2RustUnnamed_17 = 131195;
pub const __ALTMON_12: C2RustUnnamed_17 = 131194;
pub const __ALTMON_11: C2RustUnnamed_17 = 131193;
pub const __ALTMON_10: C2RustUnnamed_17 = 131192;
pub const __ALTMON_9: C2RustUnnamed_17 = 131191;
pub const __ALTMON_8: C2RustUnnamed_17 = 131190;
pub const __ALTMON_7: C2RustUnnamed_17 = 131189;
pub const __ALTMON_6: C2RustUnnamed_17 = 131188;
pub const __ALTMON_5: C2RustUnnamed_17 = 131187;
pub const __ALTMON_4: C2RustUnnamed_17 = 131186;
pub const __ALTMON_3: C2RustUnnamed_17 = 131185;
pub const __ALTMON_2: C2RustUnnamed_17 = 131184;
pub const __ALTMON_1: C2RustUnnamed_17 = 131183;
pub const _NL_TIME_CODESET: C2RustUnnamed_17 = 131182;
pub const _NL_W_DATE_FMT: C2RustUnnamed_17 = 131181;
pub const _DATE_FMT: C2RustUnnamed_17 = 131180;
pub const _NL_TIME_TIMEZONE: C2RustUnnamed_17 = 131179;
pub const _NL_TIME_CAL_DIRECTION: C2RustUnnamed_17 = 131178;
pub const _NL_TIME_FIRST_WORKDAY: C2RustUnnamed_17 = 131177;
pub const _NL_TIME_FIRST_WEEKDAY: C2RustUnnamed_17 = 131176;
pub const _NL_TIME_WEEK_1STWEEK: C2RustUnnamed_17 = 131175;
pub const _NL_TIME_WEEK_1STDAY: C2RustUnnamed_17 = 131174;
pub const _NL_TIME_WEEK_NDAYS: C2RustUnnamed_17 = 131173;
pub const _NL_WERA_T_FMT: C2RustUnnamed_17 = 131172;
pub const _NL_WERA_D_T_FMT: C2RustUnnamed_17 = 131171;
pub const _NL_WALT_DIGITS: C2RustUnnamed_17 = 131170;
pub const _NL_WERA_D_FMT: C2RustUnnamed_17 = 131169;
pub const _NL_WERA_YEAR: C2RustUnnamed_17 = 131168;
pub const _NL_WT_FMT_AMPM: C2RustUnnamed_17 = 131167;
pub const _NL_WT_FMT: C2RustUnnamed_17 = 131166;
pub const _NL_WD_FMT: C2RustUnnamed_17 = 131165;
pub const _NL_WD_T_FMT: C2RustUnnamed_17 = 131164;
pub const _NL_WPM_STR: C2RustUnnamed_17 = 131163;
pub const _NL_WAM_STR: C2RustUnnamed_17 = 131162;
pub const _NL_WMON_12: C2RustUnnamed_17 = 131161;
pub const _NL_WMON_11: C2RustUnnamed_17 = 131160;
pub const _NL_WMON_10: C2RustUnnamed_17 = 131159;
pub const _NL_WMON_9: C2RustUnnamed_17 = 131158;
pub const _NL_WMON_8: C2RustUnnamed_17 = 131157;
pub const _NL_WMON_7: C2RustUnnamed_17 = 131156;
pub const _NL_WMON_6: C2RustUnnamed_17 = 131155;
pub const _NL_WMON_5: C2RustUnnamed_17 = 131154;
pub const _NL_WMON_4: C2RustUnnamed_17 = 131153;
pub const _NL_WMON_3: C2RustUnnamed_17 = 131152;
pub const _NL_WMON_2: C2RustUnnamed_17 = 131151;
pub const _NL_WMON_1: C2RustUnnamed_17 = 131150;
pub const _NL_WABMON_12: C2RustUnnamed_17 = 131149;
pub const _NL_WABMON_11: C2RustUnnamed_17 = 131148;
pub const _NL_WABMON_10: C2RustUnnamed_17 = 131147;
pub const _NL_WABMON_9: C2RustUnnamed_17 = 131146;
pub const _NL_WABMON_8: C2RustUnnamed_17 = 131145;
pub const _NL_WABMON_7: C2RustUnnamed_17 = 131144;
pub const _NL_WABMON_6: C2RustUnnamed_17 = 131143;
pub const _NL_WABMON_5: C2RustUnnamed_17 = 131142;
pub const _NL_WABMON_4: C2RustUnnamed_17 = 131141;
pub const _NL_WABMON_3: C2RustUnnamed_17 = 131140;
pub const _NL_WABMON_2: C2RustUnnamed_17 = 131139;
pub const _NL_WABMON_1: C2RustUnnamed_17 = 131138;
pub const _NL_WDAY_7: C2RustUnnamed_17 = 131137;
pub const _NL_WDAY_6: C2RustUnnamed_17 = 131136;
pub const _NL_WDAY_5: C2RustUnnamed_17 = 131135;
pub const _NL_WDAY_4: C2RustUnnamed_17 = 131134;
pub const _NL_WDAY_3: C2RustUnnamed_17 = 131133;
pub const _NL_WDAY_2: C2RustUnnamed_17 = 131132;
pub const _NL_WDAY_1: C2RustUnnamed_17 = 131131;
pub const _NL_WABDAY_7: C2RustUnnamed_17 = 131130;
pub const _NL_WABDAY_6: C2RustUnnamed_17 = 131129;
pub const _NL_WABDAY_5: C2RustUnnamed_17 = 131128;
pub const _NL_WABDAY_4: C2RustUnnamed_17 = 131127;
pub const _NL_WABDAY_3: C2RustUnnamed_17 = 131126;
pub const _NL_WABDAY_2: C2RustUnnamed_17 = 131125;
pub const _NL_WABDAY_1: C2RustUnnamed_17 = 131124;
pub const _NL_TIME_ERA_ENTRIES: C2RustUnnamed_17 = 131123;
pub const _NL_TIME_ERA_NUM_ENTRIES: C2RustUnnamed_17 = 131122;
pub const ERA_T_FMT: C2RustUnnamed_17 = 131121;
pub const ERA_D_T_FMT: C2RustUnnamed_17 = 131120;
pub const ALT_DIGITS: C2RustUnnamed_17 = 131119;
pub const ERA_D_FMT: C2RustUnnamed_17 = 131118;
pub const __ERA_YEAR: C2RustUnnamed_17 = 131117;
pub const ERA: C2RustUnnamed_17 = 131116;
pub const T_FMT_AMPM: C2RustUnnamed_17 = 131115;
pub const T_FMT: C2RustUnnamed_17 = 131114;
pub const D_FMT: C2RustUnnamed_17 = 131113;
pub const D_T_FMT: C2RustUnnamed_17 = 131112;
pub const PM_STR: C2RustUnnamed_17 = 131111;
pub const AM_STR: C2RustUnnamed_17 = 131110;
pub const MON_12: C2RustUnnamed_17 = 131109;
pub const MON_11: C2RustUnnamed_17 = 131108;
pub const MON_10: C2RustUnnamed_17 = 131107;
pub const MON_9: C2RustUnnamed_17 = 131106;
pub const MON_8: C2RustUnnamed_17 = 131105;
pub const MON_7: C2RustUnnamed_17 = 131104;
pub const MON_6: C2RustUnnamed_17 = 131103;
pub const MON_5: C2RustUnnamed_17 = 131102;
pub const MON_4: C2RustUnnamed_17 = 131101;
pub const MON_3: C2RustUnnamed_17 = 131100;
pub const MON_2: C2RustUnnamed_17 = 131099;
pub const MON_1: C2RustUnnamed_17 = 131098;
pub const ABMON_12: C2RustUnnamed_17 = 131097;
pub const ABMON_11: C2RustUnnamed_17 = 131096;
pub const ABMON_10: C2RustUnnamed_17 = 131095;
pub const ABMON_9: C2RustUnnamed_17 = 131094;
pub const ABMON_8: C2RustUnnamed_17 = 131093;
pub const ABMON_7: C2RustUnnamed_17 = 131092;
pub const ABMON_6: C2RustUnnamed_17 = 131091;
pub const ABMON_5: C2RustUnnamed_17 = 131090;
pub const ABMON_4: C2RustUnnamed_17 = 131089;
pub const ABMON_3: C2RustUnnamed_17 = 131088;
pub const ABMON_2: C2RustUnnamed_17 = 131087;
pub const ABMON_1: C2RustUnnamed_17 = 131086;
pub const DAY_7: C2RustUnnamed_17 = 131085;
pub const DAY_6: C2RustUnnamed_17 = 131084;
pub const DAY_5: C2RustUnnamed_17 = 131083;
pub const DAY_4: C2RustUnnamed_17 = 131082;
pub const DAY_3: C2RustUnnamed_17 = 131081;
pub const DAY_2: C2RustUnnamed_17 = 131080;
pub const DAY_1: C2RustUnnamed_17 = 131079;
pub const ABDAY_7: C2RustUnnamed_17 = 131078;
pub const ABDAY_6: C2RustUnnamed_17 = 131077;
pub const ABDAY_5: C2RustUnnamed_17 = 131076;
pub const ABDAY_4: C2RustUnnamed_17 = 131075;
pub const ABDAY_3: C2RustUnnamed_17 = 131074;
pub const ABDAY_2: C2RustUnnamed_17 = 131073;
pub const ABDAY_1: C2RustUnnamed_17 = 131072;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct url_adapt_state_ex_t {
    pub tag: smart_str,
    pub arg: smart_str,
    pub val: smart_str,
    pub buf: smart_str,
    pub result: smart_str,
    pub form_app: smart_str,
    pub url_app: smart_str,
    pub active: ::core::ffi::c_int,
    pub lookup_data: *mut ::core::ffi::c_char,
    pub state: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub attr_val: smart_str,
    pub tag_type: ::core::ffi::c_int,
    pub attr_type: ::core::ffi::c_int,
    pub tags: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_basic_globals {
    pub user_shutdown_function_names: *mut HashTable,
    pub putenv_ht: HashTable,
    pub strtok_string: *mut zend_string,
    pub ctype_string: *mut zend_string,
    pub locale_changed: bool,
    pub strtok_last: *mut ::core::ffi::c_char,
    pub strtok_table: [::core::ffi::c_char; 256],
    pub strtok_len: size_t,
    pub user_compare_fci: zend_fcall_info,
    pub user_compare_fci_cache: zend_fcall_info_cache,
    pub user_tick_functions: *mut zend_llist,
    pub active_ini_file_section: zval,
    pub last_http_headers: zval,
    pub page_uid: zend_long,
    pub page_gid: zend_long,
    pub page_inode: zend_long,
    pub page_mtime: time_t,
    pub CurrentStatFile: *mut zend_string,
    pub CurrentLStatFile: *mut zend_string,
    pub ssb: php_stream_statbuf,
    pub lssb: php_stream_statbuf,
    pub syslog_device: *mut ::core::ffi::c_char,
    pub serialize_lock: ::core::ffi::c_uint,
    pub serialize: C2RustUnnamed_19,
    pub unserialize: C2RustUnnamed_18,
    pub url_adapt_session_ex: url_adapt_state_ex_t,
    pub url_adapt_session_hosts_ht: HashTable,
    pub url_adapt_output_ex: url_adapt_state_ex_t,
    pub url_adapt_output_hosts_ht: HashTable,
    pub user_filter_map: *mut HashTable,
    pub umask: ::core::ffi::c_int,
    pub unserialize_max_depth: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub data: *mut php_unserialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub data: *mut php_serialize_data,
    pub level: ::core::ffi::c_uint,
}
pub type php_basic_globals = _php_basic_globals;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_addref(mut p: *mut zend_refcounted_h) {
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        (*p).refcount = (*p).refcount.wrapping_add(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn _array_finit_ex(
    mut arg: *mut zval,
    mut size: size_t,
    mut packed: bool,
) -> bool {
    let mut ht: *mut zend_array = if 0 != 0 {
        if size as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_fnew_array_0() as *mut zend_array
        } else {
            _zend_fnew_array(size as uint32_t) as *mut zend_array
        }
    } else {
        _zend_fnew_array(size as uint32_t) as *mut zend_array
    };
    if ht.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return false_0 != 0;
    }
    if (zend_hash_real_finit(ht as *mut HashTable, packed, 1 as ::core::ffi::c_int != 0)
        as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        _efree(ht as *mut ::core::ffi::c_void);
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return false_0 != 0;
    }
    let mut __arr: *mut zend_array = ht;
    let mut __z: *mut zval = arg;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(mut zv: *mut zval, mut size: uint32_t) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if !(*ref_0).sources.ptr.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init(mut zv: *mut zval) -> *mut zval {
    return zend_try_array_init_size(zv, 0 as uint32_t);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if check_null as ::core::ffi::c_int != 0
        && str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || or_object as ::core::ffi::c_int != 0
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
    {
        *dest = arg;
    } else if check_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.arr as *mut HashTable;
    } else if or_object as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        if separate as ::core::ffi::c_int != 0
            && !(*zobj).properties.is_null()
            && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_gc_delref(&raw mut (*(*zobj).properties).gc);
            }
            (*zobj).properties = zend_array_dup((*zobj).properties);
        }
        *dest = (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if check_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<HashTable>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht_or_long(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_long: *mut zend_long,
    mut is_null: *mut bool,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if allow_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_long = (*arg).value.lval;
    } else if allow_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *is_null = 1 as ::core::ffi::c_int != 0;
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_long_slow(arg, dest_long, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if check_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if allow_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub const ZSTR_COPYABLE_CONCAT_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_delref(mut s: *mut zend_string) -> uint32_t {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        return zend_gc_delref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible);
    } else if len == 0 as size_t {
        return zend_empty_string;
    } else {
        return zend_one_char_string[*str as zend_uchar as usize];
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_init_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    return zend_string_finit_fast(str, len, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if persistent as ::core::ffi::c_int != 0 {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if fallible as ::core::ffi::c_int != 0 {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_fextend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if persistent as ::core::ffi::c_int != 0 {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if fallible as ::core::ffi::c_int != 0 {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s).len.wrapping_add(1 as size_t),
    );
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_ftruncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if persistent as ::core::ffi::c_int != 0 {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if fallible as ::core::ffi::c_int != 0 {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        len.wrapping_add(1 as size_t),
    );
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_truncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_ftruncate(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_starts_with_cstr(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && memcmp(
            &raw const (*str).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_starts_with(
    mut str: *const zend_string,
    mut prefix: *const zend_string,
) -> bool {
    return zend_string_starts_with_cstr(
        str,
        &raw const (*prefix).val as *const ::core::ffi::c_char,
        (*prefix).len,
    );
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data(mut ht: *const HashTable) -> *mut zval {
    return zend_hash_get_current_data_ex(ht, &raw const (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_int != 0;
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32 || (*tmp as ::core::ffi::c_int) < '0' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData);
    } else {
        return zend_hash_update(ht, key, pData);
    };
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root_no_ref(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(ref_0);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut off_s: size_t = 0;
    if needle_len == 1 as size_t {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    } else if (needle_len == 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let ne: ::core::ffi::c_char = *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if !p.is_null() {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_memrchr(
    mut s: *const ::core::ffi::c_void,
    mut c: ::core::ffi::c_int,
    mut n: size_t,
) -> *const ::core::ffi::c_void {
    return memrchr(s, c, n) as *const ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_memnrstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = end;
    let mut off_p: ptrdiff_t = 0;
    let mut off_s: size_t = 0;
    if needle_len == 0 as size_t {
        return p;
    }
    if needle_len == 1 as size_t {
        return zend_memrchr(
            haystack as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            p.offset_from(haystack) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    }
    off_p = end.offset_from(haystack) as ::core::ffi::c_long as ptrdiff_t;
    off_s = if off_p > 0 as ptrdiff_t {
        off_p as size_t
    } else {
        0 as size_t
    };
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 3 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let ne: ::core::ffi::c_char = *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        p = p.offset(-(needle_len as isize));
        loop {
            p = zend_memrchr(
                haystack as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (p.offset_from(haystack) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t,
            ) as *const ::core::ffi::c_char;
            if p.is_null() {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if ne as ::core::ffi::c_int
                == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                && memcmp(
                    needle.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                    p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                    needle_len.wrapping_sub(2 as size_t),
                ) == 0
            {
                return p;
            }
            let fresh0 = p;
            p = p.offset(-1);
            if !(fresh0 >= haystack) {
                break;
            }
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnrstr_ex(haystack, needle, needle_len, end);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if !tmp.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ret: *mut zend_string = (*op).value.str_0 as *mut zend_string;
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return ret;
    } else {
        *tmp = zval_try_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_toupper(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_toupper_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    *buf = '\0' as i32 as ::core::ffi::c_char;
    loop {
        buf = buf.offset(-1);
        *buf = (num.wrapping_rem(10 as zend_ulong) as ::core::ffi::c_char as ::core::ffi::c_int
            + '0' as i32) as ::core::ffi::c_char;
        num = num.wrapping_div(10 as zend_ulong);
        if !(num > 0 as zend_ulong) {
            break;
        }
    }
    return buf;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    if num < 0 as zend_long {
        let mut result: *mut ::core::ffi::c_char =
            zend_print_ulong_to_buf(buf, (!(num as zend_ulong)).wrapping_add(1 as zend_ulong));
        result = result.offset(-1);
        *result = '-' as i32 as ::core::ffi::c_char;
        return result;
    } else {
        return zend_print_ulong_to_buf(buf, num as zend_ulong);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_strnieq(
    mut ptr1: *const ::core::ffi::c_char,
    mut ptr2: *const ::core::ffi::c_char,
    mut num: size_t,
) -> bool {
    let mut end: *const ::core::ffi::c_char = ptr1.offset(num as isize);
    while ptr1 < end {
        let fresh1 = ptr1;
        ptr1 = ptr1.offset(1);
        let fresh2 = ptr2;
        ptr2 = ptr2.offset(1);
        if zend_tolower_map[*fresh1 as ::core::ffi::c_uchar as usize] as ::core::ffi::c_int
            != zend_tolower_map[*fresh2 as ::core::ffi::c_uchar as usize] as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_memnistr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if (needle_len == 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return haystack;
    }
    if (needle_len > end.offset_from(haystack) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let first_lower: ::core::ffi::c_char =
        zend_tolower_map[*needle as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let first_upper: ::core::ffi::c_char =
        zend_toupper_map[*needle as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let mut p_lower: *const ::core::ffi::c_char = memchr(
        haystack as *const ::core::ffi::c_void,
        first_lower as ::core::ffi::c_int,
        end.offset_from(haystack) as ::core::ffi::c_long as size_t,
    ) as *const ::core::ffi::c_char;
    let mut p_upper: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if first_lower as ::core::ffi::c_int != first_upper as ::core::ffi::c_int {
        let mut upper_search_length: size_t = (if needle_len == 1 as size_t && !p_lower.is_null() {
            p_lower.offset_from(haystack) as ::core::ffi::c_long
        } else {
            end.offset_from(haystack) as ::core::ffi::c_long
        }) as size_t;
        p_upper = memchr(
            haystack as *const ::core::ffi::c_void,
            first_upper as ::core::ffi::c_int,
            upper_search_length,
        ) as *const ::core::ffi::c_char;
    }
    let mut p: *const ::core::ffi::c_char =
        if p_upper.is_null() || !p_lower.is_null() && p_lower < p_upper {
            p_lower
        } else {
            p_upper
        };
    if needle_len == 1 as size_t {
        return p;
    }
    let needle_end_lower: ::core::ffi::c_char =
        zend_tolower_map[*needle.offset(needle_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let needle_end_upper: ::core::ffi::c_char =
        zend_toupper_map[*needle.offset(needle_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    end = end.offset(-(needle_len as isize));
    while !p.is_null() && p <= end {
        if needle_end_lower as ::core::ffi::c_int
            == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            || needle_end_upper as ::core::ffi::c_int
                == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
        {
            if zend_strnieq(
                needle.offset(1 as ::core::ffi::c_int as isize),
                p.offset(1 as ::core::ffi::c_int as isize),
                needle_len.wrapping_sub(2 as size_t),
            ) {
                return p;
            }
        }
        if p_lower == p {
            p_lower = memchr(
                p_lower.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                first_lower as ::core::ffi::c_int,
                end.offset_from(p_lower) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        if p_upper == p {
            p_upper = memchr(
                p_upper.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                first_upper as ::core::ffi::c_int,
                end.offset_from(p_upper) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        p = if p_upper.is_null() || !p_lower.is_null() && p_lower < p_upper {
            p_lower
        } else {
            p_upper
        };
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[inline]
unsafe extern "C" fn php_random_default_engine() -> php_random_algo_with_state {
    let mut raws: php_random_algo_with_state = _php_random_algo_with_state {
        algo: ::core::ptr::null::<php_random_algo>(),
        state: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    raws.algo = php_random_default_algo();
    raws.state = php_random_default_status();
    return raws;
}
static mut hexconvtab: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789abcdef\0")
};
unsafe extern "C" fn php_bin2hex(
    mut old: *const ::core::ffi::c_uchar,
    oldlen: size_t,
) -> *mut zend_string {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    result = zend_string_safe_alloc(
        oldlen,
        (2 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    j = 0 as size_t;
    i = j;
    while i < oldlen {
        let fresh62 = j;
        j = j.wrapping_add(1);
        *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(fresh62 as isize) = hexconvtab
            [(*old.offset(i as isize) as ::core::ffi::c_int >> 4 as ::core::ffi::c_int) as usize];
        let fresh63 = j;
        j = j.wrapping_add(1);
        *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(fresh63 as isize) = hexconvtab
            [(*old.offset(i as isize) as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
        i = i.wrapping_add(1);
    }
    *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(j as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return result;
}
unsafe extern "C" fn php_hex2bin(
    mut old: *const ::core::ffi::c_uchar,
    oldlen: size_t,
) -> *mut zend_string {
    let mut target_length: size_t = oldlen >> 1 as ::core::ffi::c_int;
    let mut str: *mut zend_string =
        zend_string_alloc(target_length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    let mut ret: *mut ::core::ffi::c_uchar =
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    j = 0 as size_t;
    i = j;
    while i < target_length {
        let fresh64 = j;
        j = j.wrapping_add(1);
        let mut c: ::core::ffi::c_uchar = *old.offset(fresh64 as isize);
        let mut l: ::core::ffi::c_uchar =
            (c as ::core::ffi::c_int & !(0x20 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
        let mut is_letter: ::core::ffi::c_int = ((l as ::core::ffi::c_int - 'A' as i32
            ^ l as ::core::ffi::c_int - 'F' as i32 - 1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            >> (8 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                .wrapping_sub(1 as usize))
            as ::core::ffi::c_int;
        let mut d: ::core::ffi::c_uchar = 0;
        if ((c as ::core::ffi::c_int ^ '0' as i32) - 10 as ::core::ffi::c_int
            >> (8 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                .wrapping_sub(1 as usize)
            | is_letter
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            d = (l as ::core::ffi::c_int
                - 0x10 as ::core::ffi::c_int
                - 0x27 as ::core::ffi::c_int * is_letter
                << 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        } else {
            zend_string_efree(str as *mut zend_string);
            return ::core::ptr::null_mut::<zend_string>();
        }
        let fresh65 = j;
        j = j.wrapping_add(1);
        c = *old.offset(fresh65 as isize);
        l = (c as ::core::ffi::c_int & !(0x20 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
        is_letter = ((l as ::core::ffi::c_int - 'A' as i32
            ^ l as ::core::ffi::c_int - 'F' as i32 - 1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            >> (8 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                .wrapping_sub(1 as usize)) as ::core::ffi::c_int;
        if ((c as ::core::ffi::c_int ^ '0' as i32) - 10 as ::core::ffi::c_int
            >> (8 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                .wrapping_sub(1 as usize)
            | is_letter
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            d = (d as ::core::ffi::c_int
                | l as ::core::ffi::c_int
                    - 0x10 as ::core::ffi::c_int
                    - 0x27 as ::core::ffi::c_int * is_letter)
                as ::core::ffi::c_uchar;
        } else {
            zend_string_efree(str as *mut zend_string);
            return ::core::ptr::null_mut::<zend_string>();
        }
        *ret.offset(i as isize) = d;
        i = i.wrapping_add(1);
    }
    *ret.offset(i as isize) = '\0' as i32 as ::core::ffi::c_uchar;
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn localeconv_r(mut out: *mut lconv) -> *mut lconv {
    *out = *localeconv();
    return out as *mut lconv;
}
#[no_mangle]
pub unsafe extern "C" fn zif_bin2hex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut data: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut data, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    result = php_bin2hex(
        &raw mut (*data).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        (*data).len,
    );
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = result;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_hex2bin(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut data: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut data, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*data).len.wrapping_rem(2 as size_t) != 0 as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Hexadecimal input string must have an even length\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    result = php_hex2bin(
        &raw mut (*data).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        (*data).len,
    );
    if result.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Input string must be hexadecimal string\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = result;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
unsafe extern "C" fn php_spn_common_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut is_strspn: bool,
) {
    let mut s11: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut s22: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut start: zend_long = 0 as zend_long;
    let mut len: zend_long = 0 as zend_long;
    let mut len_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 10945915984064580713;
            } else {
                current_block_129 = 26972500619410423;
            }
        } else {
            current_block_129 = 26972500619410423;
        }
        match current_block_129 {
            10945915984064580713 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut s11, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 10945915984064580713;
                        } else {
                            current_block_129 = 16738040538446813684;
                        }
                    } else {
                        current_block_129 = 16738040538446813684;
                    }
                    match current_block_129 {
                        10945915984064580713 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut s22,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 10945915984064580713;
                                    } else {
                                        current_block_129 = 479107131381816815;
                                    }
                                } else {
                                    current_block_129 = 479107131381816815;
                                }
                                match current_block_129 {
                                    10945915984064580713 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut start,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 10945915984064580713;
                                                } else {
                                                    current_block_129 = 3024367268842933116;
                                                }
                                            } else {
                                                current_block_129 = 3024367268842933116;
                                            }
                                            match current_block_129 {
                                                10945915984064580713 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut len,
                                                        &raw mut len_is_null,
                                                        1 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 1 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut remain_len: size_t = (*s11).len;
    if start < 0 as zend_long {
        start = (start as size_t).wrapping_add(remain_len) as zend_long as zend_long;
        if start < 0 as zend_long {
            start = 0 as zend_long;
        }
    } else if start as size_t > remain_len {
        start = remain_len as zend_long;
    }
    remain_len = remain_len.wrapping_sub(start as size_t);
    if !len_is_null {
        if len < 0 as zend_long {
            len = (len as size_t).wrapping_add(remain_len) as zend_long as zend_long;
            if len < 0 as zend_long {
                len = 0 as zend_long;
            }
        } else if len as size_t > remain_len {
            len = remain_len as zend_long;
        }
    } else {
        len = remain_len as zend_long;
    }
    if len == 0 as zend_long {
        let mut __z_3: *mut zval = return_value;
        (*__z_3).value.lval = 0 as zend_long;
        (*__z_3).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    if is_strspn {
        let mut __z_4: *mut zval = return_value;
        (*__z_4).value.lval = php_strspn(
            (&raw mut (*s11).val as *mut ::core::ffi::c_char).offset(start as isize),
            &raw mut (*s22).val as *mut ::core::ffi::c_char,
            (&raw mut (*s11).val as *mut ::core::ffi::c_char)
                .offset(start as isize)
                .offset(len as isize),
            (&raw mut (*s22).val as *mut ::core::ffi::c_char).offset((*s22).len as isize),
        ) as zend_long;
        (*__z_4).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_5: *mut zval = return_value;
        (*__z_5).value.lval = php_strcspn(
            (&raw mut (*s11).val as *mut ::core::ffi::c_char).offset(start as isize),
            &raw mut (*s22).val as *mut ::core::ffi::c_char,
            (&raw mut (*s11).val as *mut ::core::ffi::c_char)
                .offset(start as isize)
                .offset(len as isize),
            (&raw mut (*s22).val as *mut ::core::ffi::c_char).offset((*s22).len as isize),
        ) as zend_long;
        (*__z_5).u1.type_info = IS_LONG as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_strspn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_spn_common_handler(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_strcspn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_spn_common_handler(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_nl_langinfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut item: zend_long = 0;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut item,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    match item {
        131072 | 131073 | 131074 | 131075 | 131076 | 131077 | 131078 | 131079 | 131080 | 131081
        | 131082 | 131083 | 131084 | 131085 | 131086 | 131087 | 131088 | 131089 | 131090
        | 131091 | 131092 | 131093 | 131094 | 131095 | 131096 | 131097 | 131098 | 131099
        | 131100 | 131101 | 131102 | 131103 | 131104 | 131105 | 131106 | 131107 | 131108
        | 131109 | 131110 | 131111 | 131112 | 131113 | 131114 | 131115 | 131116 | 131117
        | 131120 | 131118 | 131121 | 131119 | 262144 | 262145 | 262159 | 262146 | 262147
        | 262148 | 262149 | 262150 | 262151 | 262152 | 262153 | 262154 | 262155 | 262156
        | 262157 | 262158 | 65536 | 65537 | 65538 | 327680 | 327681 | 327682 | 327683 | 14 => {}
        _ => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Item '%ld' is not valid\0" as *const u8 as *const ::core::ffi::c_char,
                item,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    value = nl_langinfo(item as nl_item);
    if value.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = value;
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_strcoll(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut s1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut s2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut s1, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut s2,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = strcoll(
        &raw mut (*s1).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
        &raw mut (*s2).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
    ) as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[inline]
unsafe extern "C" fn php_charmask(
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
    mut mask: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut end: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut c: ::core::ffi::c_uchar = 0;
    let mut result: zend_result = SUCCESS;
    memset(
        mask as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        256 as size_t,
    );
    end = input.offset(len as isize);
    while input < end {
        c = *input;
        if input.offset(3 as ::core::ffi::c_int as isize) < end
            && *input.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '.' as i32
            && *input.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '.' as i32
            && *input.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                >= c as ::core::ffi::c_int
        {
            memset(
                mask.offset(c as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                (*input.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    - c as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int) as size_t,
            );
            input = input.offset(3 as ::core::ffi::c_int as isize);
        } else if input.offset(1 as ::core::ffi::c_int as isize) < end
            && *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '.' as i32
            && *input.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '.' as i32
        {
            if end.offset(-(len as isize)) >= input {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid '..'-range, no character to the left of '..'\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                result = FAILURE;
            } else if input.offset(2 as ::core::ffi::c_int as isize) >= end {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid '..'-range, no character to the right of '..'\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                result = FAILURE;
            } else if *input.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                > *input.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid '..'-range, '..'-range needs to be incrementing\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                result = FAILURE;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid '..'-range\0" as *const u8 as *const ::core::ffi::c_char,
                );
                result = FAILURE;
            }
        } else {
            *mask.offset(c as isize) = 1 as ::core::ffi::c_char;
        }
        input = input.offset(1);
    }
    return result;
}
#[inline(always)]
unsafe extern "C" fn php_trim_int(
    mut str: *mut zend_string,
    mut what: *const ::core::ffi::c_char,
    mut what_len: size_t,
    mut mode: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut start: *const ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
    let mut end: *const ::core::ffi::c_char = start.offset((*str).len as isize);
    let mut mask: [::core::ffi::c_char; 256] = [0; 256];
    if !what.is_null() {
        if what_len == 1 as size_t {
            let mut p: ::core::ffi::c_char = *what;
            if mode & 1 as ::core::ffi::c_int != 0 {
                while start != end {
                    if !(*start as ::core::ffi::c_int == p as ::core::ffi::c_int) {
                        break;
                    }
                    start = start.offset(1);
                }
            }
            if mode & 2 as ::core::ffi::c_int != 0 {
                while start != end {
                    if !(*end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                        == p as ::core::ffi::c_int)
                    {
                        break;
                    }
                    end = end.offset(-1);
                }
            }
        } else {
            php_charmask(
                what as *const ::core::ffi::c_uchar,
                what_len,
                &raw mut mask as *mut ::core::ffi::c_char,
            );
            if mode & 1 as ::core::ffi::c_int != 0 {
                while start != end {
                    if !(mask[*start as ::core::ffi::c_uchar as usize] != 0) {
                        break;
                    }
                    start = start.offset(1);
                }
            }
            if mode & 2 as ::core::ffi::c_int != 0 {
                while start != end {
                    if !(mask[*end.offset(-(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_uchar as usize]
                        != 0)
                    {
                        break;
                    }
                    end = end.offset(-1);
                }
            }
        }
    } else {
        if mode & 1 as ::core::ffi::c_int != 0 {
            while start != end {
                let mut c: ::core::ffi::c_uchar = *start as ::core::ffi::c_uchar;
                if !(c as ::core::ffi::c_int <= ' ' as i32
                    && (c as ::core::ffi::c_int == ' ' as i32
                        || c as ::core::ffi::c_int == '\n' as i32
                        || c as ::core::ffi::c_int == '\r' as i32
                        || c as ::core::ffi::c_int == '\t' as i32
                        || c as ::core::ffi::c_int == '\u{b}' as i32
                        || c as ::core::ffi::c_int == '\0' as i32))
                {
                    break;
                }
                start = start.offset(1);
            }
        }
        if mode & 2 as ::core::ffi::c_int != 0 {
            while start != end {
                let mut c_0: ::core::ffi::c_uchar =
                    *end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_uchar;
                if !(c_0 as ::core::ffi::c_int <= ' ' as i32
                    && (c_0 as ::core::ffi::c_int == ' ' as i32
                        || c_0 as ::core::ffi::c_int == '\n' as i32
                        || c_0 as ::core::ffi::c_int == '\r' as i32
                        || c_0 as ::core::ffi::c_int == '\t' as i32
                        || c_0 as ::core::ffi::c_int == '\u{b}' as i32
                        || c_0 as ::core::ffi::c_int == '\0' as i32))
                {
                    break;
                }
                end = end.offset(-1);
            }
        }
    }
    if (*str).len == end.offset_from(start) as ::core::ffi::c_long as size_t {
        return zend_string_copy(str as *mut zend_string) as *mut zend_string;
    } else if end.offset_from(start) as ::core::ffi::c_long == 0 as ::core::ffi::c_long {
        return zend_empty_string as *mut zend_string;
    } else {
        return zend_string_init(
            start,
            end.offset_from(start) as ::core::ffi::c_long as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_trim(
    mut str: *mut zend_string,
    mut what: *const ::core::ffi::c_char,
    mut what_len: size_t,
    mut mode: ::core::ffi::c_int,
) -> *mut zend_string {
    return php_trim_int(str, what, what_len, mode);
}
#[inline(always)]
unsafe extern "C" fn php_do_trim(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut what: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 8834769789432328951;
            } else {
                current_block_71 = 13797916685926291137;
            }
        } else {
            current_block_71 = 13797916685926291137;
        }
        match current_block_71 {
            8834769789432328951 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 8834769789432328951;
                        } else {
                            current_block_71 = 13460095289871124136;
                        }
                    } else {
                        current_block_71 = 13460095289871124136;
                    }
                    match current_block_71 {
                        8834769789432328951 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut what,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s: *mut zend_string = php_trim_int(
        str,
        if !what.is_null() {
            &raw mut (*what).val as *mut ::core::ffi::c_char
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        },
        if !what.is_null() {
            (*what).len
        } else {
            0 as size_t
        },
        mode,
    );
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_trim(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_do_trim(execute_data, return_value, 3 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_trim_1(mut return_value: *mut zval, mut arg1: *mut zval) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 18421233573721953304;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = php_trim_int(
                str,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
                3 as ::core::ffi::c_int,
            );
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zflf_trim_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut what_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut what: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 12922015348807595752;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                what = (*arg2).value.str_0 as *mut zend_string;
                current_block = 17281240262373992796;
            } else {
                let mut _z1_0: *mut zval = &raw mut what_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut what_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut what,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 12922015348807595752;
                } else {
                    current_block = 17281240262373992796;
                }
            }
            match current_block {
                12922015348807595752 => {}
                _ => {
                    let mut __z: *mut zval = return_value;
                    let mut __s: *mut zend_string = php_trim_int(
                        str,
                        &raw mut (*what).val as *mut ::core::ffi::c_char,
                        (*what).len,
                        3 as ::core::ffi::c_int,
                    );
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info =
                        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut what_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_rtrim(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_do_trim(execute_data, return_value, 2 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ltrim(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_do_trim(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_wordwrap(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut text: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut breakchar: *mut ::core::ffi::c_char =
        b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut newtextlen: size_t = 0;
    let mut chk: size_t = 0;
    let mut breakchar_len: size_t = 1 as size_t;
    let mut alloced: size_t = 0;
    let mut current: zend_long = 0 as zend_long;
    let mut laststart: zend_long = 0 as zend_long;
    let mut lastspace: zend_long = 0 as zend_long;
    let mut linelength: zend_long = 75 as zend_long;
    let mut docut: bool = 0 as ::core::ffi::c_int != 0;
    let mut newtext: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 7370318721998929769;
            } else {
                current_block_129 = 18317007320854588510;
            }
        } else {
            current_block_129 = 18317007320854588510;
        }
        match current_block_129 {
            7370318721998929769 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut text, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 7370318721998929769;
                        } else {
                            current_block_129 = 10095721787123848864;
                        }
                    } else {
                        current_block_129 = 10095721787123848864;
                    }
                    match current_block_129 {
                        7370318721998929769 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut linelength,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 7370318721998929769;
                                    } else {
                                        current_block_129 = 17485376261910781866;
                                    }
                                } else {
                                    current_block_129 = 17485376261910781866;
                                }
                                match current_block_129 {
                                    7370318721998929769 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut breakchar,
                                            &raw mut breakchar_len,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 7370318721998929769;
                                                } else {
                                                    current_block_129 = 2432552683059077439;
                                                }
                                            } else {
                                                current_block_129 = 2432552683059077439;
                                            }
                                            match current_block_129 {
                                                7370318721998929769 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_bool(
                                                        _arg,
                                                        &raw mut docut,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_BOOL_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_BOOL as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*text).len == 0 as size_t {
        let mut __z_3: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_3).value.str_0 = __s as *mut zend_string;
        (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    if breakchar_len == 0 as size_t {
        zend_argument_must_not_be_empty_error(3 as uint32_t);
        return;
    }
    if linelength == 0 as zend_long && docut as ::core::ffi::c_int != 0 {
        zend_argument_value_error(
            4 as uint32_t,
            b"cannot be true when argument #2 ($width) is 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if breakchar_len == 1 as size_t && !docut {
        newtext = zend_string_finit(
            &raw mut (*text).val as *mut ::core::ffi::c_char,
            (*text).len,
            0 as ::core::ffi::c_int != 0,
            true_0 != 0,
        ) as *mut zend_string;
        if newtext.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
        lastspace = 0 as zend_long;
        laststart = lastspace;
        current = 0 as zend_long;
        while current < (*text).len as zend_long {
            if *(&raw mut (*text).val as *mut ::core::ffi::c_char).offset(current as isize)
                as ::core::ffi::c_int
                == *breakchar.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            {
                lastspace = current + 1 as zend_long;
                laststart = lastspace;
            } else if *(&raw mut (*text).val as *mut ::core::ffi::c_char).offset(current as isize)
                as ::core::ffi::c_int
                == ' ' as i32
            {
                if current - laststart >= linelength {
                    *(&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                        .offset(current as isize) =
                        *breakchar.offset(0 as ::core::ffi::c_int as isize);
                    laststart = current + 1 as zend_long;
                }
                lastspace = current;
            } else if current - laststart >= linelength && laststart != lastspace {
                *(&raw mut (*newtext).val as *mut ::core::ffi::c_char).offset(lastspace as isize) =
                    *breakchar.offset(0 as ::core::ffi::c_int as isize);
                laststart = lastspace + 1 as zend_long;
            }
            current += 1;
        }
        let mut __z_4: *mut zval = return_value;
        let mut __s_0: *mut zend_string = newtext;
        (*__z_4).value.str_0 = __s_0 as *mut zend_string;
        (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        if linelength > 0 as zend_long {
            chk = (*text)
                .len
                .wrapping_div(linelength as size_t)
                .wrapping_add(1 as size_t);
            newtext = zend_string_safe_falloc(
                chk,
                breakchar_len,
                (*text).len,
                0 as ::core::ffi::c_int != 0,
                true_0 != 0,
            ) as *mut zend_string;
            if newtext.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return;
            }
            alloced = (*text)
                .len
                .wrapping_add(chk.wrapping_mul(breakchar_len))
                .wrapping_add(1 as size_t);
        } else {
            chk = (*text).len;
            alloced = (*text)
                .len
                .wrapping_mul(breakchar_len.wrapping_add(1 as size_t))
                .wrapping_add(1 as size_t);
            newtext = zend_string_safe_falloc(
                (*text).len,
                breakchar_len.wrapping_add(1 as size_t),
                0 as size_t,
                0 as ::core::ffi::c_int != 0,
                true_0 != 0,
            ) as *mut zend_string;
            if newtext.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return;
            }
        }
        newtextlen = 0 as size_t;
        lastspace = 0 as zend_long;
        laststart = lastspace;
        current = 0 as zend_long;
        while current < (*text).len as zend_long {
            if chk == 0 as size_t {
                alloced = alloced.wrapping_add(
                    (*text)
                        .len
                        .wrapping_sub(current as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_div(linelength as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_mul(breakchar_len)
                        .wrapping_add(1 as size_t),
                );
                newtext = zend_string_fextend(
                    newtext as *mut zend_string,
                    alloced,
                    0 as ::core::ffi::c_int != 0,
                    true_0 != 0,
                ) as *mut zend_string;
                if newtext.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return;
                }
                chk = (*text)
                    .len
                    .wrapping_sub(current as size_t)
                    .wrapping_div(linelength as size_t)
                    .wrapping_add(1 as size_t);
            }
            if *(&raw mut (*text).val as *mut ::core::ffi::c_char).offset(current as isize)
                as ::core::ffi::c_int
                == *breakchar.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                && (current as size_t).wrapping_add(breakchar_len) <= (*text).len
                && strncmp(
                    (&raw mut (*text).val as *mut ::core::ffi::c_char).offset(current as isize),
                    breakchar,
                    breakchar_len,
                ) == 0
            {
                memcpy(
                    (&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                        .offset(newtextlen as isize)
                        as *mut ::core::ffi::c_void,
                    (&raw mut (*text).val as *mut ::core::ffi::c_char).offset(laststart as isize)
                        as *const ::core::ffi::c_void,
                    ((current - laststart) as size_t).wrapping_add(breakchar_len),
                );
                newtextlen = newtextlen
                    .wrapping_add(((current - laststart) as size_t).wrapping_add(breakchar_len));
                current = (current as size_t).wrapping_add(breakchar_len.wrapping_sub(1 as size_t))
                    as zend_long as zend_long;
                lastspace = current + 1 as zend_long;
                laststart = lastspace;
                chk = chk.wrapping_sub(1);
            } else if *(&raw mut (*text).val as *mut ::core::ffi::c_char).offset(current as isize)
                as ::core::ffi::c_int
                == ' ' as i32
            {
                if current - laststart >= linelength {
                    memcpy(
                        (&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                            .offset(newtextlen as isize)
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*text).val as *mut ::core::ffi::c_char)
                            .offset(laststart as isize)
                            as *const ::core::ffi::c_void,
                        (current - laststart) as size_t,
                    );
                    newtextlen = newtextlen.wrapping_add((current - laststart) as size_t);
                    memcpy(
                        (&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                            .offset(newtextlen as isize)
                            as *mut ::core::ffi::c_void,
                        breakchar as *const ::core::ffi::c_void,
                        breakchar_len,
                    );
                    newtextlen = newtextlen.wrapping_add(breakchar_len);
                    laststart = current + 1 as zend_long;
                    chk = chk.wrapping_sub(1);
                }
                lastspace = current;
            } else if current - laststart >= linelength
                && docut as ::core::ffi::c_int != 0
                && laststart >= lastspace
            {
                memcpy(
                    (&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                        .offset(newtextlen as isize)
                        as *mut ::core::ffi::c_void,
                    (&raw mut (*text).val as *mut ::core::ffi::c_char).offset(laststart as isize)
                        as *const ::core::ffi::c_void,
                    (current - laststart) as size_t,
                );
                newtextlen = newtextlen.wrapping_add((current - laststart) as size_t);
                memcpy(
                    (&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                        .offset(newtextlen as isize)
                        as *mut ::core::ffi::c_void,
                    breakchar as *const ::core::ffi::c_void,
                    breakchar_len,
                );
                newtextlen = newtextlen.wrapping_add(breakchar_len);
                lastspace = current;
                laststart = lastspace;
                chk = chk.wrapping_sub(1);
            } else if current - laststart >= linelength && laststart < lastspace {
                memcpy(
                    (&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                        .offset(newtextlen as isize)
                        as *mut ::core::ffi::c_void,
                    (&raw mut (*text).val as *mut ::core::ffi::c_char).offset(laststart as isize)
                        as *const ::core::ffi::c_void,
                    (lastspace - laststart) as size_t,
                );
                newtextlen = newtextlen.wrapping_add((lastspace - laststart) as size_t);
                memcpy(
                    (&raw mut (*newtext).val as *mut ::core::ffi::c_char)
                        .offset(newtextlen as isize)
                        as *mut ::core::ffi::c_void,
                    breakchar as *const ::core::ffi::c_void,
                    breakchar_len,
                );
                newtextlen = newtextlen.wrapping_add(breakchar_len);
                lastspace = lastspace + 1 as zend_long;
                laststart = lastspace;
                chk = chk.wrapping_sub(1);
            }
            current += 1;
        }
        if laststart != current {
            memcpy(
                (&raw mut (*newtext).val as *mut ::core::ffi::c_char).offset(newtextlen as isize)
                    as *mut ::core::ffi::c_void,
                (&raw mut (*text).val as *mut ::core::ffi::c_char).offset(laststart as isize)
                    as *const ::core::ffi::c_void,
                (current - laststart) as size_t,
            );
            newtextlen = newtextlen.wrapping_add((current - laststart) as size_t);
        }
        *(&raw mut (*newtext).val as *mut ::core::ffi::c_char).offset(newtextlen as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        newtext = zend_string_ftruncate(
            newtext as *mut zend_string,
            newtextlen,
            0 as ::core::ffi::c_int != 0,
            true_0 != 0,
        ) as *mut zend_string;
        if newtext.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
        let mut __z_5: *mut zval = return_value;
        let mut __s_1: *mut zend_string = newtext;
        (*__z_5).value.str_0 = __s_1 as *mut zend_string;
        (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_explode(
    mut delim: *const zend_string,
    mut str: *mut zend_string,
    mut return_value: *mut zval,
    mut limit: zend_long,
) {
    let mut p1: *const ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
    let mut endp: *const ::core::ffi::c_char =
        (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize);
    let mut p2: *const ::core::ffi::c_char = zend_memnstr(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        &raw const (*delim).val as *const ::core::ffi::c_char,
        (*delim).len,
        endp,
    );
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if p2.is_null() {
        let mut __z: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_hash_next_index_insert_new((*return_value).value.arr as *mut HashTable, &raw mut tmp);
    } else {
        zend_hash_real_init_packed((*return_value).value.arr as *mut HashTable);
        let mut __fill_ht: *mut HashTable = (*return_value).value.arr as *mut HashTable;
        let mut __fill_val: *mut zval = (*__fill_ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__fill_ht).nNumUsed as isize);
        let mut __fill_idx: uint32_t = (*__fill_ht).nNumUsed;
        loop {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*__fill_ht).nNumOfElements = (*__fill_ht)
                    .nNumOfElements
                    .wrapping_add(__fill_idx.wrapping_sub((*__fill_ht).nNumUsed));
                (*__fill_ht).nNumUsed = __fill_idx;
                (*__fill_ht).nNextFreeElement = __fill_idx as zend_long;
                (*__fill_ht).nInternalPointer = 0 as uint32_t;
                return;
            }
            if (__fill_idx >= (*__fill_ht).nTableSize) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*__fill_ht).nNumOfElements = (*__fill_ht)
                    .nNumOfElements
                    .wrapping_add(__fill_idx.wrapping_sub((*__fill_ht).nNumUsed));
                (*__fill_ht).nNumUsed = __fill_idx;
                (*__fill_ht).nNextFreeElement = __fill_idx as zend_long;
                zend_hash_packed_grow(__fill_ht);
                __fill_val = (*__fill_ht)
                    .c2rust_unnamed
                    .arPacked
                    .offset(__fill_idx as isize) as *mut zval;
            }
            let mut __z_0: *mut zval = __fill_val;
            let mut __s_0: *mut zend_string =
                zend_string_init_fast(p1, p2.offset_from(p1) as ::core::ffi::c_long as size_t)
                    as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info =
                (if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            __fill_val = __fill_val.offset(1);
            __fill_idx = __fill_idx.wrapping_add(1);
            p1 = p2.offset((*delim).len as isize);
            p2 = zend_memnstr(
                p1,
                &raw const (*delim).val as *const ::core::ffi::c_char,
                (*delim).len,
                endp,
            );
            if !(!p2.is_null() && {
                limit -= 1;
                limit > 1 as zend_long
            }) {
                break;
            }
        }
        if p1 <= endp {
            if (__fill_idx >= (*__fill_ht).nTableSize) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*__fill_ht).nNumOfElements = (*__fill_ht)
                    .nNumOfElements
                    .wrapping_add(__fill_idx.wrapping_sub((*__fill_ht).nNumUsed));
                (*__fill_ht).nNumUsed = __fill_idx;
                (*__fill_ht).nNextFreeElement = __fill_idx as zend_long;
                zend_hash_packed_grow(__fill_ht);
                __fill_val = (*__fill_ht)
                    .c2rust_unnamed
                    .arPacked
                    .offset(__fill_idx as isize) as *mut zval;
            }
            let mut __z_1: *mut zval = __fill_val;
            let mut __s_1: *mut zend_string =
                zend_string_init_fast(p1, endp.offset_from(p1) as ::core::ffi::c_long as size_t)
                    as *mut zend_string;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info =
                (if zval_gc_flags((*__s_1).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            __fill_val = __fill_val.offset(1);
            __fill_idx = __fill_idx.wrapping_add(1);
        }
        (*__fill_ht).nNumOfElements = (*__fill_ht)
            .nNumOfElements
            .wrapping_add(__fill_idx.wrapping_sub((*__fill_ht).nNumUsed));
        (*__fill_ht).nNumUsed = __fill_idx;
        (*__fill_ht).nNextFreeElement = __fill_idx as zend_long;
        (*__fill_ht).nInternalPointer = 0 as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_explode_negative_limit(
    mut delim: *const zend_string,
    mut str: *mut zend_string,
    mut return_value: *mut zval,
    mut limit: zend_long,
) {
    let mut p1: *const ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
    let mut endp: *const ::core::ffi::c_char =
        (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize);
    let mut p2: *const ::core::ffi::c_char = zend_memnstr(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        &raw const (*delim).val as *const ::core::ffi::c_char,
        (*delim).len,
        endp,
    );
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if !p2.is_null() {
        let mut allocated: size_t = EXPLODE_ALLOC_STEP as size_t;
        let mut found: size_t = 0 as size_t;
        let mut i: zend_long = 0;
        let mut to_return: zend_long = 0;
        let mut positions: *mut *const ::core::ffi::c_char = (if 0 != 0 {
            if allocated.wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 8 as size_t
            {
                _emalloc_8()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 16 as size_t
            {
                _emalloc_16()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 24 as size_t
            {
                _emalloc_24()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 32 as size_t
            {
                _emalloc_32()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 40 as size_t
            {
                _emalloc_40()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 48 as size_t
            {
                _emalloc_48()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 56 as size_t
            {
                _emalloc_56()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 64 as size_t
            {
                _emalloc_64()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 80 as size_t
            {
                _emalloc_80()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 96 as size_t
            {
                _emalloc_96()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 112 as size_t
            {
                _emalloc_112()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 128 as size_t
            {
                _emalloc_128()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 160 as size_t
            {
                _emalloc_160()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 192 as size_t
            {
                _emalloc_192()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 224 as size_t
            {
                _emalloc_224()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 256 as size_t
            {
                _emalloc_256()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 320 as size_t
            {
                _emalloc_320()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 384 as size_t
            {
                _emalloc_384()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 448 as size_t
            {
                _emalloc_448()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 512 as size_t
            {
                _emalloc_512()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 640 as size_t
            {
                _emalloc_640()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 768 as size_t
            {
                _emalloc_768()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 896 as size_t
            {
                _emalloc_896()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if allocated
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    allocated
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
                )
            } else {
                _emalloc_huge(
                    allocated
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
                )
            }
        } else {
            _emalloc(
                allocated
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
            )
        })
            as *mut *const ::core::ffi::c_char;
        let fresh66 = found;
        found = found.wrapping_add(1);
        let ref mut fresh67 = *positions.offset(fresh66 as isize);
        *fresh67 = p1;
        loop {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                _efree(positions as *mut ::core::ffi::c_void);
                return;
            }
            if found >= allocated {
                allocated = found.wrapping_add(EXPLODE_ALLOC_STEP as size_t);
                positions = _erealloc(
                    positions as *mut ::core::ffi::c_void,
                    allocated
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
                ) as *mut *const ::core::ffi::c_char;
            }
            p1 = p2.offset((*delim).len as isize);
            let fresh68 = found;
            found = found.wrapping_add(1);
            let ref mut fresh69 = *positions.offset(fresh68 as isize);
            *fresh69 = p1;
            p2 = zend_memnstr(
                p1,
                &raw const (*delim).val as *const ::core::ffi::c_char,
                (*delim).len,
                endp,
            );
            if p2.is_null() {
                break;
            }
        }
        to_return = (limit as size_t).wrapping_add(found) as zend_long;
        i = 0 as zend_long;
        while i < to_return {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                break;
            }
            let mut __z: *mut zval = &raw mut tmp;
            let mut __s: *mut zend_string = zend_string_init(
                *positions.offset(i as isize),
                (*positions.offset((i + 1 as zend_long) as isize))
                    .offset(-((*delim).len as isize))
                    .offset_from(*positions.offset(i as isize))
                    as ::core::ffi::c_long as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            zend_hash_next_index_insert_new(
                (*return_value).value.arr as *mut HashTable,
                &raw mut tmp,
            );
            i += 1;
        }
        _efree(positions as *mut ::core::ffi::c_void);
    }
}
pub const EXPLODE_ALLOC_STEP: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zif_explode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut delim: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut limit: zend_long = ZEND_LONG_MAX as zend_long;
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 17372050596571538954;
            } else {
                current_block_100 = 26972500619410423;
            }
        } else {
            current_block_100 = 26972500619410423;
        }
        match current_block_100 {
            17372050596571538954 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut delim, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 17372050596571538954;
                        } else {
                            current_block_100 = 16738040538446813684;
                        }
                    } else {
                        current_block_100 = 16738040538446813684;
                    }
                    match current_block_100 {
                        17372050596571538954 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut str,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 17372050596571538954;
                                    } else {
                                        current_block_100 = 479107131381816815;
                                    }
                                } else {
                                    current_block_100 = 479107131381816815;
                                }
                                match current_block_100 {
                                    17372050596571538954 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut limit,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*delim).len == 0 as size_t {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    let mut __arr_2: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    if (*str).len == 0 as size_t {
        if limit >= 0 as zend_long {
            let mut __z_3: *mut zval = &raw mut tmp;
            let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_3).value.str_0 = __s as *mut zend_string;
            (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            zend_hash_index_add_new(
                (*return_value).value.arr as *mut HashTable,
                0 as zend_ulong,
                &raw mut tmp,
            );
        }
        return;
    }
    if limit > 1 as zend_long {
        php_explode(delim, str, return_value, limit);
    } else if limit < 0 as zend_long {
        php_explode_negative_limit(delim, str, return_value, limit);
    } else {
        let mut __z_4: *mut zval = &raw mut tmp;
        let mut __s_0: *mut zend_string = str;
        (*__z_4).value.str_0 = __s_0 as *mut zend_string;
        if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_4).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_hash_index_add_new(
            (*return_value).value.arr as *mut HashTable,
            0 as zend_ulong,
            &raw mut tmp,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_implode(
    mut glue: *const zend_string,
    mut pieces: *mut HashTable,
    mut return_value: *mut zval,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut numelems: uint32_t = 0;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut cptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: size_t = 0 as size_t;
    let mut strings: *mut C2RustUnnamed_16 = ::core::ptr::null_mut::<C2RustUnnamed_16>();
    let mut ptr: *mut C2RustUnnamed_16 = ::core::ptr::null_mut::<C2RustUnnamed_16>();
    let mut use_heap: bool = false;
    numelems = zend_hash_num_elements(pieces);
    if numelems == 0 as uint32_t {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    } else if numelems == 1 as uint32_t {
        let mut __ht: *const HashTable = pieces;
        let mut _count: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
        while _count > 0 as uint32_t {
            if (zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                _count = _count.wrapping_sub(1);
            } else {
                tmp = _z;
                let mut __z_0: *mut zval = return_value;
                let mut __s_0: *mut zend_string = zval_get_string(tmp as *mut zval);
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info =
                    (if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                return;
            }
        }
    }
    use_heap = ((::core::mem::size_of::<C2RustUnnamed_16>() as usize)
        .wrapping_mul(numelems as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    strings = (if use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (::core::mem::size_of::<C2RustUnnamed_16>() as usize).wrapping_mul(numelems as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<C2RustUnnamed_16>() as usize)
                .wrapping_mul(numelems as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<C2RustUnnamed_16>() as size_t)
                        .wrapping_mul(numelems as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<C2RustUnnamed_16>() as size_t)
                        .wrapping_mul(numelems as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<C2RustUnnamed_16>() as size_t)
                    .wrapping_mul(numelems as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<C2RustUnnamed_16>() as usize).wrapping_mul(numelems as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut C2RustUnnamed_16;
    ptr = strings;
    let mut flags: uint32_t =
        zval_gc_flags((*glue).gc.u.type_info) & ZSTR_COPYABLE_CONCAT_PROPERTIES as uint32_t;
    zend_gc_try_addref(&raw mut (*pieces).gc);
    let mut __ht_0: *const HashTable = pieces;
    let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
    while _count_0 > 0 as uint32_t {
        if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            tmp = _z_0;
            if (zval_get_type(tmp) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*ptr).str_0 = (*tmp).value.str_0 as *mut zend_string;
                len = len.wrapping_add((*(*ptr).str_0).len);
                (*ptr).lval = 0 as zend_long;
                flags &= zval_gc_flags((*(*ptr).str_0).gc.u.type_info)
                    & ZSTR_COPYABLE_CONCAT_PROPERTIES as uint32_t;
                ptr = ptr.offset(1);
            } else if (zval_get_type(tmp) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut val: zend_long = (*tmp).value.lval;
                (*ptr).str_0 = ::core::ptr::null_mut::<zend_string>();
                (*ptr).lval = val;
                ptr = ptr.offset(1);
                if val <= 0 as zend_long {
                    len = len.wrapping_add(1);
                }
                while val != 0 {
                    val /= 10 as zend_long;
                    len = len.wrapping_add(1);
                }
            } else {
                (*ptr).str_0 = zval_get_string_func(tmp as *mut zval);
                len = len.wrapping_add((*(*ptr).str_0).len);
                (*ptr).lval = 1 as zend_long;
                flags &= zval_gc_flags((*(*ptr).str_0).gc.u.type_info)
                    & ZSTR_COPYABLE_CONCAT_PROPERTIES as uint32_t;
                ptr = ptr.offset(1);
            }
        }
        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize) as *mut zval;
        _count_0 = _count_0.wrapping_sub(1);
    }
    str = zend_string_safe_falloc(
        numelems.wrapping_sub(1 as uint32_t) as size_t,
        (*glue).len,
        len,
        0 as ::core::ffi::c_int != 0,
        true_0 != 0,
    ) as *mut zend_string;
    if str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        while ptr > strings {
            ptr = ptr.offset(-1);
            if !(*ptr).str_0.is_null() && (*ptr).lval != 0 {
                zend_string_release_ex(
                    (*ptr).str_0 as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        }
        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(strings as *mut ::core::ffi::c_void);
        }
        return;
    }
    (*str).gc.u.type_info |= flags << GC_FLAGS_SHIFT;
    cptr = (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize);
    *cptr = 0 as ::core::ffi::c_char;
    loop {
        ptr = ptr.offset(-1);
        if !(*ptr).str_0.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            cptr = cptr.offset(-((*(*ptr).str_0).len as isize));
            memcpy(
                cptr as *mut ::core::ffi::c_void,
                &raw mut (*(*ptr).str_0).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*(*ptr).str_0).len,
            );
            if (*ptr).lval != 0 {
                zend_string_release_ex(
                    (*ptr).str_0 as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        } else {
            let mut oldPtr: *mut ::core::ffi::c_char = cptr;
            let mut oldVal: ::core::ffi::c_char = *cptr;
            cptr = zend_print_long_to_buf(cptr, (*ptr).lval);
            *oldPtr = oldVal;
        }
        if ptr == strings {
            break;
        }
        cptr = cptr.offset(-((*glue).len as isize));
        if (*glue).len == 1 as size_t {
            *cptr = *(&raw const (*glue).val as *const ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize);
        } else {
            memcpy(
                cptr as *mut ::core::ffi::c_void,
                &raw const (*glue).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                (*glue).len,
            );
        }
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(strings as *mut ::core::ffi::c_void);
    }
    let mut _p: *mut zend_refcounted_h = &raw mut (*pieces).gc;
    if (*_p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        if zend_gc_delref(_p) == 0 as uint32_t {
            rc_dtor_func(_p as *mut zend_refcounted);
        } else {
            gc_check_possible_root_no_ref(_p as *mut zend_refcounted);
        }
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s_1: *mut zend_string = str;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_implode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arg1_array: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut pieces: *mut zend_array = ::core::ptr::null_mut::<zend_array>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 919954187481050311;
            } else {
                current_block_72 = 26972500619410423;
            }
        } else {
            current_block_72 = 26972500619410423;
        }
        match current_block_72 {
            919954187481050311 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut arg1_array,
                    &raw mut arg1_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_72 = 919954187481050311;
                        } else {
                            current_block_72 = 1423531122933789233;
                        }
                    } else {
                        current_block_72 = 1423531122933789233;
                    }
                    match current_block_72 {
                        919954187481050311 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht(
                                _arg,
                                &raw mut pieces,
                                1 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if pieces.is_null() {
        if arg1_array.is_null() {
            zend_type_error(
                b"%s(): If argument #1 ($separator) is of type string, argument #2 ($array) must be of type array, null given\0"
                    as *const u8 as *const ::core::ffi::c_char,
                get_active_function_name(),
            );
            return;
        }
        arg1_str = zend_empty_string as *mut zend_string;
        pieces = arg1_array as *mut zend_array;
    } else if arg1_str.is_null() {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type string, array given\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    php_implode(arg1_str, pieces as *mut HashTable, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_implode_1(mut return_value: *mut zval, mut arg1: *mut zval) {
    let mut pieces: *mut zval = ::core::ptr::null_mut::<zval>();
    if !zend_parse_arg_array(arg1, &raw mut pieces, false_0 != 0, false_0 != 0) {
        zend_type_error(
            b"%s(): If argument #1 ($separator) is of type string, argument #2 ($array) must be of type array, null given\0"
                as *const u8 as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
    } else {
        let mut str: *mut zend_string = zend_empty_string as *mut zend_string;
        php_implode(str, (*pieces).value.arr as *mut HashTable, return_value);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zflf_implode_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pieces: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 12039483399334584727;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 14576567515993809846;
        } else {
            current_block = 12039483399334584727;
        }
    }
    match current_block {
        12039483399334584727 => {
            if !zend_parse_arg_array(arg2, &raw mut pieces, true_0 != 0, false_0 != 0) {
                zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_ARRAY_OR_NULL, arg2);
            } else if pieces.is_null() {
                zend_type_error(
                    b"%s(): If argument #1 ($separator) is of type string, argument #2 ($array) must be of type array, null given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    get_active_function_name(),
                );
            } else {
                php_implode(str, (*pieces).value.arr as *mut HashTable, return_value);
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_strtok(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tok: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut token_end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pe: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut skipped: size_t = 0 as size_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 17441561948628420366;
            } else {
                current_block_71 = 15089075282327824602;
            }
        } else {
            current_block_71 = 15089075282327824602;
        }
        match current_block_71 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17441561948628420366;
                        } else {
                            current_block_71 = 11793792312832361944;
                        }
                    } else {
                        current_block_71 = 11793792312832361944;
                    }
                    match current_block_71 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut tok,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if tok.is_null() {
        tok = str;
    } else {
        if !basic_globals.strtok_string.is_null() {
            zend_string_release(basic_globals.strtok_string as *mut zend_string);
        }
        basic_globals.strtok_string = zend_string_copy(str as *mut zend_string) as *mut zend_string;
        basic_globals.strtok_last = &raw mut (*str).val as *mut ::core::ffi::c_char;
        basic_globals.strtok_len = (*str).len;
    }
    if basic_globals.strtok_string.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Both arguments must be provided when starting tokenization\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    p = basic_globals.strtok_last;
    pe = (&raw mut (*basic_globals.strtok_string).val as *mut ::core::ffi::c_char)
        .offset(basic_globals.strtok_len as isize);
    if p >= pe {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    token = &raw mut (*tok).val as *mut ::core::ffi::c_char;
    token_end = token.offset((*tok).len as isize);
    while token < token_end {
        let fresh70 = token;
        token = token.offset(1);
        basic_globals.strtok_table[*fresh70 as ::core::ffi::c_uchar as usize] =
            1 as ::core::ffi::c_char;
    }
    loop {
        if !(basic_globals.strtok_table[*p as ::core::ffi::c_uchar as usize] != 0) {
            current_block = 5404178929002277151;
            break;
        }
        p = p.offset(1);
        if p >= pe {
            current_block = 17387955714588048483;
            break;
        }
        skipped = skipped.wrapping_add(1);
    }
    loop {
        match current_block {
            5404178929002277151 => {
                p = p.offset(1);
                if p < pe {
                    if basic_globals.strtok_table[*p as ::core::ffi::c_uchar as usize] != 0 {
                        current_block = 15459195849425531546;
                        break;
                    } else {
                        current_block = 5404178929002277151;
                    }
                } else if p.offset_from(basic_globals.strtok_last) as ::core::ffi::c_long != 0 {
                    current_block = 15459195849425531546;
                    break;
                } else {
                    current_block = 17387955714588048483;
                }
            }
            _ => {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                zend_string_release(basic_globals.strtok_string as *mut zend_string);
                basic_globals.strtok_string = ::core::ptr::null_mut::<zend_string>();
                current_block = 3567897568976182940;
                break;
            }
        }
    }
    match current_block {
        15459195849425531546 => {
            let mut __z_1: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                basic_globals.strtok_last.offset(skipped as isize),
                (p.offset_from(basic_globals.strtok_last) as ::core::ffi::c_long as size_t)
                    .wrapping_sub(skipped),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            basic_globals.strtok_last = p.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => {}
    }
    token = &raw mut (*tok).val as *mut ::core::ffi::c_char;
    while token < token_end {
        let fresh71 = token;
        token = token.offset(1);
        basic_globals.strtok_table[*fresh71 as ::core::ffi::c_uchar as usize] =
            0 as ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_strtoupper(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut arg, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_toupper(arg);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strtolower(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_tolower(str);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_increment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*str).len == 0 as size_t {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if !zend_string_only_has_ascii_alphanumeric(str) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be composed only of alphanumeric ASCII characters\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut incremented: *mut zend_string = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        false_0 != 0,
    ) as *mut zend_string;
    let mut position: size_t = (*str).len.wrapping_sub(1 as size_t);
    let mut carry: bool = false_0 != 0;
    loop {
        let mut c: ::core::ffi::c_char =
            *(&raw mut (*incremented).val as *mut ::core::ffi::c_char).offset(position as isize);
        if (c as ::core::ffi::c_int != 'z' as i32
            && c as ::core::ffi::c_int != 'Z' as i32
            && c as ::core::ffi::c_int != '9' as i32) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            carry = false_0 != 0;
            let ref mut fresh72 = *(&raw mut (*incremented).val as *mut ::core::ffi::c_char)
                .offset(position as isize);
            *fresh72 += 1;
        } else {
            carry = true_0 != 0;
            if c as ::core::ffi::c_int == '9' as i32 {
                *(&raw mut (*incremented).val as *mut ::core::ffi::c_char)
                    .offset(position as isize) = '0' as i32 as ::core::ffi::c_char;
            } else {
                let ref mut fresh73 = *(&raw mut (*incremented).val as *mut ::core::ffi::c_char)
                    .offset(position as isize);
                *fresh73 = (*fresh73 as ::core::ffi::c_int - 25 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            }
        }
        if !(carry as ::core::ffi::c_int != 0 && {
            let fresh74 = position;
            position = position.wrapping_sub(1);
            fresh74 > 0 as size_t
        }) {
            break;
        }
    }
    if carry as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut tmp: *mut zend_string = zend_string_alloc(
            (*incremented).len.wrapping_add(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            (&raw mut (*tmp).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            &raw mut (*incremented).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*incremented).len,
        );
        *(&raw mut (*tmp).val as *mut ::core::ffi::c_char)
            .offset((*incremented).len.wrapping_add(1 as size_t) as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        match *(&raw mut (*incremented).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        {
            48 => {
                *(&raw mut (*tmp).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) = '1' as i32 as ::core::ffi::c_char;
            }
            _ => {
                *(&raw mut (*tmp).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) = *(&raw mut (*incremented).val
                    as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize);
            }
        }
        zend_string_efree(incremented as *mut zend_string);
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = tmp;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s_0: *mut zend_string = incremented;
    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_decrement(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*str).len == 0 as size_t {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if !zend_string_only_has_ascii_alphanumeric(str) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be composed only of alphanumeric ASCII characters\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*str).len >= 1 as size_t
        && *(&raw mut (*str).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"\"%s\" is out of decrement range\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*str).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    let mut decremented: *mut zend_string = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        false_0 != 0,
    ) as *mut zend_string;
    let mut position: size_t = (*str).len.wrapping_sub(1 as size_t);
    let mut carry: bool = false_0 != 0;
    loop {
        let mut c: ::core::ffi::c_char =
            *(&raw mut (*decremented).val as *mut ::core::ffi::c_char).offset(position as isize);
        if (c as ::core::ffi::c_int != 'a' as i32
            && c as ::core::ffi::c_int != 'A' as i32
            && c as ::core::ffi::c_int != '0' as i32) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            carry = false_0 != 0;
            let ref mut fresh75 = *(&raw mut (*decremented).val as *mut ::core::ffi::c_char)
                .offset(position as isize);
            *fresh75 -= 1;
        } else {
            carry = true_0 != 0;
            if c as ::core::ffi::c_int == '0' as i32 {
                *(&raw mut (*decremented).val as *mut ::core::ffi::c_char)
                    .offset(position as isize) = '9' as i32 as ::core::ffi::c_char;
            } else {
                let ref mut fresh76 = *(&raw mut (*decremented).val as *mut ::core::ffi::c_char)
                    .offset(position as isize);
                *fresh76 = (*fresh76 as ::core::ffi::c_int + 25 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            }
        }
        if !(carry as ::core::ffi::c_int != 0 && {
            let fresh77 = position;
            position = position.wrapping_sub(1);
            fresh77 > 0 as size_t
        }) {
            break;
        }
    }
    if (carry as ::core::ffi::c_int != 0
        || *(&raw mut (*decremented).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32
            && (*decremented).len > 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if (*decremented).len == 1 as size_t {
            zend_string_efree(decremented as *mut zend_string);
            zend_argument_value_error(
                1 as uint32_t,
                b"\"%s\" is out of decrement range\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*str).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        let mut tmp: *mut zend_string = zend_string_alloc(
            (*decremented).len.wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            &raw mut (*tmp).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (&raw mut (*decremented).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            (*decremented).len.wrapping_sub(1 as size_t),
        );
        *(&raw mut (*tmp).val as *mut ::core::ffi::c_char)
            .offset((*decremented).len.wrapping_sub(1 as size_t) as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        zend_string_efree(decremented as *mut zend_string);
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = tmp;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s_0: *mut zend_string = decremented;
    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_basename(
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
    mut suffix: *const ::core::ffi::c_char,
    mut suffix_len: size_t,
) -> *mut zend_string {
    let mut basename_start: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut basename_end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if compiler_globals.ascii_compatible_locale {
        basename_end = s
            .offset(len as isize)
            .offset(-(1 as ::core::ffi::c_int as isize));
        while basename_end >= s && *basename_end as ::core::ffi::c_int == '/' as i32 {
            basename_end = basename_end.offset(-1);
        }
        if basename_end < s {
            return zend_empty_string as *mut zend_string;
        }
        basename_start = basename_end;
        basename_end = basename_end.offset(1);
        while basename_start > s
            && *basename_start.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                != '/' as i32
        {
            basename_start = basename_start.offset(-1);
        }
    } else {
        let mut state: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        basename_start = s;
        basename_end = s;
        while len > 0 as size_t {
            let mut inc_len: ::core::ffi::c_int = if *s as ::core::ffi::c_int == '\0' as i32 {
                1 as ::core::ffi::c_int
            } else {
                mblen(s, len)
            };
            match inc_len {
                0 => {
                    break;
                }
                1 => {
                    if *s as ::core::ffi::c_int == '/' as i32 {
                        if state == 1 as ::core::ffi::c_int {
                            state = 0 as ::core::ffi::c_int;
                            basename_end = s;
                        }
                    } else if state == 0 as ::core::ffi::c_int {
                        basename_start = s;
                        state = 1 as ::core::ffi::c_int;
                    }
                }
                _ => {
                    if inc_len < 0 as ::core::ffi::c_int {
                        inc_len = 1 as ::core::ffi::c_int;
                        ({
                            let mut __x: ::core::ffi::c_int =
                                mblen(::core::ptr::null::<::core::ffi::c_char>(), 0 as size_t)
                                    as ::core::ffi::c_int;
                        });
                    }
                    if state == 0 as ::core::ffi::c_int {
                        basename_start = s;
                        state = 1 as ::core::ffi::c_int;
                    }
                }
            }
            s = s.offset(inc_len as isize);
            len = len.wrapping_sub(inc_len as size_t);
        }
        if state == 1 as ::core::ffi::c_int {
            basename_end = s;
        }
    }
    if !suffix.is_null()
        && suffix_len < basename_end.offset_from(basename_start) as ::core::ffi::c_long as size_t
        && memcmp(
            basename_end.offset(-(suffix_len as isize)) as *const ::core::ffi::c_void,
            suffix as *const ::core::ffi::c_void,
            suffix_len,
        ) == 0 as ::core::ffi::c_int
    {
        basename_end = basename_end.offset(-(suffix_len as isize));
    }
    return zend_string_init(
        basename_start,
        basename_end.offset_from(basename_start) as ::core::ffi::c_long as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zif_basename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut suffix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut string_len: size_t = 0;
    let mut suffix_len: size_t = 0 as size_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 8834769789432328951;
            } else {
                current_block_71 = 13797916685926291137;
            }
        } else {
            current_block_71 = 13797916685926291137;
        }
        match current_block_71 {
            8834769789432328951 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut string,
                    &raw mut string_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 8834769789432328951;
                        } else {
                            current_block_71 = 13460095289871124136;
                        }
                    } else {
                        current_block_71 = 13460095289871124136;
                    }
                    match current_block_71 {
                        8834769789432328951 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut suffix,
                                &raw mut suffix_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s: *mut zend_string = php_basename(string, string_len, suffix, suffix_len);
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_dirname(
    mut path: *mut ::core::ffi::c_char,
    mut len: size_t,
) -> size_t {
    return zend_dirname(path, len);
}
#[inline]
unsafe extern "C" fn _zend_dirname(
    mut return_value: *mut zval,
    mut str: *mut zend_string,
    mut levels: zend_long,
) {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    ret = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    if levels == 1 as zend_long {
        (*ret).len = zend_dirname(&raw mut (*ret).val as *mut ::core::ffi::c_char, (*str).len);
    } else if levels < 1 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 1\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_string_efree(ret as *mut zend_string);
        return;
    } else {
        let mut str_len: size_t = 0;
        loop {
            str_len = (*ret).len;
            (*ret).len = zend_dirname(&raw mut (*ret).val as *mut ::core::ffi::c_char, str_len);
            if !((*ret).len < str_len && {
                levels -= 1;
                levels != 0
            }) {
                break;
            }
        }
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = ret;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_dirname(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut levels: zend_long = 1 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 8834769789432328951;
            } else {
                current_block_71 = 13797916685926291137;
            }
        } else {
            current_block_71 = 13797916685926291137;
        }
        match current_block_71 {
            8834769789432328951 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 8834769789432328951;
                        } else {
                            current_block_71 = 13460095289871124136;
                        }
                    } else {
                        current_block_71 = 13460095289871124136;
                    }
                    match current_block_71 {
                        8834769789432328951 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut levels,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    _zend_dirname(return_value, str, levels);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_dirname_1(mut return_value: *mut zval, mut arg1: *mut zval) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 1516880019820028820;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            _zend_dirname(return_value, str, 1 as zend_long);
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zflf_dirname_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut levels: zend_long = 0;
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 12039483399334584727;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 13918099807211348765;
        } else {
            current_block = 12039483399334584727;
        }
    }
    match current_block {
        12039483399334584727 => {
            if !zend_parse_arg_long_ex(
                arg2,
                &raw mut levels,
                ::core::ptr::null_mut::<bool>(),
                false_0 != 0,
                2 as uint32_t,
                true_0 != 0,
            ) {
                zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_LONG, arg2);
            } else {
                _zend_dirname(return_value, str, levels);
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_pathinfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dirname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut path_len: size_t = 0;
    let mut have_basename: bool = false;
    let mut opt: zend_long = PHP_PATHINFO_ALL as zend_long;
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 17441561948628420366;
            } else {
                current_block_71 = 15089075282327824602;
            }
        } else {
            current_block_71 = 15089075282327824602;
        }
        match current_block_71 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut path,
                    &raw mut path_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17441561948628420366;
                        } else {
                            current_block_71 = 11793792312832361944;
                        }
                    } else {
                        current_block_71 = 11793792312832361944;
                    }
                    match current_block_71 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut opt,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    have_basename = opt & PHP_PATHINFO_BASENAME as zend_long != 0;
    let mut __arr_1: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = &raw mut tmp;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    if opt & PHP_PATHINFO_DIRNAME as zend_long != 0 {
        dirname = _estrndup(path, path_len);
        php_dirname(dirname, path_len);
        if *dirname != 0 {
            add_assoc_string(
                &raw mut tmp,
                b"dirname\0" as *const u8 as *const ::core::ffi::c_char,
                dirname,
            );
        }
        _efree(dirname as *mut ::core::ffi::c_void);
    }
    if have_basename {
        ret = php_basename(
            path,
            path_len,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        add_assoc_str(
            &raw mut tmp,
            b"basename\0" as *const u8 as *const ::core::ffi::c_char,
            zend_string_copy(ret as *mut zend_string) as *mut zend_string,
        );
    }
    if opt & PHP_PATHINFO_EXTENSION as zend_long != 0 {
        let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut idx: ptrdiff_t = 0;
        if !have_basename {
            ret = php_basename(
                path,
                path_len,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
            );
        }
        p = zend_memrchr(
            &raw mut (*ret).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            '.' as i32,
            (*ret).len,
        ) as *const ::core::ffi::c_char;
        if !p.is_null() {
            idx = p.offset_from(&raw mut (*ret).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as ptrdiff_t;
            add_assoc_stringl(
                &raw mut tmp,
                b"extension\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut (*ret).val as *mut ::core::ffi::c_char)
                    .offset(idx as isize)
                    .offset(1 as ::core::ffi::c_int as isize),
                (*ret)
                    .len
                    .wrapping_sub(idx as size_t)
                    .wrapping_sub(1 as size_t),
            );
        }
    }
    if opt & PHP_PATHINFO_FILENAME as zend_long != 0 {
        let mut p_0: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut idx_0: ptrdiff_t = 0;
        if !have_basename && ret.is_null() {
            ret = php_basename(
                path,
                path_len,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
            );
        }
        p_0 = zend_memrchr(
            &raw mut (*ret).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            '.' as i32,
            (*ret).len,
        ) as *const ::core::ffi::c_char;
        idx_0 = if !p_0.is_null() {
            p_0.offset_from(&raw mut (*ret).val as *mut ::core::ffi::c_char) as ptrdiff_t
        } else {
            (*ret).len as ptrdiff_t
        };
        add_assoc_stringl(
            &raw mut tmp,
            b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*ret).val as *mut ::core::ffi::c_char,
            idx_0 as size_t,
        );
    }
    if !ret.is_null() {
        zend_string_release_ex(ret as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if opt == PHP_PATHINFO_ALL as zend_long {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut tmp;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        return;
    } else {
        let mut element: *mut zval = ::core::ptr::null_mut::<zval>();
        element = zend_hash_get_current_data(tmp.value.arr) as *mut zval;
        if !element.is_null() {
            let mut _z3: *mut zval = element;
            if (*_z3).u1.type_info & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                    if (*_z3).u1.type_info & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                        zval_addref_p(_z3 as *mut zval);
                    }
                } else {
                    zval_addref_p(_z3 as *mut zval);
                }
            }
            let mut _z1_0: *mut zval = return_value;
            let mut _z2_0: *const zval = _z3;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        } else {
            let mut __z_2: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_2).value.str_0 = __s as *mut zend_string;
            (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        }
        zval_ptr_dtor(&raw mut tmp);
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_stristr(
    mut s: *const ::core::ffi::c_char,
    mut t: *const ::core::ffi::c_char,
    mut s_len: size_t,
    mut t_len: size_t,
) -> *mut ::core::ffi::c_char {
    return zend_memnistr(s, t, t_len, s.offset(s_len as isize)) as *mut ::core::ffi::c_char;
}
#[path = "byte_span_core.rs"]
mod byte_span_core;

unsafe fn php_strspn_strcspn_common(
    haystack: *const ::core::ffi::c_char,
    characters: *const ::core::ffi::c_char,
    haystack_end: *const ::core::ffi::c_char,
    characters_end: *const ::core::ffi::c_char,
    must_match: bool,
) -> size_t {
    if haystack == haystack_end {
        return 0;
    }

    // SAFETY: each nonempty range is part of one initialized byte buffer.
    // Equal endpoints can describe an empty range without valid storage.
    unsafe {
        let haystack_len = haystack_end.offset_from(haystack) as usize;
        let haystack = ::core::slice::from_raw_parts(haystack.cast::<u8>(), haystack_len);
        let mask = if characters == characters_end {
            &[]
        } else {
            let len = characters_end.offset_from(characters) as usize;
            ::core::slice::from_raw_parts(characters.cast::<u8>(), len)
        };
        byte_span_core::prefix_len(haystack, mask, must_match)
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_strspn(
    mut haystack: *const ::core::ffi::c_char,
    mut characters: *const ::core::ffi::c_char,
    mut haystack_end: *const ::core::ffi::c_char,
    mut characters_end: *const ::core::ffi::c_char,
) -> size_t {
    return php_strspn_strcspn_common(
        haystack,
        characters,
        haystack_end,
        characters_end,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_strcspn(
    mut haystack: *const ::core::ffi::c_char,
    mut characters: *const ::core::ffi::c_char,
    mut haystack_end: *const ::core::ffi::c_char,
    mut characters_end: *const ::core::ffi::c_char,
) -> size_t {
    return php_strspn_strcspn_common(
        haystack,
        characters,
        haystack_end,
        characters_end,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_stristr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut found_offset: size_t = 0;
    let mut part: bool = 0 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 11995618668192240200;
            } else {
                current_block_100 = 12147880666119273379;
            }
        } else {
            current_block_100 = 12147880666119273379;
        }
        match current_block_100 {
            11995618668192240200 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 11995618668192240200;
                        } else {
                            current_block_100 = 14220266465818359136;
                        }
                    } else {
                        current_block_100 = 14220266465818359136;
                    }
                    match current_block_100 {
                        11995618668192240200 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 11995618668192240200;
                                    } else {
                                        current_block_100 = 7318352876044315808;
                                    }
                                } else {
                                    current_block_100 = 7318352876044315808;
                                }
                                match current_block_100 {
                                    11995618668192240200 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_bool(
                                            _arg,
                                            &raw mut part,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    found = php_stristr(
        &raw mut (*haystack).val as *mut ::core::ffi::c_char,
        &raw mut (*needle).val as *mut ::core::ffi::c_char,
        (*haystack).len,
        (*needle).len,
    );
    if found.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    found_offset = found.offset_from(&raw mut (*haystack).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as size_t;
    if part {
        let mut __z_2: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (*haystack).val as *mut ::core::ffi::c_char,
            found_offset,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_2).value.str_0 = __s as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    let mut __z_3: *mut zval = return_value;
    let mut __s_0: *mut zend_string = zend_string_init(
        found,
        (*haystack).len.wrapping_sub(found_offset),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_3).value.str_0 = __s_0 as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
}
#[inline]
unsafe extern "C" fn _zend_strstr(
    mut return_value: *mut zval,
    mut haystack: *mut zend_string,
    mut needle: *mut zend_string,
    mut part: bool,
) {
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut found_offset: zend_long = 0;
    found = zend_memnstr(
        &raw mut (*haystack).val as *mut ::core::ffi::c_char,
        &raw mut (*needle).val as *mut ::core::ffi::c_char,
        (*needle).len,
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset((*haystack).len as isize),
    );
    if found.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    found_offset = found.offset_from(&raw mut (*haystack).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as zend_long;
    if part {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (*haystack).val as *mut ::core::ffi::c_char,
            found_offset as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s_0: *mut zend_string = zend_string_init(
        found,
        (*haystack).len.wrapping_sub(found_offset as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strstr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut part: bool = 0 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 14116432890150942211;
            } else {
                current_block_100 = 13797916685926291137;
            }
        } else {
            current_block_100 = 13797916685926291137;
        }
        match current_block_100 {
            14116432890150942211 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 14116432890150942211;
                        } else {
                            current_block_100 = 1924505913685386279;
                        }
                    } else {
                        current_block_100 = 1924505913685386279;
                    }
                    match current_block_100 {
                        14116432890150942211 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 14116432890150942211;
                                    } else {
                                        current_block_100 = 13723035087248630346;
                                    }
                                } else {
                                    current_block_100 = 13723035087248630346;
                                }
                                match current_block_100 {
                                    14116432890150942211 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_bool(
                                            _arg,
                                            &raw mut part,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    _zend_strstr(return_value, haystack, needle, part);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_strstr_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut haystack_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut needle_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        haystack = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut haystack_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut haystack_tmp;
        if !zend_parse_arg_str_ex(
            arg1,
            &raw mut haystack,
            false_0 != 0,
            1 as uint32_t,
            true_0 != 0,
        ) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 637360645613319444;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                needle = (*arg2).value.str_0 as *mut zend_string;
                current_block = 17281240262373992796;
            } else {
                let mut _z1_0: *mut zval = &raw mut needle_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut needle_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut needle,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 637360645613319444;
                } else {
                    current_block = 17281240262373992796;
                }
            }
            match current_block {
                637360645613319444 => {}
                _ => {
                    _zend_strstr(return_value, haystack, needle, false_0 != 0);
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut haystack_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut needle_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zflf_strstr_3(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
) {
    let mut current_block: u64;
    let mut haystack_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut needle_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut part: bool = false;
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        haystack = (*arg1).value.str_0 as *mut zend_string;
        current_block = 12039483399334584727;
    } else {
        let mut _z1: *mut zval = &raw mut haystack_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut haystack_tmp;
        if !zend_parse_arg_str_ex(
            arg1,
            &raw mut haystack,
            false_0 != 0,
            1 as uint32_t,
            true_0 != 0,
        ) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 2625797184610303869;
        } else {
            current_block = 12039483399334584727;
        }
    }
    match current_block {
        12039483399334584727 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                needle = (*arg2).value.str_0 as *mut zend_string;
                current_block = 5494826135382683477;
            } else {
                let mut _z1_0: *mut zval = &raw mut needle_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut needle_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut needle,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 2625797184610303869;
                } else {
                    current_block = 5494826135382683477;
                }
            }
            match current_block {
                2625797184610303869 => {}
                _ => {
                    if !zend_parse_arg_bool_ex(
                        arg3,
                        &raw mut part,
                        ::core::ptr::null_mut::<bool>(),
                        false_0 != 0,
                        3 as uint32_t,
                        true_0 != 0,
                    ) {
                        zend_wrong_parameter_type_error(3 as uint32_t, Z_EXPECTED_BOOL, arg3);
                    } else {
                        _zend_strstr(return_value, haystack, needle, part);
                    }
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut haystack_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut needle_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_contains(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = (if !zend_memnstr(
        &raw mut (*haystack).val as *mut ::core::ffi::c_char,
        &raw mut (*needle).val as *mut ::core::ffi::c_char,
        (*needle).len,
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset((*haystack).len as isize),
    )
    .is_null()
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zflf_str_contains_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut haystack_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut needle_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        haystack = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut haystack_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut haystack_tmp;
        if !zend_parse_arg_str_ex(
            arg1,
            &raw mut haystack,
            false_0 != 0,
            1 as uint32_t,
            true_0 != 0,
        ) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 16055982119779024046;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                needle = (*arg2).value.str_0 as *mut zend_string;
                current_block = 17281240262373992796;
            } else {
                let mut _z1_0: *mut zval = &raw mut needle_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut needle_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut needle,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 16055982119779024046;
                } else {
                    current_block = 17281240262373992796;
                }
            }
            match current_block {
                16055982119779024046 => {}
                _ => {
                    (*return_value).u1.type_info = (if !zend_memnstr(
                        &raw mut (*haystack).val as *mut ::core::ffi::c_char,
                        &raw mut (*needle).val as *mut ::core::ffi::c_char,
                        (*needle).len,
                        (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                            .offset((*haystack).len as isize),
                    )
                    .is_null()
                    {
                        IS_TRUE
                    } else {
                        IS_FALSE
                    }) as uint32_t;
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut haystack_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut needle_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_starts_with(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info =
        (if zend_string_starts_with(haystack, needle) as ::core::ffi::c_int != 0 {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zflf_str_starts_with_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut haystack_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut needle_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        haystack = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut haystack_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut haystack_tmp;
        if !zend_parse_arg_str_ex(
            arg1,
            &raw mut haystack,
            false_0 != 0,
            1 as uint32_t,
            true_0 != 0,
        ) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 14988203446100952756;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                needle = (*arg2).value.str_0 as *mut zend_string;
                current_block = 17281240262373992796;
            } else {
                let mut _z1_0: *mut zval = &raw mut needle_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut needle_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut needle,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 14988203446100952756;
                } else {
                    current_block = 17281240262373992796;
                }
            }
            match current_block {
                14988203446100952756 => {}
                _ => {
                    (*return_value).u1.type_info =
                        (if zend_string_starts_with(haystack, needle) as ::core::ffi::c_int != 0 {
                            IS_TRUE
                        } else {
                            IS_FALSE
                        }) as uint32_t;
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut haystack_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut needle_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_ends_with(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*needle).len > (*haystack).len {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if memcmp(
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
            .offset((*haystack).len as isize)
            .offset(-((*needle).len as isize)) as *const ::core::ffi::c_void,
        &raw mut (*needle).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*needle).len,
    ) == 0 as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[inline]
unsafe extern "C" fn _zend_strpos(
    mut return_value: *mut zval,
    mut haystack: *mut zend_string,
    mut needle: *mut zend_string,
    mut offset: zend_long,
) {
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if offset < 0 as zend_long {
        offset += (*haystack).len as zend_long;
    }
    if offset < 0 as zend_long || offset as size_t > (*haystack).len {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be contained in argument #1 ($haystack)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    found = zend_memnstr(
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset(offset as isize),
        &raw mut (*needle).val as *mut ::core::ffi::c_char,
        (*needle).len,
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset((*haystack).len as isize),
    ) as *mut ::core::ffi::c_char;
    if found.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = found.offset_from(&raw mut (*haystack).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strpos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 14116432890150942211;
            } else {
                current_block_100 = 13797916685926291137;
            }
        } else {
            current_block_100 = 13797916685926291137;
        }
        match current_block_100 {
            14116432890150942211 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 14116432890150942211;
                        } else {
                            current_block_100 = 1924505913685386279;
                        }
                    } else {
                        current_block_100 = 1924505913685386279;
                    }
                    match current_block_100 {
                        14116432890150942211 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 14116432890150942211;
                                    } else {
                                        current_block_100 = 13723035087248630346;
                                    }
                                } else {
                                    current_block_100 = 13723035087248630346;
                                }
                                match current_block_100 {
                                    14116432890150942211 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut offset,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    _zend_strpos(return_value, haystack, needle, offset);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_strpos_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut haystack_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut needle_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        haystack = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut haystack_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut haystack_tmp;
        if !zend_parse_arg_str_ex(
            arg1,
            &raw mut haystack,
            false_0 != 0,
            1 as uint32_t,
            true_0 != 0,
        ) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 6238227271353945970;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                needle = (*arg2).value.str_0 as *mut zend_string;
                current_block = 17281240262373992796;
            } else {
                let mut _z1_0: *mut zval = &raw mut needle_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut needle_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut needle,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 6238227271353945970;
                } else {
                    current_block = 17281240262373992796;
                }
            }
            match current_block {
                6238227271353945970 => {}
                _ => {
                    _zend_strpos(return_value, haystack, needle, 0 as zend_long);
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut haystack_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut needle_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zflf_strpos_3(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
) {
    let mut current_block: u64;
    let mut haystack_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut needle_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0;
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        haystack = (*arg1).value.str_0 as *mut zend_string;
        current_block = 12039483399334584727;
    } else {
        let mut _z1: *mut zval = &raw mut haystack_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut haystack_tmp;
        if !zend_parse_arg_str_ex(
            arg1,
            &raw mut haystack,
            false_0 != 0,
            1 as uint32_t,
            true_0 != 0,
        ) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 3776450434910594436;
        } else {
            current_block = 12039483399334584727;
        }
    }
    match current_block {
        12039483399334584727 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                needle = (*arg2).value.str_0 as *mut zend_string;
                current_block = 5494826135382683477;
            } else {
                let mut _z1_0: *mut zval = &raw mut needle_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut needle_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut needle,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 3776450434910594436;
                } else {
                    current_block = 5494826135382683477;
                }
            }
            match current_block {
                3776450434910594436 => {}
                _ => {
                    if !zend_parse_arg_long_ex(
                        arg3,
                        &raw mut offset,
                        ::core::ptr::null_mut::<bool>(),
                        false_0 != 0,
                        3 as uint32_t,
                        true_0 != 0,
                    ) {
                        zend_wrong_parameter_type_error(3 as uint32_t, Z_EXPECTED_LONG, arg3);
                    } else {
                        _zend_strpos(return_value, haystack, needle, offset);
                    }
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut haystack_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut needle_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_stripos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 17372050596571538954;
            } else {
                current_block_100 = 26972500619410423;
            }
        } else {
            current_block_100 = 26972500619410423;
        }
        match current_block_100 {
            17372050596571538954 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 17372050596571538954;
                        } else {
                            current_block_100 = 16738040538446813684;
                        }
                    } else {
                        current_block_100 = 16738040538446813684;
                    }
                    match current_block_100 {
                        17372050596571538954 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 17372050596571538954;
                                    } else {
                                        current_block_100 = 479107131381816815;
                                    }
                                } else {
                                    current_block_100 = 479107131381816815;
                                }
                                match current_block_100 {
                                    17372050596571538954 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut offset,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if offset < 0 as zend_long {
        offset += (*haystack).len as zend_long;
    }
    if offset < 0 as zend_long || offset as size_t > (*haystack).len {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be contained in argument #1 ($haystack)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    found = zend_memnistr(
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset(offset as isize),
        &raw mut (*needle).val as *mut ::core::ffi::c_char,
        (*needle).len,
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset((*haystack).len as isize),
    ) as *mut ::core::ffi::c_char;
    if found.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.lval = found.offset_from(&raw mut (*haystack).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strrpos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0 as zend_long;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 11995618668192240200;
            } else {
                current_block_100 = 12147880666119273379;
            }
        } else {
            current_block_100 = 12147880666119273379;
        }
        match current_block_100 {
            11995618668192240200 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 11995618668192240200;
                        } else {
                            current_block_100 = 14220266465818359136;
                        }
                    } else {
                        current_block_100 = 14220266465818359136;
                    }
                    match current_block_100 {
                        11995618668192240200 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 11995618668192240200;
                                    } else {
                                        current_block_100 = 7318352876044315808;
                                    }
                                } else {
                                    current_block_100 = 7318352876044315808;
                                }
                                match current_block_100 {
                                    11995618668192240200 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut offset,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if offset >= 0 as zend_long {
        if offset as size_t > (*haystack).len {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        p = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
            .offset(offset as size_t as isize);
        e = (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset((*haystack).len as isize);
    } else {
        if offset < -(ZEND_LONG_MAX as zend_long) || -offset as size_t > (*haystack).len {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        p = &raw mut (*haystack).val as *mut ::core::ffi::c_char;
        if (-offset as size_t) < (*needle).len {
            e = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                .offset((*haystack).len as isize);
        } else {
            e = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                .offset((*haystack).len as isize)
                .offset(offset as isize)
                .offset((*needle).len as isize);
        }
    }
    found = zend_memnrstr(
        p,
        &raw mut (*needle).val as *mut ::core::ffi::c_char,
        (*needle).len,
        e,
    );
    if found.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.lval = found.offset_from(&raw mut (*haystack).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strripos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0 as zend_long;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut needle_dup: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut haystack_dup: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 6074735043880891984;
            } else {
                current_block_100 = 5601891728916014340;
            }
        } else {
            current_block_100 = 5601891728916014340;
        }
        match current_block_100 {
            6074735043880891984 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 6074735043880891984;
                        } else {
                            current_block_100 = 3689906465960840878;
                        }
                    } else {
                        current_block_100 = 3689906465960840878;
                    }
                    match current_block_100 {
                        6074735043880891984 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 6074735043880891984;
                                    } else {
                                        current_block_100 = 6033931424626438518;
                                    }
                                } else {
                                    current_block_100 = 6033931424626438518;
                                }
                                match current_block_100 {
                                    6074735043880891984 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut offset,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*needle).len == 1 as size_t {
        let mut lowered: ::core::ffi::c_char = 0;
        if offset >= 0 as zend_long {
            if offset as size_t > (*haystack).len {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"must be contained in argument #1 ($haystack)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            p = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                .offset(offset as size_t as isize);
            e = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                .offset((*haystack).len as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
        } else {
            p = &raw mut (*haystack).val as *mut ::core::ffi::c_char;
            if offset < -(ZEND_LONG_MAX as zend_long) || -offset as size_t > (*haystack).len {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"must be contained in argument #1 ($haystack)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            e = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                .offset((*haystack).len.wrapping_add(offset as size_t) as isize);
        }
        lowered = zend_tolower_map
            [*(&raw mut (*needle).val as *mut ::core::ffi::c_char) as ::core::ffi::c_uchar as usize]
            as ::core::ffi::c_char;
        while e >= p {
            if zend_tolower_map[*e as ::core::ffi::c_uchar as usize] as ::core::ffi::c_int
                == lowered as ::core::ffi::c_int
            {
                let mut __z_2: *mut zval = return_value;
                (*__z_2).value.lval = e.offset_from(p) as zend_long
                    + (if offset > 0 as zend_long {
                        offset
                    } else {
                        0 as zend_long
                    });
                (*__z_2).u1.type_info = IS_LONG as uint32_t;
                return;
            }
            e = e.offset(-1);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    haystack_dup = zend_string_tolower(haystack);
    if offset >= 0 as zend_long {
        if offset as size_t > (*haystack).len {
            zend_string_release_ex(
                haystack_dup as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        p = (&raw mut (*haystack_dup).val as *mut ::core::ffi::c_char).offset(offset as isize);
        e = (&raw mut (*haystack_dup).val as *mut ::core::ffi::c_char)
            .offset((*haystack).len as isize);
    } else {
        if offset < -(ZEND_LONG_MAX as zend_long) || -offset as size_t > (*haystack).len {
            zend_string_release_ex(
                haystack_dup as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        p = &raw mut (*haystack_dup).val as *mut ::core::ffi::c_char;
        if (-offset as size_t) < (*needle).len {
            e = (&raw mut (*haystack_dup).val as *mut ::core::ffi::c_char)
                .offset((*haystack).len as isize);
        } else {
            e = (&raw mut (*haystack_dup).val as *mut ::core::ffi::c_char)
                .offset((*haystack).len as isize)
                .offset(offset as isize)
                .offset((*needle).len as isize);
        }
    }
    needle_dup = zend_string_tolower(needle);
    found = zend_memnrstr(
        p,
        &raw mut (*needle_dup).val as *mut ::core::ffi::c_char,
        (*needle_dup).len,
        e,
    ) as *mut ::core::ffi::c_char;
    if !found.is_null() {
        let mut __z_3: *mut zval = return_value;
        (*__z_3).value.lval = found
            .offset_from(&raw mut (*haystack_dup).val as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as zend_long;
        (*__z_3).u1.type_info = IS_LONG as uint32_t;
        zend_string_release_ex(needle_dup as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zend_string_release_ex(
            haystack_dup as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    } else {
        zend_string_release_ex(needle_dup as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zend_string_release_ex(
            haystack_dup as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_strrchr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut found_offset: zend_long = 0;
    let mut part: bool = 0 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 11995618668192240200;
            } else {
                current_block_100 = 12147880666119273379;
            }
        } else {
            current_block_100 = 12147880666119273379;
        }
        match current_block_100 {
            11995618668192240200 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 11995618668192240200;
                        } else {
                            current_block_100 = 14220266465818359136;
                        }
                    } else {
                        current_block_100 = 14220266465818359136;
                    }
                    match current_block_100 {
                        11995618668192240200 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut needle,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 11995618668192240200;
                                    } else {
                                        current_block_100 = 7318352876044315808;
                                    }
                                } else {
                                    current_block_100 = 7318352876044315808;
                                }
                                match current_block_100 {
                                    11995618668192240200 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_bool(
                                            _arg,
                                            &raw mut part,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    found = zend_memrchr(
        &raw mut (*haystack).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        *(&raw mut (*needle).val as *mut ::core::ffi::c_char) as ::core::ffi::c_int,
        (*haystack).len,
    ) as *const ::core::ffi::c_char;
    if found.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    found_offset = found.offset_from(&raw mut (*haystack).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as zend_long;
    if part {
        let mut __z_2: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (*haystack).val as *mut ::core::ffi::c_char,
            found_offset as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_2).value.str_0 = __s as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    let mut __z_3: *mut zval = return_value;
    let mut __s_0: *mut zend_string = zend_string_init(
        found,
        (*haystack).len.wrapping_sub(found_offset as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_3).value.str_0 = __s_0 as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
}
unsafe extern "C" fn php_chunk_split(
    mut src: *const ::core::ffi::c_char,
    mut srclen: size_t,
    mut end: *const ::core::ffi::c_char,
    mut endlen: size_t,
    mut chunklen: size_t,
) -> *mut zend_string {
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut chunks: size_t = 0;
    let mut restlen: size_t = 0;
    let mut dest: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    chunks = srclen.wrapping_div(chunklen);
    restlen = srclen.wrapping_sub(chunks.wrapping_mul(chunklen));
    if restlen != 0 {
        chunks = chunks.wrapping_add(1);
    }
    dest = zend_string_safe_falloc(
        chunks,
        endlen,
        srclen,
        0 as ::core::ffi::c_int != 0,
        true_0 != 0,
    ) as *mut zend_string;
    if dest.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    p = src;
    q = &raw mut (*dest).val as *mut ::core::ffi::c_char;
    while p < src
        .offset(srclen as isize)
        .offset(-(chunklen as isize))
        .offset(1 as ::core::ffi::c_int as isize)
    {
        q = zend_mempcpy(
            q as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            chunklen,
        ) as *mut ::core::ffi::c_char;
        q = zend_mempcpy(
            q as *mut ::core::ffi::c_void,
            end as *const ::core::ffi::c_void,
            endlen,
        ) as *mut ::core::ffi::c_char;
        p = p.offset(chunklen as isize);
    }
    if restlen != 0 {
        q = zend_mempcpy(
            q as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            restlen,
        ) as *mut ::core::ffi::c_char;
        q = zend_mempcpy(
            q as *mut ::core::ffi::c_void,
            end as *const ::core::ffi::c_void,
            endlen,
        ) as *mut ::core::ffi::c_char;
    }
    *q = '\0' as i32 as ::core::ffi::c_char;
    return dest;
}
#[no_mangle]
pub unsafe extern "C" fn zif_chunk_split(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut end: *mut ::core::ffi::c_char =
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut endlen: size_t = 2 as size_t;
    let mut chunklen: zend_long = 76 as zend_long;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 6074735043880891984;
            } else {
                current_block_100 = 5601891728916014340;
            }
        } else {
            current_block_100 = 5601891728916014340;
        }
        match current_block_100 {
            6074735043880891984 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 6074735043880891984;
                        } else {
                            current_block_100 = 14945149239039849694;
                        }
                    } else {
                        current_block_100 = 14945149239039849694;
                    }
                    match current_block_100 {
                        6074735043880891984 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut chunklen,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 6074735043880891984;
                                    } else {
                                        current_block_100 = 6033931424626438518;
                                    }
                                } else {
                                    current_block_100 = 6033931424626438518;
                                }
                                match current_block_100 {
                                    6074735043880891984 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut end,
                                            &raw mut endlen,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if chunklen <= 0 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if chunklen as size_t > (*str).len {
        result = zend_string_safe_falloc(
            (*str).len,
            1 as size_t,
            endlen,
            0 as ::core::ffi::c_int != 0,
            true_0 != 0,
        ) as *mut zend_string;
        if result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
        memcpy(
            &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*str).len,
        );
        memcpy(
            (&raw mut (*result).val as *mut ::core::ffi::c_char).offset((*str).len as isize)
                as *mut ::core::ffi::c_void,
            end as *const ::core::ffi::c_void,
            endlen,
        );
        *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset((*result).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        let mut __z_2: *mut zval = return_value;
        let mut __s: *mut zend_string = result;
        (*__z_2).value.str_0 = __s as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    if (*str).len == 0 {
        let mut __z_3: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_3).value.str_0 = __s_0 as *mut zend_string;
        (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    result = php_chunk_split(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        end,
        endlen,
        chunklen as size_t,
    );
    if result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    let mut __z_4: *mut zval = return_value;
    let mut __s_1: *mut zend_string = result;
    (*__z_4).value.str_0 = __s_1 as *mut zend_string;
    (*__z_4).u1.type_info =
        (if zval_gc_flags((*__s_1).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[inline]
unsafe extern "C" fn _zend_substr(
    mut return_value: *mut zval,
    mut str: *mut zend_string,
    mut f: zend_long,
    mut len_is_null: bool,
    mut l: zend_long,
) {
    if f < 0 as zend_long {
        if (f as size_t).wrapping_neg() > (*str).len {
            f = 0 as zend_long;
        } else {
            f = (*str).len as zend_long + f;
        }
    } else if f as size_t > (*str).len {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    if !len_is_null {
        if l < 0 as zend_long {
            if (l as size_t).wrapping_neg() > (*str).len.wrapping_sub(f as size_t) {
                l = 0 as zend_long;
            } else {
                l = (*str).len as zend_long - f + l;
            }
        } else if l as size_t > (*str).len.wrapping_sub(f as size_t) {
            l = (*str).len as zend_long - f;
        }
    } else {
        l = (*str).len as zend_long - f;
    }
    if l as size_t == (*str).len {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = str;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    } else {
        let mut __z_1: *mut zval = return_value;
        let mut __s_1: *mut zend_string = zend_string_init_fast(
            (&raw mut (*str).val as *mut ::core::ffi::c_char).offset(f as isize),
            l as size_t,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info =
            (if zval_gc_flags((*__s_1).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_substr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut l: zend_long = 0 as zend_long;
    let mut f: zend_long = 0;
    let mut len_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 17372050596571538954;
            } else {
                current_block_100 = 26972500619410423;
            }
        } else {
            current_block_100 = 26972500619410423;
        }
        match current_block_100 {
            17372050596571538954 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 17372050596571538954;
                        } else {
                            current_block_100 = 16738040538446813684;
                        }
                    } else {
                        current_block_100 = 16738040538446813684;
                    }
                    match current_block_100 {
                        17372050596571538954 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut f,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 17372050596571538954;
                                    } else {
                                        current_block_100 = 479107131381816815;
                                    }
                                } else {
                                    current_block_100 = 479107131381816815;
                                }
                                match current_block_100 {
                                    17372050596571538954 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut l,
                                            &raw mut len_is_null,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    _zend_substr(return_value, str, f, len_is_null, l);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_substr_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut f: zend_long = 0;
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 12039483399334584727;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 16361558663399421057;
        } else {
            current_block = 12039483399334584727;
        }
    }
    match current_block {
        12039483399334584727 => {
            if !zend_parse_arg_long_ex(
                arg2,
                &raw mut f,
                ::core::ptr::null_mut::<bool>(),
                false_0 != 0,
                2 as uint32_t,
                true_0 != 0,
            ) {
                zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_LONG, arg2);
            } else {
                _zend_substr(return_value, str, f, true_0 != 0, 0 as zend_long);
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zflf_substr_3(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut f: zend_long = 0;
    let mut l: zend_long = 0;
    let mut len_is_null: bool = false;
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 5143058163439228106;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 5227983952542347190;
        } else {
            current_block = 5143058163439228106;
        }
    }
    match current_block {
        5143058163439228106 => {
            if !zend_parse_arg_long_ex(
                arg2,
                &raw mut f,
                ::core::ptr::null_mut::<bool>(),
                false_0 != 0,
                2 as uint32_t,
                true_0 != 0,
            ) {
                zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_LONG, arg2);
            } else if !zend_parse_arg_long_ex(
                arg3,
                &raw mut l,
                &raw mut len_is_null,
                true_0 != 0,
                3 as uint32_t,
                true_0 != 0,
            ) {
                zend_wrong_parameter_type_error(3 as uint32_t, Z_EXPECTED_LONG_OR_NULL, arg3);
            } else {
                _zend_substr(return_value, str, f, len_is_null, l);
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_substr_replace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut repl_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut repl_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut from_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut from_long: zend_long = 0;
    let mut len_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut len_long: zend_long = 0;
    let mut len_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut l: zend_long = 0 as zend_long;
    let mut f: zend_long = 0;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut from_idx: HashPosition = 0;
    let mut repl_idx: HashPosition = 0;
    let mut len_idx: HashPosition = 0;
    let mut tmp_str: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp_repl: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp_from: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp_len: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_131: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_131 = 14114759727632161892;
            } else {
                current_block_131 = 11194104282611034094;
            }
        } else {
            current_block_131 = 11194104282611034094;
        }
        match current_block_131 {
            14114759727632161892 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut str_ht,
                    &raw mut str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_131 = 14114759727632161892;
                        } else {
                            current_block_131 = 17747245473264231573;
                        }
                    } else {
                        current_block_131 = 17747245473264231573;
                    }
                    match current_block_131 {
                        14114759727632161892 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut repl_ht,
                                &raw mut repl_str,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_131 = 14114759727632161892;
                                    } else {
                                        current_block_131 = 6002151390280567665;
                                    }
                                } else {
                                    current_block_131 = 6002151390280567665;
                                }
                                match current_block_131 {
                                    14114759727632161892 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_array_ht_or_long(
                                            _arg,
                                            &raw mut from_ht,
                                            &raw mut from_long,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_ARRAY_OR_LONG_OR_NULL
                                                    as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_ARRAY_OR_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_131 = 14114759727632161892;
                                                } else {
                                                    current_block_131 = 8656139126282042408;
                                                }
                                            } else {
                                                current_block_131 = 8656139126282042408;
                                            }
                                            match current_block_131 {
                                                14114759727632161892 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_array_ht_or_long(
                                                        _arg,
                                                        &raw mut len_ht,
                                                        &raw mut len_long,
                                                        &raw mut len_is_null,
                                                        1 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type =
                                                            (if 1 as ::core::ffi::c_int != 0 {
                                                                Z_EXPECTED_ARRAY_OR_LONG_OR_NULL
                                                                    as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_ARRAY_OR_LONG
                                                                    as ::core::ffi::c_int
                                                            })
                                                                as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if len_is_null {
        if !str.is_null() {
            l = (*str).len as zend_long;
        }
    } else if len_ht.is_null() {
        l = len_long;
    }
    if !str.is_null() {
        if !from_ht.is_null() {
            zend_argument_type_error(
                3 as uint32_t,
                b"cannot be an array when working on a single string\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if !len_ht.is_null() {
            zend_argument_type_error(
                4 as uint32_t,
                b"cannot be an array when working on a single string\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        f = from_long;
        if f < 0 as zend_long {
            f = (*str).len as zend_long + f;
            if f < 0 as zend_long {
                f = 0 as zend_long;
            }
        } else if f as size_t > (*str).len {
            f = (*str).len as zend_long;
        }
        if l < 0 as zend_long {
            l = (*str).len as zend_long - f + l;
            if l < 0 as zend_long {
                l = 0 as zend_long;
            }
        }
        if l as size_t > (*str).len {
            l = (*str).len as zend_long;
        }
        if f + l > (*str).len as zend_long {
            l = (*str).len.wrapping_sub(f as size_t) as zend_long;
        }
        let mut tmp_repl_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if !repl_ht.is_null() {
            repl_idx = 0 as HashPosition;
            if (*repl_ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                while repl_idx < (*repl_ht).nNumUsed {
                    tmp_repl = (*repl_ht).c2rust_unnamed.arPacked.offset(repl_idx as isize)
                        as *mut zval as *mut zval;
                    if zval_get_type(tmp_repl) as ::core::ffi::c_int != IS_UNDEF {
                        break;
                    }
                    repl_idx = repl_idx.wrapping_add(1);
                }
            } else {
                while repl_idx < (*repl_ht).nNumUsed {
                    tmp_repl =
                        &raw mut (*(*repl_ht).c2rust_unnamed.arData.offset(repl_idx as isize)).val
                            as *mut zval;
                    if zval_get_type(tmp_repl) as ::core::ffi::c_int != IS_UNDEF {
                        break;
                    }
                    repl_idx = repl_idx.wrapping_add(1);
                }
            }
            if repl_idx < (*repl_ht).nNumUsed {
                repl_str = zval_get_tmp_string(tmp_repl as *mut zval, &raw mut tmp_repl_str);
            } else {
                repl_str = zend_empty_string as *mut zend_string;
            }
        }
        result = zend_string_safe_alloc(
            1 as size_t,
            (*str)
                .len
                .wrapping_sub(l as size_t)
                .wrapping_add((*repl_str).len),
            0 as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            f as size_t,
        );
        if (*repl_str).len != 0 {
            memcpy(
                (&raw mut (*result).val as *mut ::core::ffi::c_char).offset(f as isize)
                    as *mut ::core::ffi::c_void,
                &raw mut (*repl_str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (*repl_str).len,
            );
        }
        memcpy(
            (&raw mut (*result).val as *mut ::core::ffi::c_char)
                .offset(f as isize)
                .offset((*repl_str).len as isize) as *mut ::core::ffi::c_void,
            (&raw mut (*str).val as *mut ::core::ffi::c_char)
                .offset(f as isize)
                .offset(l as isize) as *const ::core::ffi::c_void,
            (*str)
                .len
                .wrapping_sub(f as size_t)
                .wrapping_sub(l as size_t),
        );
        *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset((*result).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        zend_tmp_string_release(tmp_repl_str);
        let mut __z_3: *mut zval = return_value;
        let mut __s: *mut zend_string = result;
        (*__z_3).value.str_0 = __s as *mut zend_string;
        (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        let mut str_index: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut result_len: size_t = 0;
        let mut num_index: zend_ulong = 0;
        let mut __arr_3: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_4: *mut zval = return_value;
        (*__z_4).value.arr = __arr_3 as *mut zend_array;
        (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
        repl_idx = 0 as HashPosition;
        len_idx = repl_idx;
        from_idx = len_idx;
        let mut __ht: *const HashTable = str_ht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z_5: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while _count > 0 as uint32_t {
            let mut _z: *mut zval = __z_5;
            if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                __z_5 = __z_5.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_5 as *mut Bucket;
                __z_5 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_index = __h;
                str_index = __key;
                tmp_str = _z;
                let mut tmp_orig_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut orig_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return;
                }
                orig_str = zval_get_tmp_string(tmp_str as *mut zval, &raw mut tmp_orig_str);
                if !from_ht.is_null() {
                    if (*from_ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                        while from_idx < (*from_ht).nNumUsed {
                            tmp_from = (*from_ht).c2rust_unnamed.arPacked.offset(from_idx as isize)
                                as *mut zval as *mut zval;
                            if zval_get_type(tmp_from) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            from_idx = from_idx.wrapping_add(1);
                        }
                    } else {
                        while from_idx < (*from_ht).nNumUsed {
                            tmp_from = &raw mut (*(*from_ht)
                                .c2rust_unnamed
                                .arData
                                .offset(from_idx as isize))
                            .val as *mut zval;
                            if zval_get_type(tmp_from) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            from_idx = from_idx.wrapping_add(1);
                        }
                    }
                    if from_idx < (*from_ht).nNumUsed {
                        f = zval_get_long(tmp_from);
                        if f < 0 as zend_long {
                            f = (*orig_str).len as zend_long + f;
                            if f < 0 as zend_long {
                                f = 0 as zend_long;
                            }
                        } else if f > (*orig_str).len as zend_long {
                            f = (*orig_str).len as zend_long;
                        }
                        from_idx = from_idx.wrapping_add(1);
                    } else {
                        f = 0 as zend_long;
                    }
                } else {
                    f = from_long;
                    if f < 0 as zend_long {
                        f = (*orig_str).len as zend_long + f;
                        if f < 0 as zend_long {
                            f = 0 as zend_long;
                        }
                    } else if f > (*orig_str).len as zend_long {
                        f = (*orig_str).len as zend_long;
                    }
                }
                if !len_ht.is_null() {
                    if (*len_ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                        while len_idx < (*len_ht).nNumUsed {
                            tmp_len = (*len_ht).c2rust_unnamed.arPacked.offset(len_idx as isize)
                                as *mut zval as *mut zval;
                            if zval_get_type(tmp_len) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            len_idx = len_idx.wrapping_add(1);
                        }
                    } else {
                        while len_idx < (*len_ht).nNumUsed {
                            tmp_len = &raw mut (*(*len_ht)
                                .c2rust_unnamed
                                .arData
                                .offset(len_idx as isize))
                            .val as *mut zval;
                            if zval_get_type(tmp_len) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            len_idx = len_idx.wrapping_add(1);
                        }
                    }
                    if len_idx < (*len_ht).nNumUsed {
                        l = zval_get_long(tmp_len);
                        len_idx = len_idx.wrapping_add(1);
                    } else {
                        l = (*orig_str).len as zend_long;
                    }
                } else if !len_is_null {
                    l = len_long;
                } else {
                    l = (*orig_str).len as zend_long;
                }
                if l < 0 as zend_long {
                    l = (*orig_str)
                        .len
                        .wrapping_sub(f as size_t)
                        .wrapping_add(l as size_t) as zend_long;
                    if l < 0 as zend_long {
                        l = 0 as zend_long;
                    }
                }
                if (f as size_t).wrapping_add(l as size_t) > (*orig_str).len {
                    l = (*orig_str).len.wrapping_sub(f as size_t) as zend_long;
                }
                result_len = (*orig_str).len.wrapping_sub(l as size_t);
                if !repl_ht.is_null() {
                    if (*repl_ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                        while repl_idx < (*repl_ht).nNumUsed {
                            tmp_repl = (*repl_ht).c2rust_unnamed.arPacked.offset(repl_idx as isize)
                                as *mut zval as *mut zval;
                            if zval_get_type(tmp_repl) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            repl_idx = repl_idx.wrapping_add(1);
                        }
                    } else {
                        while repl_idx < (*repl_ht).nNumUsed {
                            tmp_repl = &raw mut (*(*repl_ht)
                                .c2rust_unnamed
                                .arData
                                .offset(repl_idx as isize))
                            .val as *mut zval;
                            if zval_get_type(tmp_repl) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            repl_idx = repl_idx.wrapping_add(1);
                        }
                    }
                    if repl_idx < (*repl_ht).nNumUsed {
                        let mut tmp_repl_str_0: *mut zend_string =
                            ::core::ptr::null_mut::<zend_string>();
                        let mut repl_str_0: *mut zend_string =
                            zval_get_tmp_string(tmp_repl as *mut zval, &raw mut tmp_repl_str_0);
                        result_len = result_len.wrapping_add((*repl_str_0).len);
                        repl_idx = repl_idx.wrapping_add(1);
                        result = zend_string_safe_alloc(
                            1 as size_t,
                            result_len,
                            0 as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        memcpy(
                            &raw mut (*result).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_void,
                            &raw mut (*orig_str).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            f as size_t,
                        );
                        memcpy(
                            (&raw mut (*result).val as *mut ::core::ffi::c_char).offset(f as isize)
                                as *mut ::core::ffi::c_void,
                            &raw mut (*repl_str_0).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (*repl_str_0).len,
                        );
                        memcpy(
                            (&raw mut (*result).val as *mut ::core::ffi::c_char)
                                .offset(f as isize)
                                .offset((*repl_str_0).len as isize)
                                as *mut ::core::ffi::c_void,
                            (&raw mut (*orig_str).val as *mut ::core::ffi::c_char)
                                .offset(f as isize)
                                .offset(l as isize)
                                as *const ::core::ffi::c_void,
                            (*orig_str)
                                .len
                                .wrapping_sub(f as size_t)
                                .wrapping_sub(l as size_t),
                        );
                        zend_tmp_string_release(tmp_repl_str_0);
                    } else {
                        result = zend_string_safe_alloc(
                            1 as size_t,
                            result_len,
                            0 as size_t,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        memcpy(
                            &raw mut (*result).val as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_void,
                            &raw mut (*orig_str).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            f as size_t,
                        );
                        memcpy(
                            (&raw mut (*result).val as *mut ::core::ffi::c_char).offset(f as isize)
                                as *mut ::core::ffi::c_void,
                            (&raw mut (*orig_str).val as *mut ::core::ffi::c_char)
                                .offset(f as isize)
                                .offset(l as isize)
                                as *const ::core::ffi::c_void,
                            (*orig_str)
                                .len
                                .wrapping_sub(f as size_t)
                                .wrapping_sub(l as size_t),
                        );
                    }
                } else {
                    result_len = result_len.wrapping_add((*repl_str).len);
                    result = zend_string_safe_alloc(
                        1 as size_t,
                        result_len,
                        0 as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    memcpy(
                        &raw mut (*result).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        &raw mut (*orig_str).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        f as size_t,
                    );
                    memcpy(
                        (&raw mut (*result).val as *mut ::core::ffi::c_char).offset(f as isize)
                            as *mut ::core::ffi::c_void,
                        &raw mut (*repl_str).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (*repl_str).len,
                    );
                    memcpy(
                        (&raw mut (*result).val as *mut ::core::ffi::c_char)
                            .offset(f as isize)
                            .offset((*repl_str).len as isize)
                            as *mut ::core::ffi::c_void,
                        (&raw mut (*orig_str).val as *mut ::core::ffi::c_char)
                            .offset(f as isize)
                            .offset(l as isize)
                            as *const ::core::ffi::c_void,
                        (*orig_str)
                            .len
                            .wrapping_sub(f as size_t)
                            .wrapping_sub(l as size_t),
                    );
                }
                *(&raw mut (*result).val as *mut ::core::ffi::c_char)
                    .offset((*result).len as isize) = '\0' as i32 as ::core::ffi::c_char;
                if !str_index.is_null() {
                    let mut tmp: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut __z_6: *mut zval = &raw mut tmp;
                    let mut __s_0: *mut zend_string = result;
                    (*__z_6).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                    zend_symtable_update(
                        (*return_value).value.arr as *mut HashTable,
                        str_index as *mut zend_string,
                        &raw mut tmp,
                    );
                } else {
                    add_index_str(return_value, num_index, result);
                }
                zend_tmp_string_release(tmp_orig_str);
            }
            _count = _count.wrapping_sub(1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_quotemeta(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut old: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut old_end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_char = 0;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 3160140712158701372;
            } else {
                current_block_41 = 5601891728916014340;
            }
        } else {
            current_block_41 = 5601891728916014340;
        }
        match current_block_41 {
            3160140712158701372 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut old, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    old_end = (&raw mut (*old).val as *mut ::core::ffi::c_char).offset((*old).len as isize);
    if (*old).len == 0 as size_t {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    str = zend_string_safe_alloc(
        2 as size_t,
        (*old).len,
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    p = &raw mut (*old).val as *mut ::core::ffi::c_char;
    q = &raw mut (*str).val as *mut ::core::ffi::c_char;
    while p != old_end {
        c = *p;
        match c as ::core::ffi::c_int {
            46 | 92 | 43 | 42 | 63 | 91 | 94 | 93 | 36 | 40 | 41 => {
                let fresh78 = q;
                q = q.offset(1);
                *fresh78 = '\\' as i32 as ::core::ffi::c_char;
            }
            _ => {}
        }
        let fresh79 = q;
        q = q.offset(1);
        *fresh79 = c;
        p = p.offset(1);
    }
    *q = '\0' as i32 as ::core::ffi::c_char;
    let mut __z_1: *mut zval = return_value;
    let mut __s_0: *mut zend_string = zend_string_truncate(
        str as *mut zend_string,
        q.offset_from(&raw mut (*str).val as *mut ::core::ffi::c_char) as ::core::ffi::c_long
            as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ord(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if ((*str).len != 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (*str).len == 0 as size_t {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Providing an empty string is deprecated\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = *(&raw mut (*str).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_chr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut c: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut c,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (c < 0 as zend_long || c > 255 as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_DEPRECATED,
            b"Providing a value not in-between 0 and 255 is deprecated, this is because a byte value must be in the [0, 255] interval. The value used will be constrained using %% 256\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    c &= 0xff as zend_long;
    let mut _c: ::core::ffi::c_char = c as ::core::ffi::c_char;
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_one_char_string[_c as zend_uchar as usize];
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
}
unsafe extern "C" fn php_ucfirst(mut str: *mut zend_string) -> *mut zend_string {
    let ch: ::core::ffi::c_uchar = *(&raw mut (*str).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar;
    let mut r: ::core::ffi::c_uchar = zend_toupper_map[ch as usize];
    if r as ::core::ffi::c_int == ch as ::core::ffi::c_int {
        return zend_string_copy(str as *mut zend_string) as *mut zend_string;
    } else {
        let mut s: *mut zend_string = zend_string_init(
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            (*str).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        *(&raw mut (*s).val as *mut ::core::ffi::c_char).offset(0 as ::core::ffi::c_int as isize) =
            r as ::core::ffi::c_char;
        return s;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ucfirst(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*str).len == 0 {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s_0: *mut zend_string = php_ucfirst(str);
    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
    (*__z_1).u1.type_info =
        (if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
unsafe extern "C" fn php_lcfirst(mut str: *mut zend_string) -> *mut zend_string {
    let mut r: ::core::ffi::c_uchar = zend_tolower_map[*(&raw mut (*str).val
        as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as usize];
    if r as ::core::ffi::c_int
        == *(&raw mut (*str).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    {
        return zend_string_copy(str as *mut zend_string) as *mut zend_string;
    } else {
        let mut s: *mut zend_string = zend_string_init(
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            (*str).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        *(&raw mut (*s).val as *mut ::core::ffi::c_char).offset(0 as ::core::ffi::c_int as isize) =
            r as ::core::ffi::c_char;
        return s;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_lcfirst(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*str).len == 0 {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s_0: *mut zend_string = php_lcfirst(str);
    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
    (*__z_1).u1.type_info =
        (if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ucwords(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut delims: *mut ::core::ffi::c_char =
        b" \t\r\n\x0C\x0B\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut r: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut r_end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut delims_len: size_t = 6 as size_t;
    let mut mask: [::core::ffi::c_char; 256] = [0; 256];
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 17441561948628420366;
            } else {
                current_block_71 = 15089075282327824602;
            }
        } else {
            current_block_71 = 15089075282327824602;
        }
        match current_block_71 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17441561948628420366;
                        } else {
                            current_block_71 = 11793792312832361944;
                        }
                    } else {
                        current_block_71 = 11793792312832361944;
                    }
                    match current_block_71 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut delims,
                                &raw mut delims_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*str).len == 0 {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    php_charmask(
        delims as *const ::core::ffi::c_uchar,
        delims_len,
        &raw mut mask as *mut ::core::ffi::c_char,
    );
    let mut __z_2: *mut zval = return_value;
    let mut __s_0: *mut zend_string = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    r = &raw mut (*(*return_value).value.str_0).val as *mut ::core::ffi::c_char;
    *r = zend_toupper_map[*r as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    r_end = r
        .offset((*(*return_value).value.str_0).len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while r < r_end as *mut ::core::ffi::c_char {
        let fresh80 = r;
        r = r.offset(1);
        if mask[*fresh80 as ::core::ffi::c_uchar as usize] != 0 {
            *r = zend_toupper_map[*r as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
        }
    }
}
#[path = "byte_map_core.rs"]
mod byte_map_core;

unsafe fn php_byte_translation(
    from: *const ::core::ffi::c_char,
    to: *const ::core::ffi::c_char,
    len: size_t,
) -> byte_map_core::Translation {
    // SAFETY: callers supply two readable mappings of the same nonzero length.
    unsafe {
        byte_map_core::Translation::new(
            ::core::slice::from_raw_parts(from.cast::<u8>(), len),
            ::core::slice::from_raw_parts(to.cast::<u8>(), len),
        )
    }
}

#[no_mangle]
pub unsafe extern "C" fn php_strtr(
    str: *mut ::core::ffi::c_char,
    len: size_t,
    str_from: *const ::core::ffi::c_char,
    str_to: *const ::core::ffi::c_char,
    trlen: size_t,
) -> *mut ::core::ffi::c_char {
    if len == 0 || trlen == 0 {
        return str;
    }

    // Snapshot the mapping first: a caller may use bytes from the same buffer.
    let mapping = unsafe { php_byte_translation(str_from, str_to, trlen) };
    // SAFETY: the caller provides writable, initialized string bytes.
    mapping.translate_in_place(unsafe { ::core::slice::from_raw_parts_mut(str.cast::<u8>(), len) });
    str
}

unsafe extern "C" fn php_strtr_ex(
    str: *mut zend_string,
    str_from: *const ::core::ffi::c_char,
    str_to: *const ::core::ffi::c_char,
    trlen: size_t,
) -> *mut zend_string {
    // SAFETY: Zend owns the initialized input bytes throughout the call.
    let len = unsafe { (*str).len };
    if len == 0 || trlen == 0 {
        return unsafe { zend_string_copy(str) };
    }
    let mapping = unsafe { php_byte_translation(str_from, str_to, trlen) };
    let input = unsafe {
        ::core::slice::from_raw_parts((&raw const (*str).val).cast::<u8>(), len)
    };
    let Some(first) = mapping.first_replacement(input) else {
        return unsafe { zend_string_copy(str) };
    };

    // SAFETY: allocation supplies distinct storage for len bytes and the NUL.
    // Treat it as MaybeUninit until the complete output has been written.
    let result = unsafe { zend_string_alloc(len, false) };
    let output = unsafe {
        ::core::slice::from_raw_parts_mut(
            (&raw mut (*result).val).cast::<::core::mem::MaybeUninit<u8>>(),
            len + 1,
        )
    };
    for (destination, &byte) in output[..first].iter_mut().zip(&input[..first]) {
        destination.write(byte);
    }
    for (destination, &byte) in output[first..len].iter_mut().zip(&input[first..]) {
        destination.write(mapping.map(byte));
    }
    output[len].write(0);
    result
}
unsafe extern "C" fn php_strtr_array_ex(
    mut return_value: *mut zval,
    mut input: *mut zend_string,
    mut pats: *mut HashTable,
) {
    let mut str: *const ::core::ffi::c_char = &raw mut (*input).val as *mut ::core::ffi::c_char;
    let mut slen: size_t = (*input).len;
    let mut num_key: zend_ulong = 0;
    let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut len: size_t = 0;
    let mut pos: size_t = 0;
    let mut old_pos: size_t = 0;
    let mut has_num_keys: bool = false_0 != 0;
    let mut minlen: size_t = (128 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
    let mut maxlen: size_t = 0 as size_t;
    let mut str_hash: HashTable = _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    };
    let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut result: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut bitset: [zend_ulong; 32] = [0; 32];
    let mut num_bitset: *mut zend_ulong = ::core::ptr::null_mut::<zend_ulong>();
    num_bitset = _ecalloc(
        slen.wrapping_add(::core::mem::size_of::<zend_ulong>() as size_t)
            .wrapping_div(::core::mem::size_of::<zend_ulong>() as size_t),
        ::core::mem::size_of::<zend_ulong>() as size_t,
    ) as *mut zend_ulong;
    memset(
        &raw mut bitset as *mut zend_ulong as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[zend_ulong; 32]>() as size_t,
    );
    let mut __ht: *const HashTable = pats;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while _count > 0 as uint32_t {
        let mut _z: *mut zval = __z;
        if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            str_key = __key;
            if str_key.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                has_num_keys = true_0 != 0;
            } else {
                len = (*str_key).len;
                if (len == 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Ignoring replacement of empty string\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                } else if !((len > slen) as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
                    if len > maxlen {
                        maxlen = len;
                    }
                    if len < minlen {
                        minlen = len;
                    }
                    let ref mut fresh81 = *num_bitset.offset(
                        len.wrapping_div(::core::mem::size_of::<zend_ulong>() as size_t) as isize,
                    );
                    *fresh81 = (*fresh81 as ::core::ffi::c_ulong
                        | (1 as ::core::ffi::c_ulong)
                            << len.wrapping_rem(::core::mem::size_of::<zend_ulong>() as size_t))
                        as zend_ulong;
                    bitset[(*(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_uchar as usize)
                        .wrapping_div(::core::mem::size_of::<zend_ulong>() as usize)
                        as usize] = (bitset[(*(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_uchar
                        as usize)
                        .wrapping_div(::core::mem::size_of::<zend_ulong>() as usize)
                        as usize] as ::core::ffi::c_ulong
                        | (1 as ::core::ffi::c_ulong)
                            << (*(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                                .offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_uchar as usize)
                                .wrapping_rem(::core::mem::size_of::<zend_ulong>() as usize))
                        as zend_ulong;
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    if has_num_keys as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut key_used: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        _zend_hash_init(
            &raw mut str_hash,
            zend_hash_num_elements(pats),
            None,
            0 as ::core::ffi::c_int != 0,
        );
        let mut __ht_0: *const HashTable = pats;
        let mut __h_0: zend_ulong = 0;
        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx_0: uint32_t = 0 as uint32_t;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
            as *mut zval;
        let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx_0);
        let mut current_block_70: u64;
        while _count_0 > 0 as uint32_t {
            let mut _z_0: *mut zval = __z_0;
            if (*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                __z_0 = __z_0.offset(1);
                __h_0 = _idx_0 as zend_ulong;
                _idx_0 = _idx_0.wrapping_add(1);
            } else {
                let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h_0 = (*_p_0).h;
                __key_0 = (*_p_0).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
            }
            if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_key = __h_0;
                str_key = __key_0;
                entry = _z_0;
                if str_key.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    key_used = zend_long_to_str(num_key as zend_long);
                    len = (*key_used).len;
                    if (len > slen) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_string_release(key_used as *mut zend_string);
                        current_block_70 = 6174974146017752131;
                    } else {
                        if len > maxlen {
                            maxlen = len;
                        }
                        if len < minlen {
                            minlen = len;
                        }
                        let ref mut fresh82 = *num_bitset.offset(
                            len.wrapping_div(::core::mem::size_of::<zend_ulong>() as size_t)
                                as isize,
                        );
                        *fresh82 = (*fresh82 as ::core::ffi::c_ulong
                            | (1 as ::core::ffi::c_ulong)
                                << len.wrapping_rem(::core::mem::size_of::<zend_ulong>() as size_t))
                            as zend_ulong;
                        bitset[(*(&raw mut (*key_used).val as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uchar as usize)
                            .wrapping_div(::core::mem::size_of::<zend_ulong>() as usize)
                            as usize] = (bitset[(*(&raw mut (*key_used).val
                            as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uchar
                            as usize)
                            .wrapping_div(::core::mem::size_of::<zend_ulong>() as usize)
                            as usize]
                            as ::core::ffi::c_ulong
                            | (1 as ::core::ffi::c_ulong)
                                << (*(&raw mut (*key_used).val as *mut ::core::ffi::c_char)
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_uchar
                                    as usize)
                                    .wrapping_rem(::core::mem::size_of::<zend_ulong>() as usize))
                            as zend_ulong;
                        current_block_70 = 17441561948628420366;
                    }
                } else {
                    key_used = str_key;
                    len = (*key_used).len;
                    if (len > slen) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        current_block_70 = 6174974146017752131;
                    } else {
                        current_block_70 = 17441561948628420366;
                    }
                }
                match current_block_70 {
                    6174974146017752131 => {}
                    _ => {
                        zend_hash_add(
                            &raw mut str_hash,
                            key_used as *mut zend_string,
                            entry as *mut zval,
                        );
                        if str_key.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            zend_string_release_ex(
                                key_used as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                    }
                }
            }
            _count_0 = _count_0.wrapping_sub(1);
        }
        pats = &raw mut str_hash;
    }
    if (minlen > maxlen) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if pats == &raw mut str_hash {
            zend_hash_destroy(&raw mut str_hash);
        }
        _efree(num_bitset as *mut ::core::ffi::c_void);
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = input;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    }
    pos = 0 as size_t;
    old_pos = pos;
    while pos <= slen.wrapping_sub(minlen) {
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            smart_str_free(&raw mut result);
            if pats == &raw mut str_hash {
                zend_hash_destroy(&raw mut str_hash);
            }
            _efree(num_bitset as *mut ::core::ffi::c_void);
            return;
        }
        key = str.offset(pos as isize);
        if bitset[(*key.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as usize)
            .wrapping_div(::core::mem::size_of::<zend_ulong>() as usize) as usize]
            & (1 as zend_ulong)
                << (*key.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as usize)
                    .wrapping_rem(::core::mem::size_of::<zend_ulong>() as usize)
            != 0
        {
            len = maxlen;
            if len > slen.wrapping_sub(pos) {
                len = slen.wrapping_sub(pos);
            }
            while len >= minlen {
                if *num_bitset.offset(
                    len.wrapping_div(::core::mem::size_of::<zend_ulong>() as size_t) as isize,
                ) & (1 as zend_ulong)
                    << len.wrapping_rem(::core::mem::size_of::<zend_ulong>() as size_t)
                    != 0
                {
                    entry = zend_hash_str_find(pats, key, len) as *mut zval;
                    if !entry.is_null() {
                        let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                        let mut s: *mut zend_string =
                            zval_get_tmp_string(entry as *mut zval, &raw mut tmp);
                        smart_str_appendl(
                            &raw mut result,
                            str.offset(old_pos as isize),
                            pos.wrapping_sub(old_pos),
                        );
                        smart_str_append(&raw mut result, s);
                        old_pos = pos.wrapping_add(len);
                        pos = old_pos.wrapping_sub(1 as size_t);
                        zend_tmp_string_release(tmp);
                        break;
                    }
                }
                len = len.wrapping_sub(1);
            }
        }
        pos = pos.wrapping_add(1);
    }
    if !result.s.is_null() {
        smart_str_appendl(
            &raw mut result,
            str.offset(old_pos as isize),
            slen.wrapping_sub(old_pos),
        );
        let mut __z_2: *mut zval = return_value;
        let mut __s_0: *mut zend_string = smart_str_extract(&raw mut result);
        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
        (*__z_2).u1.type_info =
            (if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        smart_str_free(&raw mut result);
        let mut __z_3: *mut zval = return_value;
        let mut __s_1: *mut zend_string = input;
        (*__z_3).value.str_0 = __s_1 as *mut zend_string;
        if zval_gc_flags((*__s_1).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_1).gc);
            (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
        }
    }
    if pats == &raw mut str_hash {
        zend_hash_destroy(&raw mut str_hash);
    }
    _efree(num_bitset as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn count_chars(
    mut p: *const ::core::ffi::c_char,
    mut length: zend_long,
    mut ch: ::core::ffi::c_char,
) -> zend_long {
    let mut count: zend_long = 0 as zend_long;
    let mut endp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if length as usize >= ::core::mem::size_of::<__m128i>() as usize {
        let mut search: __m128i = _mm_set1_epi8(ch);
        loop {
            let mut src: __m128i = _mm_loadu_si128(p as *mut __m128i);
            let mut mask: uint32_t = _mm_movemask_epi8(_mm_cmpeq_epi8(src, search)) as uint32_t;
            while mask != 0 as uint32_t {
                count += 1;
                mask = mask & mask.wrapping_sub(1 as uint32_t);
            }
            p = p.offset(::core::mem::size_of::<__m128i>() as usize as isize);
            length = (length as ::core::ffi::c_ulong)
                .wrapping_sub(::core::mem::size_of::<__m128i>() as usize as ::core::ffi::c_ulong)
                as zend_long as zend_long;
            if !(length as usize >= ::core::mem::size_of::<__m128i>() as usize) {
                break;
            }
        }
    }
    endp = p.offset(length as isize);
    while p != endp {
        count += (*p as ::core::ffi::c_int == ch as ::core::ffi::c_int) as ::core::ffi::c_int
            as zend_long;
        p = p.offset(1);
    }
    return count;
}
unsafe extern "C" fn php_char_to_str_ex(
    mut str: *mut zend_string,
    mut from: ::core::ffi::c_char,
    mut to: *mut ::core::ffi::c_char,
    mut to_len: size_t,
    mut case_sensitivity: bool,
    mut replace_count: *mut zend_long,
) -> *mut zend_string {
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut char_count: size_t = 0;
    let mut lc_from: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut source: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut source_end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if case_sensitivity {
        char_count = count_chars(
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            (*str).len as zend_long,
            from,
        ) as size_t;
    } else {
        char_count = 0 as size_t;
        lc_from = zend_tolower_map[from as ::core::ffi::c_uchar as usize] as ::core::ffi::c_int;
        source_end = (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize);
        source = &raw mut (*str).val as *mut ::core::ffi::c_char;
        while source < source_end {
            if zend_tolower_map[*source as ::core::ffi::c_uchar as usize] as ::core::ffi::c_int
                == lc_from
            {
                char_count = char_count.wrapping_add(1);
            }
            source = source.offset(1);
        }
    }
    if char_count == 0 as size_t {
        return zend_string_copy(str as *mut zend_string) as *mut zend_string;
    }
    if !replace_count.is_null() {
        *replace_count =
            (*replace_count as size_t).wrapping_add(char_count) as zend_long as zend_long;
    }
    if to_len > 0 as size_t {
        result = zend_string_safe_falloc(
            char_count,
            to_len.wrapping_sub(1 as size_t),
            (*str).len,
            0 as ::core::ffi::c_int != 0,
            true_0 != 0,
        ) as *mut zend_string;
        if result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null_mut::<zend_string>();
        }
    } else {
        result = zend_string_alloc(
            (*str).len.wrapping_sub(char_count),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    target = &raw mut (*result).val as *mut ::core::ffi::c_char;
    if case_sensitivity {
        let mut p: *mut ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
        let mut e: *mut ::core::ffi::c_char = p.offset((*str).len as isize);
        let mut s: *mut ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
        loop {
            p = memchr(
                p as *const ::core::ffi::c_void,
                from as ::core::ffi::c_int,
                e.offset_from(p) as ::core::ffi::c_long as size_t,
            ) as *mut ::core::ffi::c_char;
            if p.is_null() {
                break;
            }
            target = zend_mempcpy(
                target as *mut ::core::ffi::c_void,
                s as *const ::core::ffi::c_void,
                p.offset_from(s) as ::core::ffi::c_long as size_t,
            ) as *mut ::core::ffi::c_char;
            target = zend_mempcpy(
                target as *mut ::core::ffi::c_void,
                to as *const ::core::ffi::c_void,
                to_len,
            ) as *mut ::core::ffi::c_char;
            p = p.offset(1);
            s = p;
            char_count = char_count.wrapping_sub(1);
            if char_count == 0 as size_t {
                break;
            }
        }
        if s < e {
            target = zend_mempcpy(
                target as *mut ::core::ffi::c_void,
                s as *const ::core::ffi::c_void,
                e.offset_from(s) as ::core::ffi::c_long as size_t,
            ) as *mut ::core::ffi::c_char;
        }
    } else {
        source_end = (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize);
        source = &raw mut (*str).val as *mut ::core::ffi::c_char;
        while source < source_end {
            if zend_tolower_map[*source as ::core::ffi::c_uchar as usize] as ::core::ffi::c_int
                == lc_from
            {
                target = zend_mempcpy(
                    target as *mut ::core::ffi::c_void,
                    to as *const ::core::ffi::c_void,
                    to_len,
                ) as *mut ::core::ffi::c_char;
            } else {
                *target = *source;
                target = target.offset(1);
            }
            source = source.offset(1);
        }
    }
    *target = 0 as ::core::ffi::c_char;
    return result;
}
unsafe extern "C" fn php_str_to_str_ex(
    mut haystack: *mut zend_string,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut replace_count: *mut zend_long,
) -> *mut zend_string {
    if needle_len < (*haystack).len {
        let mut new_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut r: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if needle_len == str_len {
            new_str = ::core::ptr::null_mut::<zend_string>();
            end = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                .offset((*haystack).len as isize);
            p = &raw mut (*haystack).val as *mut ::core::ffi::c_char;
            loop {
                r = zend_memnstr(p, needle, needle_len, end) as *mut ::core::ffi::c_char;
                if r.is_null() {
                    break;
                }
                if new_str.is_null() {
                    new_str = zend_string_init(
                        &raw mut (*haystack).val as *mut ::core::ffi::c_char,
                        (*haystack).len,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
                memcpy(
                    (&raw mut (*new_str).val as *mut ::core::ffi::c_char).offset(
                        r.offset_from(&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long as isize,
                    ) as *mut ::core::ffi::c_void,
                    str as *const ::core::ffi::c_void,
                    str_len,
                );
                *replace_count += 1;
                p = r.offset(needle_len as isize);
            }
            if !new_str.is_null() {
                return new_str;
            }
        } else {
            let mut count: size_t = 0 as size_t;
            let mut o: *const ::core::ffi::c_char =
                &raw mut (*haystack).val as *mut ::core::ffi::c_char;
            let mut n: *const ::core::ffi::c_char = needle;
            let mut endp: *const ::core::ffi::c_char = o.offset((*haystack).len as isize);
            loop {
                o = zend_memnstr(o, n, needle_len, endp) as *mut ::core::ffi::c_char;
                if o.is_null() {
                    break;
                }
                o = o.offset(needle_len as isize);
                count = count.wrapping_add(1);
            }
            if !(count == 0 as size_t) {
                if str_len > needle_len {
                    new_str = zend_string_safe_falloc(
                        count,
                        str_len.wrapping_sub(needle_len),
                        (*haystack).len,
                        0 as ::core::ffi::c_int != 0,
                        true_0 != 0,
                    ) as *mut zend_string;
                    if new_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        return ::core::ptr::null_mut::<zend_string>();
                    }
                } else {
                    new_str = zend_string_alloc(
                        count
                            .wrapping_mul(str_len.wrapping_sub(needle_len))
                            .wrapping_add((*haystack).len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
                e = &raw mut (*new_str).val as *mut ::core::ffi::c_char;
                end = (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                    .offset((*haystack).len as isize);
                p = &raw mut (*haystack).val as *mut ::core::ffi::c_char;
                loop {
                    r = zend_memnstr(p, needle, needle_len, end) as *mut ::core::ffi::c_char;
                    if r.is_null() {
                        break;
                    }
                    e = zend_mempcpy(
                        e as *mut ::core::ffi::c_void,
                        p as *const ::core::ffi::c_void,
                        r.offset_from(p) as ::core::ffi::c_long as size_t,
                    ) as *mut ::core::ffi::c_char;
                    e = zend_mempcpy(
                        e as *mut ::core::ffi::c_void,
                        str as *const ::core::ffi::c_void,
                        str_len,
                    ) as *mut ::core::ffi::c_char;
                    *replace_count += 1;
                    p = r.offset(needle_len as isize);
                }
                if p < end {
                    e = zend_mempcpy(
                        e as *mut ::core::ffi::c_void,
                        p as *const ::core::ffi::c_void,
                        end.offset_from(p) as ::core::ffi::c_long as size_t,
                    ) as *mut ::core::ffi::c_char;
                }
                *e = '\0' as i32 as ::core::ffi::c_char;
                return new_str;
            }
        }
    } else if !(needle_len > (*haystack).len
        || memcmp(
            &raw mut (*haystack).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            needle as *const ::core::ffi::c_void,
            (*haystack).len,
        ) != 0)
    {
        *replace_count += 1;
        return zend_string_init_fast(str, str_len) as *mut zend_string;
    }
    return zend_string_copy(haystack as *mut zend_string) as *mut zend_string;
}
unsafe extern "C" fn php_str_to_str_i_ex(
    mut haystack: *mut zend_string,
    mut lc_haystack: *const ::core::ffi::c_char,
    mut needle: *mut zend_string,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut replace_count: *mut zend_long,
) -> *mut zend_string {
    let mut new_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lc_needle: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (*needle).len < (*haystack).len {
        let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut r: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if (*needle).len == str_len {
            lc_needle = zend_string_tolower(needle);
            end = lc_haystack.offset((*haystack).len as isize);
            p = lc_haystack;
            loop {
                r = zend_memnstr(
                    p,
                    &raw mut (*lc_needle).val as *mut ::core::ffi::c_char,
                    (*lc_needle).len,
                    end,
                ) as *mut ::core::ffi::c_char;
                if r.is_null() {
                    break;
                }
                if new_str.is_null() {
                    new_str = zend_string_init(
                        &raw mut (*haystack).val as *mut ::core::ffi::c_char,
                        (*haystack).len,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
                memcpy(
                    (&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                        .offset(r.offset_from(lc_haystack) as ::core::ffi::c_long as isize)
                        as *mut ::core::ffi::c_void,
                    str as *const ::core::ffi::c_void,
                    str_len,
                );
                *replace_count += 1;
                p = r.offset((*lc_needle).len as isize);
            }
            zend_string_release_ex(lc_needle as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            if !new_str.is_null() {
                return new_str;
            }
        } else {
            let mut count: size_t = 0 as size_t;
            let mut o: *const ::core::ffi::c_char = lc_haystack;
            let mut n: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            let mut endp: *const ::core::ffi::c_char = o.offset((*haystack).len as isize);
            lc_needle = zend_string_tolower(needle);
            n = &raw mut (*lc_needle).val as *mut ::core::ffi::c_char;
            loop {
                o = zend_memnstr(o, n, (*lc_needle).len, endp) as *mut ::core::ffi::c_char;
                if o.is_null() {
                    break;
                }
                o = o.offset((*lc_needle).len as isize);
                count = count.wrapping_add(1);
            }
            if count == 0 as size_t {
                zend_string_release_ex(lc_needle as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            } else {
                if str_len > (*lc_needle).len {
                    new_str = zend_string_safe_falloc(
                        count,
                        str_len.wrapping_sub((*lc_needle).len),
                        (*haystack).len,
                        0 as ::core::ffi::c_int != 0,
                        true_0 != 0,
                    ) as *mut zend_string;
                    if new_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_string_release_ex(
                            lc_needle as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        return ::core::ptr::null_mut::<zend_string>();
                    }
                } else {
                    new_str = zend_string_alloc(
                        count
                            .wrapping_mul(str_len.wrapping_sub((*lc_needle).len))
                            .wrapping_add((*haystack).len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
                e = &raw mut (*new_str).val as *mut ::core::ffi::c_char;
                end = lc_haystack.offset((*haystack).len as isize);
                p = lc_haystack;
                loop {
                    r = zend_memnstr(
                        p,
                        &raw mut (*lc_needle).val as *mut ::core::ffi::c_char,
                        (*lc_needle).len,
                        end,
                    ) as *mut ::core::ffi::c_char;
                    if r.is_null() {
                        break;
                    }
                    e = zend_mempcpy(
                        e as *mut ::core::ffi::c_void,
                        (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                            .offset(p.offset_from(lc_haystack) as ::core::ffi::c_long as isize)
                            as *const ::core::ffi::c_void,
                        r.offset_from(p) as ::core::ffi::c_long as size_t,
                    ) as *mut ::core::ffi::c_char;
                    e = zend_mempcpy(
                        e as *mut ::core::ffi::c_void,
                        str as *const ::core::ffi::c_void,
                        str_len,
                    ) as *mut ::core::ffi::c_char;
                    *replace_count += 1;
                    p = r.offset((*lc_needle).len as isize);
                }
                if p < end {
                    e = zend_mempcpy(
                        e as *mut ::core::ffi::c_void,
                        (&raw mut (*haystack).val as *mut ::core::ffi::c_char)
                            .offset(p.offset_from(lc_haystack) as ::core::ffi::c_long as isize)
                            as *const ::core::ffi::c_void,
                        end.offset_from(p) as ::core::ffi::c_long as size_t,
                    ) as *mut ::core::ffi::c_char;
                }
                *e = '\0' as i32 as ::core::ffi::c_char;
                zend_string_release_ex(lc_needle as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                return new_str;
            }
        }
    } else if !((*needle).len > (*haystack).len) {
        lc_needle = zend_string_tolower(needle);
        if memcmp(
            lc_haystack as *const ::core::ffi::c_void,
            &raw mut (*lc_needle).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*lc_needle).len,
        ) != 0
        {
            zend_string_release_ex(lc_needle as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        } else {
            zend_string_release_ex(lc_needle as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            new_str =
                zend_string_init(str, str_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
            *replace_count += 1;
            return new_str;
        }
    }
    return zend_string_copy(haystack as *mut zend_string) as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn php_str_to_str(
    mut haystack: *const ::core::ffi::c_char,
    mut length: size_t,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> *mut zend_string {
    let mut new_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if needle_len < length {
        let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut r: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if needle_len == str_len {
            new_str = zend_string_init(haystack, length, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
            end = (&raw mut (*new_str).val as *mut ::core::ffi::c_char).offset(length as isize);
            p = &raw mut (*new_str).val as *mut ::core::ffi::c_char;
            loop {
                r = zend_memnstr(p, needle, needle_len, end) as *mut ::core::ffi::c_char;
                if r.is_null() {
                    break;
                }
                memcpy(
                    r as *mut ::core::ffi::c_void,
                    str as *const ::core::ffi::c_void,
                    str_len,
                );
                p = r.offset(needle_len as isize);
            }
            return new_str;
        } else {
            if str_len < needle_len {
                new_str =
                    zend_string_alloc(length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
            } else {
                let mut count: size_t = 0 as size_t;
                let mut o: *const ::core::ffi::c_char = haystack;
                let mut n: *const ::core::ffi::c_char = needle;
                let mut endp: *const ::core::ffi::c_char = o.offset(length as isize);
                loop {
                    o = zend_memnstr(o, n, needle_len, endp) as *mut ::core::ffi::c_char;
                    if o.is_null() {
                        break;
                    }
                    o = o.offset(needle_len as isize);
                    count = count.wrapping_add(1);
                }
                if count == 0 as size_t {
                    new_str = zend_string_init(haystack, length, 0 as ::core::ffi::c_int != 0)
                        as *mut zend_string;
                    return new_str;
                } else if str_len > needle_len {
                    new_str = zend_string_safe_alloc(
                        count,
                        str_len.wrapping_sub(needle_len),
                        length,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                } else {
                    new_str = zend_string_alloc(
                        count
                            .wrapping_mul(str_len.wrapping_sub(needle_len))
                            .wrapping_add(length),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
            }
            e = &raw mut (*new_str).val as *mut ::core::ffi::c_char;
            s = e;
            end = haystack.offset(length as isize);
            p = haystack;
            loop {
                r = zend_memnstr(p, needle, needle_len, end) as *mut ::core::ffi::c_char;
                if r.is_null() {
                    break;
                }
                e = zend_mempcpy(
                    e as *mut ::core::ffi::c_void,
                    p as *const ::core::ffi::c_void,
                    r.offset_from(p) as ::core::ffi::c_long as size_t,
                ) as *mut ::core::ffi::c_char;
                e = zend_mempcpy(
                    e as *mut ::core::ffi::c_void,
                    str as *const ::core::ffi::c_void,
                    str_len,
                ) as *mut ::core::ffi::c_char;
                p = r.offset(needle_len as isize);
            }
            if p < end {
                e = zend_mempcpy(
                    e as *mut ::core::ffi::c_void,
                    p as *const ::core::ffi::c_void,
                    end.offset_from(p) as ::core::ffi::c_long as size_t,
                ) as *mut ::core::ffi::c_char;
            }
            *e = '\0' as i32 as ::core::ffi::c_char;
            new_str = zend_string_truncate(
                new_str as *mut zend_string,
                e.offset_from(s) as ::core::ffi::c_long as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            return new_str;
        }
    } else if needle_len > length
        || memcmp(
            haystack as *const ::core::ffi::c_void,
            needle as *const ::core::ffi::c_void,
            length,
        ) != 0
    {
        new_str =
            zend_string_init(haystack, length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        return new_str;
    } else {
        new_str = zend_string_init(str, str_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        return new_str;
    };
}
unsafe extern "C" fn php_strtr_array(
    mut return_value: *mut zval,
    mut str: *mut zend_string,
    mut from_ht: *mut HashTable,
) {
    let mut current_block: u64;
    if zend_hash_num_elements(from_ht) < 1 as uint32_t {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    }
    zend_gc_try_addref(&raw mut (*from_ht).gc);
    if zend_hash_num_elements(from_ht) == 1 as uint32_t {
        let mut num_key: zend_long = 0;
        let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut replace: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut tmp_replace: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht: *const HashTable = from_ht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while _count > 0 as uint32_t {
            let mut _z: *mut zval = __z_0;
            if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                __z_0 = __z_0.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if (zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                _count = _count.wrapping_sub(1);
            } else {
                num_key = __h as zend_long;
                str_key = __key;
                entry = _z;
                tmp_str = ::core::ptr::null_mut::<zend_string>();
                if str_key.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    tmp_str = zend_long_to_str(num_key);
                    str_key = tmp_str;
                }
                replace = zval_get_tmp_string(entry as *mut zval, &raw mut tmp_replace);
                if (*str_key).len < 1 as size_t {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Ignoring replacement of empty string\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    let mut __z_1: *mut zval = return_value;
                    let mut __s_0: *mut zend_string = str;
                    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                    if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    } else {
                        zend_gc_addref(&raw mut (*__s_0).gc);
                        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                } else {
                    if (*str_key).len == 1 as size_t {
                        let mut res: *mut zend_string = php_char_to_str_ex(
                            str,
                            *(&raw mut (*str_key).val as *mut ::core::ffi::c_char)
                                .offset(0 as ::core::ffi::c_int as isize),
                            &raw mut (*replace).val as *mut ::core::ffi::c_char,
                            (*replace).len,
                            true_0 != 0,
                            ::core::ptr::null_mut::<zend_long>(),
                        );
                        if res.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block = 16479085360539850617;
                        } else {
                            let mut __z_2: *mut zval = return_value;
                            let mut __s_1: *mut zend_string = res;
                            (*__z_2).value.str_0 = __s_1 as *mut zend_string;
                            (*__z_2).u1.type_info = (if zval_gc_flags((*__s_1).gc.u.type_info)
                                & IS_STR_INTERNED as uint32_t
                                != 0
                            {
                                IS_INTERNED_STRING_EX
                            } else {
                                IS_STRING_EX
                            }) as uint32_t;
                            current_block = 1623252117315916725;
                        }
                    } else {
                        let mut dummy: zend_long = 0 as zend_long;
                        let mut res_0: *mut zend_string = php_str_to_str_ex(
                            str,
                            &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                            (*str_key).len,
                            &raw mut (*replace).val as *mut ::core::ffi::c_char,
                            (*replace).len,
                            &raw mut dummy,
                        );
                        if res_0.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block = 16479085360539850617;
                        } else {
                            let mut __z_3: *mut zval = return_value;
                            let mut __s_2: *mut zend_string = res_0;
                            (*__z_3).value.str_0 = __s_2 as *mut zend_string;
                            (*__z_3).u1.type_info = (if zval_gc_flags((*__s_2).gc.u.type_info)
                                & IS_STR_INTERNED as uint32_t
                                != 0
                            {
                                IS_INTERNED_STRING_EX
                            } else {
                                IS_STRING_EX
                            }) as uint32_t;
                            current_block = 1623252117315916725;
                        }
                    }
                    match current_block {
                        1623252117315916725 => {}
                        _ => {
                            zend_tmp_string_release(tmp_str);
                            zend_tmp_string_release(tmp_replace);
                            return;
                        }
                    }
                }
                zend_tmp_string_release(tmp_str);
                zend_tmp_string_release(tmp_replace);
                break;
            }
        }
    } else {
        php_strtr_array_ex(return_value, str, from_ht);
    }
    let mut _p_0: *mut zend_refcounted_h = &raw mut (*from_ht).gc;
    if (*_p_0).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        if zend_gc_delref(_p_0) == 0 as uint32_t {
            rc_dtor_func(_p_0 as *mut zend_refcounted);
        } else {
            gc_check_possible_root_no_ref(_p_0 as *mut zend_refcounted);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_strtr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut from_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut from_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut to: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut to_len: size_t = 0 as size_t;
    if (*execute_data).This.u2.num_args <= 2 as uint32_t {
        let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args: uint32_t = 2 as uint32_t;
        let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
        let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i: uint32_t = 0 as uint32_t;
        let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
        let mut current_block_70: u64;
        if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
            }
            _error_code = ZPP_ERROR_FAILURE;
        } else {
            _real_arg = (execute_data as *mut zval).offset(
                (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                    as isize,
            );
            _i = _i.wrapping_add(1);
            if _optional {
                if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    current_block_70 = 919954187481050311;
                } else {
                    current_block_70 = 15089075282327824602;
                }
            } else {
                current_block_70 = 15089075282327824602;
            }
            match current_block_70 {
                919954187481050311 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _i = _i.wrapping_add(1);
                        if _optional {
                            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                                current_block_70 = 919954187481050311;
                            } else {
                                current_block_70 = 1423531122933789233;
                            }
                        } else {
                            current_block_70 = 1423531122933789233;
                        }
                        match current_block_70 {
                            919954187481050311 => {}
                            _ => {
                                _real_arg = _real_arg.offset(1);
                                _arg = _real_arg;
                                if !zend_parse_arg_array_ht(
                                    _arg,
                                    &raw mut from_ht,
                                    0 as ::core::ffi::c_int != 0,
                                    0 as ::core::ffi::c_int != 0,
                                    0 as ::core::ffi::c_int != 0,
                                ) as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                    })
                                        as zend_expected_type;
                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                }
                            }
                        }
                    }
                }
            }
        }
        if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
            }
            return;
        }
    } else {
        let _flags_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args_0: uint32_t = 3 as uint32_t;
        let mut _max_num_args_0: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
        let mut _num_args_0: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i_0: uint32_t = 0 as uint32_t;
        let mut _real_arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type_0: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut _dummy_0: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional_0: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code_0: ::core::ffi::c_int = ZPP_ERROR_OK;
        let mut current_block_180: u64;
        if (_num_args_0 < _min_num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || (_num_args_0 > _max_num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if _flags_0 & ZEND_PARSE_PARAMS_QUIET == 0 {
                zend_wrong_parameters_count_error(_min_num_args_0, _max_num_args_0);
            }
            _error_code_0 = ZPP_ERROR_FAILURE;
        } else {
            _real_arg_0 = (execute_data as *mut zval).offset(
                (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                    as isize,
            );
            _i_0 = _i_0.wrapping_add(1);
            if _optional_0 {
                if (_i_0 > _num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    current_block_180 = 11322929247169729670;
                } else {
                    current_block_180 = 4691324637564808323;
                }
            } else {
                current_block_180 = 4691324637564808323;
            }
            match current_block_180 {
                11322929247169729670 => {}
                _ => {
                    _real_arg_0 = _real_arg_0.offset(1);
                    _arg_0 = _real_arg_0;
                    if !zend_parse_arg_str(_arg_0, &raw mut str, 0 as ::core::ffi::c_int != 0, _i_0)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code_0 = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _i_0 = _i_0.wrapping_add(1);
                        if _optional_0 {
                            if (_i_0 > _num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                current_block_180 = 11322929247169729670;
                            } else {
                                current_block_180 = 2872334340672008580;
                            }
                        } else {
                            current_block_180 = 2872334340672008580;
                        }
                        match current_block_180 {
                            11322929247169729670 => {}
                            _ => {
                                _real_arg_0 = _real_arg_0.offset(1);
                                _arg_0 = _real_arg_0;
                                if !zend_parse_arg_str(
                                    _arg_0,
                                    &raw mut from_str,
                                    0 as ::core::ffi::c_int != 0,
                                    _i_0,
                                ) as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_STRING as ::core::ffi::c_int
                                    })
                                        as zend_expected_type;
                                    _error_code_0 = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _i_0 = _i_0.wrapping_add(1);
                                    if _optional_0 {
                                        if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            current_block_180 = 11322929247169729670;
                                        } else {
                                            current_block_180 = 5511877782510663281;
                                        }
                                    } else {
                                        current_block_180 = 5511877782510663281;
                                    }
                                    match current_block_180 {
                                        11322929247169729670 => {}
                                        _ => {
                                            _real_arg_0 = _real_arg_0.offset(1);
                                            _arg_0 = _real_arg_0;
                                            if !zend_parse_arg_string(
                                                _arg_0,
                                                &raw mut to,
                                                &raw mut to_len,
                                                0 as ::core::ffi::c_int != 0,
                                                _i_0,
                                            )
                                                as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                _expected_type_0 = (if 0 as ::core::ffi::c_int != 0
                                                {
                                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                                } else {
                                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                                })
                                                    as zend_expected_type;
                                                _error_code_0 = ZPP_ERROR_WRONG_ARG;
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
        if (_error_code_0 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if _flags_0 & ZEND_PARSE_PARAMS_QUIET == 0 {
                zend_wrong_parameter_error(_error_code_0, _i_0, _error_0, _expected_type_0, _arg_0);
            }
            return;
        }
    }
    if (*str).len == 0 as size_t {
        let mut __z_4: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_4).value.str_0 = __s as *mut zend_string;
        (*__z_4).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    if to.is_null() {
        php_strtr_array(return_value, str, from_ht);
    } else {
        let mut __z_5: *mut zval = return_value;
        let mut __s_0: *mut zend_string = php_strtr_ex(
            str,
            &raw mut (*from_str).val as *mut ::core::ffi::c_char,
            to,
            if (*from_str).len < to_len {
                (*from_str).len
            } else {
                to_len
            },
        );
        (*__z_5).value.str_0 = __s_0 as *mut zend_string;
        (*__z_5).u1.type_info =
            (if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zflf_strtr_2(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut from: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 12039483399334584727;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 18148343095794601832;
        } else {
            current_block = 12039483399334584727;
        }
    }
    match current_block {
        12039483399334584727 => {
            if !zend_parse_arg_array(arg2, &raw mut from, false_0 != 0, false_0 != 0) {
                zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_ARRAY, arg2);
            } else if (*str).len == 0 as size_t {
                let mut __z: *mut zval = return_value;
                let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                php_strtr_array(return_value, str, (*from).value.arr as *mut HashTable);
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zflf_strtr_3(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
) {
    let mut current_block: u64;
    let mut str_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut from_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut to_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut from: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut to: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 1054647088692577877;
    } else {
        let mut _z1: *mut zval = &raw mut str_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut str_tmp;
        if !zend_parse_arg_str_ex(arg1, &raw mut str, false_0 != 0, 1 as uint32_t, true_0 != 0) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_STRING, arg1);
            current_block = 2838126474612246294;
        } else {
            current_block = 1054647088692577877;
        }
    }
    match current_block {
        1054647088692577877 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                from = (*arg2).value.str_0 as *mut zend_string;
                current_block = 17281240262373992796;
            } else {
                let mut _z1_0: *mut zval = &raw mut from_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut from_tmp;
                if !zend_parse_arg_str_ex(
                    arg2,
                    &raw mut from,
                    false_0 != 0,
                    2 as uint32_t,
                    true_0 != 0,
                ) {
                    zend_wrong_parameter_type_error(2 as uint32_t, Z_EXPECTED_STRING, arg2);
                    current_block = 2838126474612246294;
                } else {
                    current_block = 17281240262373992796;
                }
            }
            match current_block {
                2838126474612246294 => {}
                _ => {
                    if zval_get_type(arg3) as ::core::ffi::c_int == IS_STRING {
                        to = (*arg3).value.str_0 as *mut zend_string;
                        current_block = 3160140712158701372;
                    } else {
                        let mut _z1_1: *mut zval = &raw mut to_tmp;
                        let mut _z2_1: *const zval = arg3;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                            zend_gc_addref(&raw mut (*_gc_1).gc);
                        }
                        arg3 = &raw mut to_tmp;
                        if !zend_parse_arg_str_ex(
                            arg3,
                            &raw mut to,
                            false_0 != 0,
                            3 as uint32_t,
                            true_0 != 0,
                        ) {
                            zend_wrong_parameter_type_error(3 as uint32_t, Z_EXPECTED_STRING, arg3);
                            current_block = 2838126474612246294;
                        } else {
                            current_block = 3160140712158701372;
                        }
                    }
                    match current_block {
                        2838126474612246294 => {}
                        _ => {
                            if (*str).len == 0 as size_t {
                                let mut __z: *mut zval = return_value;
                                let mut __s: *mut zend_string =
                                    zend_empty_string as *mut zend_string;
                                (*__z).value.str_0 = __s as *mut zend_string;
                                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                            } else {
                                let mut __z_0: *mut zval = return_value;
                                let mut __s_0: *mut zend_string = php_strtr_ex(
                                    str,
                                    &raw mut (*from).val as *mut ::core::ffi::c_char,
                                    &raw mut (*to).val as *mut ::core::ffi::c_char,
                                    if (*from).len < (*to).len {
                                        (*from).len
                                    } else {
                                        (*to).len
                                    },
                                );
                                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                                (*__z_0).u1.type_info = (if zval_gc_flags((*__s_0).gc.u.type_info)
                                    & IS_STR_INTERNED as uint32_t
                                    != 0
                                {
                                    IS_INTERNED_STRING_EX
                                } else {
                                    IS_STRING_EX
                                })
                                    as uint32_t;
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut str_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut from_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
    if (arg3 == &raw mut to_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg3 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_strrev(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut n: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 1434579379687443766;
            } else {
                current_block_41 = 12147880666119273379;
            }
        } else {
            current_block_41 = 12147880666119273379;
        }
        match current_block_41 {
            1434579379687443766 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    n = zend_string_alloc((*str).len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    p = &raw mut (*n).val as *mut ::core::ffi::c_char;
    s = &raw mut (*str).val as *mut ::core::ffi::c_char;
    e = s.offset((*str).len as isize);
    e = e.offset(-1);
    while e >= s {
        let fresh83 = e;
        e = e.offset(-1);
        let fresh84 = p;
        p = p.offset(1);
        *fresh84 = *fresh83;
    }
    *p = '\0' as i32 as ::core::ffi::c_char;
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = n;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
unsafe extern "C" fn php_similar_str(
    mut txt1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut txt2: *const ::core::ffi::c_char,
    mut len2: size_t,
    mut pos1: *mut size_t,
    mut pos2: *mut size_t,
    mut max: *mut size_t,
    mut count: *mut size_t,
) {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut q: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end1: *const ::core::ffi::c_char =
        (txt1 as *mut ::core::ffi::c_char).offset(len1 as isize);
    let mut end2: *const ::core::ffi::c_char =
        (txt2 as *mut ::core::ffi::c_char).offset(len2 as isize);
    let mut l: size_t = 0;
    *max = 0 as size_t;
    *count = 0 as size_t;
    p = txt1 as *mut ::core::ffi::c_char;
    while p < end1 {
        q = txt2 as *mut ::core::ffi::c_char;
        while q < end2 {
            l = 0 as size_t;
            while p.offset(l as isize) < end1
                && q.offset(l as isize) < end2
                && *p.offset(l as isize) as ::core::ffi::c_int
                    == *q.offset(l as isize) as ::core::ffi::c_int
            {
                l = l.wrapping_add(1);
            }
            if l > *max {
                *max = l;
                *count = (*count).wrapping_add(1 as size_t);
                *pos1 = p.offset_from(txt1) as ::core::ffi::c_long as size_t;
                *pos2 = q.offset_from(txt2) as ::core::ffi::c_long as size_t;
            }
            q = q.offset(1);
        }
        p = p.offset(1);
    }
}
unsafe extern "C" fn php_similar_char(
    mut txt1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut txt2: *const ::core::ffi::c_char,
    mut len2: size_t,
) -> size_t {
    let mut sum: size_t = 0;
    let mut pos1: size_t = 0 as size_t;
    let mut pos2: size_t = 0 as size_t;
    let mut max: size_t = 0;
    let mut count: size_t = 0;
    php_similar_str(
        txt1,
        len1,
        txt2,
        len2,
        &raw mut pos1,
        &raw mut pos2,
        &raw mut max,
        &raw mut count,
    );
    sum = max;
    if sum != 0 {
        if pos1 != 0 && pos2 != 0 && count > 1 as size_t {
            sum = sum.wrapping_add(php_similar_char(txt1, pos1, txt2, pos2));
        }
        if pos1.wrapping_add(max) < len1 && pos2.wrapping_add(max) < len2 {
            sum = sum.wrapping_add(php_similar_char(
                txt1.offset(pos1 as isize).offset(max as isize),
                len1.wrapping_sub(pos1).wrapping_sub(max),
                txt2.offset(pos2 as isize).offset(max as isize),
                len2.wrapping_sub(pos2).wrapping_sub(max),
            ));
        }
    }
    return sum;
}
#[no_mangle]
pub unsafe extern "C" fn zif_similar_text(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut t1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut t2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut percent: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut compute_percentage: bool = (*execute_data).This.u2.num_args >= 3 as uint32_t;
    let mut sim: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_99: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_99 = 722119776535234387;
            } else {
                current_block_99 = 12147880666119273379;
            }
        } else {
            current_block_99 = 12147880666119273379;
        }
        match current_block_99 {
            722119776535234387 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut t1, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_99 = 722119776535234387;
                        } else {
                            current_block_99 = 14220266465818359136;
                        }
                    } else {
                        current_block_99 = 14220266465818359136;
                    }
                    match current_block_99 {
                        722119776535234387 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut t2,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_99 = 722119776535234387;
                                    } else {
                                        current_block_99 = 7318352876044315808;
                                    }
                                } else {
                                    current_block_99 = 7318352876044315808;
                                }
                                match current_block_99 {
                                    722119776535234387 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        zend_parse_arg_zval_deref(
                                            _arg,
                                            &raw mut percent,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*t1).len.wrapping_add((*t2).len) == 0 as size_t {
        if compute_percentage {
            let mut current_block_116: u64;
            let mut _zv_2: *mut zval = percent;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_2) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                let mut ref_0: *mut zend_reference = (*_zv_2).value.ref_0;
                if !(*ref_0).sources.ptr.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_double(
                        ref_0,
                        0 as ::core::ffi::c_int as ::core::ffi::c_double,
                    );
                    current_block_116 = 15947798178928648489;
                } else {
                    _zv_2 = &raw mut (*ref_0).val as *mut zval;
                    current_block_116 = 1739363794695357236;
                }
            } else {
                current_block_116 = 1739363794695357236;
            }
            match current_block_116 {
                1739363794695357236 => {
                    zval_ptr_safe_dtor(_zv_2 as *mut zval);
                    let mut __z_2: *mut zval = _zv_2;
                    (*__z_2).value.dval = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
                    (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                }
                _ => {}
            }
        }
        let mut __z_3: *mut zval = return_value;
        (*__z_3).value.lval = 0 as zend_long;
        (*__z_3).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    sim = php_similar_char(
        &raw mut (*t1).val as *mut ::core::ffi::c_char,
        (*t1).len,
        &raw mut (*t2).val as *mut ::core::ffi::c_char,
        (*t2).len,
    );
    if compute_percentage {
        let mut current_block_139: u64;
        let mut _zv_3: *mut zval = percent;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv_3) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            let mut ref_1: *mut zend_reference = (*_zv_3).value.ref_0;
            if !(*ref_1).sources.ptr.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_try_assign_typed_ref_double(
                    ref_1,
                    sim as ::core::ffi::c_double * 200.0f64
                        / (*t1).len.wrapping_add((*t2).len) as ::core::ffi::c_double,
                );
                current_block_139 = 11957990509374275265;
            } else {
                _zv_3 = &raw mut (*ref_1).val as *mut zval;
                current_block_139 = 15650704408606443395;
            }
        } else {
            current_block_139 = 15650704408606443395;
        }
        match current_block_139 {
            15650704408606443395 => {
                zval_ptr_safe_dtor(_zv_3 as *mut zval);
                let mut __z_4: *mut zval = _zv_3;
                (*__z_4).value.dval = sim as ::core::ffi::c_double * 200.0f64
                    / (*t1).len.wrapping_add((*t2).len) as ::core::ffi::c_double;
                (*__z_4).u1.type_info = IS_DOUBLE as uint32_t;
            }
            _ => {}
        }
    }
    let mut __z_5: *mut zval = return_value;
    (*__z_5).value.lval = sim as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_addcslashes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut what: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut what,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*str).len == 0 as size_t {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    if (*what).len == 0 as size_t {
        let mut __z_2: *mut zval = return_value;
        let mut __s_0: *mut zend_string = str;
        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
        if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    }
    let mut __z_3: *mut zval = return_value;
    let mut __s_1: *mut zend_string = php_addcslashes_str(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        &raw mut (*what).val as *mut ::core::ffi::c_char,
        (*what).len,
    );
    (*__z_3).value.str_0 = __s_1 as *mut zend_string;
    (*__z_3).u1.type_info =
        (if zval_gc_flags((*__s_1).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_addslashes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*str).len == 0 as size_t {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s_0: *mut zend_string = php_addslashes(str);
    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
    (*__z_1).u1.type_info =
        (if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_stripcslashes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    php_stripcslashes((*return_value).value.str_0 as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zif_stripslashes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    php_stripslashes((*return_value).value.str_0 as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn php_stripcslashes(mut str: *mut zend_string) {
    let mut source: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut nlen: size_t = (*str).len;
    let mut i: size_t = 0;
    let mut numtmp: [::core::ffi::c_char; 4] = [0; 4];
    source = &raw mut (*str).val as *mut ::core::ffi::c_char;
    end = source.offset((*str).len as isize);
    target = &raw mut (*str).val as *mut ::core::ffi::c_char;
    while source < end {
        if *source as ::core::ffi::c_int == '\\' as i32
            && source.offset(1 as ::core::ffi::c_int as isize) < end
        {
            source = source.offset(1);
            let mut current_block_41: u64;
            match *source as ::core::ffi::c_int {
                110 => {
                    let fresh39 = target;
                    target = target.offset(1);
                    *fresh39 = '\n' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                114 => {
                    let fresh40 = target;
                    target = target.offset(1);
                    *fresh40 = '\r' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                97 => {
                    let fresh41 = target;
                    target = target.offset(1);
                    *fresh41 = '\u{7}' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                116 => {
                    let fresh42 = target;
                    target = target.offset(1);
                    *fresh42 = '\t' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                118 => {
                    let fresh43 = target;
                    target = target.offset(1);
                    *fresh43 = '\u{b}' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                98 => {
                    let fresh44 = target;
                    target = target.offset(1);
                    *fresh44 = '\u{8}' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                102 => {
                    let fresh45 = target;
                    target = target.offset(1);
                    *fresh45 = '\u{c}' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                92 => {
                    let fresh46 = target;
                    target = target.offset(1);
                    *fresh46 = '\\' as i32 as ::core::ffi::c_char;
                    nlen = nlen.wrapping_sub(1);
                    current_block_41 = 572715077006366937;
                }
                120 => {
                    if source.offset(1 as ::core::ffi::c_int as isize) < end
                        && *(*__ctype_b_loc())
                            .offset(*source.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_uchar
                                as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int
                            != 0
                    {
                        source = source.offset(1);
                        numtmp[0 as ::core::ffi::c_int as usize] = *source;
                        if source.offset(1 as ::core::ffi::c_int as isize) < end
                            && *(*__ctype_b_loc()).offset(
                                *source.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_uchar
                                    as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                                & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int
                                != 0
                        {
                            source = source.offset(1);
                            numtmp[1 as ::core::ffi::c_int as usize] = *source;
                            numtmp[2 as ::core::ffi::c_int as usize] =
                                '\0' as i32 as ::core::ffi::c_char;
                            nlen = nlen.wrapping_sub(3 as size_t);
                        } else {
                            numtmp[1 as ::core::ffi::c_int as usize] =
                                '\0' as i32 as ::core::ffi::c_char;
                            nlen = nlen.wrapping_sub(2 as size_t);
                        }
                        let fresh47 = target;
                        target = target.offset(1);
                        *fresh47 = strtol(
                            &raw mut numtmp as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            16 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_char;
                        current_block_41 = 572715077006366937;
                    } else {
                        current_block_41 = 9045034793518124045;
                    }
                }
                _ => {
                    current_block_41 = 9045034793518124045;
                }
            }
            match current_block_41 {
                9045034793518124045 => {
                    i = 0 as size_t;
                    while source < end
                        && *source as ::core::ffi::c_int >= '0' as i32
                        && *source as ::core::ffi::c_int <= '7' as i32
                        && i < 3 as size_t
                    {
                        let fresh48 = source;
                        source = source.offset(1);
                        let fresh49 = i;
                        i = i.wrapping_add(1);
                        numtmp[fresh49 as usize] = *fresh48;
                    }
                    if i != 0 {
                        numtmp[i as usize] = '\0' as i32 as ::core::ffi::c_char;
                        let fresh50 = target;
                        target = target.offset(1);
                        *fresh50 = strtol(
                            &raw mut numtmp as *mut ::core::ffi::c_char,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            8 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_char;
                        nlen = nlen.wrapping_sub(i);
                        source = source.offset(-1);
                    } else {
                        let fresh51 = target;
                        target = target.offset(1);
                        *fresh51 = *source;
                        nlen = nlen.wrapping_sub(1);
                    }
                }
                _ => {}
            }
        } else {
            let fresh52 = target;
            target = target.offset(1);
            *fresh52 = *source;
        }
        source = source.offset(1);
    }
    if nlen != 0 as size_t {
        *target = '\0' as i32 as ::core::ffi::c_char;
    }
    (*str).len = nlen;
}
#[no_mangle]
pub unsafe extern "C" fn php_addcslashes_str(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut what: *const ::core::ffi::c_char,
    mut wlength: size_t,
) -> *mut zend_string {
    let mut flags: [::core::ffi::c_char; 256] = [0; 256];
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut source: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_char = 0;
    let mut newlen: size_t = 0;
    let mut new_str: *mut zend_string =
        zend_string_safe_alloc(4 as size_t, len, 0 as size_t, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    php_charmask(
        what as *const ::core::ffi::c_uchar,
        wlength,
        &raw mut flags as *mut ::core::ffi::c_char,
    );
    let mut current_block_14: u64;
    source = str;
    end = source.offset(len as isize);
    target = &raw mut (*new_str).val as *mut ::core::ffi::c_char;
    while source < end {
        c = *source;
        if flags[c as ::core::ffi::c_uchar as usize] != 0 {
            if (c as ::core::ffi::c_uchar as ::core::ffi::c_int) < 32 as ::core::ffi::c_int
                || c as ::core::ffi::c_uchar as ::core::ffi::c_int > 126 as ::core::ffi::c_int
            {
                let fresh29 = target;
                target = target.offset(1);
                *fresh29 = '\\' as i32 as ::core::ffi::c_char;
                match c as ::core::ffi::c_int {
                    10 => {
                        let fresh30 = target;
                        target = target.offset(1);
                        *fresh30 = 'n' as i32 as ::core::ffi::c_char;
                    }
                    9 => {
                        let fresh31 = target;
                        target = target.offset(1);
                        *fresh31 = 't' as i32 as ::core::ffi::c_char;
                    }
                    13 => {
                        let fresh32 = target;
                        target = target.offset(1);
                        *fresh32 = 'r' as i32 as ::core::ffi::c_char;
                    }
                    7 => {
                        let fresh33 = target;
                        target = target.offset(1);
                        *fresh33 = 'a' as i32 as ::core::ffi::c_char;
                    }
                    11 => {
                        let fresh34 = target;
                        target = target.offset(1);
                        *fresh34 = 'v' as i32 as ::core::ffi::c_char;
                    }
                    8 => {
                        let fresh35 = target;
                        target = target.offset(1);
                        *fresh35 = 'b' as i32 as ::core::ffi::c_char;
                    }
                    12 => {
                        let fresh36 = target;
                        target = target.offset(1);
                        *fresh36 = 'f' as i32 as ::core::ffi::c_char;
                    }
                    _ => {
                        target = target.offset(ap_php_snprintf(
                            target,
                            4 as size_t,
                            b"%03o\0" as *const u8 as *const ::core::ffi::c_char,
                            c as ::core::ffi::c_uchar as ::core::ffi::c_int,
                        ) as isize);
                    }
                }
                current_block_14 = 10680521327981672866;
            } else {
                let fresh37 = target;
                target = target.offset(1);
                *fresh37 = '\\' as i32 as ::core::ffi::c_char;
                current_block_14 = 15089075282327824602;
            }
        } else {
            current_block_14 = 15089075282327824602;
        }
        match current_block_14 {
            15089075282327824602 => {
                let fresh38 = target;
                target = target.offset(1);
                *fresh38 = c;
            }
            _ => {}
        }
        source = source.offset(1);
    }
    *target = 0 as ::core::ffi::c_char;
    newlen = target.offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as size_t;
    if newlen < len.wrapping_mul(4 as size_t) {
        new_str = zend_string_truncate(
            new_str as *mut zend_string,
            newlen,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    return new_str;
}
#[no_mangle]
pub unsafe extern "C" fn php_addcslashes(
    mut str: *mut zend_string,
    mut what: *const ::core::ffi::c_char,
    mut wlength: size_t,
) -> *mut zend_string {
    return php_addcslashes_str(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        what,
        wlength,
    );
}
static mut php_addslashes_ptr: Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string> =
    None;
#[no_mangle]
pub unsafe extern "C" fn php_addslashes(mut str: *mut zend_string) -> *mut zend_string {
    return php_addslashes_ptr.expect("non-null function pointer")(str);
}
#[inline(always)]
unsafe fn zend_cpu_supports_sse42() -> ::core::ffi::c_int {
    // Hand-written (round 7): c2rust cannot translate
    // `__builtin_cpu_init` / `__builtin_cpu_supports` in
    // Zend/zend_cpuinfo.h. Equivalent check: CPUID.1:ECX bit 20 is
    // SSE4.2, via the stable `__cpuid_count` intrinsic (same approach
    // as round 6's zend_cpuinfo.rs).
    let cpuid = ::core::arch::x86_64::__cpuid_count(1, 0);
    ((cpuid.ecx >> 20) & 1) as ::core::ffi::c_int
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_string_intrin(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if zend_cpu_supports_sse42() != 0 {
        php_addslashes_ptr = Some(
            php_addslashes_sse42 as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
        )
            as Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    } else {
        php_addslashes_ptr = Some(
            php_addslashes_default as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
        )
            as Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    }
    return SUCCESS;
}
#[no_mangle]
#[target_feature(enable = "sse4.2")]
pub unsafe extern "C" fn php_addslashes_sse42(mut str: *mut zend_string) -> *mut zend_string {
    let mut current_block: u64;
    static mut slashchars: [::core::ffi::c_char; 16] = unsafe {
        ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
            *b"'\"\\\0\0\0\0\0\0\0\0\0\0\0\0\0",
        )
    };
    let mut w128: __m128i = _mm_setzero_si128();
    let mut s128: __m128i = _mm_setzero_si128();
    let mut res: uint32_t = 0 as uint32_t;
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut source: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut offset: size_t = 0;
    let mut new_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if str.is_null() {
        return zend_empty_string as *mut zend_string;
    }
    source = &raw mut (*str).val as *mut ::core::ffi::c_char;
    end = source.offset((*str).len as isize);
    if (*str).len > 15 as size_t {
        w128 = _mm_load_si128(&raw const slashchars as *const ::core::ffi::c_char as *mut __m128i);
        loop {
            s128 = _mm_loadu_si128(source as *mut __m128i);
            res = _mm_cvtsi128_si32(_mm_cmpestrm(
                w128,
                4 as ::core::ffi::c_int,
                s128,
                16 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int | 0 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
            )) as uint32_t;
            if res != 0 {
                current_block = 8308885371825485652;
                break;
            }
            source = source.offset(16 as ::core::ffi::c_int as isize);
            if !(end.offset_from(source) as ::core::ffi::c_long > 15 as ::core::ffi::c_long) {
                current_block = 2979737022853876585;
                break;
            }
        }
    } else {
        current_block = 2979737022853876585;
    }
    loop {
        match current_block {
            2979737022853876585 => {
                if source < end {
                    match *source as ::core::ffi::c_int {
                        0 | 39 | 34 | 92 => {
                            current_block = 8308885371825485652;
                            continue;
                        }
                        _ => {}
                    }
                    source = source.offset(1);
                    current_block = 2979737022853876585;
                } else {
                    return zend_string_copy(str as *mut zend_string) as *mut zend_string;
                }
            }
            _ => {
                offset = source.offset_from(&raw mut (*str).val as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as size_t;
                new_str = zend_string_safe_alloc(
                    2 as size_t,
                    (*str).len.wrapping_sub(offset),
                    offset,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                memcpy(
                    &raw mut (*new_str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                    offset,
                );
                target =
                    (&raw mut (*new_str).val as *mut ::core::ffi::c_char).offset(offset as isize);
                if res != 0 {
                    let mut pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    loop {
                        let mut i: ::core::ffi::c_int = 0;
                        let mut n: ::core::ffi::c_int = zend_ulong_ntz(res as zend_ulong);
                        i = 0 as ::core::ffi::c_int;
                        while i < n {
                            let fresh7 = target;
                            target = target.offset(1);
                            *fresh7 = *source.offset((pos + i) as isize);
                            i += 1;
                        }
                        pos += n;
                        let fresh8 = target;
                        target = target.offset(1);
                        *fresh8 = '\\' as i32 as ::core::ffi::c_char;
                        if *source.offset(pos as isize) as ::core::ffi::c_int == '\0' as i32 {
                            let fresh9 = target;
                            target = target.offset(1);
                            *fresh9 = '0' as i32 as ::core::ffi::c_char;
                        } else {
                            let fresh10 = target;
                            target = target.offset(1);
                            *fresh10 = *source.offset(pos as isize);
                        }
                        pos += 1;
                        res = res >> n + 1 as ::core::ffi::c_int;
                        if !(res != 0) {
                            break;
                        }
                    }
                    while pos < 16 as ::core::ffi::c_int {
                        let fresh11 = target;
                        target = target.offset(1);
                        *fresh11 = *source.offset(pos as isize);
                        pos += 1;
                    }
                    source = source.offset(16 as ::core::ffi::c_int as isize);
                } else if end.offset_from(source) as ::core::ffi::c_long > 15 as ::core::ffi::c_long
                {
                    w128 = _mm_load_si128(
                        &raw const slashchars as *const ::core::ffi::c_char as *mut __m128i,
                    );
                }
                while end.offset_from(source) as ::core::ffi::c_long > 15 as ::core::ffi::c_long {
                    let mut pos_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    s128 = _mm_loadu_si128(source as *mut __m128i);
                    res = _mm_cvtsi128_si32(_mm_cmpestrm(
                        w128,
                        4 as ::core::ffi::c_int,
                        s128,
                        16 as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int | 0 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
                    )) as uint32_t;
                    if res != 0 {
                        loop {
                            let mut i_0: ::core::ffi::c_int = 0;
                            let mut n_0: ::core::ffi::c_int = zend_ulong_ntz(res as zend_ulong);
                            i_0 = 0 as ::core::ffi::c_int;
                            while i_0 < n_0 {
                                let fresh12 = target;
                                target = target.offset(1);
                                *fresh12 = *source.offset((pos_0 + i_0) as isize);
                                i_0 += 1;
                            }
                            pos_0 += n_0;
                            let fresh13 = target;
                            target = target.offset(1);
                            *fresh13 = '\\' as i32 as ::core::ffi::c_char;
                            if *source.offset(pos_0 as isize) as ::core::ffi::c_int == '\0' as i32 {
                                let fresh14 = target;
                                target = target.offset(1);
                                *fresh14 = '0' as i32 as ::core::ffi::c_char;
                            } else {
                                let fresh15 = target;
                                target = target.offset(1);
                                *fresh15 = *source.offset(pos_0 as isize);
                            }
                            pos_0 += 1;
                            res = res >> n_0 + 1 as ::core::ffi::c_int;
                            if !(res != 0) {
                                break;
                            }
                        }
                        while pos_0 < 16 as ::core::ffi::c_int {
                            let fresh16 = target;
                            target = target.offset(1);
                            *fresh16 = *source.offset(pos_0 as isize);
                            pos_0 += 1;
                        }
                    } else {
                        _mm_storeu_si128(target as *mut __m128i_u, s128);
                        target = target.offset(16 as ::core::ffi::c_int as isize);
                    }
                    source = source.offset(16 as ::core::ffi::c_int as isize);
                }
                while source < end {
                    let mut current_block_70: u64;
                    match *source as ::core::ffi::c_int {
                        0 => {
                            let fresh17 = target;
                            target = target.offset(1);
                            *fresh17 = '\\' as i32 as ::core::ffi::c_char;
                            let fresh18 = target;
                            target = target.offset(1);
                            *fresh18 = '0' as i32 as ::core::ffi::c_char;
                            current_block_70 = 16029476503615101993;
                        }
                        39 | 34 | 92 => {
                            let fresh19 = target;
                            target = target.offset(1);
                            *fresh19 = '\\' as i32 as ::core::ffi::c_char;
                            current_block_70 = 18431225737164312147;
                        }
                        _ => {
                            current_block_70 = 18431225737164312147;
                        }
                    }
                    match current_block_70 {
                        18431225737164312147 => {
                            let fresh20 = target;
                            target = target.offset(1);
                            *fresh20 = *source;
                        }
                        _ => {}
                    }
                    source = source.offset(1);
                }
                *target = '\0' as i32 as ::core::ffi::c_char;
                if (*new_str).len.wrapping_sub(
                    target.offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as size_t,
                ) > 16 as size_t
                {
                    new_str = zend_string_truncate(
                        new_str as *mut zend_string,
                        target.offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                } else {
                    (*new_str).len = target
                        .offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as size_t;
                }
                return new_str;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_addslashes_default(mut str: *mut zend_string) -> *mut zend_string {
    let mut current_block: u64;
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut source: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut offset: size_t = 0;
    let mut new_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if str.is_null() {
        return zend_empty_string as *mut zend_string;
    }
    source = &raw mut (*str).val as *mut ::core::ffi::c_char;
    end = source.offset((*str).len as isize);
    loop {
        if !(source < end) {
            current_block = 3640593987805443782;
            break;
        }
        match *source as ::core::ffi::c_int {
            0 | 39 | 34 | 92 => {
                current_block = 18317768843337965688;
                break;
            }
            _ => {}
        }
        source = source.offset(1);
    }
    match current_block {
        3640593987805443782 => {
            return zend_string_copy(str as *mut zend_string) as *mut zend_string;
        }
        _ => {
            offset = source.offset_from(&raw mut (*str).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t;
            new_str = zend_string_safe_alloc(
                2 as size_t,
                (*str).len.wrapping_sub(offset),
                offset,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            memcpy(
                &raw mut (*new_str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                offset,
            );
            target = (&raw mut (*new_str).val as *mut ::core::ffi::c_char).offset(offset as isize);
            while source < end {
                let mut current_block_15: u64;
                match *source as ::core::ffi::c_int {
                    0 => {
                        let fresh3 = target;
                        target = target.offset(1);
                        *fresh3 = '\\' as i32 as ::core::ffi::c_char;
                        let fresh4 = target;
                        target = target.offset(1);
                        *fresh4 = '0' as i32 as ::core::ffi::c_char;
                        current_block_15 = 11584701595673473500;
                    }
                    39 | 34 | 92 => {
                        let fresh5 = target;
                        target = target.offset(1);
                        *fresh5 = '\\' as i32 as ::core::ffi::c_char;
                        current_block_15 = 8894223370446605952;
                    }
                    _ => {
                        current_block_15 = 8894223370446605952;
                    }
                }
                match current_block_15 {
                    8894223370446605952 => {
                        let fresh6 = target;
                        target = target.offset(1);
                        *fresh6 = *source;
                    }
                    _ => {}
                }
                source = source.offset(1);
            }
            *target = '\0' as i32 as ::core::ffi::c_char;
            if (*new_str).len.wrapping_sub(
                target.offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as size_t,
            ) > 16 as size_t
            {
                new_str = zend_string_truncate(
                    new_str as *mut zend_string,
                    target.offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            } else {
                (*new_str).len = target
                    .offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as size_t;
            }
            return new_str;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn php_stripslashes_impl(
    mut str: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_char {
    while len > 0 as size_t {
        if *str as ::core::ffi::c_int == '\\' as i32 {
            str = str.offset(1);
            len = len.wrapping_sub(1);
            if len > 0 as size_t {
                if *str as ::core::ffi::c_int == '0' as i32 {
                    let fresh24 = out;
                    out = out.offset(1);
                    *fresh24 = '\0' as i32 as ::core::ffi::c_char;
                    str = str.offset(1);
                } else {
                    let fresh25 = str;
                    str = str.offset(1);
                    let fresh26 = out;
                    out = out.offset(1);
                    *fresh26 = *fresh25;
                }
                len = len.wrapping_sub(1);
            }
        } else {
            let fresh27 = str;
            str = str.offset(1);
            let fresh28 = out;
            out = out.offset(1);
            *fresh28 = *fresh27;
            len = len.wrapping_sub(1);
        }
    }
    return out;
}
#[no_mangle]
pub unsafe extern "C" fn php_stripslashes(mut str: *mut zend_string) {
    let mut s: *const ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
    let mut t: *mut ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
    let mut l: size_t = (*str).len;
    if l > 15 as size_t {
        let slash: __m128i = _mm_set1_epi8('\\' as i32 as ::core::ffi::c_char) as __m128i;
        loop {
            let mut in_0: __m128i = _mm_loadu_si128(s as *mut __m128i);
            let mut any_slash: __m128i = _mm_cmpeq_epi8(in_0, slash);
            let mut res: uint32_t = _mm_movemask_epi8(any_slash) as uint32_t;
            if res != 0 {
                let mut i: ::core::ffi::c_int = 0;
                let mut n: ::core::ffi::c_int = zend_ulong_ntz(res as zend_ulong);
                let mut e: *const ::core::ffi::c_char = s.offset(15 as ::core::ffi::c_int as isize);
                l = l.wrapping_sub(n as size_t);
                i = 0 as ::core::ffi::c_int;
                while i < n {
                    let fresh22 = s;
                    s = s.offset(1);
                    let fresh23 = t;
                    t = t.offset(1);
                    *fresh23 = *fresh22;
                    i += 1;
                }
                while s < e {
                    if *s as ::core::ffi::c_int == '\\' as i32 {
                        s = s.offset(1);
                        l = l.wrapping_sub(1);
                        if *s as ::core::ffi::c_int == '0' as i32 {
                            *t = '\0' as i32 as ::core::ffi::c_char;
                        } else {
                            *t = *s;
                        }
                    } else {
                        *t = *s;
                    }
                    t = t.offset(1);
                    l = l.wrapping_sub(1);
                    s = s.offset(1);
                }
            } else {
                _mm_storeu_si128(t as *mut __m128i_u, in_0);
                s = s.offset(16 as ::core::ffi::c_int as isize);
                t = t.offset(16 as ::core::ffi::c_int as isize);
                l = l.wrapping_sub(16 as size_t);
            }
            if !(l > 15 as size_t) {
                break;
            }
        }
    }
    t = php_stripslashes_impl(s, t, l);
    if t != (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) {
        (*str).len = t.offset_from(&raw mut (*str).val as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as size_t;
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
pub const _HEB_BLOCK_TYPE_ENG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const _HEB_BLOCK_TYPE_HEB: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn php_str_replace_in_subject(
    mut search_str: *mut zend_string,
    mut search_ht: *mut HashTable,
    mut replace_str: *mut zend_string,
    mut replace_ht: *mut HashTable,
    mut subject_str: *mut zend_string,
    mut result: *mut zval,
    mut case_sensitivity: bool,
) -> zend_long {
    let mut search_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp_result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut replace_value: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut replace_len: size_t = 0 as size_t;
    let mut replace_count: zend_long = 0 as zend_long;
    let mut lc_subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut replace_idx: uint32_t = 0;
    if (*subject_str).len == 0 as size_t {
        let mut __z: *mut zval = result;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return 0 as zend_long;
    }
    if !search_ht.is_null() {
        zend_string_addref(subject_str as *mut zend_string);
        if !replace_ht.is_null() {
            replace_idx = 0 as uint32_t;
        } else {
            replace_value = &raw mut (*replace_str).val as *mut ::core::ffi::c_char;
            replace_len = (*replace_str).len;
        }
        let mut __ht: *const HashTable = search_ht;
        let mut _count: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
        let mut current_block_92: u64;
        while _count > 0 as uint32_t {
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                search_entry = _z;
                let mut tmp_search_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut search_str_0: *mut zend_string =
                    zval_get_tmp_string(search_entry as *mut zval, &raw mut tmp_search_str);
                let mut replace_entry_str: *mut zend_string =
                    ::core::ptr::null_mut::<zend_string>();
                let mut tmp_replace_entry_str: *mut zend_string =
                    ::core::ptr::null_mut::<zend_string>();
                if !replace_ht.is_null() {
                    let mut replace_entry: *mut zval = ::core::ptr::null_mut::<zval>();
                    if (*replace_ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                        while replace_idx < (*replace_ht).nNumUsed {
                            replace_entry = (*replace_ht)
                                .c2rust_unnamed
                                .arPacked
                                .offset(replace_idx as isize)
                                as *mut zval
                                as *mut zval;
                            if zval_get_type(replace_entry) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            replace_idx = replace_idx.wrapping_add(1);
                        }
                    } else {
                        while replace_idx < (*replace_ht).nNumUsed {
                            replace_entry = &raw mut (*(*replace_ht)
                                .c2rust_unnamed
                                .arData
                                .offset(replace_idx as isize))
                            .val as *mut zval;
                            if zval_get_type(replace_entry) as ::core::ffi::c_int != IS_UNDEF {
                                break;
                            }
                            replace_idx = replace_idx.wrapping_add(1);
                        }
                    }
                    if replace_idx < (*replace_ht).nNumUsed {
                        replace_entry_str = zval_get_tmp_string(
                            replace_entry as *mut zval,
                            &raw mut tmp_replace_entry_str,
                        );
                        replace_value =
                            &raw mut (*replace_entry_str).val as *mut ::core::ffi::c_char;
                        replace_len = (*replace_entry_str).len;
                        replace_idx = replace_idx.wrapping_add(1);
                    } else {
                        replace_value = b"\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                        replace_len = 0 as size_t;
                    }
                }
                if (*search_str_0).len == 1 as size_t {
                    let mut old_replace_count: zend_long = replace_count;
                    tmp_result = php_char_to_str_ex(
                        subject_str,
                        *(&raw mut (*search_str_0).val as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize),
                        replace_value,
                        replace_len,
                        case_sensitivity,
                        &raw mut replace_count,
                    );
                    if !lc_subject_str.is_null() && replace_count != old_replace_count {
                        zend_string_release_ex(
                            lc_subject_str as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        lc_subject_str = ::core::ptr::null_mut::<zend_string>();
                    }
                    current_block_92 = 5807581744382915773;
                } else if (*search_str_0).len > 1 as size_t {
                    if case_sensitivity {
                        tmp_result = php_str_to_str_ex(
                            subject_str,
                            &raw mut (*search_str_0).val as *mut ::core::ffi::c_char,
                            (*search_str_0).len,
                            replace_value,
                            replace_len,
                            &raw mut replace_count,
                        );
                    } else {
                        let mut old_replace_count_0: zend_long = replace_count;
                        if lc_subject_str.is_null() {
                            lc_subject_str = zend_string_tolower(subject_str);
                        }
                        tmp_result = php_str_to_str_i_ex(
                            subject_str,
                            &raw mut (*lc_subject_str).val as *mut ::core::ffi::c_char,
                            search_str_0,
                            replace_value,
                            replace_len,
                            &raw mut replace_count,
                        );
                        if replace_count != old_replace_count_0 {
                            zend_string_release_ex(
                                lc_subject_str as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            lc_subject_str = ::core::ptr::null_mut::<zend_string>();
                        }
                    }
                    current_block_92 = 5807581744382915773;
                } else {
                    zend_tmp_string_release(tmp_search_str);
                    zend_tmp_string_release(tmp_replace_entry_str);
                    current_block_92 = 2838571290723028321;
                }
                match current_block_92 {
                    2838571290723028321 => {}
                    _ => {
                        zend_tmp_string_release(tmp_search_str);
                        zend_tmp_string_release(tmp_replace_entry_str);
                        if tmp_result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            zend_string_release_ex(
                                subject_str as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let mut __z_0: *mut zval = result;
                            let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
                            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                            if !lc_subject_str.is_null() {
                                zend_string_release_ex(
                                    lc_subject_str as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                            }
                            return replace_count;
                        }
                        if subject_str == tmp_result {
                            zend_string_delref(subject_str as *mut zend_string);
                        } else {
                            zend_string_release_ex(
                                subject_str as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            subject_str = tmp_result;
                            if (*subject_str).len == 0 as size_t {
                                zend_string_release_ex(
                                    subject_str as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let mut __z_1: *mut zval = result;
                                let mut __s_1: *mut zend_string =
                                    zend_empty_string as *mut zend_string;
                                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                                (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                                if !lc_subject_str.is_null() {
                                    zend_string_release_ex(
                                        lc_subject_str as *mut zend_string,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                }
                                return replace_count;
                            }
                        }
                    }
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        let mut __z_2: *mut zval = result;
        let mut __s_2: *mut zend_string = subject_str;
        (*__z_2).value.str_0 = __s_2 as *mut zend_string;
        (*__z_2).u1.type_info =
            (if zval_gc_flags((*__s_2).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        if !lc_subject_str.is_null() {
            zend_string_release_ex(
                lc_subject_str as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
    } else if (*search_str).len == 1 as size_t {
        tmp_result = php_char_to_str_ex(
            subject_str,
            *(&raw mut (*search_str).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize),
            &raw mut (*replace_str).val as *mut ::core::ffi::c_char,
            (*replace_str).len,
            case_sensitivity,
            &raw mut replace_count,
        );
        if tmp_result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            let mut __z_3: *mut zval = result;
            let mut __s_3: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_3).value.str_0 = __s_3 as *mut zend_string;
            (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return replace_count;
        }
        let mut __z_4: *mut zval = result;
        let mut __s_4: *mut zend_string = tmp_result;
        (*__z_4).value.str_0 = __s_4 as *mut zend_string;
        (*__z_4).u1.type_info =
            (if zval_gc_flags((*__s_4).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else if (*search_str).len > 1 as size_t {
        if case_sensitivity {
            tmp_result = php_str_to_str_ex(
                subject_str,
                &raw mut (*search_str).val as *mut ::core::ffi::c_char,
                (*search_str).len,
                &raw mut (*replace_str).val as *mut ::core::ffi::c_char,
                (*replace_str).len,
                &raw mut replace_count,
            );
        } else {
            lc_subject_str = zend_string_tolower(subject_str);
            tmp_result = php_str_to_str_i_ex(
                subject_str,
                &raw mut (*lc_subject_str).val as *mut ::core::ffi::c_char,
                search_str,
                &raw mut (*replace_str).val as *mut ::core::ffi::c_char,
                (*replace_str).len,
                &raw mut replace_count,
            );
            zend_string_release_ex(
                lc_subject_str as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        if tmp_result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            let mut __z_5: *mut zval = result;
            let mut __s_5: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_5).value.str_0 = __s_5 as *mut zend_string;
            (*__z_5).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return replace_count;
        }
        let mut __z_6: *mut zval = result;
        let mut __s_6: *mut zend_string = tmp_result;
        (*__z_6).value.str_0 = __s_6 as *mut zend_string;
        (*__z_6).u1.type_info =
            (if zval_gc_flags((*__s_6).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        let mut __z_7: *mut zval = result;
        let mut __s_7: *mut zend_string = subject_str;
        (*__z_7).value.str_0 = __s_7 as *mut zend_string;
        if zval_gc_flags((*__s_7).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_7).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_7).gc);
            (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
        }
    }
    return replace_count;
}
unsafe extern "C" fn _php_str_replace_common(
    mut return_value: *mut zval,
    mut search_ht: *mut HashTable,
    mut search_str: *mut zend_string,
    mut replace_ht: *mut HashTable,
    mut replace_str: *mut zend_string,
    mut subject_ht: *mut HashTable,
    mut subject_str: *mut zend_string,
    mut zcount: *mut zval,
    mut case_sensitivity: bool,
) {
    let mut subject_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_key: zend_ulong = 0;
    let mut count: zend_long = 0 as zend_long;
    if !search_str.is_null() && !replace_ht.is_null() {
        zend_argument_type_error(
            2 as uint32_t,
            b"must be of type string when argument #1 ($search) is a string\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !search_ht.is_null() {
        zend_gc_try_addref(&raw mut (*search_ht).gc);
    }
    if !replace_ht.is_null() {
        zend_gc_try_addref(&raw mut (*replace_ht).gc);
    }
    if !subject_ht.is_null() {
        zend_gc_try_addref(&raw mut (*subject_ht).gc);
    }
    if !subject_ht.is_null() {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        let mut __ht: *const HashTable = subject_ht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while _count > 0 as uint32_t {
            let mut _z: *mut zval = __z_0;
            if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                __z_0 = __z_0.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_key = __h;
                string_key = __key;
                subject_entry = _z;
                let mut tmp_subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                if (zval_get_type(subject_entry) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    subject_entry = &raw mut (*(*subject_entry).value.ref_0).val as *mut zval;
                }
                subject_str =
                    zval_get_tmp_string(subject_entry as *mut zval, &raw mut tmp_subject_str);
                count += php_str_replace_in_subject(
                    search_str,
                    search_ht,
                    replace_str,
                    replace_ht,
                    subject_str,
                    &raw mut result,
                    case_sensitivity,
                );
                zend_tmp_string_release(tmp_subject_str);
                if !string_key.is_null() {
                    zend_hash_add_new(
                        (*return_value).value.arr as *mut HashTable,
                        string_key as *mut zend_string,
                        &raw mut result,
                    );
                } else {
                    zend_hash_index_add_new(
                        (*return_value).value.arr as *mut HashTable,
                        num_key,
                        &raw mut result,
                    );
                }
            }
            _count = _count.wrapping_sub(1);
        }
    } else {
        count = php_str_replace_in_subject(
            search_str,
            search_ht,
            replace_str,
            replace_ht,
            subject_str,
            return_value,
            case_sensitivity,
        );
    }
    if !zcount.is_null() {
        let mut current_block_68: u64;
        let mut _zv: *mut zval = zcount;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
            if !(*ref_0).sources.ptr.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_try_assign_typed_ref_long(ref_0, count);
                current_block_68 = 2631791190359682872;
            } else {
                _zv = &raw mut (*ref_0).val as *mut zval;
                current_block_68 = 4888910987971495881;
            }
        } else {
            current_block_68 = 4888910987971495881;
        }
        match current_block_68 {
            4888910987971495881 => {
                zval_ptr_safe_dtor(_zv as *mut zval);
                let mut __z_1: *mut zval = _zv;
                (*__z_1).value.lval = count;
                (*__z_1).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
    if !search_ht.is_null() {
        let mut _p_0: *mut zend_refcounted_h = &raw mut (*search_ht).gc;
        if (*_p_0).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
            if zend_gc_delref(_p_0) == 0 as uint32_t {
                rc_dtor_func(_p_0 as *mut zend_refcounted);
            } else {
                gc_check_possible_root_no_ref(_p_0 as *mut zend_refcounted);
            }
        }
    }
    if !replace_ht.is_null() {
        let mut _p_1: *mut zend_refcounted_h = &raw mut (*replace_ht).gc;
        if (*_p_1).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
            if zend_gc_delref(_p_1) == 0 as uint32_t {
                rc_dtor_func(_p_1 as *mut zend_refcounted);
            } else {
                gc_check_possible_root_no_ref(_p_1 as *mut zend_refcounted);
            }
        }
    }
    if !subject_ht.is_null() {
        let mut _p_2: *mut zend_refcounted_h = &raw mut (*subject_ht).gc;
        if (*_p_2).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
            if zend_gc_delref(_p_2) == 0 as uint32_t {
                rc_dtor_func(_p_2 as *mut zend_refcounted);
            } else {
                gc_check_possible_root_no_ref(_p_2 as *mut zend_refcounted);
            }
        }
    }
}
unsafe extern "C" fn php_str_replace_common(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut case_sensitivity: bool,
) {
    let mut search_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut search_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut replace_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut replace_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut zcount: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_131: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_131 = 914440069034635393;
            } else {
                current_block_131 = 2668756484064249700;
            }
        } else {
            current_block_131 = 2668756484064249700;
        }
        match current_block_131 {
            914440069034635393 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut search_ht,
                    &raw mut search_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_131 = 914440069034635393;
                        } else {
                            current_block_131 = 9627623479216730126;
                        }
                    } else {
                        current_block_131 = 9627623479216730126;
                    }
                    match current_block_131 {
                        914440069034635393 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut replace_ht,
                                &raw mut replace_str,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_131 = 914440069034635393;
                                    } else {
                                        current_block_131 = 17787701279558130514;
                                    }
                                } else {
                                    current_block_131 = 17787701279558130514;
                                }
                                match current_block_131 {
                                    914440069034635393 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_array_ht_or_str(
                                            _arg,
                                            &raw mut subject_ht,
                                            &raw mut subject_str,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL
                                                    as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_131 = 914440069034635393;
                                                } else {
                                                    current_block_131 = 2463987395154258233;
                                                }
                                            } else {
                                                current_block_131 = 2463987395154258233;
                                            }
                                            match current_block_131 {
                                                914440069034635393 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    zend_parse_arg_zval_deref(
                                                        _arg,
                                                        &raw mut zcount,
                                                        0 as ::core::ffi::c_int != 0,
                                                    );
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    _php_str_replace_common(
        return_value,
        search_ht,
        search_str,
        replace_ht,
        replace_str,
        subject_ht,
        subject_str,
        zcount,
        case_sensitivity,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_replace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_str_replace_common(execute_data, return_value, 1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_str_replace_3(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
) {
    let mut current_block: u64;
    let mut search_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut replace_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut subject_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut search_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut replace_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut subject_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut search_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut replace_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut subject_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        search_ht = ::core::ptr::null_mut::<HashTable>();
        search_str = (*arg1).value.str_0 as *mut zend_string;
        current_block = 11584701595673473500;
    } else if (zval_get_type(arg1) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        search_ht = (*arg1).value.arr as *mut HashTable;
        search_str = ::core::ptr::null_mut::<zend_string>();
        current_block = 11584701595673473500;
    } else {
        search_ht = ::core::ptr::null_mut::<HashTable>();
        let mut _z1: *mut zval = &raw mut search_tmp;
        let mut _z2: *const zval = arg1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arg1 = &raw mut search_tmp;
        if !zend_flf_parse_arg_str_slow(arg1, &raw mut search_str, 1 as uint32_t) {
            zend_wrong_parameter_type_error(1 as uint32_t, Z_EXPECTED_ARRAY_OR_STRING, arg1);
            current_block = 16203797167131938757;
        } else {
            current_block = 11584701595673473500;
        }
    }
    match current_block {
        11584701595673473500 => {
            if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
                replace_ht = ::core::ptr::null_mut::<HashTable>();
                replace_str = (*arg2).value.str_0 as *mut zend_string;
                current_block = 6450597802325118133;
            } else if (zval_get_type(arg2) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                replace_ht = (*arg2).value.arr as *mut HashTable;
                replace_str = ::core::ptr::null_mut::<zend_string>();
                current_block = 6450597802325118133;
            } else {
                replace_ht = ::core::ptr::null_mut::<HashTable>();
                let mut _z1_0: *mut zval = &raw mut replace_tmp;
                let mut _z2_0: *const zval = arg2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                arg2 = &raw mut replace_tmp;
                if !zend_flf_parse_arg_str_slow(arg2, &raw mut replace_str, 2 as uint32_t) {
                    zend_wrong_parameter_type_error(
                        2 as uint32_t,
                        Z_EXPECTED_ARRAY_OR_STRING,
                        arg2,
                    );
                    current_block = 16203797167131938757;
                } else {
                    current_block = 6450597802325118133;
                }
            }
            match current_block {
                16203797167131938757 => {}
                _ => {
                    if zval_get_type(arg3) as ::core::ffi::c_int == IS_STRING {
                        subject_ht = ::core::ptr::null_mut::<HashTable>();
                        subject_str = (*arg3).value.str_0 as *mut zend_string;
                        current_block = 11441799814184323368;
                    } else if (zval_get_type(arg3) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        subject_ht = (*arg3).value.arr as *mut HashTable;
                        subject_str = ::core::ptr::null_mut::<zend_string>();
                        current_block = 11441799814184323368;
                    } else {
                        subject_ht = ::core::ptr::null_mut::<HashTable>();
                        let mut _z1_1: *mut zval = &raw mut subject_tmp;
                        let mut _z2_1: *const zval = arg3;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                            zend_gc_addref(&raw mut (*_gc_1).gc);
                        }
                        arg3 = &raw mut subject_tmp;
                        if !zend_flf_parse_arg_str_slow(arg3, &raw mut subject_str, 3 as uint32_t) {
                            zend_wrong_parameter_type_error(
                                3 as uint32_t,
                                Z_EXPECTED_ARRAY_OR_STRING,
                                arg3,
                            );
                            current_block = 16203797167131938757;
                        } else {
                            current_block = 11441799814184323368;
                        }
                    }
                    match current_block {
                        16203797167131938757 => {}
                        _ => {
                            _php_str_replace_common(
                                return_value,
                                search_ht,
                                search_str,
                                replace_ht,
                                replace_str,
                                subject_ht,
                                subject_str,
                                ::core::ptr::null_mut::<zval>(),
                                true_0 != 0,
                            );
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if (arg1 == &raw mut search_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg1 as *mut zval);
    }
    if (arg2 == &raw mut replace_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg2 as *mut zval);
    }
    if (arg3 == &raw mut subject_tmp) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(arg3 as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_ireplace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_str_replace_common(execute_data, return_value, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_hebrev(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut heb_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut block_start: size_t = 0;
    let mut block_end: size_t = 0;
    let mut block_type: size_t = 0;
    let mut i: size_t = 0;
    let mut max_chars: zend_long = 0 as zend_long;
    let mut char_count: zend_long = 0;
    let mut begin: size_t = 0;
    let mut end: size_t = 0;
    let mut orig_begin: size_t = 0;
    let mut str_len: size_t = 0;
    let mut broken_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 10809827304263610514;
            } else {
                current_block_71 = 2668756484064249700;
            }
        } else {
            current_block_71 = 2668756484064249700;
        }
        match current_block_71 {
            10809827304263610514 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut str,
                    &raw mut str_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 10809827304263610514;
                        } else {
                            current_block_71 = 9627623479216730126;
                        }
                    } else {
                        current_block_71 = 9627623479216730126;
                    }
                    match current_block_71 {
                        10809827304263610514 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut max_chars,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if str_len == 0 as size_t {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    tmp = str;
    block_end = 0 as size_t;
    block_start = block_end;
    heb_str = (if 0 != 0 {
        if str_len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if str_len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if str_len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if str_len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if str_len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if str_len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if str_len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if str_len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if str_len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if str_len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if str_len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if str_len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if str_len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if str_len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if str_len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if str_len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if str_len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if str_len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if str_len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if str_len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if str_len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if str_len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if str_len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if str_len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if str_len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if str_len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if str_len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if str_len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if str_len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if str_len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if str_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(str_len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(str_len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(str_len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    target = heb_str.offset(str_len as isize);
    *target = 0 as ::core::ffi::c_char;
    target = target.offset(-1);
    if if *tmp as ::core::ffi::c_uchar as ::core::ffi::c_int >= 224 as ::core::ffi::c_int
        && *tmp as ::core::ffi::c_uchar as ::core::ffi::c_int <= 250 as ::core::ffi::c_int
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        block_type = _HEB_BLOCK_TYPE_HEB as size_t;
    } else {
        block_type = _HEB_BLOCK_TYPE_ENG as size_t;
    }
    loop {
        if block_type == _HEB_BLOCK_TYPE_HEB as size_t {
            while ((if *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                >= 224 as ::core::ffi::c_int
                && *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    as ::core::ffi::c_uchar as ::core::ffi::c_int
                    <= 250 as ::core::ffi::c_int
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
                || (if *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    as ::core::ffi::c_uchar as ::core::ffi::c_int
                    == ' ' as i32
                    || *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == '\t' as i32
                {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) != 0
                || *(*__ctype_b_loc()).offset(*tmp.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & _ISpunct as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
                || *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\n' as i32)
                && block_end < str_len.wrapping_sub(1 as size_t)
            {
                tmp = tmp.offset(1);
                block_end = block_end.wrapping_add(1);
            }
            i = block_start.wrapping_add(1 as size_t);
            while i <= block_end.wrapping_add(1 as size_t) {
                *target = *str.offset(i.wrapping_sub(1 as size_t) as isize);
                match *target as ::core::ffi::c_int {
                    40 => {
                        *target = ')' as i32 as ::core::ffi::c_char;
                    }
                    41 => {
                        *target = '(' as i32 as ::core::ffi::c_char;
                    }
                    91 => {
                        *target = ']' as i32 as ::core::ffi::c_char;
                    }
                    93 => {
                        *target = '[' as i32 as ::core::ffi::c_char;
                    }
                    123 => {
                        *target = '}' as i32 as ::core::ffi::c_char;
                    }
                    125 => {
                        *target = '{' as i32 as ::core::ffi::c_char;
                    }
                    60 => {
                        *target = '>' as i32 as ::core::ffi::c_char;
                    }
                    62 => {
                        *target = '<' as i32 as ::core::ffi::c_char;
                    }
                    92 => {
                        *target = '/' as i32 as ::core::ffi::c_char;
                    }
                    47 => {
                        *target = '\\' as i32 as ::core::ffi::c_char;
                    }
                    _ => {}
                }
                target = target.offset(-1);
                i = i.wrapping_add(1);
            }
            block_type = _HEB_BLOCK_TYPE_ENG as size_t;
        } else {
            while (if *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int
                >= 224 as ::core::ffi::c_int
                && *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int
                    <= 250 as ::core::ffi::c_int
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) == 0
                && *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '\n' as i32
                && block_end < str_len.wrapping_sub(1 as size_t)
            {
                tmp = tmp.offset(1);
                block_end = block_end.wrapping_add(1);
            }
            while ((if *tmp as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int
                == ' ' as i32
                || *tmp as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int
                    == '\t' as i32
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
                || *(*__ctype_b_loc())
                    .offset(*tmp as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISpunct as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0)
                && *tmp as ::core::ffi::c_int != '/' as i32
                && *tmp as ::core::ffi::c_int != '-' as i32
                && block_end > block_start
            {
                tmp = tmp.offset(-1);
                block_end = block_end.wrapping_sub(1);
            }
            i = block_end.wrapping_add(1 as size_t);
            while i >= block_start.wrapping_add(1 as size_t) {
                *target = *str.offset(i.wrapping_sub(1 as size_t) as isize);
                target = target.offset(-1);
                i = i.wrapping_sub(1);
            }
            block_type = _HEB_BLOCK_TYPE_HEB as size_t;
        }
        block_start = block_end.wrapping_add(1 as size_t);
        if !(block_end < str_len.wrapping_sub(1 as size_t)) {
            break;
        }
    }
    broken_str = zend_string_alloc(str_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    end = str_len.wrapping_sub(1 as size_t);
    begin = end;
    target = &raw mut (*broken_str).val as *mut ::core::ffi::c_char;
    loop {
        char_count = 0 as zend_long;
        while (max_chars == 0 || max_chars > 0 as zend_long && char_count < max_chars)
            && begin > 0 as size_t
        {
            char_count += 1;
            begin = begin.wrapping_sub(1);
            if !(if *heb_str.offset(begin as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                == '\n' as i32
                || *heb_str.offset(begin as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                    == '\r' as i32
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } != 0)
            {
                continue;
            }
            while begin > 0 as size_t
                && (if *heb_str.offset(begin.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int
                    == '\n' as i32
                    || *heb_str.offset(begin.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == '\r' as i32
                {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) != 0
            {
                begin = begin.wrapping_sub(1);
                char_count += 1;
            }
            break;
        }
        if max_chars >= 0 as zend_long && char_count == max_chars {
            let mut new_char_count: size_t = char_count as size_t;
            let mut new_begin: size_t = begin;
            while new_char_count > 0 as size_t {
                if (if *heb_str.offset(new_begin as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int
                    == ' ' as i32
                    || *heb_str.offset(new_begin as isize) as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                        == '\t' as i32
                {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) != 0
                    || (if *heb_str.offset(new_begin as isize) as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                        == '\n' as i32
                        || *heb_str.offset(new_begin as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int
                            == '\r' as i32
                    {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }) != 0
                {
                    break;
                }
                new_begin = new_begin.wrapping_add(1);
                new_char_count = new_char_count.wrapping_sub(1);
            }
            if new_char_count > 0 as size_t {
                begin = new_begin;
            }
        }
        orig_begin = begin;
        if if *heb_str.offset(begin as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
            == ' ' as i32
            || *heb_str.offset(begin as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                == '\t' as i32
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            *heb_str.offset(begin as isize) = '\n' as i32 as ::core::ffi::c_char;
        }
        while begin <= end
            && (if *heb_str.offset(begin as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                == '\n' as i32
                || *heb_str.offset(begin as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                    == '\r' as i32
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
        {
            begin = begin.wrapping_add(1);
        }
        i = begin;
        while i <= end {
            *target = *heb_str.offset(i as isize);
            target = target.offset(1);
            i = i.wrapping_add(1);
        }
        i = orig_begin;
        while i <= end
            && (if *heb_str.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                == '\n' as i32
                || *heb_str.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                    == '\r' as i32
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
        {
            *target = *heb_str.offset(i as isize);
            target = target.offset(1);
            i = i.wrapping_add(1);
        }
        begin = orig_begin;
        if begin == 0 as size_t {
            *target = 0 as ::core::ffi::c_char;
            break;
        } else {
            begin = begin.wrapping_sub(1);
            end = begin;
        }
    }
    _efree(heb_str as *mut ::core::ffi::c_void);
    let mut __z_2: *mut zval = return_value;
    let mut __s_0: *mut zend_string = broken_str;
    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_nl2br(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut repl_cnt: size_t = 0 as size_t;
    let mut is_xhtml: bool = 1 as ::core::ffi::c_int != 0;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 17441561948628420366;
            } else {
                current_block_71 = 15089075282327824602;
            }
        } else {
            current_block_71 = 15089075282327824602;
        }
        match current_block_71 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17441561948628420366;
                        } else {
                            current_block_71 = 11793792312832361944;
                        }
                    } else {
                        current_block_71 = 11793792312832361944;
                    }
                    match current_block_71 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut is_xhtml,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_BOOL as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    tmp = &raw mut (*str).val as *mut ::core::ffi::c_char;
    end = (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize);
    while tmp < end {
        if *tmp as ::core::ffi::c_int == '\r' as i32 {
            if *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\n' as i32 {
                tmp = tmp.offset(1);
            }
            repl_cnt = repl_cnt.wrapping_add(1);
        } else if *tmp as ::core::ffi::c_int == '\n' as i32 {
            if *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\r' as i32 {
                tmp = tmp.offset(1);
            }
            repl_cnt = repl_cnt.wrapping_add(1);
        }
        tmp = tmp.offset(1);
    }
    if repl_cnt == 0 as size_t {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    }
    let mut repl_len: size_t = if is_xhtml as ::core::ffi::c_int != 0 {
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t)
    } else {
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t)
    };
    result = zend_string_safe_falloc(
        repl_cnt,
        repl_len,
        (*str).len,
        0 as ::core::ffi::c_int != 0,
        true_0 != 0,
    ) as *mut zend_string;
    if result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    target = &raw mut (*result).val as *mut ::core::ffi::c_char;
    tmp = &raw mut (*str).val as *mut ::core::ffi::c_char;
    while tmp < end {
        match *tmp as ::core::ffi::c_int {
            13 | 10 => {
                let fresh85 = target;
                target = target.offset(1);
                *fresh85 = '<' as i32 as ::core::ffi::c_char;
                let fresh86 = target;
                target = target.offset(1);
                *fresh86 = 'b' as i32 as ::core::ffi::c_char;
                let fresh87 = target;
                target = target.offset(1);
                *fresh87 = 'r' as i32 as ::core::ffi::c_char;
                if is_xhtml {
                    let fresh88 = target;
                    target = target.offset(1);
                    *fresh88 = ' ' as i32 as ::core::ffi::c_char;
                    let fresh89 = target;
                    target = target.offset(1);
                    *fresh89 = '/' as i32 as ::core::ffi::c_char;
                }
                let fresh90 = target;
                target = target.offset(1);
                *fresh90 = '>' as i32 as ::core::ffi::c_char;
                if *tmp as ::core::ffi::c_int == '\r' as i32
                    && *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '\n' as i32
                    || *tmp as ::core::ffi::c_int == '\n' as i32
                        && *tmp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            == '\r' as i32
                {
                    let fresh91 = tmp;
                    tmp = tmp.offset(1);
                    let fresh92 = target;
                    target = target.offset(1);
                    *fresh92 = *fresh91;
                }
            }
            _ => {}
        }
        let fresh93 = target;
        target = target.offset(1);
        *fresh93 = *tmp;
        tmp = tmp.offset(1);
    }
    *target = '\0' as i32 as ::core::ffi::c_char;
    let mut __z_2: *mut zval = return_value;
    let mut __s_0: *mut zend_string = result;
    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strip_tags(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut allow_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut allow_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut allowed_tags: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut allowed_tags_len: size_t = 0 as size_t;
    let mut tags_ss: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 5854763015135596753;
            } else {
                current_block_72 = 2668756484064249700;
            }
        } else {
            current_block_72 = 2668756484064249700;
        }
        match current_block_72 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_72 = 5854763015135596753;
                        } else {
                            current_block_72 = 9627623479216730126;
                        }
                    } else {
                        current_block_72 = 9627623479216730126;
                    }
                    match current_block_72 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut allow_ht,
                                &raw mut allow_str,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !allow_ht.is_null() {
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut tag: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = allow_ht;
        let mut _count: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
        while _count > 0 as uint32_t {
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                tmp = _z;
                tag = zval_get_string(tmp as *mut zval);
                smart_str_appendc(&raw mut tags_ss, '<' as i32 as ::core::ffi::c_char);
                smart_str_append(&raw mut tags_ss, tag);
                smart_str_appendc(&raw mut tags_ss, '>' as i32 as ::core::ffi::c_char);
                zend_string_release(tag as *mut zend_string);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        if !tags_ss.s.is_null() {
            smart_str_0(&raw mut tags_ss);
            allowed_tags = &raw mut (*tags_ss.s).val as *mut ::core::ffi::c_char;
            allowed_tags_len = (*tags_ss.s).len;
        }
    } else if !allow_str.is_null() {
        allowed_tags = &raw mut (*allow_str).val as *mut ::core::ffi::c_char;
        allowed_tags_len = (*allow_str).len;
    }
    buf = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*buf).len = php_strip_tags_ex(
        &raw mut (*buf).val as *mut ::core::ffi::c_char,
        (*str).len,
        allowed_tags,
        allowed_tags_len,
        0 as ::core::ffi::c_int != 0,
    );
    smart_str_free(&raw mut tags_ss);
    let mut __z_1: *mut zval = return_value;
    let mut __s: *mut zend_string = buf;
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
}
unsafe extern "C" fn try_setlocale_str(
    mut cat: zend_long,
    mut loc: *mut zend_string,
) -> *mut zend_string {
    let mut retval: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if zend_string_equals_cstr(
        loc,
        b"0\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        loc = ::core::ptr::null_mut::<zend_string>();
    } else if (*loc).len >= 255 as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Specified locale name is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    retval = setlocale(
        cat as ::core::ffi::c_int,
        if !loc.is_null() {
            &raw mut (*loc).val as *mut ::core::ffi::c_char
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        },
    );
    if retval.is_null() {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if !loc.is_null() {
        let mut len: size_t = strlen(retval);
        basic_globals.locale_changed = 1 as ::core::ffi::c_int != 0;
        if cat == LC_CTYPE as zend_long || cat == LC_ALL as zend_long {
            zend_update_current_locale();
            if !basic_globals.ctype_string.is_null() {
                zend_string_release_ex(
                    basic_globals.ctype_string as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            if len == 1 as size_t && *retval as ::core::ffi::c_int == 'C' as i32 {
                basic_globals.ctype_string = ::core::ptr::null_mut::<zend_string>();
                return zend_one_char_string['C' as i32 as usize];
            } else if zend_string_equals_cstr(loc, retval, len) {
                basic_globals.ctype_string =
                    zend_string_copy(loc as *mut zend_string) as *mut zend_string;
                return zend_string_copy(basic_globals.ctype_string as *mut zend_string)
                    as *mut zend_string;
            } else {
                basic_globals.ctype_string =
                    zend_string_init(retval, len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
                return zend_string_copy(basic_globals.ctype_string as *mut zend_string)
                    as *mut zend_string;
            }
        } else if zend_string_equals_cstr(loc, retval, len) {
            return zend_string_copy(loc as *mut zend_string) as *mut zend_string;
        }
    }
    return zend_string_init(retval, strlen(retval), 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
}
unsafe extern "C" fn try_setlocale_zval(
    mut cat: zend_long,
    mut loc_zv: *mut zval,
) -> *mut zend_string {
    let mut tmp_loc_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut loc_str: *mut zend_string =
        zval_try_get_tmp_string(loc_zv as *mut zval, &raw mut tmp_loc_str);
    if loc_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut result: *mut zend_string = try_setlocale_str(cat, loc_str);
    zend_tmp_string_release(tmp_loc_str);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zif_setlocale(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut current_block: u64;
    let mut cat: zend_long = 0;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num_args: uint32_t = 0;
    let mut use_heap: bool = false;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_53: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_53 = 2520131295878969859;
            } else {
                current_block_53 = 4495394744059808450;
            }
        } else {
            current_block_53 = 4495394744059808450;
        }
        match current_block_53 {
            2520131295878969859 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut cat,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    let mut _num_varargs: uint32_t =
                        _num_args.wrapping_sub(_i).wrapping_sub(0 as uint32_t);
                    if (_num_varargs > 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                        num_args = _num_varargs;
                        _i = _i.wrapping_add(_num_varargs);
                        _real_arg = _real_arg.offset(_num_varargs as isize);
                    } else {
                        args = ::core::ptr::null_mut::<zval>();
                        num_args = 0 as uint32_t;
                    }
                    if ((*execute_data).This.u1.type_info
                        & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t
                        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    use_heap = ((::core::mem::size_of::<*mut zend_string>() as usize)
        .wrapping_mul(num_args as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    let mut strings: *mut *mut zend_string = (if use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(num_args as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<*mut zend_string>() as usize)
                .wrapping_mul(num_args as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<*mut zend_string>() as size_t)
                        .wrapping_mul(num_args as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<*mut zend_string>() as size_t)
                        .wrapping_mul(num_args as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<*mut zend_string>() as size_t)
                    .wrapping_mul(num_args as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(num_args as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut *mut zend_string;
    let mut i: uint32_t = 0 as uint32_t;
    loop {
        if !(i < num_args) {
            current_block = 6281126495347172768;
            break;
        }
        if (zval_get_type(args.offset(i as isize) as *mut zval) as ::core::ffi::c_int
            != 7 as ::core::ffi::c_int
            && !zend_parse_arg_str(
                args.offset(i as isize) as *mut zval,
                strings.offset(i as isize) as *mut *mut zend_string,
                1 as ::core::ffi::c_int != 0,
                i.wrapping_add(2 as uint32_t),
            )) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_wrong_parameter_type_error(
                i.wrapping_add(2 as uint32_t),
                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL,
                args.offset(i as isize) as *mut zval,
            );
            current_block = 12193022135333303212;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    match current_block {
        6281126495347172768 => {
            let mut i_0: uint32_t = 0 as uint32_t;
            's_345: loop {
                if !(i_0 < num_args) {
                    current_block = 1934991416718554651;
                    break;
                }
                let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                if zval_get_type(args.offset(i_0 as isize) as *mut zval) as ::core::ffi::c_int
                    == IS_ARRAY
                {
                    let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut __ht: *const HashTable = (*args.offset(i_0 as isize)).value.arr;
                    let mut _count: uint32_t = (*__ht).nNumUsed;
                    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
                    while _count > 0 as uint32_t {
                        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            elem = _z;
                            result = try_setlocale_zval(cat, elem);
                            if !executor_globals.exception.is_null() {
                                current_block = 12193022135333303212;
                                break 's_345;
                            }
                            if !result.is_null() {
                                let mut __z_0: *mut zval = return_value;
                                let mut __s: *mut zend_string = result;
                                (*__z_0).value.str_0 = __s as *mut zend_string;
                                (*__z_0).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
                                    & IS_STR_INTERNED as uint32_t
                                    != 0
                                {
                                    IS_INTERNED_STRING_EX
                                } else {
                                    IS_STRING_EX
                                })
                                    as uint32_t;
                                current_block = 12193022135333303212;
                                break 's_345;
                            }
                        }
                        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                        _count = _count.wrapping_sub(1);
                    }
                } else {
                    if zval_get_type(args.offset(i_0 as isize) as *mut zval) as ::core::ffi::c_int
                        == IS_NULL
                    {
                        result = try_setlocale_str(cat, zend_empty_string as *mut zend_string);
                    } else {
                        result = try_setlocale_str(cat, *strings.offset(i_0 as isize));
                    }
                    if !executor_globals.exception.is_null() {
                        current_block = 12193022135333303212;
                        break;
                    }
                    if !result.is_null() {
                        let mut __z_1: *mut zval = return_value;
                        let mut __s_0: *mut zend_string = result;
                        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                        (*__z_1).u1.type_info = (if zval_gc_flags((*__s_0).gc.u.type_info)
                            & IS_STR_INTERNED as uint32_t
                            != 0
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                        current_block = 12193022135333303212;
                        break;
                    }
                }
                i_0 = i_0.wrapping_add(1);
            }
            match current_block {
                12193022135333303212 => {}
                _ => {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                }
            }
        }
        _ => {}
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(strings as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_parse_str(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arrayArg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arglen: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_69: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_69 = 7158658067966855297;
            } else {
                current_block_69 = 12147880666119273379;
            }
        } else {
            current_block_69 = 12147880666119273379;
        }
        match current_block_69 {
            7158658067966855297 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut arg,
                    &raw mut arglen,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_69 = 7158658067966855297;
                        } else {
                            current_block_69 = 14220266465818359136;
                        }
                    } else {
                        current_block_69 = 14220266465818359136;
                    }
                    match current_block_69 {
                        7158658067966855297 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut arrayArg,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    arrayArg = zend_try_array_init(arrayArg);
    if arrayArg.is_null() {
        return;
    }
    res = _estrndup(arg, arglen);
    sapi_module.treat_data.expect("non-null function pointer")(PARSE_STRING, res, arrayArg);
}
pub const PHP_TAG_BUF_SIZE: ::core::ffi::c_int = 1023 as ::core::ffi::c_int;
unsafe extern "C" fn php_tag_find(
    mut tag: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut set: *const ::core::ffi::c_char,
) -> bool {
    let mut c: ::core::ffi::c_char = 0;
    let mut n: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut t: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut state: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut done: bool = 0 as ::core::ffi::c_int != 0;
    let mut norm: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if len == 0 as size_t {
        return 0 as ::core::ffi::c_int != 0;
    }
    norm = (if 0 != 0 {
        if len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    n = norm;
    t = tag;
    c = zend_tolower_map[*t as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    while !done {
        match c as ::core::ffi::c_int {
            60 => {
                let fresh59 = n;
                n = n.offset(1);
                *fresh59 = c;
            }
            62 => {
                done = 1 as ::core::ffi::c_int != 0;
            }
            _ => {
                if *(*__ctype_b_loc())
                    .offset(c as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                {
                    if state == 0 as ::core::ffi::c_int {
                        state = 1 as ::core::ffi::c_int;
                    }
                    if c as ::core::ffi::c_int != '/' as i32
                        || *t.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                            != '<' as i32
                            && *t.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                != '>' as i32
                    {
                        let fresh60 = n;
                        n = n.offset(1);
                        *fresh60 = c;
                    }
                } else if state == 1 as ::core::ffi::c_int {
                    done = 1 as ::core::ffi::c_int != 0;
                }
            }
        }
        t = t.offset(1);
        c = zend_tolower_map[*t as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    }
    let fresh61 = n;
    n = n.offset(1);
    *fresh61 = '>' as i32 as ::core::ffi::c_char;
    *n = '\0' as i32 as ::core::ffi::c_char;
    if !strstr(set, norm).is_null() {
        done = 1 as ::core::ffi::c_int != 0;
    } else {
        done = 0 as ::core::ffi::c_int != 0;
    }
    _efree(norm as *mut ::core::ffi::c_void);
    return done;
}
#[no_mangle]
pub unsafe extern "C" fn php_strip_tags(
    mut rbuf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut allow: *const ::core::ffi::c_char,
    mut allow_len: size_t,
) -> size_t {
    return php_strip_tags_ex(rbuf, len, allow, allow_len, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn php_strip_tags_ex(
    mut rbuf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut allow: *const ::core::ffi::c_char,
    mut allow_len: size_t,
    mut allow_tag_spaces: bool,
) -> size_t {
    let mut current_block: u64;
    let mut tbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut rp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_char = 0;
    let mut lc: ::core::ffi::c_char = 0;
    let mut buf: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut br: ::core::ffi::c_int = 0;
    let mut depth: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut in_q: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut state: uint8_t = 0 as uint8_t;
    let mut pos: size_t = 0;
    let mut allow_free: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut is_xml: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    buf = _estrndup(rbuf, len);
    end = buf.offset(len as isize);
    lc = '\0' as i32 as ::core::ffi::c_char;
    p = buf;
    rp = rbuf;
    br = 0 as ::core::ffi::c_int;
    if !allow.is_null() {
        allow_free = zend_str_tolower_dup_ex(allow, allow_len);
        allow = if !allow_free.is_null() {
            allow_free as *const ::core::ffi::c_char
        } else {
            allow
        };
        tbuf = (if 0 != 0 {
            if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 16 as ::core::ffi::c_int
            {
                _emalloc_16()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 24 as ::core::ffi::c_int
            {
                _emalloc_24()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 32 as ::core::ffi::c_int
            {
                _emalloc_32()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 40 as ::core::ffi::c_int
            {
                _emalloc_40()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 48 as ::core::ffi::c_int
            {
                _emalloc_48()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 56 as ::core::ffi::c_int
            {
                _emalloc_56()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 64 as ::core::ffi::c_int
            {
                _emalloc_64()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 80 as ::core::ffi::c_int
            {
                _emalloc_80()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 96 as ::core::ffi::c_int
            {
                _emalloc_96()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 112 as ::core::ffi::c_int
            {
                _emalloc_112()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 128 as ::core::ffi::c_int
            {
                _emalloc_128()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 160 as ::core::ffi::c_int
            {
                _emalloc_160()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 192 as ::core::ffi::c_int
            {
                _emalloc_192()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 224 as ::core::ffi::c_int
            {
                _emalloc_224()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 256 as ::core::ffi::c_int
            {
                _emalloc_256()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 320 as ::core::ffi::c_int
            {
                _emalloc_320()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 384 as ::core::ffi::c_int
            {
                _emalloc_384()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 448 as ::core::ffi::c_int
            {
                _emalloc_448()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 512 as ::core::ffi::c_int
            {
                _emalloc_512()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 640 as ::core::ffi::c_int
            {
                _emalloc_640()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 768 as ::core::ffi::c_int
            {
                _emalloc_768()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 896 as ::core::ffi::c_int
            {
                _emalloc_896()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1024 as ::core::ffi::c_int
            {
                _emalloc_1024()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1280 as ::core::ffi::c_int
            {
                _emalloc_1280()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1536 as ::core::ffi::c_int
            {
                _emalloc_1536()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 1792 as ::core::ffi::c_int
            {
                _emalloc_1792()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 2048 as ::core::ffi::c_int
            {
                _emalloc_2048()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 2560 as ::core::ffi::c_int
            {
                _emalloc_2560()
            } else if 1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                <= 3072 as ::core::ffi::c_int
            {
                _emalloc_3072()
            } else if (1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large((1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
            } else {
                _emalloc_huge((1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
            }
        } else {
            _emalloc((1023 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
        }) as *mut ::core::ffi::c_char;
        tp = tbuf;
    } else {
        tp = ::core::ptr::null_mut::<::core::ffi::c_char>();
        tbuf = tp;
    }
    '_state_0: while !(p >= end) {
        c = *p;
        match c as ::core::ffi::c_int {
            0 => {}
            60 => {
                if !(in_q != 0) {
                    if *(*__ctype_b_loc()).offset(*p.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_uchar
                        as ::core::ffi::c_int
                        as isize) as ::core::ffi::c_int
                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                        && !allow_tag_spaces
                    {
                        let fresh53 = rp;
                        rp = rp.offset(1);
                        *fresh53 = c;
                    } else {
                        lc = '<' as i32 as ::core::ffi::c_char;
                        state = 1 as uint8_t;
                        if !allow.is_null() {
                            if tp.offset_from(tbuf) as ::core::ffi::c_long
                                >= PHP_TAG_BUF_SIZE as ::core::ffi::c_long
                            {
                                pos = tp.offset_from(tbuf) as ::core::ffi::c_long as size_t;
                                tbuf = _erealloc(
                                    tbuf as *mut ::core::ffi::c_void,
                                    (tp.offset_from(tbuf) as ::core::ffi::c_long
                                        + 1023 as ::core::ffi::c_long
                                        + 1 as ::core::ffi::c_long)
                                        as size_t,
                                )
                                    as *mut ::core::ffi::c_char;
                                tp = tbuf.offset(pos as isize);
                            }
                            let fresh54 = tp;
                            tp = tp.offset(1);
                            *fresh54 = '<' as i32 as ::core::ffi::c_char;
                        }
                        p = p.offset(1);
                        '_state_1: loop {
                            if p >= end {
                                break '_state_0;
                            }
                            c = *p;
                            match c as ::core::ffi::c_int {
                                0 => {
                                    current_block = 14294131666767243020;
                                }
                                60 => {
                                    if in_q != 0 {
                                        current_block = 14294131666767243020;
                                    } else if *(*__ctype_b_loc()).offset(
                                        *p.offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_uchar
                                            as ::core::ffi::c_int
                                            as isize,
                                    )
                                        as ::core::ffi::c_int
                                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                                            as ::core::ffi::c_int
                                        != 0
                                        && !allow_tag_spaces
                                    {
                                        current_block = 14138605301892849060;
                                    } else {
                                        depth += 1;
                                        current_block = 14294131666767243020;
                                    }
                                }
                                62 => {
                                    if depth != 0 {
                                        depth -= 1;
                                    } else if !(in_q != 0) {
                                        lc = '>' as i32 as ::core::ffi::c_char;
                                        if !(is_xml as ::core::ffi::c_int != 0
                                            && p >= buf.offset(1 as ::core::ffi::c_int as isize)
                                            && *p.offset(-(1 as ::core::ffi::c_int as isize))
                                                as ::core::ffi::c_int
                                                == '-' as i32)
                                        {
                                            is_xml = 0 as ::core::ffi::c_char;
                                            state = is_xml as uint8_t;
                                            in_q = state as ::core::ffi::c_int;
                                            if !allow.is_null() {
                                                if tp.offset_from(tbuf) as ::core::ffi::c_long
                                                    >= PHP_TAG_BUF_SIZE as ::core::ffi::c_long
                                                {
                                                    pos = tp.offset_from(tbuf)
                                                        as ::core::ffi::c_long
                                                        as size_t;
                                                    tbuf = _erealloc(
                                                        tbuf as *mut ::core::ffi::c_void,
                                                        (tp.offset_from(tbuf)
                                                            as ::core::ffi::c_long
                                                            + 1023 as ::core::ffi::c_long
                                                            + 1 as ::core::ffi::c_long)
                                                            as size_t,
                                                    )
                                                        as *mut ::core::ffi::c_char;
                                                    tp = tbuf.offset(pos as isize);
                                                }
                                                let fresh57 = tp;
                                                tp = tp.offset(1);
                                                *fresh57 = '>' as i32 as ::core::ffi::c_char;
                                                *tp = '\0' as i32 as ::core::ffi::c_char;
                                                if php_tag_find(
                                                    tbuf,
                                                    tp.offset_from(tbuf) as ::core::ffi::c_long
                                                        as size_t,
                                                    allow,
                                                ) {
                                                    rp = zend_mempcpy(
                                                        rp as *mut ::core::ffi::c_void,
                                                        tbuf as *const ::core::ffi::c_void,
                                                        tp.offset_from(tbuf) as ::core::ffi::c_long
                                                            as size_t,
                                                    )
                                                        as *mut ::core::ffi::c_char;
                                                }
                                                tp = tbuf;
                                            }
                                            p = p.offset(1);
                                            continue '_state_0;
                                        }
                                    }
                                    current_block = 14294131666767243020;
                                }
                                34 | 39 => {
                                    if p != buf && (in_q == 0 || *p as ::core::ffi::c_int == in_q) {
                                        if in_q != 0 {
                                            in_q = 0 as ::core::ffi::c_int;
                                        } else {
                                            in_q = *p as ::core::ffi::c_int;
                                        }
                                    }
                                    current_block = 14138605301892849060;
                                }
                                33 => {
                                    if p >= buf.offset(1 as ::core::ffi::c_int as isize)
                                        && *p.offset(-(1 as ::core::ffi::c_int as isize))
                                            as ::core::ffi::c_int
                                            == '<' as i32
                                    {
                                        state = 3 as uint8_t;
                                        lc = c;
                                        p = p.offset(1);
                                        loop {
                                            if p >= end {
                                                break '_state_0;
                                            }
                                            c = *p;
                                            match c as ::core::ffi::c_int {
                                                62 => {
                                                    if depth != 0 {
                                                        depth -= 1;
                                                    } else if !(in_q != 0) {
                                                        state = 0 as uint8_t;
                                                        in_q = state as ::core::ffi::c_int;
                                                        tp = tbuf;
                                                        p = p.offset(1);
                                                        continue '_state_0;
                                                    }
                                                }
                                                34 | 39 => {
                                                    if p != buf
                                                        && *p.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            != '\\' as i32
                                                        && (in_q == 0
                                                            || *p as ::core::ffi::c_int == in_q)
                                                    {
                                                        if in_q != 0 {
                                                            in_q = 0 as ::core::ffi::c_int;
                                                        } else {
                                                            in_q = *p as ::core::ffi::c_int;
                                                        }
                                                    }
                                                }
                                                45 => {
                                                    if p >= buf
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                        && *p.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == '-' as i32
                                                        && *p.offset(
                                                            -(2 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == '!' as i32
                                                    {
                                                        state = 4 as uint8_t;
                                                        p = p.offset(1);
                                                        break '_state_1;
                                                    }
                                                }
                                                69 | 101 => {
                                                    if p > buf
                                                        .offset(6 as ::core::ffi::c_int as isize)
                                                        && (*p.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 'p' as i32
                                                            || *p.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'P' as i32)
                                                        && (*p.offset(
                                                            -(2 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 'y' as i32
                                                            || *p.offset(
                                                                -(2 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'Y' as i32)
                                                        && (*p.offset(
                                                            -(3 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 't' as i32
                                                            || *p.offset(
                                                                -(3 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'T' as i32)
                                                        && (*p.offset(
                                                            -(4 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 'c' as i32
                                                            || *p.offset(
                                                                -(4 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'C' as i32)
                                                        && (*p.offset(
                                                            -(5 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 'o' as i32
                                                            || *p.offset(
                                                                -(5 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'O' as i32)
                                                        && (*p.offset(
                                                            -(6 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 'd' as i32
                                                            || *p.offset(
                                                                -(6 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'D' as i32)
                                                    {
                                                        state = 1 as uint8_t;
                                                        p = p.offset(1);
                                                        continue '_state_1;
                                                    }
                                                }
                                                _ => {}
                                            }
                                            p = p.offset(1);
                                        }
                                    } else {
                                        current_block = 14138605301892849060;
                                    }
                                }
                                63 => {
                                    if p >= buf.offset(1 as ::core::ffi::c_int as isize)
                                        && *p.offset(-(1 as ::core::ffi::c_int as isize))
                                            as ::core::ffi::c_int
                                            == '<' as i32
                                    {
                                        br = 0 as ::core::ffi::c_int;
                                        state = 2 as uint8_t;
                                        p = p.offset(1);
                                        loop {
                                            if p >= end {
                                                break '_state_0;
                                            }
                                            c = *p;
                                            match c as ::core::ffi::c_int {
                                                40 => {
                                                    if lc as ::core::ffi::c_int != '"' as i32
                                                        && lc as ::core::ffi::c_int != '\'' as i32
                                                    {
                                                        lc = '(' as i32 as ::core::ffi::c_char;
                                                        br += 1;
                                                    }
                                                }
                                                41 => {
                                                    if lc as ::core::ffi::c_int != '"' as i32
                                                        && lc as ::core::ffi::c_int != '\'' as i32
                                                    {
                                                        lc = ')' as i32 as ::core::ffi::c_char;
                                                        br -= 1;
                                                    }
                                                }
                                                62 => {
                                                    if depth != 0 {
                                                        depth -= 1;
                                                    } else if !(in_q != 0) {
                                                        if br == 0
                                                            && p >= buf.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            && lc as ::core::ffi::c_int
                                                                != '"' as i32
                                                            && *p.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == '?' as i32
                                                        {
                                                            state = 0 as uint8_t;
                                                            in_q = state as ::core::ffi::c_int;
                                                            tp = tbuf;
                                                            p = p.offset(1);
                                                            continue '_state_0;
                                                        }
                                                    }
                                                }
                                                34 | 39 => {
                                                    if p >= buf
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                        && *p.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            != '\\' as i32
                                                    {
                                                        if lc as ::core::ffi::c_int
                                                            == c as ::core::ffi::c_int
                                                        {
                                                            lc = '\0' as i32 as ::core::ffi::c_char;
                                                        } else if lc as ::core::ffi::c_int
                                                            != '\\' as i32
                                                        {
                                                            lc = c;
                                                        }
                                                        if p != buf
                                                            && (in_q == 0
                                                                || *p as ::core::ffi::c_int == in_q)
                                                        {
                                                            if in_q != 0 {
                                                                in_q = 0 as ::core::ffi::c_int;
                                                            } else {
                                                                in_q = *p as ::core::ffi::c_int;
                                                            }
                                                        }
                                                    }
                                                }
                                                108 | 76 => {
                                                    if state as ::core::ffi::c_int
                                                        == 2 as ::core::ffi::c_int
                                                        && p > buf.offset(
                                                            4 as ::core::ffi::c_int as isize,
                                                        )
                                                        && (*p.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 'm' as i32
                                                            || *p.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'M' as i32)
                                                        && (*p.offset(
                                                            -(2 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == 'x' as i32
                                                            || *p.offset(
                                                                -(2 as ::core::ffi::c_int as isize),
                                                            )
                                                                as ::core::ffi::c_int
                                                                == 'X' as i32)
                                                        && *p.offset(
                                                            -(3 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == '?' as i32
                                                        && *p.offset(
                                                            -(4 as ::core::ffi::c_int as isize),
                                                        )
                                                            as ::core::ffi::c_int
                                                            == '<' as i32
                                                    {
                                                        state = 1 as uint8_t;
                                                        is_xml = 1 as ::core::ffi::c_char;
                                                        p = p.offset(1);
                                                        continue '_state_1;
                                                    }
                                                }
                                                _ => {}
                                            }
                                            p = p.offset(1);
                                        }
                                    } else {
                                        current_block = 14138605301892849060;
                                    }
                                }
                                _ => {
                                    current_block = 14138605301892849060;
                                }
                            }
                            match current_block {
                                14138605301892849060 => {
                                    if !allow.is_null() {
                                        if tp.offset_from(tbuf) as ::core::ffi::c_long
                                            >= PHP_TAG_BUF_SIZE as ::core::ffi::c_long
                                        {
                                            pos = tp.offset_from(tbuf) as ::core::ffi::c_long
                                                as size_t;
                                            tbuf = _erealloc(
                                                tbuf as *mut ::core::ffi::c_void,
                                                (tp.offset_from(tbuf) as ::core::ffi::c_long
                                                    + 1023 as ::core::ffi::c_long
                                                    + 1 as ::core::ffi::c_long)
                                                    as size_t,
                                            )
                                                as *mut ::core::ffi::c_char;
                                            tp = tbuf.offset(pos as isize);
                                        }
                                        let fresh58 = tp;
                                        tp = tp.offset(1);
                                        *fresh58 = c;
                                    }
                                }
                                _ => {}
                            }
                            p = p.offset(1);
                        }
                        loop {
                            if !(p < end) {
                                break '_state_0;
                            }
                            c = *p;
                            if c as ::core::ffi::c_int == '>' as i32 && in_q == 0 {
                                if p >= buf.offset(2 as ::core::ffi::c_int as isize)
                                    && *p.offset(-(1 as ::core::ffi::c_int as isize))
                                        as ::core::ffi::c_int
                                        == '-' as i32
                                    && *p.offset(-(2 as ::core::ffi::c_int as isize))
                                        as ::core::ffi::c_int
                                        == '-' as i32
                                {
                                    state = 0 as uint8_t;
                                    in_q = state as ::core::ffi::c_int;
                                    tp = tbuf;
                                    p = p.offset(1);
                                    continue '_state_0;
                                }
                            }
                            p = p.offset(1);
                        }
                    }
                }
            }
            62 => {
                if depth != 0 {
                    depth -= 1;
                } else if !(in_q != 0) {
                    let fresh55 = rp;
                    rp = rp.offset(1);
                    *fresh55 = c;
                }
            }
            _ => {
                let fresh56 = rp;
                rp = rp.offset(1);
                *fresh56 = c;
            }
        }
        p = p.offset(1);
    }
    if rp < rbuf.offset(len as isize) {
        *rp = '\0' as i32 as ::core::ffi::c_char;
    }
    _efree(buf as *mut ::core::ffi::c_void);
    if !tbuf.is_null() {
        _efree(tbuf as *mut ::core::ffi::c_void);
    }
    if !allow_free.is_null() {
        _efree(allow_free as *mut ::core::ffi::c_void);
    }
    return rp.offset_from(rbuf) as ::core::ffi::c_long as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_getcsv(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut delimiter: ::core::ffi::c_char = ',' as i32 as ::core::ffi::c_char;
    let mut enclosure: ::core::ffi::c_char = '"' as i32 as ::core::ffi::c_char;
    let mut delimiter_str: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut enclosure_str: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut delimiter_str_len: size_t = 0 as size_t;
    let mut enclosure_str_len: size_t = 0 as size_t;
    let mut escape_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 13454018412769612774;
            } else {
                current_block_129 = 5601891728916014340;
            }
        } else {
            current_block_129 = 5601891728916014340;
        }
        match current_block_129 {
            13454018412769612774 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 13454018412769612774;
                        } else {
                            current_block_129 = 14945149239039849694;
                        }
                    } else {
                        current_block_129 = 14945149239039849694;
                    }
                    match current_block_129 {
                        13454018412769612774 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut delimiter_str,
                                &raw mut delimiter_str_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 13454018412769612774;
                                    } else {
                                        current_block_129 = 6033931424626438518;
                                    }
                                } else {
                                    current_block_129 = 6033931424626438518;
                                }
                                match current_block_129 {
                                    13454018412769612774 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut enclosure_str,
                                            &raw mut enclosure_str_len,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 13454018412769612774;
                                                } else {
                                                    current_block_129 = 3812947724376655173;
                                                }
                                            } else {
                                                current_block_129 = 3812947724376655173;
                                            }
                                            match current_block_129 {
                                                13454018412769612774 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_str(
                                                        _arg,
                                                        &raw mut escape_str,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_STRING_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_STRING as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !delimiter_str.is_null() {
        if delimiter_str_len != 1 as size_t {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a single character\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        delimiter = *delimiter_str.offset(0 as ::core::ffi::c_int as isize);
    }
    if !enclosure_str.is_null() {
        if enclosure_str_len != 1 as size_t {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be a single character\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        enclosure = *enclosure_str.offset(0 as ::core::ffi::c_int as isize);
    }
    let mut escape_char: ::core::ffi::c_int =
        php_csv_handle_escape_argument(escape_str, 4 as uint32_t);
    if escape_char == PHP_CSV_ESCAPE_ERROR {
        return;
    }
    let mut values: *mut HashTable = php_fgetcsv(
        ::core::ptr::null_mut::<php_stream>(),
        delimiter,
        enclosure,
        escape_char,
        (*str).len,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
    );
    if values.is_null() {
        values = php_bc_fgetcsv_empty_line();
    }
    let mut __arr_3: *mut zend_array = values as *mut zend_array;
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.arr = __arr_3 as *mut zend_array;
    (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_repeat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut input_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut mult: zend_long = 0;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut result_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 17515716450947708786;
            } else {
                current_block_70 = 12147880666119273379;
            }
        } else {
            current_block_70 = 12147880666119273379;
        }
        match current_block_70 {
            17515716450947708786 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut input_str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 17515716450947708786;
                        } else {
                            current_block_70 = 14220266465818359136;
                        }
                    } else {
                        current_block_70 = 14220266465818359136;
                    }
                    match current_block_70 {
                        17515716450947708786 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut mult,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if mult < 0 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*input_str).len == 0 as size_t || mult == 0 as zend_long {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    result = zend_string_safe_falloc(
        (*input_str).len,
        mult as size_t,
        0 as size_t,
        false_0 != 0,
        true_0 != 0,
    ) as *mut zend_string;
    if result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    result_len = (*input_str).len.wrapping_mul(mult as size_t);
    let mut _out: *mut zend_string = result;
    let mut properties: uint32_t =
        zval_gc_flags((*input_str).gc.u.type_info) & ZSTR_COPYABLE_CONCAT_PROPERTIES as uint32_t;
    (*_out).gc.u.type_info |= properties << GC_FLAGS_SHIFT;
    if (*input_str).len == 1 as size_t {
        memset(
            &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            *(&raw mut (*input_str).val as *mut ::core::ffi::c_char) as ::core::ffi::c_int,
            mult as size_t,
        );
    } else {
        let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut ee: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut l: ptrdiff_t = 0 as ptrdiff_t;
        memcpy(
            &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut (*input_str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*input_str).len,
        );
        s = &raw mut (*result).val as *mut ::core::ffi::c_char;
        e = (&raw mut (*result).val as *mut ::core::ffi::c_char).offset((*input_str).len as isize);
        ee = (&raw mut (*result).val as *mut ::core::ffi::c_char).offset(result_len as isize);
        while e < ee as *mut ::core::ffi::c_char {
            l = (if (e.offset_from(s) as ::core::ffi::c_long)
                < ee.offset_from(e) as ::core::ffi::c_long
            {
                e.offset_from(s) as ::core::ffi::c_long
            } else {
                ee.offset_from(e) as ::core::ffi::c_long
            }) as ptrdiff_t;
            memmove(
                e as *mut ::core::ffi::c_void,
                s as *const ::core::ffi::c_void,
                l as size_t,
            );
            e = e.offset(l as isize);
        }
    }
    *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(result_len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    let mut __z_2: *mut zval = return_value;
    let mut __s_0: *mut zend_string = result;
    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_count_chars(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut input: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut chars: [::core::ffi::c_int; 256] = [0; 256];
    let mut mymode: zend_long = 0 as zend_long;
    let mut buf: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut inx: ::core::ffi::c_int = 0;
    let mut retstr: [::core::ffi::c_char; 256] = [0; 256];
    let mut retlen: size_t = 0 as size_t;
    let mut tmp: size_t = 0 as size_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 5658374378798827547;
            } else {
                current_block_71 = 18317007320854588510;
            }
        } else {
            current_block_71 = 18317007320854588510;
        }
        match current_block_71 {
            5658374378798827547 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut input, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 5658374378798827547;
                        } else {
                            current_block_71 = 10095721787123848864;
                        }
                    } else {
                        current_block_71 = 10095721787123848864;
                    }
                    match current_block_71 {
                        5658374378798827547 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut mymode,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if mymode < 0 as zend_long || mymode > 4 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 0 and 4 (inclusive)\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    buf = &raw mut (*input).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_uchar;
    memset(
        &raw mut chars as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_int; 256]>() as size_t,
    );
    while tmp < (*input).len {
        chars[*buf as usize] += 1;
        buf = buf.offset(1);
        tmp = tmp.wrapping_add(1);
    }
    if mymode < 3 as zend_long {
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = return_value;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    }
    inx = 0 as ::core::ffi::c_int;
    while inx < 256 as ::core::ffi::c_int {
        match mymode {
            0 => {
                add_index_long(
                    return_value,
                    inx as zend_ulong,
                    chars[inx as usize] as zend_long,
                );
            }
            1 => {
                if chars[inx as usize] != 0 as ::core::ffi::c_int {
                    add_index_long(
                        return_value,
                        inx as zend_ulong,
                        chars[inx as usize] as zend_long,
                    );
                }
            }
            2 => {
                if chars[inx as usize] == 0 as ::core::ffi::c_int {
                    add_index_long(
                        return_value,
                        inx as zend_ulong,
                        chars[inx as usize] as zend_long,
                    );
                }
            }
            3 => {
                if chars[inx as usize] != 0 as ::core::ffi::c_int {
                    let fresh94 = retlen;
                    retlen = retlen.wrapping_add(1);
                    retstr[fresh94 as usize] = inx as ::core::ffi::c_char;
                }
            }
            4 => {
                if chars[inx as usize] == 0 as ::core::ffi::c_int {
                    let fresh95 = retlen;
                    retlen = retlen.wrapping_add(1);
                    retstr[fresh95 as usize] = inx as ::core::ffi::c_char;
                }
            }
            _ => {}
        }
        inx += 1;
    }
    if mymode == 3 as zend_long || mymode == 4 as zend_long {
        let mut __z_2: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut retstr as *mut ::core::ffi::c_char,
            retlen,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_2).value.str_0 = __s as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
}
unsafe extern "C" fn php_strnatcmp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut is_case_insensitive: bool,
) {
    let mut s1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut s2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut s1, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut s2,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = strnatcmp_ex(
        &raw mut (*s1).val as *mut ::core::ffi::c_char,
        (*s1).len,
        &raw mut (*s2).val as *mut ::core::ffi::c_char,
        (*s2).len,
        is_case_insensitive,
    ) as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strnatcmp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_strnatcmp(execute_data, return_value, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_strnatcasecmp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_strnatcmp(execute_data, return_value, 1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_localeconv(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut grouping: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut mon_grouping: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut len: size_t = 0;
    let mut i: size_t = 0;
    if ((*execute_data).This.u2.num_args != 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut grouping;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __arr_1: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = &raw mut mon_grouping;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut currlocdata: lconv = lconv {
        decimal_point: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        thousands_sep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        grouping: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        int_curr_symbol: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        currency_symbol: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        mon_decimal_point: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        mon_thousands_sep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        mon_grouping: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        positive_sign: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        negative_sign: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        int_frac_digits: 0,
        frac_digits: 0,
        p_cs_precedes: 0,
        p_sep_by_space: 0,
        n_cs_precedes: 0,
        n_sep_by_space: 0,
        p_sign_posn: 0,
        n_sign_posn: 0,
        int_p_cs_precedes: 0,
        int_p_sep_by_space: 0,
        int_n_cs_precedes: 0,
        int_n_sep_by_space: 0,
        int_p_sign_posn: 0,
        int_n_sign_posn: 0,
    };
    localeconv_r(&raw mut currlocdata);
    len = strlen(currlocdata.grouping);
    i = 0 as size_t;
    while i < len {
        add_index_long(
            &raw mut grouping,
            i as zend_ulong,
            *currlocdata.grouping.offset(i as isize) as zend_long,
        );
        i = i.wrapping_add(1);
    }
    len = strlen(currlocdata.mon_grouping);
    i = 0 as size_t;
    while i < len {
        add_index_long(
            &raw mut mon_grouping,
            i as zend_ulong,
            *currlocdata.mon_grouping.offset(i as isize) as zend_long,
        );
        i = i.wrapping_add(1);
    }
    add_assoc_string(
        return_value,
        b"decimal_point\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.decimal_point,
    );
    add_assoc_string(
        return_value,
        b"thousands_sep\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.thousands_sep,
    );
    add_assoc_string(
        return_value,
        b"int_curr_symbol\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.int_curr_symbol,
    );
    add_assoc_string(
        return_value,
        b"currency_symbol\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.currency_symbol,
    );
    add_assoc_string(
        return_value,
        b"mon_decimal_point\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.mon_decimal_point,
    );
    add_assoc_string(
        return_value,
        b"mon_thousands_sep\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.mon_thousands_sep,
    );
    add_assoc_string(
        return_value,
        b"positive_sign\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.positive_sign,
    );
    add_assoc_string(
        return_value,
        b"negative_sign\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.negative_sign,
    );
    add_assoc_long(
        return_value,
        b"int_frac_digits\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.int_frac_digits as zend_long,
    );
    add_assoc_long(
        return_value,
        b"frac_digits\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.frac_digits as zend_long,
    );
    add_assoc_long(
        return_value,
        b"p_cs_precedes\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.p_cs_precedes as zend_long,
    );
    add_assoc_long(
        return_value,
        b"p_sep_by_space\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.p_sep_by_space as zend_long,
    );
    add_assoc_long(
        return_value,
        b"n_cs_precedes\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.n_cs_precedes as zend_long,
    );
    add_assoc_long(
        return_value,
        b"n_sep_by_space\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.n_sep_by_space as zend_long,
    );
    add_assoc_long(
        return_value,
        b"p_sign_posn\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.p_sign_posn as zend_long,
    );
    add_assoc_long(
        return_value,
        b"n_sign_posn\0" as *const u8 as *const ::core::ffi::c_char,
        currlocdata.n_sign_posn as zend_long,
    );
    zend_hash_str_update(
        (*return_value).value.arr as *mut HashTable,
        b"grouping\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        &raw mut grouping,
    );
    zend_hash_str_update(
        (*return_value).value.arr as *mut HashTable,
        b"mon_grouping\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        &raw mut mon_grouping,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_substr_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut needle: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut offset: zend_long = 0 as zend_long;
    let mut length: zend_long = 0 as zend_long;
    let mut length_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut count: zend_long = 0;
    let mut haystack_len: size_t = 0;
    let mut needle_len: size_t = 0;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut endp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 15460309861373144675;
            } else {
                current_block_129 = 15089075282327824602;
            }
        } else {
            current_block_129 = 15089075282327824602;
        }
        match current_block_129 {
            15460309861373144675 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut haystack,
                    &raw mut haystack_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 15460309861373144675;
                        } else {
                            current_block_129 = 1423531122933789233;
                        }
                    } else {
                        current_block_129 = 1423531122933789233;
                    }
                    match current_block_129 {
                        15460309861373144675 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut needle,
                                &raw mut needle_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 15460309861373144675;
                                    } else {
                                        current_block_129 = 851619935621435220;
                                    }
                                } else {
                                    current_block_129 = 851619935621435220;
                                }
                                match current_block_129 {
                                    15460309861373144675 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut offset,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 15460309861373144675;
                                                } else {
                                                    current_block_129 = 5697748000427295508;
                                                }
                                            } else {
                                                current_block_129 = 5697748000427295508;
                                            }
                                            match current_block_129 {
                                                15460309861373144675 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut length,
                                                        &raw mut length_is_null,
                                                        1 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 1 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if needle_len == 0 as size_t {
        zend_argument_must_not_be_empty_error(2 as uint32_t);
        return;
    }
    p = haystack;
    if offset != 0 {
        if offset < 0 as zend_long {
            offset += haystack_len as zend_long;
        }
        if offset < 0 as zend_long || offset as size_t > haystack_len {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        p = p.offset(offset as isize);
        haystack_len = haystack_len.wrapping_sub(offset as size_t);
    }
    if !length_is_null {
        if length < 0 as zend_long {
            length = (length as size_t).wrapping_add(haystack_len) as zend_long as zend_long;
        }
        if length < 0 as zend_long || length as size_t > haystack_len {
            zend_argument_value_error(
                4 as uint32_t,
                b"must be contained in argument #1 ($haystack)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    } else {
        length = haystack_len as zend_long;
    }
    if needle_len == 1 as size_t {
        count = count_chars(p, length, *needle.offset(0 as ::core::ffi::c_int as isize));
    } else {
        count = 0 as zend_long;
        endp = p.offset(length as isize);
        loop {
            p = zend_memnstr(p, needle, needle_len, endp) as *mut ::core::ffi::c_char;
            if p.is_null() {
                break;
            }
            p = p.offset(needle_len as isize);
            count += 1;
        }
    }
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.lval = count;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_pad(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut input: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pad_length: zend_long = 0;
    let mut num_pad_chars: size_t = 0;
    let mut pad_str: *mut ::core::ffi::c_char =
        b" \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut pad_str_len: size_t = 1 as size_t;
    let mut pad_type_val: zend_long = PHP_STR_PAD_RIGHT as zend_long;
    let mut i: size_t = 0;
    let mut left_pad: size_t = 0 as size_t;
    let mut right_pad: size_t = 0 as size_t;
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 7370318721998929769;
            } else {
                current_block_129 = 18317007320854588510;
            }
        } else {
            current_block_129 = 18317007320854588510;
        }
        match current_block_129 {
            7370318721998929769 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut input, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 7370318721998929769;
                        } else {
                            current_block_129 = 5141539773904409130;
                        }
                    } else {
                        current_block_129 = 5141539773904409130;
                    }
                    match current_block_129 {
                        7370318721998929769 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut pad_length,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 7370318721998929769;
                                    } else {
                                        current_block_129 = 17485376261910781866;
                                    }
                                } else {
                                    current_block_129 = 17485376261910781866;
                                }
                                match current_block_129 {
                                    7370318721998929769 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut pad_str,
                                            &raw mut pad_str_len,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 7370318721998929769;
                                                } else {
                                                    current_block_129 = 2432552683059077439;
                                                }
                                            } else {
                                                current_block_129 = 2432552683059077439;
                                            }
                                            match current_block_129 {
                                                7370318721998929769 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut pad_type_val,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if pad_length < 0 as zend_long || pad_length as size_t <= (*input).len {
        let mut __z_3: *mut zval = return_value;
        let mut __s: *mut zend_string = input;
        (*__z_3).value.str_0 = __s as *mut zend_string;
        if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    }
    if pad_str_len == 0 as size_t {
        zend_argument_must_not_be_empty_error(3 as uint32_t);
        return;
    }
    if pad_type_val < PHP_STR_PAD_LEFT as zend_long || pad_type_val > PHP_STR_PAD_BOTH as zend_long
    {
        zend_argument_value_error(
            4 as uint32_t,
            b"must be STR_PAD_LEFT, STR_PAD_RIGHT, or STR_PAD_BOTH\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    num_pad_chars = (pad_length as size_t).wrapping_sub((*input).len);
    result = zend_string_safe_falloc(
        1 as size_t,
        (*input).len,
        num_pad_chars,
        0 as ::core::ffi::c_int != 0,
        true_0 != 0,
    ) as *mut zend_string;
    if result.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    (*result).len = 0 as size_t;
    match pad_type_val {
        1 => {
            left_pad = 0 as size_t;
            right_pad = num_pad_chars;
        }
        0 => {
            left_pad = num_pad_chars;
            right_pad = 0 as size_t;
        }
        2 => {
            left_pad = num_pad_chars.wrapping_div(2 as size_t);
            right_pad = num_pad_chars.wrapping_sub(left_pad);
        }
        _ => {}
    }
    i = 0 as size_t;
    while i < left_pad {
        let fresh96 = (*result).len;
        (*result).len = (*result).len.wrapping_add(1);
        *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(fresh96 as isize) =
            *pad_str.offset(i.wrapping_rem(pad_str_len) as isize);
        i = i.wrapping_add(1);
    }
    memcpy(
        (&raw mut (*result).val as *mut ::core::ffi::c_char).offset((*result).len as isize)
            as *mut ::core::ffi::c_void,
        &raw mut (*input).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*input).len,
    );
    (*result).len = (*result).len.wrapping_add((*input).len);
    i = 0 as size_t;
    while i < right_pad {
        let fresh97 = (*result).len;
        (*result).len = (*result).len.wrapping_add(1);
        *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(fresh97 as isize) =
            *pad_str.offset(i.wrapping_rem(pad_str_len) as isize);
        i = i.wrapping_add(1);
    }
    *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset((*result).len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    let mut __z_4: *mut zval = return_value;
    let mut __s_0: *mut zend_string = result;
    (*__z_4).value.str_0 = __s_0 as *mut zend_string;
    (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_sscanf(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut str_len: size_t = 0;
    let mut format_len: size_t = 0;
    let mut result: ::core::ffi::c_int = 0;
    let mut num_args: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_81: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_81 = 15587532755333643506;
            } else {
                current_block_81 = 12147880666119273379;
            }
        } else {
            current_block_81 = 12147880666119273379;
        }
        match current_block_81 {
            15587532755333643506 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut str,
                    &raw mut str_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_81 = 15587532755333643506;
                        } else {
                            current_block_81 = 14220266465818359136;
                        }
                    } else {
                        current_block_81 = 14220266465818359136;
                    }
                    match current_block_81 {
                        15587532755333643506 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut format,
                                &raw mut format_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                let mut _num_varargs: uint32_t =
                                    _num_args.wrapping_sub(_i).wrapping_sub(0 as uint32_t);
                                if (_num_varargs > 0 as uint32_t) as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                                    num_args = _num_varargs as ::core::ffi::c_int;
                                    _i = _i.wrapping_add(_num_varargs);
                                    _real_arg = _real_arg.offset(_num_varargs as isize);
                                } else {
                                    args = ::core::ptr::null_mut::<zval>();
                                    num_args = 0 as ::core::ffi::c_int;
                                }
                                if ((*execute_data).This.u1.type_info
                                    & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int)
                                        as uint32_t
                                    != 0) as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    result = php_sscanf_internal(
        str,
        format,
        num_args,
        args,
        0 as ::core::ffi::c_int,
        return_value,
    );
    if SCAN_ERROR_WRONG_PARAM_COUNT == result {
        zend_wrong_param_count();
        return;
    }
}
unsafe extern "C" fn php_str_rot13(mut str: *mut zend_string) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if ((*str).len == 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_empty_string as *mut zend_string;
    }
    ret = zend_string_alloc((*str).len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    p = &raw mut (*str).val as *mut ::core::ffi::c_char;
    e = p.offset((*str).len as isize);
    target = &raw mut (*ret).val as *mut ::core::ffi::c_char;
    if e.offset_from(p) as ::core::ffi::c_long > 15 as ::core::ffi::c_long {
        let a_minus_1: __m128i =
            _mm_set1_epi8(('a' as i32 - 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let m_plus_1: __m128i =
            _mm_set1_epi8(('m' as i32 + 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let n_minus_1: __m128i =
            _mm_set1_epi8(('n' as i32 - 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let z_plus_1: __m128i =
            _mm_set1_epi8(('z' as i32 + 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let A_minus_1: __m128i =
            _mm_set1_epi8(('A' as i32 - 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let M_plus_1: __m128i =
            _mm_set1_epi8(('M' as i32 + 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let N_minus_1: __m128i =
            _mm_set1_epi8(('N' as i32 - 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let Z_plus_1: __m128i =
            _mm_set1_epi8(('Z' as i32 + 1 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        let add: __m128i = _mm_set1_epi8(13 as ::core::ffi::c_char) as __m128i;
        let sub: __m128i =
            _mm_set1_epi8(-(13 as ::core::ffi::c_int) as ::core::ffi::c_char) as __m128i;
        loop {
            let mut in_0: __m128i = _mm_setzero_si128();
            let mut gt: __m128i = _mm_setzero_si128();
            let mut lt: __m128i = _mm_setzero_si128();
            let mut cmp: __m128i = _mm_setzero_si128();
            let mut delta: __m128i = _mm_setzero_si128();
            delta = _mm_setzero_si128();
            in_0 = _mm_loadu_si128(p as *mut __m128i);
            gt = _mm_cmpgt_epi8(in_0, a_minus_1);
            lt = _mm_cmplt_epi8(in_0, m_plus_1);
            cmp = _mm_and_si128(lt, gt);
            if _mm_movemask_epi8(cmp) != 0 {
                cmp = _mm_and_si128(cmp, add);
                delta = _mm_or_si128(delta, cmp);
            }
            gt = _mm_cmpgt_epi8(in_0, n_minus_1);
            lt = _mm_cmplt_epi8(in_0, z_plus_1);
            cmp = _mm_and_si128(lt, gt);
            if _mm_movemask_epi8(cmp) != 0 {
                cmp = _mm_and_si128(cmp, sub);
                delta = _mm_or_si128(delta, cmp);
            }
            gt = _mm_cmpgt_epi8(in_0, A_minus_1);
            lt = _mm_cmplt_epi8(in_0, M_plus_1);
            cmp = _mm_and_si128(lt, gt);
            if _mm_movemask_epi8(cmp) != 0 {
                cmp = _mm_and_si128(cmp, add);
                delta = _mm_or_si128(delta, cmp);
            }
            gt = _mm_cmpgt_epi8(in_0, N_minus_1);
            lt = _mm_cmplt_epi8(in_0, Z_plus_1);
            cmp = _mm_and_si128(lt, gt);
            if _mm_movemask_epi8(cmp) != 0 {
                cmp = _mm_and_si128(cmp, sub);
                delta = _mm_or_si128(delta, cmp);
            }
            in_0 = _mm_add_epi8(in_0, delta);
            _mm_storeu_si128(target as *mut __m128i_u, in_0);
            p = p.offset(16 as ::core::ffi::c_int as isize);
            target = target.offset(16 as ::core::ffi::c_int as isize);
            if !(e.offset_from(p) as ::core::ffi::c_long > 15 as ::core::ffi::c_long) {
                break;
            }
        }
    }
    while p < e {
        if *p as ::core::ffi::c_int >= 'a' as i32 && *p as ::core::ffi::c_int <= 'z' as i32 {
            let fresh98 = p;
            p = p.offset(1);
            let fresh99 = target;
            target = target.offset(1);
            *fresh99 = ('a' as i32
                + (*fresh98 as ::core::ffi::c_int - 'a' as i32 + 13 as ::core::ffi::c_int)
                    % 26 as ::core::ffi::c_int) as ::core::ffi::c_char;
        } else if *p as ::core::ffi::c_int >= 'A' as i32 && *p as ::core::ffi::c_int <= 'Z' as i32 {
            let fresh100 = p;
            p = p.offset(1);
            let fresh101 = target;
            target = target.offset(1);
            *fresh101 = ('A' as i32
                + (*fresh100 as ::core::ffi::c_int - 'A' as i32 + 13 as ::core::ffi::c_int)
                    % 26 as ::core::ffi::c_int) as ::core::ffi::c_char;
        } else {
            let fresh102 = p;
            p = p.offset(1);
            let fresh103 = target;
            target = target.offset(1);
            *fresh103 = *fresh102;
        }
    }
    *target = '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_rot13(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut arg, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = php_str_rot13(arg);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_binary_string_shuffle(
    mut engine: php_random_algo_with_state,
    mut str: *mut ::core::ffi::c_char,
    mut len: zend_long,
) -> bool {
    let mut algo: *const php_random_algo = engine.algo;
    let mut state: *mut ::core::ffi::c_void = engine.state;
    let mut n_elems: int64_t = 0;
    let mut rnd_idx: int64_t = 0;
    let mut n_left: int64_t = 0;
    let mut temp: ::core::ffi::c_char = 0;
    n_elems = len as int64_t;
    if n_elems <= 1 as int64_t {
        return true_0 != 0;
    }
    n_left = n_elems;
    loop {
        n_left -= 1;
        if !(n_left != 0) {
            break;
        }
        rnd_idx = (*algo).range.expect("non-null function pointer")(
            state,
            0 as zend_long,
            n_left as zend_long,
        ) as int64_t;
        if !executor_globals.exception.is_null() {
            return false_0 != 0;
        }
        if rnd_idx != n_left {
            temp = *str.offset(n_left as isize);
            *str.offset(n_left as isize) = *str.offset(rnd_idx as isize);
            *str.offset(rnd_idx as isize) = temp;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_shuffle(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut arg, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*arg).val as *mut ::core::ffi::c_char,
        (*arg).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    if (*(*return_value).value.str_0).len > 1 as size_t {
        php_binary_string_shuffle(
            php_random_default_engine(),
            &raw mut (*(*return_value).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*return_value).value.str_0).len as zend_long,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_word_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut char_list: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ch: [::core::ffi::c_char; 256] = [0; 256];
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut char_list_len: size_t = 0 as size_t;
    let mut word_count: size_t = 0 as size_t;
    let mut type_0: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 6074735043880891984;
            } else {
                current_block_100 = 5601891728916014340;
            }
        } else {
            current_block_100 = 5601891728916014340;
        }
        match current_block_100 {
            6074735043880891984 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 6074735043880891984;
                        } else {
                            current_block_100 = 14945149239039849694;
                        }
                    } else {
                        current_block_100 = 14945149239039849694;
                    }
                    match current_block_100 {
                        6074735043880891984 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut type_0,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 6074735043880891984;
                                    } else {
                                        current_block_100 = 6033931424626438518;
                                    }
                                } else {
                                    current_block_100 = 6033931424626438518;
                                }
                                match current_block_100 {
                                    6074735043880891984 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut char_list,
                                            &raw mut char_list_len,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    match type_0 {
        1 | 2 => {
            let mut __arr_2: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_2: *mut zval = return_value;
            (*__z_2).value.arr = __arr_2 as *mut zend_array;
            (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
            if (*str).len == 0 {
                return;
            }
        }
        0 => {
            if (*str).len == 0 {
                let mut __z_3: *mut zval = return_value;
                (*__z_3).value.lval = 0 as zend_long;
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
                return;
            }
        }
        _ => {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a valid format value\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if !char_list.is_null() {
        php_charmask(
            char_list as *const ::core::ffi::c_uchar,
            char_list_len,
            &raw mut ch as *mut ::core::ffi::c_char,
        );
    }
    p = &raw mut (*str).val as *mut ::core::ffi::c_char;
    e = (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize);
    if *p as ::core::ffi::c_int == '\'' as i32
        && (char_list.is_null() || ch['\'' as i32 as usize] == 0)
        || *p as ::core::ffi::c_int == '-' as i32
            && (char_list.is_null() || ch['-' as i32 as usize] == 0)
    {
        p = p.offset(1);
    }
    if *e.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int == '-' as i32
        && (char_list.is_null() || ch['-' as i32 as usize] == 0)
    {
        e = e.offset(-1);
    }
    while p < e {
        if type_0 != 0
            && (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            return;
        }
        s = p;
        while p < e
            && (*(*__ctype_b_loc())
                .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
                || !char_list.is_null()
                    && ch[*p as ::core::ffi::c_uchar as usize] as ::core::ffi::c_int != 0
                || *p as ::core::ffi::c_int == '\'' as i32
                || *p as ::core::ffi::c_int == '-' as i32)
        {
            p = p.offset(1);
        }
        if p > s {
            match type_0 {
                1 => {
                    add_next_index_stringl(
                        return_value,
                        s,
                        p.offset_from(s) as ::core::ffi::c_long as size_t,
                    );
                }
                2 => {
                    add_index_stringl(
                        return_value,
                        s.offset_from(&raw mut (*str).val as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long as zend_ulong,
                        s,
                        p.offset_from(s) as ::core::ffi::c_long as size_t,
                    );
                }
                _ => {
                    word_count = word_count.wrapping_add(1);
                }
            }
        }
        p = p.offset(1);
    }
    if type_0 == 0 {
        let mut __z_4: *mut zval = return_value;
        (*__z_4).value.lval = word_count as zend_long;
        (*__z_4).u1.type_info = IS_LONG as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_str_split(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut split_length: zend_long = 1 as zend_long;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut n_reg_segments: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 17020603795727957434;
            } else {
                current_block_71 = 12147880666119273379;
            }
        } else {
            current_block_71 = 12147880666119273379;
        }
        match current_block_71 {
            17020603795727957434 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17020603795727957434;
                        } else {
                            current_block_71 = 13678349939556791712;
                        }
                    } else {
                        current_block_71 = 13678349939556791712;
                    }
                    match current_block_71 {
                        17020603795727957434 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut split_length,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if split_length <= 0 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if split_length as size_t >= (*str).len {
        if 0 as size_t == (*str).len {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
            (*__z_1).u1.type_info = IS_ARRAY as uint32_t;
            return;
        }
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 1 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(1 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(1 as uint32_t) as *mut zend_array
        };
        let mut __z_2: *mut zval = return_value;
        (*__z_2).value.arr = __arr_1 as *mut zend_array;
        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_next_index_stringl(
            return_value,
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            (*str).len,
        );
        return;
    }
    if !_array_finit_ex(
        return_value,
        (*str)
            .len
            .wrapping_sub(1 as size_t)
            .wrapping_div(split_length as size_t)
            .wrapping_add(1 as size_t) as uint32_t as size_t,
        1 as ::core::ffi::c_int != 0,
    ) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    n_reg_segments = (*str).len.wrapping_div(split_length as size_t);
    p = &raw mut (*str).val as *mut ::core::ffi::c_char;
    loop {
        let fresh104 = n_reg_segments;
        n_reg_segments = n_reg_segments.wrapping_sub(1);
        if !(fresh104 > 0 as size_t) {
            break;
        }
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return;
        }
        add_next_index_stringl(return_value, p, split_length as size_t);
        p = p.offset(split_length as isize);
    }
    if p != (&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize)
        as *const ::core::ffi::c_char
    {
        add_next_index_stringl(
            return_value,
            p,
            (&raw mut (*str).val as *mut ::core::ffi::c_char)
                .offset((*str).len as isize)
                .offset_from(p) as ::core::ffi::c_long as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_strpbrk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut haystack: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut char_list: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut haystack, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut char_list,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (*char_list).len == 0 {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be a non-empty string\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut shift: size_t = php_strcspn(
        &raw mut (*haystack).val as *mut ::core::ffi::c_char,
        &raw mut (*char_list).val as *mut ::core::ffi::c_char,
        (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset((*haystack).len as isize),
        (&raw mut (*char_list).val as *mut ::core::ffi::c_char).offset((*char_list).len as isize),
    );
    if shift < (*haystack).len {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            (&raw mut (*haystack).val as *mut ::core::ffi::c_char).offset(shift as isize),
            (*haystack).len.wrapping_sub(shift),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_substr_compare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut s1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut s2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut offset: zend_long = 0;
    let mut len: zend_long = 0 as zend_long;
    let mut len_is_default: bool = 1 as ::core::ffi::c_int != 0;
    let mut cs: bool = 0 as ::core::ffi::c_int != 0;
    let mut cmp_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_158: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_158 = 18316056106135622027;
            } else {
                current_block_158 = 5601891728916014340;
            }
        } else {
            current_block_158 = 5601891728916014340;
        }
        match current_block_158 {
            18316056106135622027 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut s1, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_158 = 18316056106135622027;
                        } else {
                            current_block_158 = 3689906465960840878;
                        }
                    } else {
                        current_block_158 = 3689906465960840878;
                    }
                    match current_block_158 {
                        18316056106135622027 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut s2,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_158 = 18316056106135622027;
                                    } else {
                                        current_block_158 = 1352918242886884122;
                                    }
                                } else {
                                    current_block_158 = 1352918242886884122;
                                }
                                match current_block_158 {
                                    18316056106135622027 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut offset,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_158 = 18316056106135622027;
                                                } else {
                                                    current_block_158 = 3812947724376655173;
                                                }
                                            } else {
                                                current_block_158 = 3812947724376655173;
                                            }
                                            match current_block_158 {
                                                18316056106135622027 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut len,
                                                        &raw mut len_is_default,
                                                        1 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 1 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args)
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                current_block_158 =
                                                                    18316056106135622027;
                                                            } else {
                                                                current_block_158 =
                                                                    17394276730598727748;
                                                            }
                                                        } else {
                                                            current_block_158 =
                                                                17394276730598727748;
                                                        }
                                                        match current_block_158 {
                                                            18316056106135622027 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_bool(
                                                                    _arg,
                                                                    &raw mut cs,
                                                                    &raw mut _dummy,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i,
                                                                )
                                                                    as ::core::ffi::c_int
                                                                    as ::core::ffi::c_long
                                                                    != 0
                                                                {
                                                                    _expected_type = (if 0
                                                                        as ::core::ffi::c_int
                                                                        != 0
                                                                    {
                                                                        Z_EXPECTED_BOOL_OR_NULL
                                                                            as ::core::ffi::c_int
                                                                    } else {
                                                                        Z_EXPECTED_BOOL
                                                                            as ::core::ffi::c_int
                                                                    })
                                                                        as zend_expected_type;
                                                                    _error_code =
                                                                        ZPP_ERROR_WRONG_ARG;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !len_is_default && len <= 0 as zend_long {
        if len == 0 as zend_long {
            let mut __z_4: *mut zval = return_value;
            (*__z_4).value.lval = 0 as ::core::ffi::c_long as zend_long;
            (*__z_4).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            zend_argument_value_error(
                4 as uint32_t,
                b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if offset < 0 as zend_long {
        offset = (*s1).len.wrapping_add(offset as size_t) as zend_long;
        offset = if offset < 0 as zend_long {
            0 as zend_long
        } else {
            offset
        };
    }
    if offset as size_t > (*s1).len {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be contained in argument #1 ($haystack)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    cmp_len = if len != 0 {
        len as size_t
    } else if (*s2).len > (*s1).len.wrapping_sub(offset as size_t) {
        (*s2).len
    } else {
        (*s1).len.wrapping_sub(offset as size_t)
    };
    if !cs {
        let mut __z_5: *mut zval = return_value;
        (*__z_5).value.lval = zend_binary_strncmp(
            (&raw mut (*s1).val as *mut ::core::ffi::c_char).offset(offset as isize),
            (*s1).len.wrapping_sub(offset as size_t),
            &raw mut (*s2).val as *mut ::core::ffi::c_char,
            (*s2).len,
            cmp_len,
        ) as zend_long;
        (*__z_5).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        let mut __z_6: *mut zval = return_value;
        (*__z_6).value.lval = zend_binary_strncasecmp(
            (&raw mut (*s1).val as *mut ::core::ffi::c_char).offset(offset as isize),
            (*s1).len.wrapping_sub(offset as size_t),
            &raw mut (*s2).val as *mut ::core::ffi::c_char,
            (*s2).len,
            cmp_len,
        ) as zend_long;
        (*__z_6).u1.type_info = IS_LONG as uint32_t;
        return;
    };
}
unsafe extern "C" fn php_utf8_encode(
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    let mut pos: size_t = len;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut c: ::core::ffi::c_uchar = 0;
    str = zend_string_safe_alloc(len, 2 as size_t, 0 as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    (*str).len = 0 as size_t;
    while pos > 0 as size_t {
        c = *s as ::core::ffi::c_uchar;
        if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            let fresh105 = (*str).len;
            (*str).len = (*str).len.wrapping_add(1);
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(fresh105 as isize) =
                c as ::core::ffi::c_char;
        } else {
            let fresh106 = (*str).len;
            (*str).len = (*str).len.wrapping_add(1);
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(fresh106 as isize) =
                (0xc0 as ::core::ffi::c_int | c as ::core::ffi::c_int >> 6 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            let fresh107 = (*str).len;
            (*str).len = (*str).len.wrapping_add(1);
            *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(fresh107 as isize) =
                (0x80 as ::core::ffi::c_int | c as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
        }
        pos = pos.wrapping_sub(1);
        s = s.offset(1);
    }
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    str = zend_string_truncate(
        str as *mut zend_string,
        (*str).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    return str;
}
unsafe extern "C" fn php_utf8_decode(
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    let mut pos: size_t = 0 as size_t;
    let mut c: ::core::ffi::c_uint = 0;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    str = zend_string_alloc(len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*str).len = 0 as size_t;
    while pos < len {
        let mut status: zend_result = FAILURE;
        c = php_next_utf8_char(
            s as *const ::core::ffi::c_uchar,
            len,
            &raw mut pos,
            &raw mut status,
        );
        if status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            || c > 0xff as ::core::ffi::c_uint
        {
            c = '?' as i32 as ::core::ffi::c_uint;
        }
        let fresh108 = (*str).len;
        (*str).len = (*str).len.wrapping_add(1);
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(fresh108 as isize) =
            c as ::core::ffi::c_char;
    }
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    if (*str).len < len {
        str = zend_string_truncate(
            str as *mut zend_string,
            (*str).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn zif_utf8_encode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut arg,
                    &raw mut arg_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = php_utf8_encode(arg, arg_len);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_utf8_decode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut arg,
                    &raw mut arg_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = php_utf8_decode(arg, arg_len);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
pub const PHP_STR_PAD_LEFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STR_PAD_RIGHT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STR_PAD_BOTH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_PATHINFO_DIRNAME: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_PATHINFO_BASENAME: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_PATHINFO_EXTENSION: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_PATHINFO_FILENAME: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PHP_PATHINFO_ALL: ::core::ffi::c_int =
    PHP_PATHINFO_DIRNAME | PHP_PATHINFO_BASENAME | PHP_PATHINFO_EXTENSION | PHP_PATHINFO_FILENAME;
pub const LC_CTYPE: ::core::ffi::c_int = __LC_CTYPE;
pub const LC_ALL: ::core::ffi::c_int = __LC_ALL;
pub const PARSE_STRING: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ABDAY_1_0: zend_long = 131072 as zend_long;
pub const ABDAY_2_0: zend_long = 131073 as zend_long;
pub const ABDAY_3_0: zend_long = 131074 as zend_long;
pub const ABDAY_4_0: zend_long = 131075 as zend_long;
pub const ABDAY_5_0: zend_long = 131076 as zend_long;
pub const ABDAY_6_0: zend_long = 131077 as zend_long;
pub const ABDAY_7_0: zend_long = 131078 as zend_long;
pub const DAY_1_0: zend_long = 131079 as zend_long;
pub const DAY_2_0: zend_long = 131080 as zend_long;
pub const DAY_3_0: zend_long = 131081 as zend_long;
pub const DAY_4_0: zend_long = 131082 as zend_long;
pub const DAY_5_0: zend_long = 131083 as zend_long;
pub const DAY_6_0: zend_long = 131084 as zend_long;
pub const DAY_7_0: zend_long = 131085 as zend_long;
pub const ABMON_1_0: zend_long = 131086 as zend_long;
pub const ABMON_2_0: zend_long = 131087 as zend_long;
pub const ABMON_3_0: zend_long = 131088 as zend_long;
pub const ABMON_4_0: zend_long = 131089 as zend_long;
pub const ABMON_5_0: zend_long = 131090 as zend_long;
pub const ABMON_6_0: zend_long = 131091 as zend_long;
pub const ABMON_7_0: zend_long = 131092 as zend_long;
pub const ABMON_8_0: zend_long = 131093 as zend_long;
pub const ABMON_9_0: zend_long = 131094 as zend_long;
pub const ABMON_10_0: zend_long = 131095 as zend_long;
pub const ABMON_11_0: zend_long = 131096 as zend_long;
pub const ABMON_12_0: zend_long = 131097 as zend_long;
pub const MON_1_0: zend_long = 131098 as zend_long;
pub const MON_2_0: zend_long = 131099 as zend_long;
pub const MON_3_0: zend_long = 131100 as zend_long;
pub const MON_4_0: zend_long = 131101 as zend_long;
pub const MON_5_0: zend_long = 131102 as zend_long;
pub const MON_6_0: zend_long = 131103 as zend_long;
pub const MON_7_0: zend_long = 131104 as zend_long;
pub const MON_8_0: zend_long = 131105 as zend_long;
pub const MON_9_0: zend_long = 131106 as zend_long;
pub const MON_10_0: zend_long = 131107 as zend_long;
pub const MON_11_0: zend_long = 131108 as zend_long;
pub const MON_12_0: zend_long = 131109 as zend_long;
pub const AM_STR_0: zend_long = 131110 as zend_long;
pub const PM_STR_0: zend_long = 131111 as zend_long;
pub const D_T_FMT_0: zend_long = 131112 as zend_long;
pub const D_FMT_0: zend_long = 131113 as zend_long;
pub const T_FMT_0: zend_long = 131114 as zend_long;
pub const T_FMT_AMPM_0: zend_long = 131115 as zend_long;
pub const ERA_0: zend_long = 131116 as zend_long;
pub const ERA_YEAR: zend_long = 131117 as zend_long;
pub const ERA_D_FMT_0: zend_long = 131118 as zend_long;
pub const ALT_DIGITS_0: zend_long = 131119 as zend_long;
pub const ERA_D_T_FMT_0: zend_long = 131120 as zend_long;
pub const ERA_T_FMT_0: zend_long = 131121 as zend_long;
pub const CODESET_0: zend_long = 14 as zend_long;
pub const INT_CURR_SYMBOL: zend_long = 262144 as zend_long;
pub const CURRENCY_SYMBOL: zend_long = 262145 as zend_long;
pub const MON_DECIMAL_POINT: zend_long = 262146 as zend_long;
pub const MON_THOUSANDS_SEP: zend_long = 262147 as zend_long;
pub const MON_GROUPING: zend_long = 262148 as zend_long;
pub const POSITIVE_SIGN: zend_long = 262149 as zend_long;
pub const NEGATIVE_SIGN: zend_long = 262150 as zend_long;
pub const INT_FRAC_DIGITS: zend_long = 262151 as zend_long;
pub const FRAC_DIGITS: zend_long = 262152 as zend_long;
pub const P_CS_PRECEDES: zend_long = 262153 as zend_long;
pub const P_SEP_BY_SPACE: zend_long = 262154 as zend_long;
pub const N_CS_PRECEDES: zend_long = 262155 as zend_long;
pub const N_SEP_BY_SPACE: zend_long = 262156 as zend_long;
pub const P_SIGN_POSN: zend_long = 262157 as zend_long;
pub const N_SIGN_POSN: zend_long = 262158 as zend_long;
pub const CRNCYSTR: zend_long = 262159 as zend_long;
pub const DECIMAL_POINT: zend_long = 65536 as zend_long;
pub const THOUSANDS_SEP: zend_long = 65537 as zend_long;
pub const GROUPING: zend_long = 65538 as zend_long;
pub const YESEXPR: zend_long = 327680 as zend_long;
pub const NOEXPR: zend_long = 327681 as zend_long;
pub const YESSTR: zend_long = 327682 as zend_long;
pub const NOSTR: zend_long = 327683 as zend_long;
pub const SCAN_ERROR_EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SCAN_ERROR_INVALID_FORMAT: ::core::ffi::c_int = SCAN_ERROR_EOF - 1 as ::core::ffi::c_int;
pub const SCAN_ERROR_WRONG_PARAM_COUNT: ::core::ffi::c_int =
    SCAN_ERROR_INVALID_FORMAT - 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if (*str).s.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 935481312878280558;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 935481312878280558;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        935481312878280558 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if !(*str).s.is_null() {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if !(*str).s.is_null() {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(mut str: *mut smart_str, mut persistent: bool) {
    if !(*str).s.is_null() && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s as *mut zend_string, (*(*str).s).len, persistent)
            as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if !(*str).s.is_null() {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string;
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const PHP_CSV_ESCAPE_ERROR: ::core::ffi::c_int = -(500 as ::core::ffi::c_int);
#[inline(always)]
unsafe extern "C" fn zend_ulong_ntz(mut num: zend_ulong) -> ::core::ffi::c_int {
    return num.trailing_zeros() as i32;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __LC_CTYPE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const __LC_ALL: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
