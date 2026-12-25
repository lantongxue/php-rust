#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_md_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_pkey_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_md_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bio_st {
    _private: [u8; 0],
}
extern "C" {
    fn time(__timer: *mut time_t) -> time_t;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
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
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_is_executing() -> bool;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_flush(
        stream: *mut php_stream,
        closing: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_stat_path(
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        ssb: *mut php_stream_statbuf,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn _php_stream_truncate_set_size(
        stream: *mut php_stream,
        newsize: size_t,
    ) -> ::core::ffi::c_int;
    fn _php_stream_copy_to_stream_ex(
        src: *mut php_stream,
        dest: *mut php_stream,
        maxlen: size_t,
        len: *mut size_t,
    ) -> zend_result;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn _php_stream_filter_append(
        chain: *mut php_stream_filter_chain,
        filter: *mut php_stream_filter,
    );
    fn _php_stream_filter_flush(
        filter: *mut php_stream_filter,
        finish: bool,
    ) -> zend_result;
    fn php_stream_filter_remove(
        filter: *mut php_stream_filter,
        call_dtor: bool,
    ) -> *mut php_stream_filter;
    fn php_stream_filter_create(
        filtername: *const ::core::ffi::c_char,
        filterparams: *mut zval,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add_empty_element(
        ht: *mut HashTable,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    static mut core_globals: _php_core_globals;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn php_resolve_path(
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
        path: *const ::core::ffi::c_char,
    ) -> *mut zend_string;
    static mut phar_globals: zend_phar_globals;
    fn phar_request_initialize();
    fn phar_postprocess_file(
        idata: *mut phar_entry_data,
        crc32: uint32_t,
        error: *mut *mut ::core::ffi::c_char,
        process_zip: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_fix_filepath(
        path: *mut ::core::ffi::c_char,
        new_len: *mut size_t,
        use_cwd: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn phar_metadata_tracker_clone(tracker: *mut phar_metadata_tracker);
    fn destroy_phar_manifest_entry(zv: *mut zval);
    static mut cached_phars: HashTable;
    static mut cached_alias: HashTable;
    fn phar_fp_addref(phar: *mut phar_archive_data, fp: *mut php_stream);
    fn phar_split_fname(
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
        arch: *mut *mut ::core::ffi::c_char,
        arch_len: *mut size_t,
        entry: *mut *mut ::core::ffi::c_char,
        entry_len: *mut size_t,
        executable: ::core::ffi::c_int,
        for_create: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_path_check(
        p: *mut *mut ::core::ffi::c_char,
        len: *mut size_t,
        error: *mut *const ::core::ffi::c_char,
    ) -> phar_path_check_result;
    fn PHP_SHA1InitArgs(_: *mut PHP_SHA1_CTX, _: *mut HashTable);
    fn PHP_SHA1Update(_: *mut PHP_SHA1_CTX, _: *const ::core::ffi::c_uchar, _: size_t);
    fn PHP_SHA1Final(_: *mut ::core::ffi::c_uchar, _: *mut PHP_SHA1_CTX);
    fn PHP_SHA256InitArgs(_: *mut PHP_SHA256_CTX, _: *mut HashTable);
    fn PHP_SHA256Update(
        _: *mut PHP_SHA256_CTX,
        _: *const ::core::ffi::c_uchar,
        _: size_t,
    );
    fn PHP_SHA256Final(_: *mut ::core::ffi::c_uchar, _: *mut PHP_SHA256_CTX);
    fn PHP_SHA512InitArgs(_: *mut PHP_SHA512_CTX, _: *mut HashTable);
    fn PHP_SHA512Update(
        _: *mut PHP_SHA512_CTX,
        _: *const ::core::ffi::c_uchar,
        _: size_t,
    );
    fn PHP_SHA512Final(_: *mut ::core::ffi::c_uchar, _: *mut PHP_SHA512_CTX);
    fn PHP_MD5InitArgs(context: *mut PHP_MD5_CTX, args: *mut HashTable);
    fn PHP_MD5Update(
        ctx: *mut PHP_MD5_CTX,
        data: *const ::core::ffi::c_void,
        size: size_t,
    );
    fn PHP_MD5Final(result: *mut ::core::ffi::c_uchar, ctx: *mut PHP_MD5_CTX);
    fn PEM_read_bio_PrivateKey(
        out: *mut BIO,
        x: *mut *mut EVP_PKEY,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut EVP_PKEY;
    fn PEM_read_bio_PUBKEY(
        out: *mut BIO,
        x: *mut *mut EVP_PKEY,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut EVP_PKEY;
    fn EVP_MD_CTX_new() -> *mut EVP_MD_CTX;
    fn EVP_MD_CTX_free(ctx: *mut EVP_MD_CTX);
    fn EVP_DigestUpdate(
        ctx: *mut EVP_MD_CTX,
        d: *const ::core::ffi::c_void,
        cnt: size_t,
    ) -> ::core::ffi::c_int;
    fn EVP_DigestInit(ctx: *mut EVP_MD_CTX, type_0: *const EVP_MD) -> ::core::ffi::c_int;
    fn EVP_SignFinal(
        ctx: *mut EVP_MD_CTX,
        md: *mut ::core::ffi::c_uchar,
        s: *mut ::core::ffi::c_uint,
        pkey: *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn EVP_VerifyFinal(
        ctx: *mut EVP_MD_CTX,
        sigbuf: *const ::core::ffi::c_uchar,
        siglen: ::core::ffi::c_uint,
        pkey: *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn EVP_sha1() -> *const EVP_MD;
    fn EVP_sha256() -> *const EVP_MD;
    fn EVP_sha512() -> *const EVP_MD;
    fn EVP_PKEY_get_size(pkey: *const EVP_PKEY) -> ::core::ffi::c_int;
    fn EVP_PKEY_free(pkey: *mut EVP_PKEY);
    fn BIO_free(a: *mut BIO) -> ::core::ffi::c_int;
    fn BIO_new_mem_buf(
        buf: *const ::core::ffi::c_void,
        len: ::core::ffi::c_int,
    ) -> *mut BIO;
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
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type time_t = __time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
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
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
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
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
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
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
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
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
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
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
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
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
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
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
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
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
pub type apply_func_arg_t = Option<
    unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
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
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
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
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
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
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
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
pub struct _php_stream_dirent {
    pub d_name: [::core::ffi::c_char; 4096],
    pub d_type: ::core::ffi::c_uchar,
}
pub type php_stream_dirent = _php_stream_dirent;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_core_globals {
    pub output_buffering: zend_long,
    pub implicit_flush: bool,
    pub enable_dl: bool,
    pub display_errors: uint8_t,
    pub display_startup_errors: bool,
    pub log_errors: bool,
    pub ignore_repeated_errors: bool,
    pub ignore_repeated_source: bool,
    pub report_memleaks: bool,
    pub output_handler: *mut ::core::ffi::c_char,
    pub unserialize_callback_func: *mut ::core::ffi::c_char,
    pub serialize_precision: zend_long,
    pub memory_limit: zend_long,
    pub max_memory_limit: zend_long,
    pub max_input_time: zend_long,
    pub error_log: *mut ::core::ffi::c_char,
    pub doc_root: *mut ::core::ffi::c_char,
    pub user_dir: *mut ::core::ffi::c_char,
    pub include_path: *mut ::core::ffi::c_char,
    pub open_basedir: *mut ::core::ffi::c_char,
    pub open_basedir_modified: bool,
    pub extension_dir: *mut ::core::ffi::c_char,
    pub php_binary: *mut ::core::ffi::c_char,
    pub sys_temp_dir: *mut ::core::ffi::c_char,
    pub upload_tmp_dir: *mut ::core::ffi::c_char,
    pub upload_max_filesize: zend_long,
    pub error_append_string: *mut ::core::ffi::c_char,
    pub error_prepend_string: *mut ::core::ffi::c_char,
    pub auto_prepend_file: *mut ::core::ffi::c_char,
    pub auto_append_file: *mut ::core::ffi::c_char,
    pub input_encoding: *mut ::core::ffi::c_char,
    pub internal_encoding: *mut ::core::ffi::c_char,
    pub output_encoding: *mut ::core::ffi::c_char,
    pub arg_separator: arg_separators,
    pub variables_order: *mut ::core::ffi::c_char,
    pub rfc1867_protected_variables: HashTable,
    pub connection_status: ::core::ffi::c_short,
    pub ignore_user_abort: bool,
    pub header_is_being_sent: ::core::ffi::c_uchar,
    pub tick_functions: zend_llist,
    pub http_globals: [zval; 6],
    pub expose_php: bool,
    pub register_argc_argv: bool,
    pub auto_globals_jit: bool,
    pub html_errors: bool,
    pub xmlrpc_errors: bool,
    pub docref_root: *mut ::core::ffi::c_char,
    pub docref_ext: *mut ::core::ffi::c_char,
    pub xmlrpc_error_number: zend_long,
    pub activated_auto_globals: [bool; 8],
    pub modules_activated: bool,
    pub file_uploads: bool,
    pub during_request_startup: bool,
    pub allow_url_fopen: bool,
    pub enable_post_data_reading: bool,
    pub report_zend_debug: bool,
    pub last_error_type: ::core::ffi::c_int,
    pub last_error_lineno: ::core::ffi::c_int,
    pub last_error_message: *mut zend_string,
    pub last_error_file: *mut zend_string,
    pub php_sys_temp_dir: *mut ::core::ffi::c_char,
    pub max_input_nesting_level: zend_long,
    pub max_input_vars: zend_long,
    pub user_ini_filename: *mut ::core::ffi::c_char,
    pub user_ini_cache_ttl: zend_long,
    pub request_order: *mut ::core::ffi::c_char,
    pub mail_log: *mut ::core::ffi::c_char,
    pub mail_cr_lf_mode: *mut zend_string,
    pub mail_x_header: bool,
    pub mail_mixed_lf_and_crlf: bool,
    pub in_error_log: bool,
    pub allow_url_include: bool,
    pub in_user_include: bool,
    pub have_called_openlog: bool,
    pub syslog_facility: zend_long,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_filter: zend_long,
    pub error_log_mode: zend_long,
}
pub type arg_separators = _arg_separators;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _arg_separators {
    pub output: *mut zend_string,
    pub input: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _spl_filesystem_object {
    pub oth: *mut ::core::ffi::c_void,
    pub oth_handler: *const spl_other_handler,
    pub path: *mut zend_string,
    pub orig_path: *mut zend_string,
    pub file_name: *mut zend_string,
    pub type_0: SPL_FS_OBJ_TYPE,
    pub flags: zend_long,
    pub file_class: *mut zend_class_entry,
    pub info_class: *mut zend_class_entry,
    pub u: C2RustUnnamed_15,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub dir: C2RustUnnamed_17,
    pub file: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub stream: *mut php_stream,
    pub context: *mut php_stream_context,
    pub zcontext: *mut zval,
    pub open_mode: *mut zend_string,
    pub current_zval: zval,
    pub current_line: *mut zend_string,
    pub max_line_len: size_t,
    pub current_line_num: zend_long,
    pub zresource: zval,
    pub func_getCurr: *mut zend_function,
    pub delimiter: ::core::ffi::c_char,
    pub enclosure: ::core::ffi::c_char,
    pub escape: ::core::ffi::c_int,
    pub is_escape_default: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub dirp: *mut php_stream,
    pub sub_path: *mut zend_string,
    pub index: ::core::ffi::c_int,
    pub func_rewind: *mut zend_function,
    pub func_next: *mut zend_function,
    pub func_valid: *mut zend_function,
    pub entry: php_stream_dirent,
}
pub type SPL_FS_OBJ_TYPE = ::core::ffi::c_uint;
pub const SPL_FS_FILE: SPL_FS_OBJ_TYPE = 2;
pub const SPL_FS_DIR: SPL_FS_OBJ_TYPE = 1;
pub const SPL_FS_INFO: SPL_FS_OBJ_TYPE = 0;
pub type spl_other_handler = _spl_other_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _spl_other_handler {
    pub dtor: spl_foreign_dtor_t,
    pub clone: spl_foreign_clone_t,
}
pub type spl_foreign_clone_t = Option<
    unsafe extern "C" fn(*mut spl_filesystem_object, *mut spl_filesystem_object) -> (),
>;
pub type spl_filesystem_object = _spl_filesystem_object;
pub type spl_foreign_dtor_t = Option<
    unsafe extern "C" fn(*mut spl_filesystem_object) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_fp {
    pub fp: *mut php_stream,
    pub ufp: *mut php_stream,
    pub manifest: *mut phar_entry_fp_info,
}
pub type phar_entry_fp_info = _phar_entry_fp_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_fp_info {
    pub fp_type: phar_fp_type,
    pub offset: zend_long,
}
pub type phar_fp_type = ::core::ffi::c_uint;
pub const PHAR_TMP: phar_fp_type = 3;
pub const PHAR_MOD: phar_fp_type = 2;
pub const PHAR_UFP: phar_fp_type = 1;
pub const PHAR_FP: phar_fp_type = 0;
pub type phar_entry_fp = _phar_entry_fp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_archive_data {
    pub fname: *mut ::core::ffi::c_char,
    pub fname_len: uint32_t,
    pub ext: *mut ::core::ffi::c_char,
    pub ext_len: uint32_t,
    pub alias: *mut ::core::ffi::c_char,
    pub alias_len: uint32_t,
    pub version: [::core::ffi::c_char; 12],
    pub halt_offset: size_t,
    pub manifest: HashTable,
    pub virtual_dirs: HashTable,
    pub mounted_dirs: HashTable,
    pub flags: uint32_t,
    pub min_timestamp: uint32_t,
    pub max_timestamp: uint32_t,
    pub fp: *mut php_stream,
    pub ufp: *mut php_stream,
    pub fp_refs: *mut HashTable,
    pub refcount: ::core::ffi::c_int,
    pub sig_flags: uint32_t,
    pub sig_len: uint32_t,
    pub signature: *mut ::core::ffi::c_char,
    pub metadata_tracker: phar_metadata_tracker,
    pub phar_pos: uint32_t,
    pub is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
impl _phar_archive_data {
    pub fn is_temporary_alias(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 0) & 1) as u32
    }
    pub fn set_is_temporary_alias(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 1) & 1) as u32
    }
    pub fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_writeable(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 2) & 1) as u32
    }
    pub fn set_is_writeable(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_brandnew(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 3) & 1) as u32
    }
    pub fn set_is_brandnew(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn donotflush(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 4) & 1) as u32
    }
    pub fn set_donotflush(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 5) & 1) as u32
    }
    pub fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 6) & 1) as u32
    }
    pub fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_data(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 7) & 1) as u32
    }
    pub fn set_is_data(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 8) & 1) as u32
    }
    pub fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
}
pub type phar_metadata_tracker = _phar_metadata_tracker;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_metadata_tracker {
    pub val: zval,
    pub str_0: *mut zend_string,
}
pub type phar_archive_data = _phar_archive_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phar_globals {
    pub phar_persist_map: HashTable,
    pub phar_fname_map: HashTable,
    pub cached_fp: *mut phar_entry_fp,
    pub phar_alias_map: HashTable,
    pub phar_SERVER_mung_list: ::core::ffi::c_int,
    pub cache_list: *mut ::core::ffi::c_char,
    pub readonly: bool,
    pub manifest_cached: bool,
    pub persist: bool,
    pub has_zlib: bool,
    pub has_bz2: bool,
    pub readonly_orig: bool,
    pub require_hash_orig: bool,
    pub intercepted: bool,
    pub request_init: bool,
    pub require_hash: bool,
    pub request_done: bool,
    pub request_ends: bool,
    pub orig_fopen: zif_handler,
    pub orig_file_get_contents: zif_handler,
    pub orig_is_file: zif_handler,
    pub orig_is_link: zif_handler,
    pub orig_is_dir: zif_handler,
    pub orig_opendir: zif_handler,
    pub orig_file_exists: zif_handler,
    pub orig_fileperms: zif_handler,
    pub orig_fileinode: zif_handler,
    pub orig_filesize: zif_handler,
    pub orig_fileowner: zif_handler,
    pub orig_filegroup: zif_handler,
    pub orig_fileatime: zif_handler,
    pub orig_filemtime: zif_handler,
    pub orig_filectime: zif_handler,
    pub orig_filetype: zif_handler,
    pub orig_is_writable: zif_handler,
    pub orig_is_readable: zif_handler,
    pub orig_is_executable: zif_handler,
    pub orig_lstat: zif_handler,
    pub orig_readfile: zif_handler,
    pub orig_stat: zif_handler,
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_len: uint32_t,
    pub cwd_init: bool,
    pub openssl_privatekey: *mut zend_string,
    pub last_phar_name: *mut ::core::ffi::c_char,
    pub last_phar_name_len: uint32_t,
    pub last_alias: *mut ::core::ffi::c_char,
    pub last_alias_len: uint32_t,
    pub last_phar: *mut phar_archive_data,
    pub mime_types: HashTable,
}
pub type zend_phar_globals = _zend_phar_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phar_archive_object {
    pub spl: spl_filesystem_object,
    pub archive: *mut phar_archive_data,
}
pub type phar_archive_object = _phar_archive_object;
pub type phar_entry_info = _phar_entry_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_info {
    pub uncompressed_filesize: uint32_t,
    pub timestamp: uint32_t,
    pub compressed_filesize: uint32_t,
    pub crc32: uint32_t,
    pub flags: uint32_t,
    pub old_flags: uint32_t,
    pub metadata_tracker: phar_metadata_tracker,
    pub filename: *mut zend_string,
    pub fp_type: phar_fp_type,
    pub offset_abs: zend_long,
    pub offset: zend_long,
    pub header_offset: zend_long,
    pub fp: *mut php_stream,
    pub cfp: *mut php_stream,
    pub fp_refcount: ::core::ffi::c_int,
    pub fileinfo_lock_count: ::core::ffi::c_uint,
    pub tmp: *mut ::core::ffi::c_char,
    pub phar: *mut phar_archive_data,
    pub link: *mut ::core::ffi::c_char,
    pub tar_type: ::core::ffi::c_char,
    pub manifest_pos: uint32_t,
    pub inode: ::core::ffi::c_ushort,
    pub is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
impl _phar_entry_info {
    pub fn is_crc_checked(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 0) & 1) as u32
    }
    pub fn set_is_crc_checked(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 1) & 1) as u32
    }
    pub fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_deleted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 2) & 1) as u32
    }
    pub fn set_is_deleted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 3) & 1) as u32
    }
    pub fn set_is_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_mounted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 4) & 1) as u32
    }
    pub fn set_is_mounted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_temp_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 5) & 1) as u32
    }
    pub fn set_is_temp_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 6) & 1) as u32
    }
    pub fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 7) & 1) as u32
    }
    pub fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 8) & 1) as u32
    }
    pub fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_data {
    pub phar: *mut phar_archive_data,
    pub fp: *mut php_stream,
    pub position: zend_off_t,
    pub zero: zend_off_t,
    pub internal_file: *mut phar_entry_info,
}
pub type phar_entry_data = _phar_entry_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MD5_CTX {
    pub lo: uint32_t,
    pub hi: uint32_t,
    pub a: uint32_t,
    pub b: uint32_t,
    pub c: uint32_t,
    pub d: uint32_t,
    pub buffer: [::core::ffi::c_uchar; 64],
    pub block: [uint32_t; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA1_CTX {
    pub state: [uint32_t; 5],
    pub count: [uint32_t; 2],
    pub buffer: [::core::ffi::c_uchar; 64],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA256_CTX {
    pub state: [uint32_t; 8],
    pub count: [uint32_t; 2],
    pub buffer: [::core::ffi::c_uchar; 64],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA512_CTX {
    pub state: [uint64_t; 8],
    pub count: [uint64_t; 2],
    pub buffer: [::core::ffi::c_uchar; 128],
}
pub type EVP_MD_CTX = evp_md_ctx_st;
pub type EVP_PKEY = evp_pkey_st;
pub type EVP_MD = evp_md_st;
pub type BIO = bio_st;
pub type pem_password_cb = unsafe extern "C" fn(
    *mut ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub const pcr_is_ok: phar_path_check_result = 1;
pub type phar_path_check_result = ::core::ffi::c_uint;
pub const pcr_err_empty_entry: phar_path_check_result = 8;
pub const pcr_err_illegal_char: phar_path_check_result = 7;
pub const pcr_err_star: phar_path_check_result = 6;
pub const pcr_err_back_slash: phar_path_check_result = 5;
pub const pcr_err_curr_dir: phar_path_check_result = 4;
pub const pcr_err_up_dir: phar_path_check_result = 3;
pub const pcr_err_double_slash: phar_path_check_result = 2;
pub const pcr_use_query: phar_path_check_result = 0;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SEEK_CUR: ::core::ffi::c_int = 1;
pub const SEEK_END: ::core::ffi::c_int = 2;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn zend_string_starts_with_cstr_ci(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && strncasecmp(
            &raw const (*str).val as *const ::core::ffi::c_char,
            prefix,
            prefix_length,
        ) == 0;
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            __zend_malloc(size)
        } else if 0 != 0 {
            if size <= 8 as size_t {
                _emalloc_8()
            } else if size <= 16 as size_t {
                _emalloc_16()
            } else if size <= 24 as size_t {
                _emalloc_24()
            } else if size <= 32 as size_t {
                _emalloc_32()
            } else if size <= 40 as size_t {
                _emalloc_40()
            } else if size <= 48 as size_t {
                _emalloc_48()
            } else if size <= 56 as size_t {
                _emalloc_56()
            } else if size <= 64 as size_t {
                _emalloc_64()
            } else if size <= 80 as size_t {
                _emalloc_80()
            } else if size <= 96 as size_t {
                _emalloc_96()
            } else if size <= 112 as size_t {
                _emalloc_112()
            } else if size <= 128 as size_t {
                _emalloc_128()
            } else if size <= 160 as size_t {
                _emalloc_160()
            } else if size <= 192 as size_t {
                _emalloc_192()
            } else if size <= 224 as size_t {
                _emalloc_224()
            } else if size <= 256 as size_t {
                _emalloc_256()
            } else if size <= 320 as size_t {
                _emalloc_320()
            } else if size <= 384 as size_t {
                _emalloc_384()
            } else if size <= 448 as size_t {
                _emalloc_448()
            } else if size <= 512 as size_t {
                _emalloc_512()
            } else if size <= 640 as size_t {
                _emalloc_640()
            } else if size <= 768 as size_t {
                _emalloc_768()
            } else if size <= 896 as size_t {
                _emalloc_896()
            } else if size <= 1024 as size_t {
                _emalloc_1024()
            } else if size <= 1280 as size_t {
                _emalloc_1280()
            } else if size <= 1536 as size_t {
                _emalloc_1536()
            } else if size <= 1792 as size_t {
                _emalloc_1792()
            } else if size <= 2048 as size_t {
                _emalloc_2048()
            } else if size <= 2560 as size_t {
                _emalloc_2560()
            } else if size <= 3072 as size_t {
                _emalloc_3072()
            } else if size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(size)
            } else {
                _emalloc_huge(size)
            }
        } else {
            _emalloc(size)
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
pub const DEFAULT_DIR_SEPARATOR: ::core::ffi::c_int = ':' as i32;
pub const PHAR_SIG_MD5: uint32_t = 1 as uint32_t;
pub const PHAR_SIG_SHA1: uint32_t = 2 as uint32_t;
pub const PHAR_SIG_SHA256: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const PHAR_SIG_SHA512: uint32_t = 4 as uint32_t;
pub const PHAR_SIG_OPENSSL: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHAR_SIG_OPENSSL_SHA256: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const PHAR_SIG_OPENSSL_SHA512: ::core::ffi::c_int = 0x12 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSION_MASK: ::core::ffi::c_int = 0xf000 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSED_GZ: uint32_t = 4096 as uint32_t;
pub const PHAR_ENT_COMPRESSED_BZ2: uint32_t = 8192 as uint32_t;
pub const PHAR_ENT_PERM_DEF_FILE: ::core::ffi::c_int = 0x1b6 as ::core::ffi::c_int;
pub const PHAR_ENT_PERM_DEF_DIR: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
pub const TAR_FILE: ::core::ffi::c_int = '0' as i32;
pub const TAR_DIR: ::core::ffi::c_int = '5' as i32;
#[inline]
unsafe extern "C" fn phar_get_entrypfp(
    mut entry: *const phar_entry_info,
) -> *mut php_stream {
    if (*entry).is_persistent() == 0 {
        return (*(*entry).phar).fp;
    }
    return (*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize)).fp;
}
#[inline]
unsafe extern "C" fn phar_get_pharfp(
    mut phar: *const phar_archive_data,
) -> *mut php_stream {
    if (*phar).is_persistent() == 0 {
        return (*phar).fp;
    }
    return (*phar_globals.cached_fp.offset((*phar).phar_pos as isize)).fp;
}
#[inline]
unsafe extern "C" fn phar_get_fp_type(
    mut entry: *const phar_entry_info,
) -> phar_fp_type {
    if (*entry).is_persistent() == 0 {
        return (*entry).fp_type;
    }
    return (*(*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize))
        .manifest
        .offset((*entry).manifest_pos as isize))
        .fp_type;
}
#[inline]
unsafe extern "C" fn phar_path_is_magic_phar_ex(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
) -> bool {
    if php_zend_type_core::value_is_positive(path_len)
        && *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        path = path.offset(1);
        path_len = path_len.wrapping_sub(1);
    }
    if path_len
        < (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
        || memcmp(
            path as *const ::core::ffi::c_void,
            b".phar\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) != 0 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if path_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
    {
        return true_0 != 0;
    }
    return *path
        .offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as isize,
        ) as ::core::ffi::c_int == '/' as i32
        || *path
            .offset(
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as isize,
            ) as ::core::ffi::c_int == '\\' as i32;
}
unsafe extern "C" fn phar_get_link_location(
    mut entry: *mut phar_entry_info,
) -> *mut ::core::ffi::c_char {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent((*entry).link.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if *(*entry).link.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
    {
        return _estrdup((*entry).link.offset(1 as ::core::ffi::c_int as isize));
    }
    p = strrchr(
        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        '/' as i32,
    );
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        let mut new_name: *mut zend_string = zend_string_init(
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            p.offset_from(&raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t,
            false_0 != 0,
        ) as *mut zend_string;
        zend_spprintf(
            &raw mut ret,
            0 as size_t,
            b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*new_name).val as *mut ::core::ffi::c_char,
            (*entry).link,
        );
        zend_string_release((*entry).filename as *mut zend_string);
        (*entry).filename = new_name;
        return ret;
    }
    return (*entry).link;
}
unsafe extern "C" fn phar_follow_one_link(
    mut entry: *mut phar_entry_info,
) -> *mut phar_entry_info {
    let mut link_entry: *mut phar_entry_info = ::core::ptr::null_mut::<
        phar_entry_info,
    >();
    let mut link: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    link = phar_get_link_location(entry);
    link_entry = zend_hash_str_find_ptr(
        &raw mut (*(*entry).phar).manifest,
        (*entry).link,
        strlen((*entry).link),
    ) as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_present(link_entry.is_null())
        || {
            link_entry = zend_hash_str_find_ptr(
                &raw mut (*(*entry).phar).manifest,
                link,
                strlen(link),
            ) as *mut phar_entry_info;
            php_zend_type_core::ptr_is_present(link_entry.is_null())
        }
    {
        if link != (*entry).link {
            _efree(link as *mut ::core::ffi::c_void);
        }
        return link_entry;
    }
    if link != (*entry).link {
        _efree(link as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null_mut::<phar_entry_info>();
}
#[no_mangle]
pub unsafe extern "C" fn phar_get_link_source(
    mut entry: *mut phar_entry_info,
) -> *mut phar_entry_info {
    let mut slow: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut fast: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if php_zend_type_core::ptr_is_absent((*entry).link.is_null()) {
        return entry;
    }
    fast = entry;
    slow = fast;
    loop {
        fast = phar_follow_one_link(fast);
        if php_zend_type_core::ptr_is_absent(fast.is_null()) || php_zend_type_core::ptr_is_absent((*fast).link.is_null()) {
            return fast;
        }
        fast = phar_follow_one_link(fast);
        if php_zend_type_core::ptr_is_absent(fast.is_null()) || php_zend_type_core::ptr_is_absent((*fast).link.is_null()) {
            return fast;
        }
        slow = phar_follow_one_link(slow);
        if slow == fast {
            return ::core::ptr::null_mut::<phar_entry_info>();
        }
    };
}
unsafe extern "C" fn phar_get_entrypufp(
    mut entry: *const phar_entry_info,
) -> *mut php_stream {
    if (*entry).is_persistent() == 0 {
        return (*(*entry).phar).ufp;
    }
    return (*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize)).ufp;
}
#[no_mangle]
pub unsafe extern "C" fn phar_get_efp(
    mut entry: *mut phar_entry_info,
    mut follow_links: ::core::ffi::c_int,
) -> *mut php_stream {
    if php_zend_type_core::value_is_nonzero(follow_links) && php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
        let mut link_entry: *mut phar_entry_info = phar_get_link_source(entry);
        if php_zend_type_core::ptr_is_present(link_entry.is_null()) && link_entry != entry {
            return phar_get_efp(link_entry, 1 as ::core::ffi::c_int);
        }
    }
    if phar_get_fp_type(entry) as ::core::ffi::c_uint
        == PHAR_FP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if phar_get_entrypfp(entry).is_null() {
            phar_open_archive_fp((*entry).phar);
        }
        return phar_get_entrypfp(entry);
    } else if phar_get_fp_type(entry) as ::core::ffi::c_uint
        == PHAR_UFP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return phar_get_entrypufp(entry)
    } else if (*entry).fp_type as ::core::ffi::c_uint
        == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return (*entry).fp
    } else {
        if php_zend_type_core::ptr_is_absent((*entry).fp.is_null()) {
            (*entry).fp = _php_stream_open_wrapper_ex(
                (*entry).tmp,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                0x10 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<*mut zend_string>(),
                ::core::ptr::null_mut::<php_stream_context>(),
            );
        }
        return (*entry).fp;
    };
}
unsafe extern "C" fn phar_get_fp_offset(
    mut entry: *const phar_entry_info,
) -> zend_off_t {
    if (*entry).is_persistent() == 0 {
        return (*entry).offset as zend_off_t;
    }
    if (*(*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize))
        .manifest
        .offset((*entry).manifest_pos as isize))
        .fp_type as ::core::ffi::c_uint
        == PHAR_FP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*(*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize))
            .manifest
            .offset((*entry).manifest_pos as isize))
            .offset == 0
        {
            (*(*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize))
                .manifest
                .offset((*entry).manifest_pos as isize))
                .offset = (*entry).offset;
        }
    }
    return (*(*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize))
        .manifest
        .offset((*entry).manifest_pos as isize))
        .offset as zend_off_t;
}
#[no_mangle]
pub unsafe extern "C" fn phar_seek_efp(
    mut entry: *mut phar_entry_info,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut position: zend_off_t,
    mut follow_links: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fp: *mut php_stream = phar_get_efp(entry, follow_links);
    let mut temp: zend_off_t = 0;
    let mut eoffset: zend_off_t = 0;
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero(follow_links) {
        let mut t: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
        t = phar_get_link_source(entry);
        if php_zend_type_core::ptr_is_present(t.is_null()) {
            entry = t;
        }
    }
    if (*entry).is_dir() != 0 {
        return 0 as ::core::ffi::c_int;
    }
    eoffset = phar_get_fp_offset(entry);
    match whence {
        SEEK_END => {
            temp = eoffset + (*entry).uncompressed_filesize as zend_off_t + offset;
        }
        SEEK_CUR => {
            temp = eoffset + position + offset;
        }
        SEEK_SET => {
            temp = eoffset + offset;
        }
        _ => {
            temp = 0 as zend_off_t;
        }
    }
    if temp > eoffset + (*entry).uncompressed_filesize as zend_off_t {
        return -(1 as ::core::ffi::c_int);
    }
    if temp < eoffset {
        return -(1 as ::core::ffi::c_int);
    }
    return _php_stream_seek(fp, temp, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn phar_mount_entry(
    mut phar: *mut phar_archive_data,
    mut filename: *mut ::core::ffi::c_char,
    mut filename_len: size_t,
    mut path: *mut ::core::ffi::c_char,
    mut path_len: size_t,
) -> zend_result {
    let mut entry: phar_entry_info = {
        let mut init = _phar_entry_info {
            is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
            c2rust_padding: [0; 4],
            uncompressed_filesize: 0 as uint32_t,
            timestamp: 0,
            compressed_filesize: 0,
            crc32: 0,
            flags: 0,
            old_flags: 0,
            metadata_tracker: _phar_metadata_tracker {
                val: _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                },
                str_0: ::core::ptr::null_mut::<zend_string>(),
            },
            filename: ::core::ptr::null_mut::<zend_string>(),
            fp_type: PHAR_FP,
            offset_abs: 0,
            offset: 0,
            header_offset: 0,
            fp: ::core::ptr::null_mut::<php_stream>(),
            cfp: ::core::ptr::null_mut::<php_stream>(),
            fp_refcount: 0,
            fileinfo_lock_count: 0,
            tmp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            phar: ::core::ptr::null_mut::<phar_archive_data>(),
            link: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            tar_type: 0,
            manifest_pos: 0,
            inode: 0,
        };
        init.set_is_crc_checked(0);
        init.set_is_modified(0);
        init.set_is_deleted(0);
        init.set_is_dir(0);
        init.set_is_mounted(0);
        init.set_is_temp_dir(0);
        init.set_is_tar(0);
        init.set_is_zip(0);
        init.set_is_persistent(0);
        init
    };
    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        },
    };
    let mut is_phar: ::core::ffi::c_int = 0;
    let mut err: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if phar_path_check(&raw mut path, &raw mut path_len, &raw mut err)
        as ::core::ffi::c_uint > pcr_is_ok as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return FAILURE;
    }
    if phar_path_is_magic_phar_ex(path, path_len) {
        return FAILURE;
    }
    is_phar = (filename_len > 7 as size_t
        && memcmp(
            filename as *const ::core::ffi::c_void,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            7 as size_t,
        ) == 0) as ::core::ffi::c_int;
    entry.phar = phar;
    if php_zend_type_core::value_is_nonzero(is_phar) {
        entry.tmp = _estrndup(filename, filename_len);
    } else {
        entry.tmp = expand_filepath(
            filename,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_absent(entry.tmp.is_null()) {
            entry.tmp = _estrndup(filename, filename_len);
        }
    }
    filename = entry.tmp;
    if php_zend_type_core::value_is_zero(is_phar) && php_check_open_basedir(filename) != 0 {
        _efree(entry.tmp as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    entry.set_is_mounted(1 as uint32_t as uint32_t);
    entry.set_is_crc_checked(1 as uint32_t as uint32_t);
    entry.fp_type = PHAR_TMP;
    if SUCCESS as ::core::ffi::c_int
        != _php_stream_stat_path(
            filename,
            0 as ::core::ffi::c_int,
            &raw mut ssb,
            ::core::ptr::null_mut::<php_stream_context>(),
        )
    {
        _efree(entry.tmp as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    entry.filename = zend_string_init(path, path_len, false_0 != 0) as *mut zend_string;
    if php_zend_type_core::flags_any_set(ssb.sb.st_mode, S_IFDIR as __mode_t) {
        entry.set_is_dir(1 as uint32_t as uint32_t);
        if zend_hash_add_ptr(
                &raw mut (*phar).mounted_dirs,
                entry.filename as *mut zend_string,
                entry.filename as *mut ::core::ffi::c_void,
            )
            .is_null()
        {
            _efree(entry.tmp as *mut ::core::ffi::c_void);
            zend_string_efree(entry.filename as *mut zend_string);
            return FAILURE;
        }
    } else {
        entry.set_is_dir(0 as uint32_t as uint32_t);
        entry.compressed_filesize = ssb.sb.st_size as uint32_t;
        entry.uncompressed_filesize = entry.compressed_filesize;
    }
    entry.flags = ssb.sb.st_mode as uint32_t;
    if !zend_hash_add_mem(
            &raw mut (*phar).manifest,
            entry.filename as *mut zend_string,
            &raw mut entry as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<phar_entry_info>() as size_t,
        )
        .is_null()
    {
        return SUCCESS;
    }
    _efree(entry.tmp as *mut ::core::ffi::c_void);
    zend_string_release_ex(entry.filename as *mut zend_string, false_0 != 0);
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn phar_find_in_include_path(
    mut filename: *mut zend_string,
    mut pphar: *mut *mut phar_archive_data,
) -> *mut zend_string {
    let mut try_len: size_t = 0;
    let mut current_block: u64;
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut test: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    if php_zend_type_core::ptr_is_present(pphar.is_null()) {
        *pphar = ::core::ptr::null_mut::<phar_archive_data>();
    } else {
        pphar = &raw mut phar;
    }
    if !zend_is_executing() || php_zend_type_core::ptr_is_absent(phar_globals.cwd.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut fname: *mut zend_string = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_absent(fname.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut is_file_a_phar_wrapper: bool = zend_string_starts_with_cstr_ci(
        fname,
        b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
    );
    let mut length_phar_protocol: size_t = strlen(
        b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(phar_globals.last_phar.is_null())
        && is_file_a_phar_wrapper as ::core::ffi::c_int != 0
        && (*fname).len.wrapping_sub(length_phar_protocol)
            >= phar_globals.last_phar_name_len as size_t
        && memcmp(
            (&raw mut (*fname).val as *mut ::core::ffi::c_char)
                .offset(length_phar_protocol as isize) as *const ::core::ffi::c_void,
            phar_globals.last_phar_name as *const ::core::ffi::c_void,
            phar_globals.last_phar_name_len as size_t,
        ) == 0
    {
        arch = _estrndup(
            phar_globals.last_phar_name,
            phar_globals.last_phar_name_len as size_t,
        );
        arch_len = phar_globals.last_phar_name_len as size_t;
        phar = phar_globals.last_phar;
        current_block = 877975556082354477;
    } else {
        if !is_file_a_phar_wrapper
            || SUCCESS as ::core::ffi::c_int
                != phar_split_fname(
                    &raw mut (*fname).val as *mut ::core::ffi::c_char,
                    (*fname).len,
                    &raw mut arch,
                    &raw mut arch_len,
                    &raw mut entry,
                    &raw mut entry_len,
                    1 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<zend_string>();
        }
        _efree(entry as *mut ::core::ffi::c_void);
        if *(&raw mut (*filename).val as *mut ::core::ffi::c_char) as ::core::ffi::c_int
            == '.' as i32
        {
            try_len = 0;
            if FAILURE as ::core::ffi::c_int
                == phar_get_archive(
                    &raw mut phar,
                    arch,
                    arch_len,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as size_t,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                ) as ::core::ffi::c_int
            {
                _efree(arch as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<zend_string>();
            }
            current_block = 877975556082354477;
        } else {
            current_block = 17184638872671510253;
        }
    }
    match current_block {
        877975556082354477 => {
            if php_zend_type_core::ptr_is_present(pphar.is_null()) {
                *pphar = phar;
            }
            try_len = (*filename).len;
            test = phar_fix_filepath(
                _estrndup(
                    &raw mut (*filename).val as *mut ::core::ffi::c_char,
                    (*filename).len,
                ),
                &raw mut try_len,
                1 as ::core::ffi::c_int,
            );
            if *test as ::core::ffi::c_int == '/' as i32 {
                if zend_hash_str_exists(
                    &raw mut (*phar).manifest,
                    test.offset(1 as ::core::ffi::c_int as isize),
                    try_len.wrapping_sub(1 as size_t),
                ) {
                    ret = zend_strpprintf(
                        0 as size_t,
                        b"phar://%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        arch,
                        test,
                    );
                    _efree(arch as *mut ::core::ffi::c_void);
                    _efree(test as *mut ::core::ffi::c_void);
                    return ret;
                }
            } else if zend_hash_str_exists(&raw mut (*phar).manifest, test, try_len) {
                ret = zend_strpprintf(
                    0 as size_t,
                    b"phar://%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                    arch,
                    test,
                );
                _efree(arch as *mut ::core::ffi::c_void);
                _efree(test as *mut ::core::ffi::c_void);
                return ret;
            }
            _efree(test as *mut ::core::ffi::c_void);
        }
        _ => {}
    }
    zend_spprintf(
        &raw mut path,
        ((MAXPATHLEN + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_add(strlen(core_globals.include_path)),
        b"phar://%s/%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
        arch,
        phar_globals.cwd,
        DEFAULT_DIR_SEPARATOR,
        core_globals.include_path,
    );
    _efree(arch as *mut ::core::ffi::c_void);
    ret = php_resolve_path(
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        (*filename).len,
        path,
    );
    _efree(path as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(ret.is_null())
        && zend_string_starts_with_cstr_ci(
            ret,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != 0
    {
        if SUCCESS as ::core::ffi::c_int
            != phar_split_fname(
                &raw mut (*ret).val as *mut ::core::ffi::c_char,
                (*ret).len,
                &raw mut arch,
                &raw mut arch_len,
                &raw mut entry,
                &raw mut entry_len,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
        {
            return ret;
        }
        *pphar = zend_hash_str_find_ptr(
            &raw mut phar_globals.phar_fname_map,
            arch,
            arch_len,
        ) as *mut phar_archive_data;
        if php_zend_type_core::ptr_is_absent((*pphar).is_null()) && phar_globals.manifest_cached as ::core::ffi::c_int != 0
        {
            *pphar = zend_hash_str_find_ptr(&raw mut cached_phars, arch, arch_len)
                as *mut phar_archive_data;
        }
        _efree(arch as *mut ::core::ffi::c_void);
        _efree(entry as *mut ::core::ffi::c_void);
    }
    return ret;
}
unsafe extern "C" fn phar_create_writeable_entry(
    mut phar: *mut phar_archive_data,
    mut entry: *mut phar_entry_info,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    if (*entry).fp_type as ::core::ffi::c_uint
        == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        _php_stream_truncate_set_size((*entry).fp, 0 as size_t);
        (*entry).old_flags = (*entry).flags;
        (*entry).set_is_modified(1 as uint32_t as uint32_t);
        (*phar).set_is_modified(1 as uint32_t as uint32_t);
        (*entry).uncompressed_filesize = 0 as uint32_t;
        (*entry).compressed_filesize = 0 as uint32_t;
        (*entry).crc32 = 0 as uint32_t;
        (*entry).flags = PHAR_ENT_PERM_DEF_FILE as uint32_t;
        (*entry).fp_type = PHAR_MOD;
        (*entry).offset = 0 as zend_long;
        return SUCCESS;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
        _efree((*entry).link as *mut ::core::ffi::c_void);
        (*entry).link = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*entry).tar_type = (if (*entry).is_tar() as ::core::ffi::c_int != 0 {
            TAR_FILE
        } else {
            '\0' as i32
        }) as ::core::ffi::c_char;
    }
    (*entry).fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent((*entry).fp.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar error: unable to create temporary file\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    (*entry).old_flags = (*entry).flags;
    (*entry).set_is_modified(1 as uint32_t as uint32_t);
    (*phar).set_is_modified(1 as uint32_t as uint32_t);
    (*entry).uncompressed_filesize = 0 as uint32_t;
    (*entry).compressed_filesize = 0 as uint32_t;
    (*entry).crc32 = 0 as uint32_t;
    (*entry).flags = PHAR_ENT_PERM_DEF_FILE as uint32_t;
    (*entry).fp_type = PHAR_MOD;
    (*entry).offset = 0 as zend_long;
    return SUCCESS;
}
unsafe extern "C" fn phar_separate_entry_fp(
    mut entry: *mut phar_entry_info,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut link: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if FAILURE as ::core::ffi::c_int
        == phar_open_entry_fp(entry, error, 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if (*entry).fp_type as ::core::ffi::c_uint
        == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return SUCCESS;
    }
    fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        zend_spprintf(
            error,
            0 as size_t,
            b"phar error: unable to create temporary file\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    phar_seek_efp(
        entry,
        0 as zend_off_t,
        SEEK_SET,
        0 as zend_off_t,
        1 as ::core::ffi::c_int,
    );
    link = phar_get_link_source(entry);
    if php_zend_type_core::ptr_is_absent(link.is_null()) {
        link = entry;
    }
    if SUCCESS as ::core::ffi::c_int
        != _php_stream_copy_to_stream_ex(
            phar_get_efp(link, 0 as ::core::ffi::c_int),
            fp,
            (*link).uncompressed_filesize as size_t,
            ::core::ptr::null_mut::<size_t>(),
        ) as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: cannot separate entry file \"%s\" contents in phar archive \"%s\" for write access\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                (*(*entry).phar).fname,
            );
        }
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
        _efree((*entry).link as *mut ::core::ffi::c_void);
        (*entry).link = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*entry).tar_type = (if (*entry).is_tar() as ::core::ffi::c_int != 0 {
            TAR_FILE
        } else {
            '\0' as i32
        }) as ::core::ffi::c_char;
    }
    (*entry).offset = 0 as zend_long;
    (*entry).fp = fp;
    (*entry).fp_type = PHAR_MOD;
    (*entry).set_is_modified(1 as uint32_t as uint32_t);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_get_entry_data(
    mut ret: *mut *mut phar_entry_data,
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut path: *mut ::core::ffi::c_char,
    mut path_len: size_t,
    mut mode: *const ::core::ffi::c_char,
    mut allow_dir: ::core::ffi::c_char,
    mut error: *mut *mut ::core::ffi::c_char,
    mut security: ::core::ffi::c_int,
) -> zend_result {
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut for_write: bool = *mode.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int != 'r' as i32
        || *mode.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '+' as i32;
    let mut for_append: bool = *mode.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int == 'a' as i32;
    let mut for_create: bool = *mode.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int != 'r' as i32;
    let mut for_trunc: bool = *mode.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int == 'w' as i32;
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return FAILURE;
    }
    *ret = ::core::ptr::null_mut::<phar_entry_data>();
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if FAILURE as ::core::ffi::c_int
        == phar_get_archive(
            &raw mut phar,
            fname,
            fname_len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            error,
        ) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if for_write as ::core::ffi::c_int != 0
        && phar_globals.readonly as ::core::ffi::c_int != 0 && (*phar).is_data() == 0
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: file \"%s\" in phar \"%s\" cannot be opened for writing, disabled by ini setting\0"
                    as *const u8 as *const ::core::ffi::c_char,
                path,
                fname,
            );
        }
        return FAILURE;
    }
    if php_zend_type_core::value_is_zero(path_len) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: file \"\" in phar \"%s\" must not be empty\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    loop {
        if php_zend_type_core::value_is_nonzero(allow_dir) {
            entry = phar_get_entry_info_dir(
                phar,
                path,
                path_len,
                allow_dir,
                if for_create as ::core::ffi::c_int != 0 && !phar_globals.readonly
                    && (*phar).is_data() == 0
                {
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
                } else {
                    error
                },
                security,
            );
            if php_zend_type_core::ptr_is_absent(entry.is_null()) {
                if for_create as ::core::ffi::c_int != 0
                    && (!phar_globals.readonly
                        || (*phar).is_data() as ::core::ffi::c_int != 0)
                {
                    return SUCCESS;
                }
                return FAILURE;
            }
        } else {
            entry = phar_get_entry_info(
                phar,
                path,
                path_len,
                if for_create as ::core::ffi::c_int != 0 && !phar_globals.readonly
                    && (*phar).is_data() == 0
                {
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
                } else {
                    error
                },
                security,
            );
            if php_zend_type_core::ptr_is_absent(entry.is_null()) {
                if for_create as ::core::ffi::c_int != 0
                    && (!phar_globals.readonly
                        || (*phar).is_data() as ::core::ffi::c_int != 0)
                {
                    return SUCCESS;
                }
                return FAILURE;
            }
        }
        if for_write as ::core::ffi::c_int != 0
            && (*phar).is_persistent() as ::core::ffi::c_int != 0
        {
            if !(FAILURE as ::core::ffi::c_int
                == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int)
            {
                continue;
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"phar error: file \"%s\" in phar \"%s\" cannot be opened for writing, could not make cached phar writeable\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    path,
                    fname,
                );
            }
            return FAILURE;
        } else {
            if (*entry).is_modified() as ::core::ffi::c_int != 0 && !for_write {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: file \"%s\" in phar \"%s\" cannot be opened for reading, writable file pointers are open\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        path,
                        fname,
                    );
                }
                return FAILURE;
            }
            if php_zend_type_core::value_is_nonzero((*entry).fp_refcount) && for_write as ::core::ffi::c_int != 0 {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: file \"%s\" in phar \"%s\" cannot be opened for writing, readable file pointers are open\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        path,
                        fname,
                    );
                }
                return FAILURE;
            }
            if (*entry).is_deleted() != 0 {
                if !for_create {
                    return FAILURE;
                }
                (*entry).set_is_deleted(0 as uint32_t as uint32_t);
            }
            if (*entry).is_dir() != 0 {
                *ret = (if 0 != 0 {
                    if ::core::mem::size_of::<phar_entry_data>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<phar_entry_data>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<phar_entry_data>() as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            ::core::mem::size_of::<phar_entry_data>() as size_t,
                        )
                    }
                } else {
                    _emalloc(::core::mem::size_of::<phar_entry_data>() as size_t)
                }) as *mut phar_entry_data;
                (**ret).position = 0 as zend_off_t;
                (**ret).fp = ::core::ptr::null_mut::<php_stream>();
                (**ret).phar = phar;
                (**ret).internal_file = entry;
                if (*phar).is_persistent() == 0 {
                    (*(*entry).phar).refcount += 1;
                    (*entry).fp_refcount += 1;
                }
                return SUCCESS;
            }
            if (*entry).fp_type as ::core::ffi::c_uint
                == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if for_trunc {
                    if FAILURE as ::core::ffi::c_int
                        == phar_create_writeable_entry(phar, entry, error)
                            as ::core::ffi::c_int
                    {
                        return FAILURE;
                    }
                } else if for_append {
                    phar_seek_efp(
                        entry,
                        0 as zend_off_t,
                        SEEK_END,
                        0 as zend_off_t,
                        0 as ::core::ffi::c_int,
                    );
                }
            } else if for_write {
                if php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
                    _efree((*entry).link as *mut ::core::ffi::c_void);
                    (*entry).link = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    (*entry).tar_type = (if (*entry).is_tar() as ::core::ffi::c_int != 0
                    {
                        TAR_FILE
                    } else {
                        '\0' as i32
                    }) as ::core::ffi::c_char;
                }
                if for_trunc {
                    if FAILURE as ::core::ffi::c_int
                        == phar_create_writeable_entry(phar, entry, error)
                            as ::core::ffi::c_int
                    {
                        return FAILURE;
                    }
                } else if FAILURE as ::core::ffi::c_int
                    == phar_separate_entry_fp(entry, error) as ::core::ffi::c_int
                {
                    return FAILURE
                }
            } else if FAILURE as ::core::ffi::c_int
                == phar_open_entry_fp(entry, error, 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_int
            {
                return FAILURE
            }
            *ret = (if 0 != 0 {
                if ::core::mem::size_of::<phar_entry_data>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<phar_entry_data>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<phar_entry_data>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<phar_entry_data>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<phar_entry_data>() as size_t)
            }) as *mut phar_entry_data;
            (**ret).position = 0 as zend_off_t;
            (**ret).phar = phar;
            (**ret).internal_file = entry;
            (**ret).fp = phar_get_efp(entry, 1 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
                let mut link: *mut phar_entry_info = phar_get_link_source(entry);
                if php_zend_type_core::ptr_is_absent(link.is_null()) {
                    _efree(*ret as *mut ::core::ffi::c_void);
                    return FAILURE;
                }
                (**ret).zero = phar_get_fp_offset(link);
            } else {
                (**ret).zero = phar_get_fp_offset(entry);
            }
            if (*phar).is_persistent() == 0 {
                (*entry).fp_refcount += 1;
                (*(*entry).phar).refcount += 1;
                if !(**ret).fp.is_null()
                    && ((**ret).fp == (*phar).fp || (**ret).fp == (*phar).ufp)
                {
                    phar_fp_addref(phar, (**ret).fp);
                }
            }
            return SUCCESS;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_get_or_create_entry_data(
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut path: *mut ::core::ffi::c_char,
    mut path_len: size_t,
    mut mode: *const ::core::ffi::c_char,
    mut allow_dir: ::core::ffi::c_char,
    mut error: *mut *mut ::core::ffi::c_char,
    mut security: ::core::ffi::c_int,
) -> *mut phar_entry_data {
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut etemp: phar_entry_info = _phar_entry_info {
        uncompressed_filesize: 0,
        timestamp: 0,
        compressed_filesize: 0,
        crc32: 0,
        flags: 0,
        old_flags: 0,
        metadata_tracker: _phar_metadata_tracker {
            val: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
            str_0: ::core::ptr::null_mut::<zend_string>(),
        },
        filename: ::core::ptr::null_mut::<zend_string>(),
        fp_type: PHAR_FP,
        offset_abs: 0,
        offset: 0,
        header_offset: 0,
        fp: ::core::ptr::null_mut::<php_stream>(),
        cfp: ::core::ptr::null_mut::<php_stream>(),
        fp_refcount: 0,
        fileinfo_lock_count: 0,
        tmp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        phar: ::core::ptr::null_mut::<phar_archive_data>(),
        link: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        tar_type: 0,
        manifest_pos: 0,
        inode: 0,
        is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
        c2rust_padding: [0; 4],
    };
    let mut ret: *mut phar_entry_data = ::core::ptr::null_mut::<phar_entry_data>();
    let mut pcr_error: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut is_dir: ::core::ffi::c_char = 0;
    is_dir = (if php_zend_type_core::value_is_nonzero(path_len)
        && *path.offset(path_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '/' as i32
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
    if FAILURE as ::core::ffi::c_int
        == phar_get_archive(
            &raw mut phar,
            fname,
            fname_len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            error,
        ) as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<phar_entry_data>();
    }
    if FAILURE as ::core::ffi::c_int
        == phar_get_entry_data(
            &raw mut ret,
            fname,
            fname_len,
            path,
            path_len,
            mode,
            allow_dir,
            error,
            security,
        ) as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<phar_entry_data>()
    } else if php_zend_type_core::ptr_is_present(ret.is_null()) {
        return ret
    }
    if phar_path_check(&raw mut path, &raw mut path_len, &raw mut pcr_error)
        as ::core::ffi::c_uint > pcr_is_ok as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar error: invalid path \"%s\" contains %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                path,
                pcr_error,
            );
        }
        return ::core::ptr::null_mut::<phar_entry_data>();
    }
    if (*phar).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: file \"%s\" in phar \"%s\" cannot be created, could not make cached phar writeable\0"
                    as *const u8 as *const ::core::ffi::c_char,
                path,
                fname,
            );
        }
        return ::core::ptr::null_mut::<phar_entry_data>();
    }
    ret = (if 0 != 0 {
        if ::core::mem::size_of::<phar_entry_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<phar_entry_data>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<phar_entry_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<phar_entry_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<phar_entry_data>() as size_t)
    }) as *mut phar_entry_data;
    memset(
        &raw mut etemp as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phar_entry_info>() as size_t,
    );
    etemp.fp_type = PHAR_MOD;
    etemp.fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(etemp.fp.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar error: unable to create temporary file\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        _efree(ret as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<phar_entry_data>();
    }
    etemp.fp_refcount = 1 as ::core::ffi::c_int;
    if allow_dir as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
        etemp.set_is_dir(1 as uint32_t as uint32_t);
        etemp.old_flags = PHAR_ENT_PERM_DEF_DIR as uint32_t;
        etemp.flags = etemp.old_flags;
    } else {
        etemp.old_flags = PHAR_ENT_PERM_DEF_FILE as uint32_t;
        etemp.flags = etemp.old_flags;
    }
    if is_dir as ::core::ffi::c_int != 0 && php_zend_type_core::value_is_nonzero(path_len) {
        path_len = path_len.wrapping_sub(1);
    }
    phar_add_virtual_dirs(phar, path, path_len);
    etemp.set_is_modified(1 as uint32_t as uint32_t);
    etemp.timestamp = time(::core::ptr::null_mut::<time_t>()) as uint32_t;
    etemp.set_is_crc_checked(1 as uint32_t as uint32_t);
    etemp.phar = phar;
    etemp.filename = zend_string_init(path, path_len, false_0 != 0) as *mut zend_string;
    etemp.set_is_zip((*phar).is_zip() as uint32_t);
    if (*phar).is_tar() != 0 {
        etemp.set_is_tar((*phar).is_tar() as uint32_t);
        etemp.tar_type = (if etemp.is_dir() as ::core::ffi::c_int != 0 {
            TAR_DIR
        } else {
            TAR_FILE
        }) as ::core::ffi::c_char;
    }
    entry = zend_hash_add_mem(
        &raw mut (*phar).manifest,
        etemp.filename as *mut zend_string,
        &raw mut etemp as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_entry_info>() as size_t,
    ) as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        _php_stream_free(etemp.fp, PHP_STREAM_FREE_CLOSE);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar error: unable to add new entry \"%s\" to phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*etemp.filename).val as *mut ::core::ffi::c_char,
                (*phar).fname,
            );
        }
        _efree(ret as *mut ::core::ffi::c_void);
        zend_string_efree(etemp.filename as *mut zend_string);
        return ::core::ptr::null_mut::<phar_entry_data>();
    }
    (*phar).refcount += 1;
    (*ret).phar = phar;
    (*ret).fp = (*entry).fp;
    (*ret).zero = 0 as zend_off_t;
    (*ret).position = (*ret).zero;
    (*ret).internal_file = entry;
    return ret;
}
#[inline]
unsafe extern "C" fn phar_set_pharfp(
    mut phar: *mut phar_archive_data,
    mut fp: *mut php_stream,
) {
    if (*phar).is_persistent() == 0 {
        (*phar).fp = fp;
        return;
    }
    let ref mut fresh0 = (*phar_globals.cached_fp.offset((*phar).phar_pos as isize)).fp;
    *fresh0 = fp;
}
#[no_mangle]
pub unsafe extern "C" fn phar_open_archive_fp(
    mut phar: *mut phar_archive_data,
) -> zend_result {
    if !phar_get_pharfp(phar).is_null() {
        return SUCCESS;
    }
    if php_check_open_basedir((*phar).fname) != 0 {
        return FAILURE;
    }
    phar_set_pharfp(
        phar,
        _php_stream_open_wrapper_ex(
            (*phar).fname,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
            0x2 as ::core::ffi::c_int | 0x10 as ::core::ffi::c_int
                | 0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<php_stream_context>(),
        ),
    );
    if phar_get_pharfp(phar).is_null() {
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_copy_entry_fp(
    mut source: *mut phar_entry_info,
    mut dest: *mut phar_entry_info,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut link: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if FAILURE as ::core::ffi::c_int
        == phar_open_entry_fp(source, error, 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*dest).link.is_null()) {
        _efree((*dest).link as *mut ::core::ffi::c_void);
        (*dest).link = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*dest).tar_type = (if (*dest).is_tar() as ::core::ffi::c_int != 0 {
            TAR_FILE
        } else {
            '\0' as i32
        }) as ::core::ffi::c_char;
    }
    (*dest).fp_type = PHAR_MOD;
    (*dest).offset = 0 as zend_long;
    (*dest).set_is_modified(1 as uint32_t as uint32_t);
    (*dest).fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent((*dest).fp.is_null()) {
        zend_spprintf(
            error,
            0 as size_t,
            b"phar error: unable to create temporary file\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    phar_seek_efp(
        source,
        0 as zend_off_t,
        SEEK_SET,
        0 as zend_off_t,
        1 as ::core::ffi::c_int,
    );
    link = phar_get_link_source(source);
    if php_zend_type_core::ptr_is_absent(link.is_null()) {
        link = source;
    }
    if SUCCESS as ::core::ffi::c_int
        != _php_stream_copy_to_stream_ex(
            phar_get_efp(link, 0 as ::core::ffi::c_int),
            (*dest).fp,
            (*link).uncompressed_filesize as size_t,
            ::core::ptr::null_mut::<size_t>(),
        ) as ::core::ffi::c_int
    {
        _php_stream_free((*dest).fp, PHP_STREAM_FREE_CLOSE);
        (*dest).fp_type = PHAR_FP;
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: unable to copy contents of file \"%s\" to \"%s\" in phar archive \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*source).filename).val as *mut ::core::ffi::c_char,
                &raw mut (*(*dest).filename).val as *mut ::core::ffi::c_char,
                (*(*source).phar).fname,
            );
        }
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn phar_set_entrypufp(
    mut entry: *const phar_entry_info,
    mut fp: *mut php_stream,
) {
    if (*(*entry).phar).is_persistent() == 0 {
        (*(*entry).phar).ufp = fp;
        return;
    }
    let ref mut fresh1 = (*phar_globals
        .cached_fp
        .offset((*(*entry).phar).phar_pos as isize))
        .ufp;
    *fresh1 = fp;
}
unsafe extern "C" fn phar_set_fp_type(
    mut entry: *mut phar_entry_info,
    mut type_0: phar_fp_type,
    mut offset: zend_off_t,
) {
    let mut data: *mut phar_entry_fp_info = ::core::ptr::null_mut::<
        phar_entry_fp_info,
    >();
    if (*entry).is_persistent() == 0 {
        (*entry).fp_type = type_0;
        (*entry).offset = offset as zend_long;
        return;
    }
    data = (*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize))
        .manifest
        .offset((*entry).manifest_pos as isize) as *mut phar_entry_fp_info;
    (*data).fp_type = type_0;
    (*data).offset = offset as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn phar_open_entry_fp(
    mut entry: *mut phar_entry_info,
    mut error: *mut *mut ::core::ffi::c_char,
    mut follow_links: ::core::ffi::c_int,
) -> zend_result {
    let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<
        php_stream_filter,
    >();
    let mut phar: *mut phar_archive_data = (*entry).phar;
    let mut filtername: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut loc: zend_off_t = 0;
    let mut ufp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut dummy: phar_entry_data = _phar_entry_data {
        phar: ::core::ptr::null_mut::<phar_archive_data>(),
        fp: ::core::ptr::null_mut::<php_stream>(),
        position: 0,
        zero: 0,
        internal_file: ::core::ptr::null_mut::<phar_entry_info>(),
    };
    if php_zend_type_core::value_is_nonzero(follow_links) && php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
        let mut link_entry: *mut phar_entry_info = phar_get_link_source(entry);
        if php_zend_type_core::ptr_is_present(link_entry.is_null()) && link_entry != entry {
            return phar_open_entry_fp(link_entry, error, 1 as ::core::ffi::c_int);
        }
    }
    if (*entry).is_modified() != 0 {
        return SUCCESS;
    }
    if (*entry).fp_type as ::core::ffi::c_uint
        == PHAR_TMP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_absent((*entry).fp.is_null()) {
            (*entry).fp = _php_stream_open_wrapper_ex(
                (*entry).tmp,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                0x10 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<*mut zend_string>(),
                ::core::ptr::null_mut::<php_stream_context>(),
            );
        }
        return SUCCESS;
    }
    if (*entry).fp_type as ::core::ffi::c_uint
        != PHAR_FP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return SUCCESS;
    }
    if phar_get_pharfp(phar).is_null() {
        if FAILURE as ::core::ffi::c_int
            == phar_open_archive_fp(phar) as ::core::ffi::c_int
        {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: Cannot open phar archive \"%s\" for reading\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*phar).fname,
            );
            return FAILURE;
        }
    }
    if php_zend_type_core::value_is_nonzero((*entry).old_flags)
        && php_zend_type_core::flags_are_clear((*entry).old_flags, PHAR_ENT_COMPRESSION_MASK as uint32_t)
        || php_zend_type_core::flags_are_clear((*entry).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t)
    {
        dummy.internal_file = entry;
        dummy.phar = phar;
        dummy.zero = (*entry).offset as zend_off_t;
        dummy.fp = phar_get_pharfp(phar);
        if FAILURE as ::core::ffi::c_int
            == phar_postprocess_file(
                &raw mut dummy,
                (*entry).crc32,
                error,
                1 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
        {
            return FAILURE;
        }
        return SUCCESS;
    }
    if phar_get_entrypufp(entry).is_null() {
        phar_set_entrypufp(entry, _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int));
        if phar_get_entrypufp(entry).is_null() {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: Cannot open temporary file for decompressing phar archive \"%s\" file \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*phar).fname,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    dummy.internal_file = entry;
    dummy.phar = phar;
    dummy.zero = (*entry).offset as zend_off_t;
    dummy.fp = phar_get_pharfp(phar);
    if FAILURE as ::core::ffi::c_int
        == phar_postprocess_file(
            &raw mut dummy,
            (*entry).crc32,
            error,
            1 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    ufp = phar_get_entrypufp(entry);
    filtername = phar_decompress_filter(entry, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(filtername.is_null()) {
        filter = php_stream_filter_create(
            filtername,
            ::core::ptr::null_mut::<zval>(),
            0 as uint8_t,
        );
    } else {
        filter = ::core::ptr::null_mut::<php_stream_filter>();
    }
    if php_zend_type_core::ptr_is_absent(filter.is_null()) {
        zend_spprintf(
            error,
            4096 as size_t,
            b"phar error: unable to read phar \"%s\" (cannot create %s filter while decompressing file \"%s\")\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*phar).fname,
            phar_decompress_filter(entry, 1 as ::core::ffi::c_int),
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        );
        return FAILURE;
    }
    _php_stream_seek(ufp, 0 as zend_off_t, 2 as ::core::ffi::c_int);
    loc = _php_stream_tell(ufp);
    _php_stream_filter_append(&raw mut (*ufp).writefilters, filter);
    _php_stream_seek(
        phar_get_entrypfp(entry),
        phar_get_fp_offset(entry),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_nonzero((*entry).uncompressed_filesize) {
        if SUCCESS as ::core::ffi::c_int
            != _php_stream_copy_to_stream_ex(
                phar_get_entrypfp(entry),
                ufp,
                (*entry).compressed_filesize as size_t,
                ::core::ptr::null_mut::<size_t>(),
            ) as ::core::ffi::c_int
        {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: internal corruption of phar \"%s\" (actual filesize mismatch on file \"%s\")\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*phar).fname,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            );
            php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
            return FAILURE;
        }
    }
    _php_stream_filter_flush(filter, 1 as ::core::ffi::c_int != 0);
    _php_stream_flush(ufp, 0 as ::core::ffi::c_int);
    php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
    if _php_stream_tell(ufp) - loc != (*entry).uncompressed_filesize as zend_off_t {
        zend_spprintf(
            error,
            4096 as size_t,
            b"phar error: internal corruption of phar \"%s\" (actual filesize mismatch on file \"%s\")\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*phar).fname,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        );
        return FAILURE;
    }
    (*entry).old_flags = (*entry).flags;
    phar_set_fp_type(entry, PHAR_UFP, loc);
    dummy.zero = (*entry).offset as zend_off_t;
    dummy.fp = ufp;
    if FAILURE as ::core::ffi::c_int
        == phar_postprocess_file(
            &raw mut dummy,
            (*entry).crc32,
            error,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_open_jit(
    mut phar: *mut phar_archive_data,
    mut entry: *mut phar_entry_info,
    mut error: *mut *mut ::core::ffi::c_char,
) -> *mut phar_entry_info {
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if FAILURE as ::core::ffi::c_int
        == phar_open_entry_fp(entry, error, 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<phar_entry_info>();
    }
    if -(1 as ::core::ffi::c_int)
        == phar_seek_efp(
            entry,
            0 as zend_off_t,
            SEEK_SET,
            0 as zend_off_t,
            1 as ::core::ffi::c_int,
        )
    {
        zend_spprintf(
            error,
            4096 as size_t,
            b"phar error: cannot seek to start of file \"%s\" in phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            (*phar).fname,
        );
        return ::core::ptr::null_mut::<phar_entry_info>();
    }
    return entry;
}
#[no_mangle]
pub unsafe extern "C" fn phar_free_alias(
    mut phar: *mut phar_archive_data,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
) -> zend_result {
    if php_zend_type_core::value_is_nonzero((*phar).refcount) || (*phar).is_persistent() as ::core::ffi::c_int != 0 {
        return FAILURE;
    }
    if zend_hash_str_del(
        &raw mut phar_globals.phar_fname_map,
        (*phar).fname,
        (*phar).fname_len as size_t,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return FAILURE;
    }
    phar_globals.last_phar = ::core::ptr::null_mut::<phar_archive_data>();
    phar_globals.last_alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
    phar_globals.last_phar_name = phar_globals.last_alias;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_get_archive(
    mut archive: *mut *mut phar_archive_data,
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut current_block: u64;
    let mut fd: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut fd_ptr: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    let mut my_realpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut save: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut save_len: size_t = 0;
    phar_request_initialize();
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    *archive = ::core::ptr::null_mut::<phar_archive_data>();
    if php_zend_type_core::ptr_is_present(phar_globals.last_phar.is_null())
        && fname_len == phar_globals.last_phar_name_len as size_t
        && memcmp(
            fname as *const ::core::ffi::c_void,
            phar_globals.last_phar_name as *const ::core::ffi::c_void,
            fname_len,
        ) == 0
    {
        *archive = phar_globals.last_phar;
        if php_zend_type_core::ptr_is_present(alias.is_null()) && php_zend_type_core::value_is_nonzero(alias_len) {
            if (*phar_globals.last_phar).is_temporary_alias() == 0
                && (alias_len != (*phar_globals.last_phar).alias_len as size_t
                    || memcmp(
                        (*phar_globals.last_phar).alias as *const ::core::ffi::c_void,
                        alias as *const ::core::ffi::c_void,
                        alias_len,
                    ) != 0)
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"alias \"%s\" is already used for archive \"%s\" cannot be overloaded with \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        alias,
                        (*phar_globals.last_phar).fname,
                        fname,
                    );
                }
                *archive = ::core::ptr::null_mut::<phar_archive_data>();
                return FAILURE;
            }
            if php_zend_type_core::value_is_nonzero((*phar_globals.last_phar).alias_len)
                && {
                    fd_ptr = zend_hash_str_find_ptr(
                        &raw mut phar_globals.phar_alias_map,
                        (*phar_globals.last_phar).alias,
                        (*phar_globals.last_phar).alias_len as size_t,
                    ) as *mut phar_archive_data;
                    php_zend_type_core::ptr_is_present(fd_ptr.is_null())
                }
            {
                zend_hash_str_del(
                    &raw mut phar_globals.phar_alias_map,
                    (*phar_globals.last_phar).alias,
                    (*phar_globals.last_phar).alias_len as size_t,
                );
            }
            zend_hash_str_add_ptr(
                &raw mut phar_globals.phar_alias_map,
                alias,
                alias_len,
                *archive as *mut ::core::ffi::c_void,
            );
            phar_globals.last_alias = alias;
            phar_globals.last_alias_len = alias_len as uint32_t;
        }
        return SUCCESS;
    }
    if php_zend_type_core::ptr_is_present(alias.is_null()) && php_zend_type_core::value_is_nonzero(alias_len) && php_zend_type_core::ptr_is_present(phar_globals.last_phar.is_null())
        && alias_len == phar_globals.last_alias_len as size_t
        && memcmp(
            alias as *const ::core::ffi::c_void,
            phar_globals.last_alias as *const ::core::ffi::c_void,
            alias_len,
        ) == 0
    {
        fd = phar_globals.last_phar;
        fd_ptr = fd;
    } else {
        if php_zend_type_core::ptr_is_present(alias.is_null()) && php_zend_type_core::value_is_nonzero(alias_len) {
            fd_ptr = zend_hash_str_find_ptr(
                &raw mut phar_globals.phar_alias_map,
                alias,
                alias_len,
            ) as *mut phar_archive_data;
            if php_zend_type_core::ptr_is_present(fd_ptr.is_null()) {
                current_block = 9476521898188432260;
            } else if phar_globals.manifest_cached as ::core::ffi::c_int != 0
                && {
                    fd_ptr = zend_hash_str_find_ptr(
                        &raw mut cached_alias,
                        alias,
                        alias_len,
                    ) as *mut phar_archive_data;
                    php_zend_type_core::ptr_is_present(fd_ptr.is_null())
                }
            {
                current_block = 9476521898188432260;
            } else {
                current_block = 14072441030219150333;
            }
        } else {
            current_block = 14072441030219150333;
        }
        match current_block {
            9476521898188432260 => {}
            _ => {
                my_realpath = ::core::ptr::null_mut::<::core::ffi::c_char>();
                save = fname;
                save_len = fname_len;
                if php_zend_type_core::ptr_is_present(fname.is_null()) && php_zend_type_core::value_is_nonzero(fname_len) {
                    's_485: {
                        fd_ptr = zend_hash_str_find_ptr(
                            &raw mut phar_globals.phar_fname_map,
                            fname,
                            fname_len,
                        ) as *mut phar_archive_data;
                        if php_zend_type_core::ptr_is_present(fd_ptr.is_null()) {
                            *archive = fd_ptr;
                            fd = fd_ptr;
                            if php_zend_type_core::ptr_is_present(alias.is_null()) && php_zend_type_core::value_is_nonzero(alias_len) {
                                if (*fd).is_temporary_alias() == 0
                                    && (alias_len != (*fd).alias_len as size_t
                                        || memcmp(
                                            (*fd).alias as *const ::core::ffi::c_void,
                                            alias as *const ::core::ffi::c_void,
                                            alias_len,
                                        ) != 0)
                                {
                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                        zend_spprintf(
                                            error,
                                            0 as size_t,
                                            b"alias \"%s\" is already used for archive \"%s\" cannot be overloaded with \"%s\"\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            alias,
                                            (*fd_ptr).fname,
                                            fname,
                                        );
                                    }
                                    return FAILURE;
                                }
                                if php_zend_type_core::value_is_nonzero((*fd).alias_len)
                                    && {
                                        fd_ptr = zend_hash_str_find_ptr(
                                            &raw mut phar_globals.phar_alias_map,
                                            (*fd).alias,
                                            (*fd).alias_len as size_t,
                                        ) as *mut phar_archive_data;
                                        php_zend_type_core::ptr_is_present(fd_ptr.is_null())
                                    }
                                {
                                    zend_hash_str_del(
                                        &raw mut phar_globals.phar_alias_map,
                                        (*fd).alias,
                                        (*fd).alias_len as size_t,
                                    );
                                }
                                zend_hash_str_add_ptr(
                                    &raw mut phar_globals.phar_alias_map,
                                    alias,
                                    alias_len,
                                    fd as *mut ::core::ffi::c_void,
                                );
                            }
                            phar_globals.last_phar = fd;
                            phar_globals.last_phar_name = (*fd).fname;
                            phar_globals.last_phar_name_len = (*fd).fname_len;
                            phar_globals.last_alias = (*fd).alias;
                            phar_globals.last_alias_len = (*fd).alias_len;
                            return SUCCESS;
                        }
                        if phar_globals.manifest_cached as ::core::ffi::c_int != 0
                            && {
                                fd_ptr = zend_hash_str_find_ptr(
                                    &raw mut cached_phars,
                                    fname,
                                    fname_len,
                                ) as *mut phar_archive_data;
                                php_zend_type_core::ptr_is_present(fd_ptr.is_null())
                            }
                        {
                            *archive = fd_ptr;
                            fd = fd_ptr;
                            if (*fd).is_temporary_alias() == 0 && php_zend_type_core::ptr_is_present(alias.is_null())
                                && php_zend_type_core::value_is_nonzero(alias_len)
                            {
                                if alias_len != (*fd).alias_len as size_t
                                    || memcmp(
                                        (*fd).alias as *const ::core::ffi::c_void,
                                        alias as *const ::core::ffi::c_void,
                                        alias_len,
                                    ) != 0
                                {
                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                        zend_spprintf(
                                            error,
                                            0 as size_t,
                                            b"alias \"%s\" is already used for archive \"%s\" cannot be overloaded with \"%s\"\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            alias,
                                            (*fd_ptr).fname,
                                            fname,
                                        );
                                    }
                                    return FAILURE;
                                }
                            }
                            phar_globals.last_phar = fd;
                            phar_globals.last_phar_name = (*fd).fname;
                            phar_globals.last_phar_name_len = (*fd).fname_len;
                            phar_globals.last_alias = (*fd).alias;
                            phar_globals.last_alias_len = (*fd).alias_len;
                            return SUCCESS;
                        }
                        fd_ptr = zend_hash_str_find_ptr(
                            &raw mut phar_globals.phar_alias_map,
                            save,
                            save_len,
                        ) as *mut phar_archive_data;
                        if php_zend_type_core::ptr_is_present(fd_ptr.is_null()) {
                            *archive = fd_ptr;
                            fd = *archive;
                            phar_globals.last_phar = fd;
                            phar_globals.last_phar_name = (*fd).fname;
                            phar_globals.last_phar_name_len = (*fd).fname_len;
                            phar_globals.last_alias = (*fd).alias;
                            phar_globals.last_alias_len = (*fd).alias_len;
                            return SUCCESS;
                        }
                        if phar_globals.manifest_cached as ::core::ffi::c_int != 0
                            && {
                                fd_ptr = zend_hash_str_find_ptr(
                                    &raw mut cached_alias,
                                    save,
                                    save_len,
                                ) as *mut phar_archive_data;
                                php_zend_type_core::ptr_is_present(fd_ptr.is_null())
                            }
                        {
                            *archive = fd_ptr;
                            fd = *archive;
                            phar_globals.last_phar = fd;
                            phar_globals.last_phar_name = (*fd).fname;
                            phar_globals.last_phar_name_len = (*fd).fname_len;
                            phar_globals.last_alias = (*fd).alias;
                            phar_globals.last_alias_len = (*fd).alias_len;
                            return SUCCESS;
                        }
                        my_realpath = expand_filepath(fname, my_realpath);
                        if php_zend_type_core::ptr_is_present(my_realpath.is_null()) {
                            fname_len = strlen(my_realpath);
                            fname = my_realpath;
                        } else {
                            return FAILURE
                        }
                        fd_ptr = zend_hash_str_find_ptr(
                            &raw mut phar_globals.phar_fname_map,
                            fname,
                            fname_len,
                        ) as *mut phar_archive_data;
                        if php_zend_type_core::ptr_is_absent(fd_ptr.is_null()) {
                            if !(phar_globals.manifest_cached as ::core::ffi::c_int != 0
                                && {
                                    fd_ptr = zend_hash_str_find_ptr(
                                        &raw mut cached_phars,
                                        fname,
                                        fname_len,
                                    ) as *mut phar_archive_data;
                                    php_zend_type_core::ptr_is_present(fd_ptr.is_null())
                                })
                            {
                                _efree(my_realpath as *mut ::core::ffi::c_void);
                                break 's_485;
                            }
                        }
                        *archive = fd_ptr;
                        fd = fd_ptr;
                        if php_zend_type_core::ptr_is_present(alias.is_null()) && php_zend_type_core::value_is_nonzero(alias_len) {
                            zend_hash_str_add_ptr(
                                &raw mut phar_globals.phar_alias_map,
                                alias,
                                alias_len,
                                fd as *mut ::core::ffi::c_void,
                            );
                        }
                        _efree(my_realpath as *mut ::core::ffi::c_void);
                        phar_globals.last_phar = fd;
                        phar_globals.last_phar_name = (*fd).fname;
                        phar_globals.last_phar_name_len = (*fd).fname_len;
                        phar_globals.last_alias = (*fd).alias;
                        phar_globals.last_alias_len = (*fd).alias_len;
                        return SUCCESS;
                    }
                }
                return FAILURE;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(fname.is_null())
        && (fname_len != (*fd_ptr).fname_len as size_t
            || strncmp(fname, (*fd_ptr).fname, fname_len) != 0)
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"alias \"%s\" is already used for archive \"%s\" cannot be overloaded with \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                alias,
                (*fd_ptr).fname,
                fname,
            );
        }
        if SUCCESS as ::core::ffi::c_int
            == phar_free_alias(fd_ptr, alias, alias_len) as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                _efree(*error as *mut ::core::ffi::c_void);
                *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        }
        return FAILURE;
    }
    *archive = fd_ptr;
    fd = fd_ptr;
    phar_globals.last_phar = fd;
    phar_globals.last_phar_name = (*fd).fname;
    phar_globals.last_phar_name_len = (*fd).fname_len;
    phar_globals.last_alias = alias;
    phar_globals.last_alias_len = alias_len as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_compress_filter(
    mut entry: *mut phar_entry_info,
    mut return_unknown: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    match (*entry).flags & PHAR_ENT_COMPRESSION_MASK as uint32_t {
        4096 => {
            return b"zlib.deflate\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        8192 => {
            return b"bzip2.compress\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        _ => {
            return (if php_zend_type_core::value_is_nonzero(return_unknown) {
                b"unknown\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                ::core::ptr::null::<::core::ffi::c_char>()
            }) as *mut ::core::ffi::c_char;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_decompress_filter(
    mut entry: *mut phar_entry_info,
    mut return_unknown: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut flags: uint32_t = 0;
    if (*entry).is_modified() != 0 {
        flags = (*entry).old_flags;
    } else {
        flags = (*entry).flags;
    }
    match flags & PHAR_ENT_COMPRESSION_MASK as uint32_t {
        4096 => {
            return b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        8192 => {
            return b"bzip2.decompress\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        _ => {
            return (if php_zend_type_core::value_is_nonzero(return_unknown) {
                b"unknown\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                ::core::ptr::null::<::core::ffi::c_char>()
            }) as *mut ::core::ffi::c_char;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_get_entry_info(
    mut phar: *mut phar_archive_data,
    mut path: *mut ::core::ffi::c_char,
    mut path_len: size_t,
    mut error: *mut *mut ::core::ffi::c_char,
    mut security: ::core::ffi::c_int,
) -> *mut phar_entry_info {
    return phar_get_entry_info_dir(
        phar,
        path,
        path_len,
        0 as ::core::ffi::c_char,
        error,
        security,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phar_get_entry_info_dir(
    mut phar: *mut phar_archive_data,
    mut path: *mut ::core::ffi::c_char,
    mut path_len: size_t,
    mut dir: ::core::ffi::c_char,
    mut error: *mut *mut ::core::ffi::c_char,
    mut security: ::core::ffi::c_int,
) -> *mut phar_entry_info {
    let mut pcr_error: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut is_dir: ::core::ffi::c_int = 0;
    is_dir = if php_zend_type_core::value_is_nonzero(path_len)
        && *path.offset(path_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '/' as i32
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::value_is_nonzero(security)
        && phar_path_is_magic_phar_ex(path, path_len) as ::core::ffi::c_int != 0
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: cannot directly access magic \".phar\" directory or files within it\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return ::core::ptr::null_mut::<phar_entry_info>();
    }
    if php_zend_type_core::value_is_zero(path_len) && php_zend_type_core::value_is_zero(dir) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: invalid path \"%s\" must not be empty\0" as *const u8
                    as *const ::core::ffi::c_char,
                path,
            );
        }
        return ::core::ptr::null_mut::<phar_entry_info>();
    }
    if phar_path_check(&raw mut path, &raw mut path_len, &raw mut pcr_error)
        as ::core::ffi::c_uint > pcr_is_ok as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                4096 as size_t,
                b"phar error: invalid path \"%s\" contains %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                path,
                pcr_error,
            );
        }
        return ::core::ptr::null_mut::<phar_entry_info>();
    }
    if !(php_zend_type_core::flags_are_clear((*phar).manifest.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t))
    {
        return ::core::ptr::null_mut::<phar_entry_info>();
    }
    if php_zend_type_core::value_is_nonzero(is_dir) {
        if path_len <= 1 as size_t {
            return ::core::ptr::null_mut::<phar_entry_info>();
        }
        path_len = path_len.wrapping_sub(1);
    }
    entry = zend_hash_str_find_ptr(&raw mut (*phar).manifest, path, path_len)
        as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        if (*entry).is_deleted() != 0 {
            return ::core::ptr::null_mut::<phar_entry_info>();
        }
        if (*entry).is_dir() as ::core::ffi::c_int != 0 && php_zend_type_core::value_is_zero(dir) {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"phar error: path \"%s\" is a directory\0" as *const u8
                        as *const ::core::ffi::c_char,
                    path,
                );
            }
            return ::core::ptr::null_mut::<phar_entry_info>();
        }
        if (*entry).is_dir() == 0 && dir as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"phar error: path \"%s\" exists and is a not a directory\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    path,
                );
            }
            return ::core::ptr::null_mut::<phar_entry_info>();
        }
        return entry;
    }
    if php_zend_type_core::value_is_nonzero(dir) {
        if zend_hash_str_exists(&raw mut (*phar).virtual_dirs, path, path_len) {
            entry = _ecalloc(
                1 as size_t,
                ::core::mem::size_of::<phar_entry_info>() as size_t,
            ) as *mut phar_entry_info;
            let mut rhs = {
                (*entry).set_is_dir(1 as uint32_t as uint32_t);
                (*entry).is_dir()
            } as uint32_t;
            (*entry).set_is_temp_dir(rhs);
            (*entry).filename = zend_string_init(path, path_len, false_0 != 0)
                as *mut zend_string;
            (*entry).phar = phar;
            return entry;
        }
    }
    if php_zend_type_core::flags_are_clear((*phar).mounted_dirs.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) && zend_hash_num_elements(&raw mut (*phar).mounted_dirs) != 0
    {
        let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = &raw mut (*phar).mounted_dirs;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                str_key = (*_p).key as *mut zend_string;
                if !((*str_key).len >= path_len
                    || strncmp(
                        &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                        path,
                        (*str_key).len,
                    ) != 0)
                {
                    let mut test: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut mount_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut test_len: size_t = 0;
                    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
                        sb: stat {
                            st_dev: 0,
                            st_ino: 0,
                            st_nlink: 0,
                            st_mode: 0,
                            st_uid: 0,
                            st_gid: 0,
                            __pad0: 0,
                            st_rdev: 0,
                            st_size: 0,
                            st_blksize: 0,
                            st_blocks: 0,
                            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
                            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
                            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
                            __glibc_reserved: [0; 3],
                        },
                    };
                    entry = zend_hash_find_ptr(
                        &raw mut (*phar).manifest,
                        str_key as *mut zend_string,
                    ) as *mut phar_entry_info;
                    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar internal error: mounted path \"%s\" could not be retrieved from manifest\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                            );
                        }
                        return ::core::ptr::null_mut::<phar_entry_info>();
                    }
                    if php_zend_type_core::ptr_is_absent((*entry).tmp.is_null()) || (*entry).is_mounted() == 0 {
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar internal error: mounted path \"%s\" is not properly initialized as a mounted path\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                            );
                        }
                        return ::core::ptr::null_mut::<phar_entry_info>();
                    }
                    test_len = zend_spprintf(
                        &raw mut test,
                        MAXPATHLEN as size_t,
                        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*entry).tmp,
                        path.offset((*str_key).len as isize),
                    );
                    if SUCCESS as ::core::ffi::c_int
                        != _php_stream_stat_path(
                            test,
                            0 as ::core::ffi::c_int,
                            &raw mut ssb,
                            ::core::ptr::null_mut::<php_stream_context>(),
                        )
                    {
                        _efree(test as *mut ::core::ffi::c_void);
                        return ::core::ptr::null_mut::<phar_entry_info>();
                    }
                    if php_zend_type_core::flags_any_set(ssb.sb.st_mode, S_IFDIR as __mode_t) && php_zend_type_core::value_is_zero(dir) {
                        _efree(test as *mut ::core::ffi::c_void);
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: path \"%s\" is a directory\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                path,
                            );
                        }
                        return ::core::ptr::null_mut::<phar_entry_info>();
                    }
                    if php_zend_type_core::flags_are_clear(ssb.sb.st_mode, S_IFDIR as __mode_t)
                        && dir as ::core::ffi::c_int != 0
                    {
                        _efree(test as *mut ::core::ffi::c_void);
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: path \"%s\" exists and is a not a directory\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                path,
                            );
                        }
                        return ::core::ptr::null_mut::<phar_entry_info>();
                    }
                    mount_path = _estrndup(path, path_len);
                    if SUCCESS as ::core::ffi::c_int
                        != phar_mount_entry(phar, test, test_len, mount_path, path_len)
                            as ::core::ffi::c_int
                    {
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: path \"%s\" exists as file \"%s\" and could not be mounted\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                path,
                                test,
                            );
                        }
                        _efree(mount_path as *mut ::core::ffi::c_void);
                        _efree(test as *mut ::core::ffi::c_void);
                        return ::core::ptr::null_mut::<phar_entry_info>();
                    }
                    _efree(mount_path as *mut ::core::ffi::c_void);
                    entry = zend_hash_str_find_ptr(
                        &raw mut (*phar).manifest,
                        path,
                        path_len,
                    ) as *mut phar_entry_info;
                    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                4096 as size_t,
                                b"phar error: path \"%s\" exists as file \"%s\" and could not be retrieved after being mounted\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                path,
                                test,
                            );
                        }
                        _efree(test as *mut ::core::ffi::c_void);
                        return ::core::ptr::null_mut::<phar_entry_info>();
                    }
                    _efree(test as *mut ::core::ffi::c_void);
                    return entry;
                }
            }
            _p = _p.offset(1);
        }
    }
    return ::core::ptr::null_mut::<phar_entry_info>();
}
static mut hexChars: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789ABCDEF\0")
};
unsafe extern "C" fn phar_hex_str(
    mut digest: *const ::core::ffi::c_char,
    mut digest_len: size_t,
    mut signature: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut pos: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut len: size_t = 0 as size_t;
    *signature = (if phar_globals.persist as ::core::ffi::c_int != 0 {
        _safe_malloc(digest_len, 2 as size_t, 1 as size_t)
    } else {
        _safe_emalloc(digest_len, 2 as size_t, 1 as size_t)
    }) as *mut ::core::ffi::c_char;
    while len < digest_len {
        pos += 1;
        *(*signature).offset(pos as isize) = hexChars[(*(digest
            as *const ::core::ffi::c_uchar)
            .offset(len as isize) as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
            as usize];
        pos += 1;
        *(*signature).offset(pos as isize) = hexChars[(*(digest
            as *const ::core::ffi::c_uchar)
            .offset(len as isize) as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
            as usize];
        len = len.wrapping_add(1);
    }
    pos += 1;
    *(*signature).offset(pos as isize) = '\0' as i32 as ::core::ffi::c_char;
    return pos;
}
#[no_mangle]
pub unsafe extern "C" fn phar_verify_signature(
    mut fp: *mut php_stream,
    mut end_of_phar: size_t,
    mut sig_type: uint32_t,
    mut sig: *mut ::core::ffi::c_char,
    mut sig_len: size_t,
    mut fname: *mut ::core::ffi::c_char,
    mut signature: *mut *mut ::core::ffi::c_char,
    mut signature_len: *mut size_t,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut read_size: size_t = 0;
    let mut len: size_t = 0;
    let mut read_len: zend_off_t = 0;
    let mut buf: [::core::ffi::c_uchar; 1024] = [0; 1024];
    _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
    if sig_type != PHAR_SIG_OPENSSL as uint32_t
        && sig_type != PHAR_SIG_OPENSSL_SHA256 as uint32_t
        && sig_type != PHAR_SIG_OPENSSL_SHA512 as uint32_t
    {
        let mut ssb: php_stream_statbuf = _php_stream_statbuf {
            sb: stat {
                st_dev: 0,
                st_ino: 0,
                st_nlink: 0,
                st_mode: 0,
                st_uid: 0,
                st_gid: 0,
                __pad0: 0,
                st_rdev: 0,
                st_size: 0,
                st_blksize: 0,
                st_blocks: 0,
                st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
                __glibc_reserved: [0; 3],
            },
        };
        let mut pfile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut has_pubkey: bool = false;
        zend_spprintf(
            &raw mut pfile,
            0 as size_t,
            b"%s.pubkey\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
        has_pubkey = _php_stream_stat_path(
            pfile,
            2 as ::core::ffi::c_int,
            &raw mut ssb,
            ::core::ptr::null_mut::<php_stream_context>(),
        ) == 0 as ::core::ffi::c_int;
        _efree(pfile as *mut ::core::ffi::c_void);
        if has_pubkey {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"openssl public key found, but the signature does not use openssl\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return FAILURE;
        }
    }
    match sig_type {
        18 | 17 | 16 => 's_346: {
            let mut current_block_80: u64;
            let mut in_0: *mut BIO = ::core::ptr::null_mut::<BIO>();
            let mut key: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
            let mut mdtype: *const EVP_MD = ::core::ptr::null::<EVP_MD>();
            let mut md_ctx: *mut EVP_MD_CTX = ::core::ptr::null_mut::<EVP_MD_CTX>();
            if sig_type == PHAR_SIG_OPENSSL_SHA512 as uint32_t {
                mdtype = EVP_sha512();
            } else if sig_type == PHAR_SIG_OPENSSL_SHA256 as uint32_t {
                mdtype = EVP_sha256();
            } else {
                mdtype = EVP_sha1();
            }
            let mut pubkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut pfile_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut pfp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
            zend_spprintf(
                &raw mut pfile_0,
                0 as size_t,
                b"%s.pubkey\0" as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
            pfp = _php_stream_open_wrapper_ex(
                pfile_0,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<*mut zend_string>(),
                ::core::ptr::null_mut::<php_stream_context>(),
            );
            _efree(pfile_0 as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_absent(pfp.is_null())
                || {
                    pubkey = _php_stream_copy_to_mem(
                        pfp,
                        -(1 as ::core::ffi::c_int) as size_t,
                        0 as ::core::ffi::c_int != 0,
                    );
                    php_zend_type_core::ptr_is_absent(pubkey.is_null())
                } || php_zend_type_core::value_is_zero((*pubkey).len)
            {
                if php_zend_type_core::ptr_is_present(pfp.is_null()) {
                    _php_stream_free(pfp, PHP_STREAM_FREE_CLOSE);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"openssl public key could not be read\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            _php_stream_free(pfp, PHP_STREAM_FREE_CLOSE);
            in_0 = BIO_new_mem_buf(
                &raw mut (*pubkey).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*pubkey).len as ::core::ffi::c_int,
            );
            if php_zend_type_core::ptr_is_absent(in_0.is_null()) {
                zend_string_release_ex(
                    pubkey as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"openssl signature could not be processed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            key = PEM_read_bio_PUBKEY(
                in_0,
                ::core::ptr::null_mut::<*mut EVP_PKEY>(),
                None,
                NULL_0,
            );
            BIO_free(in_0);
            zend_string_release_ex(
                pubkey as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"openssl signature could not be processed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            md_ctx = EVP_MD_CTX_new();
            if php_zend_type_core::ptr_is_absent(md_ctx.is_null()) || EVP_DigestInit(md_ctx, mdtype) == 0 {
                if php_zend_type_core::ptr_is_present(md_ctx.is_null()) {
                    EVP_MD_CTX_free(md_ctx);
                }
                EVP_PKEY_free(key);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"openssl signature could not be verified\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            read_len = end_of_phar as zend_off_t;
            if read_len as size_t
                > ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as usize
            {
                read_size = ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>()
                    as usize as size_t;
            } else {
                read_size = read_len as size_t;
            }
            _php_stream_seek(fp, 0 as zend_off_t, 0 as ::core::ffi::c_int);
            loop {
                if !(php_zend_type_core::value_is_nonzero(read_size)
                    && {
                        len = _php_stream_read(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_uchar
                                as *mut ::core::ffi::c_char,
                            read_size,
                        ) as size_t;
                        php_zend_type_core::value_is_positive(len)
                    })
                {
                    current_block_80 = 3546145585875536353;
                    break;
                }
                if (EVP_DigestUpdate(
                    md_ctx,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    len,
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    current_block_80 = 8426462035193502515;
                    break;
                }
                read_len -= len as zend_off_t;
                if (read_len as size_t) < read_size {
                    read_size = read_len as size_t;
                }
            }
            match current_block_80 {
                3546145585875536353 => {
                    if !(EVP_VerifyFinal(
                        md_ctx,
                        sig as *mut ::core::ffi::c_uchar,
                        sig_len as ::core::ffi::c_uint,
                        key,
                    ) != 1 as ::core::ffi::c_int)
                    {
                        EVP_PKEY_free(key);
                        EVP_MD_CTX_free(md_ctx);
                        *signature_len = phar_hex_str(
                            sig as *const ::core::ffi::c_char,
                            sig_len,
                            signature,
                        ) as size_t;
                        break 's_346;
                    }
                }
                _ => {}
            }
            EVP_PKEY_free(key);
            EVP_MD_CTX_free(md_ctx);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"broken openssl signature\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return FAILURE;
        }
        4 => {
            let mut digest: [::core::ffi::c_uchar; 64] = [0; 64];
            let mut context: PHP_SHA512_CTX = PHP_SHA512_CTX {
                state: [0; 8],
                count: [0; 2],
                buffer: [0; 128],
            };
            if sig_len < ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as usize {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            PHP_SHA512InitArgs(&raw mut context, ::core::ptr::null_mut::<HashTable>());
            read_len = end_of_phar as zend_off_t;
            if read_len as size_t
                > ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as usize
            {
                read_size = ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>()
                    as usize as size_t;
            } else {
                read_size = read_len as size_t;
            }
            loop {
                len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    read_size,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(len)) {
                    break;
                }
                PHP_SHA512Update(
                    &raw mut context,
                    &raw mut buf as *mut ::core::ffi::c_uchar,
                    len,
                );
                read_len -= len as zend_off_t;
                if (read_len as size_t) < read_size {
                    read_size = read_len as size_t;
                }
            }
            PHP_SHA512Final(
                &raw mut digest as *mut ::core::ffi::c_uchar,
                &raw mut context,
            );
            if memcmp(
                &raw mut digest as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                sig as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as size_t,
            ) != 0
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            *signature_len = phar_hex_str(
                &raw mut digest as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as size_t,
                signature,
            ) as size_t;
        }
        3 => {
            let mut digest_0: [::core::ffi::c_uchar; 32] = [0; 32];
            let mut context_0: PHP_SHA256_CTX = PHP_SHA256_CTX {
                state: [0; 8],
                count: [0; 2],
                buffer: [0; 64],
            };
            if sig_len < ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as usize {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            PHP_SHA256InitArgs(&raw mut context_0, ::core::ptr::null_mut::<HashTable>());
            read_len = end_of_phar as zend_off_t;
            if read_len as size_t
                > ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as usize
            {
                read_size = ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>()
                    as usize as size_t;
            } else {
                read_size = read_len as size_t;
            }
            loop {
                len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    read_size,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(len)) {
                    break;
                }
                PHP_SHA256Update(
                    &raw mut context_0,
                    &raw mut buf as *mut ::core::ffi::c_uchar,
                    len,
                );
                read_len -= len as zend_off_t;
                if (read_len as size_t) < read_size {
                    read_size = read_len as size_t;
                }
            }
            PHP_SHA256Final(
                &raw mut digest_0 as *mut ::core::ffi::c_uchar,
                &raw mut context_0,
            );
            if memcmp(
                &raw mut digest_0 as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                sig as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as size_t,
            ) != 0
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            *signature_len = phar_hex_str(
                &raw mut digest_0 as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as size_t,
                signature,
            ) as size_t;
        }
        2 => {
            let mut digest_1: [::core::ffi::c_uchar; 20] = [0; 20];
            let mut context_1: PHP_SHA1_CTX = PHP_SHA1_CTX {
                state: [0; 5],
                count: [0; 2],
                buffer: [0; 64],
            };
            if sig_len < ::core::mem::size_of::<[::core::ffi::c_uchar; 20]>() as usize {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            PHP_SHA1InitArgs(&raw mut context_1, ::core::ptr::null_mut::<HashTable>());
            read_len = end_of_phar as zend_off_t;
            if read_len as size_t
                > ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as usize
            {
                read_size = ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>()
                    as usize as size_t;
            } else {
                read_size = read_len as size_t;
            }
            loop {
                len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    read_size,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(len)) {
                    break;
                }
                PHP_SHA1Update(
                    &raw mut context_1,
                    &raw mut buf as *mut ::core::ffi::c_uchar,
                    len,
                );
                read_len -= len as zend_off_t;
                if (read_len as size_t) < read_size {
                    read_size = read_len as size_t;
                }
            }
            PHP_SHA1Final(
                &raw mut digest_1 as *mut ::core::ffi::c_uchar,
                &raw mut context_1,
            );
            if memcmp(
                &raw mut digest_1 as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                sig as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 20]>() as size_t,
            ) != 0
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            *signature_len = phar_hex_str(
                &raw mut digest_1 as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 20]>() as size_t,
                signature,
            ) as size_t;
        }
        1 => {
            let mut digest_2: [::core::ffi::c_uchar; 16] = [0; 16];
            let mut context_2: PHP_MD5_CTX = PHP_MD5_CTX {
                lo: 0,
                hi: 0,
                a: 0,
                b: 0,
                c: 0,
                d: 0,
                buffer: [0; 64],
                block: [0; 16],
            };
            if sig_len < ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as usize {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            PHP_MD5InitArgs(&raw mut context_2, ::core::ptr::null_mut::<HashTable>());
            read_len = end_of_phar as zend_off_t;
            if read_len as size_t
                > ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as usize
            {
                read_size = ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>()
                    as usize as size_t;
            } else {
                read_size = read_len as size_t;
            }
            loop {
                len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    read_size,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(len)) {
                    break;
                }
                PHP_MD5Update(
                    &raw mut context_2,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    len,
                );
                read_len -= len as zend_off_t;
                if (read_len as size_t) < read_size {
                    read_size = read_len as size_t;
                }
            }
            PHP_MD5Final(
                &raw mut digest_2 as *mut ::core::ffi::c_uchar,
                &raw mut context_2,
            );
            if memcmp(
                &raw mut digest_2 as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                sig as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
            ) != 0
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"broken signature\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            *signature_len = phar_hex_str(
                &raw mut digest_2 as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
                signature,
            ) as size_t;
        }
        _ => {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"broken or unsupported signature\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return FAILURE;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_create_signature(
    mut phar: *mut phar_archive_data,
    mut fp: *mut php_stream,
    mut signature: *mut *mut ::core::ffi::c_char,
    mut signature_length: *mut size_t,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut buf: [::core::ffi::c_uchar; 1024] = [0; 1024];
    let mut sig_len: size_t = 0;
    _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
    if php_zend_type_core::ptr_is_present((*phar).signature.is_null()) {
        _efree((*phar).signature as *mut ::core::ffi::c_void);
        (*phar).signature = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut current_block_102: u64;
    match (*phar).sig_flags {
        4 => {
            let mut digest: [::core::ffi::c_uchar; 64] = [0; 64];
            let mut context: PHP_SHA512_CTX = PHP_SHA512_CTX {
                state: [0; 8],
                count: [0; 2],
                buffer: [0; 128],
            };
            PHP_SHA512InitArgs(&raw mut context, ::core::ptr::null_mut::<HashTable>());
            loop {
                sig_len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as size_t,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(sig_len)) {
                    break;
                }
                PHP_SHA512Update(
                    &raw mut context,
                    &raw mut buf as *mut ::core::ffi::c_uchar,
                    sig_len,
                );
            }
            PHP_SHA512Final(
                &raw mut digest as *mut ::core::ffi::c_uchar,
                &raw mut context,
            );
            *signature = _estrndup(
                &raw mut digest as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
                64 as size_t,
            );
            *signature_length = 64 as size_t;
            current_block_102 = 8062065914618164218;
        }
        3 => {
            current_block_102 = 12800627514080957624;
        }
        18 | 17 | 16 => {
            let mut sigbuf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
                ::core::ffi::c_uchar,
            >();
            let mut siglen: ::core::ffi::c_uint = 0;
            let mut in_0: *mut BIO = ::core::ptr::null_mut::<BIO>();
            let mut key: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
            let mut md_ctx: *mut EVP_MD_CTX = ::core::ptr::null_mut::<EVP_MD_CTX>();
            let mut mdtype: *const EVP_MD = ::core::ptr::null::<EVP_MD>();
            if (*phar).sig_flags == PHAR_SIG_OPENSSL_SHA512 as uint32_t {
                mdtype = EVP_sha512();
            } else if (*phar).sig_flags == PHAR_SIG_OPENSSL_SHA256 as uint32_t {
                mdtype = EVP_sha256();
            } else {
                mdtype = EVP_sha1();
            }
            in_0 = if php_zend_type_core::ptr_is_present(phar_globals.openssl_privatekey.is_null()) {
                BIO_new_mem_buf(
                    &raw mut (*phar_globals.openssl_privatekey).val
                        as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                    (*phar_globals.openssl_privatekey).len as ::core::ffi::c_int,
                )
            } else {
                ::core::ptr::null_mut::<BIO>()
            };
            if php_zend_type_core::ptr_is_absent(in_0.is_null()) {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to write to phar \"%s\" with requested openssl signature\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                return FAILURE;
            }
            key = PEM_read_bio_PrivateKey(
                in_0,
                ::core::ptr::null_mut::<*mut EVP_PKEY>(),
                None,
                b"\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
            );
            BIO_free(in_0);
            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to process private key\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                return FAILURE;
            }
            md_ctx = EVP_MD_CTX_new();
            if php_zend_type_core::ptr_is_absent(md_ctx.is_null()) {
                EVP_PKEY_free(key);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to initialize openssl signature for phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                return FAILURE;
            }
            siglen = EVP_PKEY_get_size(key) as ::core::ffi::c_uint;
            sigbuf = (if 0 != 0 {
                if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 8 as ::core::ffi::c_uint
                {
                    _emalloc_8()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 16 as ::core::ffi::c_uint
                {
                    _emalloc_16()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 24 as ::core::ffi::c_uint
                {
                    _emalloc_24()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 32 as ::core::ffi::c_uint
                {
                    _emalloc_32()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 40 as ::core::ffi::c_uint
                {
                    _emalloc_40()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 48 as ::core::ffi::c_uint
                {
                    _emalloc_48()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 56 as ::core::ffi::c_uint
                {
                    _emalloc_56()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 64 as ::core::ffi::c_uint
                {
                    _emalloc_64()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 80 as ::core::ffi::c_uint
                {
                    _emalloc_80()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 96 as ::core::ffi::c_uint
                {
                    _emalloc_96()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 112 as ::core::ffi::c_uint
                {
                    _emalloc_112()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 128 as ::core::ffi::c_uint
                {
                    _emalloc_128()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 160 as ::core::ffi::c_uint
                {
                    _emalloc_160()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 192 as ::core::ffi::c_uint
                {
                    _emalloc_192()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 224 as ::core::ffi::c_uint
                {
                    _emalloc_224()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 256 as ::core::ffi::c_uint
                {
                    _emalloc_256()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 320 as ::core::ffi::c_uint
                {
                    _emalloc_320()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 384 as ::core::ffi::c_uint
                {
                    _emalloc_384()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 448 as ::core::ffi::c_uint
                {
                    _emalloc_448()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 512 as ::core::ffi::c_uint
                {
                    _emalloc_512()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 640 as ::core::ffi::c_uint
                {
                    _emalloc_640()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 768 as ::core::ffi::c_uint
                {
                    _emalloc_768()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 896 as ::core::ffi::c_uint
                {
                    _emalloc_896()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 1024 as ::core::ffi::c_uint
                {
                    _emalloc_1024()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 1280 as ::core::ffi::c_uint
                {
                    _emalloc_1280()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 1536 as ::core::ffi::c_uint
                {
                    _emalloc_1536()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 1792 as ::core::ffi::c_uint
                {
                    _emalloc_1792()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 2048 as ::core::ffi::c_uint
                {
                    _emalloc_2048()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 2560 as ::core::ffi::c_uint
                {
                    _emalloc_2560()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint)
                    <= 3072 as ::core::ffi::c_uint
                {
                    _emalloc_3072()
                } else if siglen.wrapping_add(1 as ::core::ffi::c_uint) as size_t
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        siglen.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
                    )
                } else {
                    _emalloc_huge(
                        siglen.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
                    )
                }
            } else {
                _emalloc(siglen.wrapping_add(1 as ::core::ffi::c_uint) as size_t)
            }) as *mut ::core::ffi::c_uchar;
            if EVP_DigestInit(md_ctx, mdtype) == 0 {
                EVP_PKEY_free(key);
                EVP_MD_CTX_free(md_ctx);
                _efree(sigbuf as *mut ::core::ffi::c_void);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to initialize openssl signature for phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                return FAILURE;
            }
            loop {
                sig_len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as size_t,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(sig_len)) {
                    break;
                }
                if EVP_DigestUpdate(
                    md_ctx,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    sig_len,
                ) == 0
                {
                    EVP_PKEY_free(key);
                    EVP_MD_CTX_free(md_ctx);
                    _efree(sigbuf as *mut ::core::ffi::c_void);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to update the openssl signature for phar \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*phar).fname,
                        );
                    }
                    return FAILURE;
                }
            }
            if EVP_SignFinal(md_ctx, sigbuf, &raw mut siglen, key) == 0 {
                EVP_PKEY_free(key);
                EVP_MD_CTX_free(md_ctx);
                _efree(sigbuf as *mut ::core::ffi::c_void);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to write phar \"%s\" with requested openssl signature\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
                return FAILURE;
            }
            *sigbuf.offset(siglen as isize) = '\0' as i32 as ::core::ffi::c_uchar;
            EVP_PKEY_free(key);
            EVP_MD_CTX_free(md_ctx);
            *signature = sigbuf as *mut ::core::ffi::c_char;
            *signature_length = siglen as size_t;
            current_block_102 = 8062065914618164218;
        }
        2 => {
            let mut digest_1: [::core::ffi::c_uchar; 20] = [0; 20];
            let mut context_1: PHP_SHA1_CTX = PHP_SHA1_CTX {
                state: [0; 5],
                count: [0; 2],
                buffer: [0; 64],
            };
            PHP_SHA1InitArgs(&raw mut context_1, ::core::ptr::null_mut::<HashTable>());
            loop {
                sig_len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as size_t,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(sig_len)) {
                    break;
                }
                PHP_SHA1Update(
                    &raw mut context_1,
                    &raw mut buf as *mut ::core::ffi::c_uchar,
                    sig_len,
                );
            }
            PHP_SHA1Final(
                &raw mut digest_1 as *mut ::core::ffi::c_uchar,
                &raw mut context_1,
            );
            *signature = _estrndup(
                &raw mut digest_1 as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_char,
                20 as size_t,
            );
            *signature_length = 20 as size_t;
            current_block_102 = 8062065914618164218;
        }
        1 => {
            let mut digest_2: [::core::ffi::c_uchar; 16] = [0; 16];
            let mut context_2: PHP_MD5_CTX = PHP_MD5_CTX {
                lo: 0,
                hi: 0,
                a: 0,
                b: 0,
                c: 0,
                d: 0,
                buffer: [0; 64],
                block: [0; 16],
            };
            PHP_MD5InitArgs(&raw mut context_2, ::core::ptr::null_mut::<HashTable>());
            loop {
                sig_len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as size_t,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(sig_len)) {
                    break;
                }
                PHP_MD5Update(
                    &raw mut context_2,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    sig_len,
                );
            }
            PHP_MD5Final(
                &raw mut digest_2 as *mut ::core::ffi::c_uchar,
                &raw mut context_2,
            );
            *signature = _estrndup(
                &raw mut digest_2 as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_char,
                16 as size_t,
            );
            *signature_length = 16 as size_t;
            current_block_102 = 8062065914618164218;
        }
        _ => {
            (*phar).sig_flags = PHAR_SIG_SHA256 as uint32_t;
            current_block_102 = 12800627514080957624;
        }
    }
    match current_block_102 {
        12800627514080957624 => {
            let mut digest_0: [::core::ffi::c_uchar; 32] = [0; 32];
            let mut context_0: PHP_SHA256_CTX = PHP_SHA256_CTX {
                state: [0; 8],
                count: [0; 2],
                buffer: [0; 64],
            };
            PHP_SHA256InitArgs(&raw mut context_0, ::core::ptr::null_mut::<HashTable>());
            loop {
                sig_len = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as size_t,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(sig_len)) {
                    break;
                }
                PHP_SHA256Update(
                    &raw mut context_0,
                    &raw mut buf as *mut ::core::ffi::c_uchar,
                    sig_len,
                );
            }
            PHP_SHA256Final(
                &raw mut digest_0 as *mut ::core::ffi::c_uchar,
                &raw mut context_0,
            );
            *signature = _estrndup(
                &raw mut digest_0 as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_char,
                32 as size_t,
            );
            *signature_length = 32 as size_t;
        }
        _ => {}
    }
    (*phar).sig_len = phar_hex_str(
        *signature as *const ::core::ffi::c_char,
        *signature_length,
        &raw mut (*phar).signature,
    ) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_add_virtual_dirs(
    mut phar: *mut phar_archive_data,
    mut filename: *mut ::core::ffi::c_char,
    mut filename_len: size_t,
) {
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: *mut zval = ::core::ptr::null_mut::<zval>();
    loop {
        s = zend_memrchr(
            filename as *const ::core::ffi::c_void,
            '/' as i32,
            filename_len,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(s.is_null()) {
            break;
        }
        filename_len = s.offset_from(filename) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::value_is_zero(filename_len) {
            break;
        }
        if php_zend_type_core::flags_any_set(zval_gc_flags((*phar).virtual_dirs.gc.u.type_info), GC_PERSISTENT as uint32_t)
        {
            str = zend_string_init_interned
                .expect(
                    "non-null function pointer",
                )(filename, filename_len, 1 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        } else {
            str = zend_string_init(filename, filename_len, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        }
        ret = zend_hash_add_empty_element(
            &raw mut (*phar).virtual_dirs,
            str as *mut zend_string,
        ) as *mut zval;
        zend_string_release(str as *mut zend_string);
        if php_zend_type_core::ptr_is_absent(ret.is_null()) {
            break;
        }
    };
}
unsafe extern "C" fn phar_update_cached_entry(
    mut data: *mut zval,
    mut argument: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut entry: *mut phar_entry_info = (*data).value.ptr as *mut phar_entry_info;
    (*entry).phar = argument as *mut phar_archive_data;
    if php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
        (*entry).link = _estrdup((*entry).link);
    }
    if php_zend_type_core::ptr_is_present((*entry).tmp.is_null()) {
        (*entry).tmp = _estrdup((*entry).tmp);
    }
    zend_string_addref((*entry).filename as *mut zend_string);
    (*entry).set_is_persistent(0 as uint32_t as uint32_t);
    phar_metadata_tracker_clone(&raw mut (*entry).metadata_tracker);
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn phar_manifest_copy_ctor(mut zv: *mut zval) {
    let mut info: *mut phar_entry_info = (if 0 != 0 {
        if ::core::mem::size_of::<phar_entry_info>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<phar_entry_info>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<phar_entry_info>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<phar_entry_info>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<phar_entry_info>() as size_t)
    }) as *mut phar_entry_info;
    memcpy(
        info as *mut ::core::ffi::c_void,
        (*zv).value.ptr,
        ::core::mem::size_of::<phar_entry_info>() as size_t,
    );
    (*zv).value.ptr = info as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn phar_copy_cached_phar(mut pphar: *mut *mut phar_archive_data) {
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut newmanifest: HashTable = _zend_array {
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
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut objphar: *mut phar_archive_object = ::core::ptr::null_mut::<
        phar_archive_object,
    >();
    phar = (if 0 != 0 {
        if ::core::mem::size_of::<phar_archive_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<phar_archive_data>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<phar_archive_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<phar_archive_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<phar_archive_data>() as size_t)
    }) as *mut phar_archive_data;
    *phar = **pphar;
    (*phar).set_is_persistent(0 as uint32_t as uint32_t);
    fname = (*phar).fname;
    (*phar).fname = _estrndup((*phar).fname, (*phar).fname_len as size_t);
    (*phar).ext = (*phar)
        .fname
        .offset((*phar).ext.offset_from(fname) as ::core::ffi::c_long as isize);
    if php_zend_type_core::ptr_is_present((*phar).alias.is_null()) {
        (*phar).alias = _estrndup((*phar).alias, (*phar).alias_len as size_t);
    }
    if php_zend_type_core::ptr_is_present((*phar).signature.is_null()) {
        (*phar).signature = _estrdup((*phar).signature);
    }
    phar_metadata_tracker_clone(&raw mut (*phar).metadata_tracker);
    _zend_hash_init(
        &raw mut newmanifest,
        ::core::mem::size_of::<phar_entry_info>() as uint32_t,
        Some(destroy_phar_manifest_entry as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_copy(
        &raw mut newmanifest,
        &raw mut (**pphar).manifest,
        Some(phar_manifest_copy_ctor as unsafe extern "C" fn(*mut zval) -> ()),
    );
    zend_hash_apply_with_argument(
        &raw mut newmanifest,
        Some(
            phar_update_cached_entry
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        phar as *mut ::core::ffi::c_void,
    );
    (*phar).manifest = newmanifest;
    _zend_hash_init(
        &raw mut (*phar).mounted_dirs,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut (*phar).virtual_dirs,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_copy(&raw mut (*phar).virtual_dirs, &raw mut (**pphar).virtual_dirs, None);
    *pphar = phar;
    let mut __ht: *const HashTable = &raw mut phar_globals.phar_persist_map;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            objphar = (*_z).value.ptr as *mut phar_archive_object;
            if (*(*objphar).archive).fname_len == (*phar).fname_len
                && memcmp(
                    (*(*objphar).archive).fname as *const ::core::ffi::c_void,
                    (*phar).fname as *const ::core::ffi::c_void,
                    (*phar).fname_len as size_t,
                ) == 0
            {
                (*objphar).archive = phar;
            }
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phar_copy_on_write(
    mut pphar: *mut *mut phar_archive_data,
) -> zend_result {
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pzv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newpphar: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    zv.value.ptr = *pphar as *mut ::core::ffi::c_void;
    zv.u1.type_info = IS_PTR as uint32_t;
    pzv = zend_hash_str_add(
        &raw mut phar_globals.phar_fname_map,
        (**pphar).fname,
        (**pphar).fname_len as size_t,
        &raw mut zv,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(pzv.is_null()) {
        return FAILURE;
    }
    phar_copy_cached_phar(&raw mut (*pzv).value.ptr as *mut *mut phar_archive_data);
    newpphar = (*pzv).value.ptr as *mut phar_archive_data;
    phar_globals.last_phar = ::core::ptr::null_mut::<phar_archive_data>();
    phar_globals.last_alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
    phar_globals.last_phar_name = phar_globals.last_alias;
    if php_zend_type_core::value_is_nonzero((*newpphar).alias_len)
        && zend_hash_str_add_ptr(
                &raw mut phar_globals.phar_alias_map,
                (*newpphar).alias,
                (*newpphar).alias_len as size_t,
                newpphar as *mut ::core::ffi::c_void,
            )
            .is_null()
    {
        zend_hash_str_del(
            &raw mut phar_globals.phar_fname_map,
            (**pphar).fname,
            (**pphar).fname_len as size_t,
        );
        return FAILURE;
    }
    *pphar = newpphar;
    return SUCCESS;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
