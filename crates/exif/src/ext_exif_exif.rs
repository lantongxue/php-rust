// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strnlen(__string: *const ::core::ffi::c_char, __maxlen: size_t) -> size_t;
    fn expf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    fn logf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    static mut module_registry: HashTable;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn display_ini_entries(module: *mut zend_module_entry);
    fn OnUpdateString(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_null_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    );
    fn add_assoc_double_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        d: ::core::ffi::c_double,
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
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_index_double(arg: *mut zval, index: zend_ulong, d: ::core::ffi::c_double);
    fn add_index_string(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
    );
    fn zend_try_assign_typed_ref_long(
        ref_0: *mut zend_reference,
        lval: zend_long,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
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
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_index_add(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn _try_convert_to_string(op: *mut zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn zend_multibyte_fetch_encoding(
        name: *const ::core::ffi::c_char,
    ) -> *const zend_encoding;
    fn zend_multibyte_encoding_converter(
        to: *mut *mut ::core::ffi::c_uchar,
        to_length: *mut size_t,
        from: *const ::core::ffi::c_uchar,
        from_length: size_t,
        encoding_to: *const zend_encoding,
        encoding_from: *const zend_encoding,
    ) -> size_t;
    fn zend_multibyte_parse_encoding_list(
        encoding_list: *const ::core::ffi::c_char,
        encoding_list_len: size_t,
        return_list: *mut *mut *const zend_encoding,
        return_size: *mut size_t,
        persistent: bool,
    ) -> zend_result;
    fn zend_fetch_resource2(
        res: *mut zend_resource,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_verror(
        docref: *const ::core::ffi::c_char,
        params: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        args: ::core::ffi::VaList,
    );
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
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
    fn _php_stream_getc(stream: *mut php_stream) -> ::core::ffi::c_int;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    static mut php_stream_stdio_ops: php_stream_ops;
    fn php_getimagetype(
        stream: *mut php_stream,
        input: *const ::core::ffi::c_char,
        filetype: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn php_image_type_to_mime_type(
        image_type: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn php_basename(
        s: *const ::core::ffi::c_char,
        len: size_t,
        suffix: *const ::core::ffi::c_char,
        sufflen: size_t,
    ) -> *mut zend_string;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type off_t = __off_t;
pub type ssize_t = isize;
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
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_encoding = _zend_encoding;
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
pub type zend_module_dep = _zend_module_dep;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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
// Hand-written bitfield accessors (round 527, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type zend_exif_globals = _zend_exif_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_exif_globals {
    pub encode_unicode: *mut ::core::ffi::c_char,
    pub decode_unicode_be: *mut ::core::ffi::c_char,
    pub decode_unicode_le: *mut ::core::ffi::c_char,
    pub encode_jis: *mut ::core::ffi::c_char,
    pub decode_jis_be: *mut ::core::ffi::c_char,
    pub decode_jis_le: *mut ::core::ffi::c_char,
    pub tag_table_cache: *mut HashTable,
}
pub const IMAGE_FILETYPE_UNKNOWN: image_filetype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct image_info_type {
    pub infile: *mut php_stream,
    pub FileName: *mut ::core::ffi::c_char,
    pub FileDateTime: time_t,
    pub FileSize: size_t,
    pub FileType: image_filetype,
    pub Height: ::core::ffi::c_int,
    pub Width: ::core::ffi::c_int,
    pub IsColor: ::core::ffi::c_int,
    pub make: *mut ::core::ffi::c_char,
    pub model: *mut ::core::ffi::c_char,
    pub ApertureFNumber: ::core::ffi::c_float,
    pub ExposureTime: ::core::ffi::c_float,
    pub FocalplaneUnits: ::core::ffi::c_double,
    pub CCDWidth: ::core::ffi::c_float,
    pub FocalplaneXRes: ::core::ffi::c_double,
    pub ExifImageWidth: size_t,
    pub FocalLength: ::core::ffi::c_float,
    pub Distance: ::core::ffi::c_float,
    pub motorola_intel: ::core::ffi::c_int,
    pub UserComment: *mut ::core::ffi::c_char,
    pub UserCommentLength: ::core::ffi::c_int,
    pub UserCommentEncoding: *mut ::core::ffi::c_char,
    pub encode_unicode: *mut ::core::ffi::c_char,
    pub decode_unicode_be: *mut ::core::ffi::c_char,
    pub decode_unicode_le: *mut ::core::ffi::c_char,
    pub encode_jis: *mut ::core::ffi::c_char,
    pub decode_jis_be: *mut ::core::ffi::c_char,
    pub decode_jis_le: *mut ::core::ffi::c_char,
    pub Copyright: *mut ::core::ffi::c_char,
    pub CopyrightPhotographer: *mut ::core::ffi::c_char,
    pub CopyrightEditor: *mut ::core::ffi::c_char,
    pub xp_fields: xp_field_list,
    pub Thumbnail: thumbnail_data,
    pub sections_found: ::core::ffi::c_int,
    pub info_list: [image_info_list; 14],
    pub read_thumbnail: ::core::ffi::c_int,
    pub read_all: ::core::ffi::c_int,
    pub ifd_nesting_level: ::core::ffi::c_int,
    pub ifd_count: ::core::ffi::c_int,
    pub num_errors: ::core::ffi::c_int,
    pub file: file_section_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct file_section_list {
    pub count: ::core::ffi::c_int,
    pub alloc_count: ::core::ffi::c_int,
    pub list: *mut file_section,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct file_section {
    pub type_0: ::core::ffi::c_int,
    pub size: size_t,
    pub data: *mut uchar,
}
pub type uchar = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct image_info_list {
    pub count: ::core::ffi::c_int,
    pub alloc_count: ::core::ffi::c_int,
    pub list: *mut image_info_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct image_info_data {
    pub tag: ::core::ffi::c_ushort,
    pub format: ::core::ffi::c_ushort,
    pub length: ::core::ffi::c_uint,
    pub dummy: ::core::ffi::c_uint,
    pub name: *mut ::core::ffi::c_char,
    pub value: image_info_value,
}
pub type image_info_value = _image_info_value;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _image_info_value {
    pub s: *mut ::core::ffi::c_char,
    pub u: ::core::ffi::c_uint,
    pub i: ::core::ffi::c_int,
    pub f: ::core::ffi::c_float,
    pub d: ::core::ffi::c_double,
    pub sr: signed_rational,
    pub ur: unsigned_rational,
    pub list: *mut _image_info_value,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct unsigned_rational {
    pub num: ::core::ffi::c_uint,
    pub den: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct signed_rational {
    pub num: ::core::ffi::c_int,
    pub den: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct thumbnail_data {
    pub filetype: image_filetype,
    pub width: size_t,
    pub height: size_t,
    pub size: size_t,
    pub offset: size_t,
    pub data: *mut ::core::ffi::c_char,
}
pub type image_filetype = ::core::ffi::c_uint;
pub const IMAGE_FILETYPE_FIXED_COUNT: image_filetype = 21;
pub const IMAGE_FILETYPE_HEIF: image_filetype = 20;
pub const IMAGE_FILETYPE_AVIF: image_filetype = 19;
pub const IMAGE_FILETYPE_WEBP: image_filetype = 18;
pub const IMAGE_FILETYPE_ICO: image_filetype = 17;
pub const IMAGE_FILETYPE_XBM: image_filetype = 16;
pub const IMAGE_FILETYPE_WBMP: image_filetype = 15;
pub const IMAGE_FILETYPE_IFF: image_filetype = 14;
pub const IMAGE_FILETYPE_SWC: image_filetype = 13;
pub const IMAGE_FILETYPE_JB2: image_filetype = 12;
pub const IMAGE_FILETYPE_JPX: image_filetype = 11;
pub const IMAGE_FILETYPE_JP2: image_filetype = 10;
pub const IMAGE_FILETYPE_JPC: image_filetype = 9;
pub const IMAGE_FILETYPE_TIFF_MM: image_filetype = 8;
pub const IMAGE_FILETYPE_TIFF_II: image_filetype = 7;
pub const IMAGE_FILETYPE_BMP: image_filetype = 6;
pub const IMAGE_FILETYPE_PSD: image_filetype = 5;
pub const IMAGE_FILETYPE_SWF: image_filetype = 4;
pub const IMAGE_FILETYPE_PNG: image_filetype = 3;
pub const IMAGE_FILETYPE_JPEG: image_filetype = 2;
pub const IMAGE_FILETYPE_GIF: image_filetype = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xp_field_list {
    pub count: ::core::ffi::c_int,
    pub list: *mut xp_field_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xp_field_type {
    pub value: *mut ::core::ffi::c_char,
    pub size: size_t,
    pub tag: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct jpeg_sof_info {
    pub bits_per_sample: ::core::ffi::c_int,
    pub width: size_t,
    pub height: size_t,
    pub num_components: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct isobmff_box_type {
    pub size: uint64_t,
    pub type_0: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct isobmff_item_pos_type {
    pub offset: uint32_t,
    pub size: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct exif_offset_info {
    pub offset_base: *mut ::core::ffi::c_char,
    pub valid_start: *mut ::core::ffi::c_char,
    pub valid_end: *mut ::core::ffi::c_char,
}
pub type tag_table_type = *const tag_info_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tag_info_type {
    pub Tag: ::core::ffi::c_ushort,
    pub Desc: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub i: uint64_t,
    pub f: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub i: uint32_t,
    pub f: ::core::ffi::c_float,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct maker_note_type {
    pub tag_table: tag_table_type,
    pub make: *mut ::core::ffi::c_char,
    pub id_string: *mut ::core::ffi::c_char,
    pub id_string_len: ::core::ffi::c_int,
    pub offset: ::core::ffi::c_int,
    pub byte_order: mn_byte_order_t,
    pub offset_mode: mn_offset_mode_t,
}
pub type mn_offset_mode_t = ::core::ffi::c_uint;
pub const MN_OFFSET_MAKER: mn_offset_mode_t = 1;
pub const MN_OFFSET_NORMAL: mn_offset_mode_t = 0;
pub type mn_byte_order_t = ::core::ffi::c_uint;
pub const MN_ORDER_NORMAL: mn_byte_order_t = 2;
pub const MN_ORDER_MOTOROLA: mn_byte_order_t = 1;
pub const MN_ORDER_INTEL: mn_byte_order_t = 0;
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const INT32_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const UINTPTR_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MODULE_DEP_OPTIONAL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_null(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
) {
    add_assoc_null_ex(arg, key, strlen(key));
}
#[inline(always)]
unsafe extern "C" fn add_assoc_double(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut d: ::core::ffi::c_double,
) {
    add_assoc_double_ex(arg, key, strlen(key), d);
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
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn ZVAL_FSTRINGL(
    mut z: *mut zval,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) -> bool {
    let mut str: *mut zend_string = zend_string_finit(s, l, false_0 != 0, true_0 != 0)
        as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut __z: *mut zval = z;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return false_0 != 0;
    }
    let mut __z_0: *mut zval = z;
    let mut __s_0: *mut zend_string = str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    return true_0 != 0;
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num)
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
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num)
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
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_safe_falloc(
        len,
        1 as size_t,
        0 as size_t,
        persistent,
        fallible,
    );
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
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
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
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
    zv = zend_hash_index_add(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_new_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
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
    zv = zend_hash_index_add_new(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const S_IFMT: ::core::ffi::c_int = __S_IFMT;
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
#[inline(always)]
unsafe extern "C" fn zend_strnlen(
    mut s: *const ::core::ffi::c_char,
    mut maxlen: size_t,
) -> size_t {
    return strnlen(s, maxlen);
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const MAX_IFD_NESTING_LEVEL: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAX_IFD_TAGS: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zm_info_exif(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"EXIF Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Supported EXIF Version\0" as *const u8 as *const ::core::ffi::c_char,
        b"0220\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Supported filetypes\0" as *const u8 as *const ::core::ffi::c_char,
        b"JPEG, TIFF\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_hash_str_exists(
        &raw mut module_registry,
        b"mbstring\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Multibyte decoding support using mbstring\0" as *const u8
                as *const ::core::ffi::c_char,
            b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Multibyte decoding support using mbstring\0" as *const u8
                as *const ::core::ffi::c_char,
            b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Extended EXIF tag formats\0" as *const u8 as *const ::core::ffi::c_char,
        b"Canon, Casio, Fujifilm, Nikon, Olympus, Samsung, Panasonic, DJI, Sony, Pentax, Minolta, Sigma, Foveon, Kyocera, Ricoh, AGFA, Epson\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[no_mangle]
pub static mut exif_globals: zend_exif_globals = _zend_exif_globals {
    encode_unicode: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    decode_unicode_be: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    decode_unicode_le: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    encode_jis: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    decode_jis_be: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    decode_jis_le: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    tag_table_cache: ::core::ptr::null::<HashTable>() as *mut HashTable,
};
#[no_mangle]
pub unsafe extern "C" fn OnUpdateEncode(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(new_value.is_null()) && php_zend_type_core::value_is_nonzero((*new_value).len) {
        let mut return_list: *mut *const zend_encoding = ::core::ptr::null_mut::<
            *const zend_encoding,
        >();
        let mut return_size: size_t = 0;
        if FAILURE as ::core::ffi::c_int
            == zend_multibyte_parse_encoding_list(
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
                (*new_value).len,
                &raw mut return_list,
                &raw mut return_size,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Illegal encoding ignored: '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        if 0 as ::core::ffi::c_int != 0 {
            free(return_list as *mut ::core::ffi::c_void);
        } else {
            _efree(return_list as *mut ::core::ffi::c_void);
        };
    }
    return OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateDecode(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(new_value.is_null()) {
        let mut return_list: *mut *const zend_encoding = ::core::ptr::null_mut::<
            *const zend_encoding,
        >();
        let mut return_size: size_t = 0;
        if FAILURE as ::core::ffi::c_int
            == zend_multibyte_parse_encoding_list(
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
                (*new_value).len,
                &raw mut return_list,
                &raw mut return_size,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Illegal encoding ignored: '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        if 0 as ::core::ffi::c_int != 0 {
            free(return_list as *mut ::core::ffi::c_void);
        } else {
            _efree(return_list as *mut ::core::ffi::c_void);
        };
    }
    return OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
pub static mut ini_entries: [zend_ini_entry_def; 7] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 7];
pub unsafe extern "C" fn zm_globals_ctor_exif(mut exif_globals_0: *mut zend_exif_globals) {
    (*exif_globals_0).encode_unicode = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*exif_globals_0).decode_unicode_be = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*exif_globals_0).decode_unicode_le = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*exif_globals_0).encode_jis = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*exif_globals_0).decode_jis_be = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*exif_globals_0).decode_jis_le = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*exif_globals_0).tag_table_cache = ::core::ptr::null_mut::<HashTable>();
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_exif(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 551: real startup (php-fpm/phpdbg) restores the
    // GINIT + REGISTER_INI_ENTRIES stripped for the harness
    // (harness INI_INIT registers this table Once instead);
    // without it the ini surface was 174 vs oracle 292.
    extern "C" {
        static PHP_C2RUST_REAL_STARTUP: bool;
    }
    if PHP_C2RUST_REAL_STARTUP {
        zm_globals_ctor_exif(&raw mut exif_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    // Round 527: REGISTER_INI_ENTRIES stripped from the
    // per-request MINIT; the exif ini table (6 entries) registers
    // Once in the harness INI_INIT, like the other extensions.
    register_exif_symbols(module_number);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_exif(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    if php_zend_type_core::ptr_is_present(exif_globals.tag_table_cache.is_null()) {
        zend_hash_destroy(exif_globals.tag_table_cache);
        free(exif_globals.tag_table_cache as *mut ::core::ffi::c_void);
    }
    return SUCCESS;
}
static mut exif_module_deps: [zend_module_dep; 3] = [
    _zend_module_dep {
        name: b"standard\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"mbstring\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_uchar,
    },
];
#[no_mangle]
pub static mut exif_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const exif_module_deps as *const _zend_module_dep,
        name: b"exif\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_exif
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_exif
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_exif as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_EXIF_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_exif_globals>() as size_t,
        globals_ptr: &raw const exif_globals as *mut zend_exif_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_exif_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_exif
                    as unsafe extern "C" fn(*mut zend_exif_globals) -> (),
            ),
        ),
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn exif_read_from_stream_file_looped(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut total_read: size_t = 0 as size_t;
    while total_read < count {
        let mut ret: ssize_t = _php_stream_read(
            stream,
            buf.offset(total_read as isize),
            count.wrapping_sub(total_read),
        );
        if ret == -(1 as ::core::ffi::c_int) as ssize_t {
            return -(1 as ::core::ffi::c_int) as ssize_t;
        }
        if php_zend_type_core::value_is_zero(ret) {
            break;
        }
        total_read = total_read.wrapping_add(ret as size_t);
    }
    return total_read as ssize_t;
}
static mut EXIF_ERROR_FILEEOF: *const ::core::ffi::c_char = b"Unexpected end of file reached\0"
    as *const u8 as *const ::core::ffi::c_char;
static mut EXIF_ERROR_CORRUPT: *const ::core::ffi::c_char = b"File structure corrupted\0"
    as *const u8 as *const ::core::ffi::c_char;
static mut EXIF_ERROR_THUMBEOF: *const ::core::ffi::c_char = b"Thumbnail goes IFD boundary or end of file reached\0"
    as *const u8 as *const ::core::ffi::c_char;
static mut EXIF_ERROR_FSREALLOC: *const ::core::ffi::c_char = b"Illegal reallocating of undefined file section\0"
    as *const u8 as *const ::core::ffi::c_char;
static mut php_tiff_bytes_per_format: [::core::ffi::c_int; 14] = [
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
];
pub const NUM_FORMATS: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const TAG_FMT_BYTE: ::core::ffi::c_int = 1;
pub const TAG_FMT_STRING: ::core::ffi::c_int = 2;
pub const TAG_FMT_USHORT: ::core::ffi::c_int = 3;
pub const TAG_FMT_ULONG: ::core::ffi::c_int = 4;
pub const TAG_FMT_URATIONAL: ::core::ffi::c_int = 5;
pub const TAG_FMT_SBYTE: ::core::ffi::c_int = 6;
pub const TAG_FMT_UNDEFINED: ::core::ffi::c_int = 7;
pub const TAG_FMT_SSHORT: ::core::ffi::c_int = 8;
pub const TAG_FMT_SLONG: ::core::ffi::c_int = 9;
pub const TAG_FMT_SRATIONAL: ::core::ffi::c_int = 10;
pub const TAG_FMT_SINGLE: ::core::ffi::c_int = 11;
pub const TAG_FMT_DOUBLE: ::core::ffi::c_int = 12;
pub const TAG_FMT_IFD: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const TAG_IMAGEWIDTH: ::core::ffi::c_int = 256;
pub const TAG_IMAGEHEIGHT: ::core::ffi::c_int = 257;
pub const TAG_PHOTOMETRIC_INTERPRETATION: ::core::ffi::c_int = 262;
pub const TAG_MAKE: ::core::ffi::c_uint = 271 as ::core::ffi::c_uint;
pub const TAG_MODEL: ::core::ffi::c_uint = 272 as ::core::ffi::c_uint;
pub const TAG_STRIP_OFFSETS: ::core::ffi::c_int = 0x111 as ::core::ffi::c_int;
pub const TAG_STRIP_BYTE_COUNTS: ::core::ffi::c_uint = 279 as ::core::ffi::c_uint;
pub const TAG_SUB_IFD: ::core::ffi::c_int = 0x14a as ::core::ffi::c_int;
pub const TAG_JPEG_INTERCHANGE_FORMAT: ::core::ffi::c_int = 0x201 as ::core::ffi::c_int;
pub const TAG_JPEG_INTERCHANGE_FORMAT_LEN: ::core::ffi::c_uint = 514
    as ::core::ffi::c_uint;
pub const TAG_COPYRIGHT: ::core::ffi::c_uint = 33432 as ::core::ffi::c_uint;
pub const TAG_EXPOSURETIME: ::core::ffi::c_uint = 33434 as ::core::ffi::c_uint;
pub const TAG_FNUMBER: ::core::ffi::c_uint = 33437 as ::core::ffi::c_uint;
pub const TAG_EXIF_IFD_POINTER: ::core::ffi::c_int = 0x8769 as ::core::ffi::c_int;
pub const TAG_GPS_IFD_POINTER: ::core::ffi::c_int = 0x8825 as ::core::ffi::c_int;
pub const TAG_SHUTTERSPEED: ::core::ffi::c_uint = 37377 as ::core::ffi::c_uint;
pub const TAG_APERTURE: ::core::ffi::c_uint = 37378 as ::core::ffi::c_uint;
pub const TAG_MAX_APERTURE: ::core::ffi::c_uint = 37381 as ::core::ffi::c_uint;
pub const TAG_SUBJECT_DISTANCE: ::core::ffi::c_uint = 37382 as ::core::ffi::c_uint;
pub const TAG_MAKER_NOTE: ::core::ffi::c_int = 0x927c as ::core::ffi::c_int;
pub const TAG_USERCOMMENT: ::core::ffi::c_uint = 37510 as ::core::ffi::c_uint;
pub const TAG_XP_TITLE: ::core::ffi::c_uint = 40091 as ::core::ffi::c_uint;
pub const TAG_XP_COMMENTS: ::core::ffi::c_uint = 40092 as ::core::ffi::c_uint;
pub const TAG_XP_AUTHOR: ::core::ffi::c_uint = 40093 as ::core::ffi::c_uint;
pub const TAG_XP_KEYWORDS: ::core::ffi::c_uint = 40094 as ::core::ffi::c_uint;
pub const TAG_XP_SUBJECT: ::core::ffi::c_uint = 40095 as ::core::ffi::c_uint;
pub const TAG_COMP_IMAGE_WIDTH: ::core::ffi::c_int = 40962;
pub const TAG_COMP_IMAGE_HEIGHT: ::core::ffi::c_int = 40963;
pub const TAG_INTEROP_IFD_POINTER: ::core::ffi::c_int = 40965;
pub const TAG_FOCALPLANE_X_RES: ::core::ffi::c_uint = 41486 as ::core::ffi::c_uint;
pub const TAG_FOCALPLANE_RESOLUTION_UNIT: ::core::ffi::c_uint = 41488
    as ::core::ffi::c_uint;
pub const TAG_NONE: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const TAG_COMPUTED_VALUE: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const TAG_END_OF_LIST: ::core::ffi::c_int = 0xfffd as ::core::ffi::c_int;
pub const PMI_BLACK_IS_ZERO: size_t = 0 as size_t;
pub const PMI_WHITE_IS_ZERO: size_t = 1 as size_t;
pub const PMI_RGB: size_t = 2 as size_t;
pub const PMI_PALETTE_COLOR: size_t = 3 as size_t;
pub const PMI_TRANSPARENCY_MASK: size_t = 4 as size_t;
pub const PMI_SEPARATED: size_t = 5 as size_t;
pub const PMI_YCBCR: size_t = 6 as size_t;
pub const PMI_CIELAB: size_t = 8 as size_t;
static mut tag_table_IFD: [tag_info_type; 250] = [
    tag_info_type {
        Tag: 0xb as ::core::ffi::c_ushort,
        Desc: b"ACDComment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xfe as ::core::ffi::c_ushort,
        Desc: b"NewSubFile\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xff as ::core::ffi::c_ushort,
        Desc: b"SubFile\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x100 as ::core::ffi::c_ushort,
        Desc: b"ImageWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x101 as ::core::ffi::c_ushort,
        Desc: b"ImageLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x102 as ::core::ffi::c_ushort,
        Desc: b"BitsPerSample\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x103 as ::core::ffi::c_ushort,
        Desc: b"Compression\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x106 as ::core::ffi::c_ushort,
        Desc: b"PhotometricInterpretation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10a as ::core::ffi::c_ushort,
        Desc: b"FillOrder\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10d as ::core::ffi::c_ushort,
        Desc: b"DocumentName\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10e as ::core::ffi::c_ushort,
        Desc: b"ImageDescription\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10f as ::core::ffi::c_ushort,
        Desc: b"Make\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x110 as ::core::ffi::c_ushort,
        Desc: b"Model\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x111 as ::core::ffi::c_ushort,
        Desc: b"StripOffsets\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x112 as ::core::ffi::c_ushort,
        Desc: b"Orientation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x115 as ::core::ffi::c_ushort,
        Desc: b"SamplesPerPixel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x116 as ::core::ffi::c_ushort,
        Desc: b"RowsPerStrip\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x117 as ::core::ffi::c_ushort,
        Desc: b"StripByteCounts\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x118 as ::core::ffi::c_ushort,
        Desc: b"MinSampleValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x119 as ::core::ffi::c_ushort,
        Desc: b"MaxSampleValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11a as ::core::ffi::c_ushort,
        Desc: b"XResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11b as ::core::ffi::c_ushort,
        Desc: b"YResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11c as ::core::ffi::c_ushort,
        Desc: b"PlanarConfiguration\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11d as ::core::ffi::c_ushort,
        Desc: b"PageName\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11e as ::core::ffi::c_ushort,
        Desc: b"XPosition\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11f as ::core::ffi::c_ushort,
        Desc: b"YPosition\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x120 as ::core::ffi::c_ushort,
        Desc: b"FreeOffsets\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x121 as ::core::ffi::c_ushort,
        Desc: b"FreeByteCounts\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x122 as ::core::ffi::c_ushort,
        Desc: b"GrayResponseUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x123 as ::core::ffi::c_ushort,
        Desc: b"GrayResponseCurve\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x124 as ::core::ffi::c_ushort,
        Desc: b"T4Options\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x125 as ::core::ffi::c_ushort,
        Desc: b"T6Options\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x128 as ::core::ffi::c_ushort,
        Desc: b"ResolutionUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x129 as ::core::ffi::c_ushort,
        Desc: b"PageNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x12d as ::core::ffi::c_ushort,
        Desc: b"TransferFunction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x131 as ::core::ffi::c_ushort,
        Desc: b"Software\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x132 as ::core::ffi::c_ushort,
        Desc: b"DateTime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x13b as ::core::ffi::c_ushort,
        Desc: b"Artist\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x13c as ::core::ffi::c_ushort,
        Desc: b"HostComputer\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x13d as ::core::ffi::c_ushort,
        Desc: b"Predictor\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x13e as ::core::ffi::c_ushort,
        Desc: b"WhitePoint\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x13f as ::core::ffi::c_ushort,
        Desc: b"PrimaryChromaticities\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x140 as ::core::ffi::c_ushort,
        Desc: b"ColorMap\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x141 as ::core::ffi::c_ushort,
        Desc: b"HalfToneHints\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x142 as ::core::ffi::c_ushort,
        Desc: b"TileWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x143 as ::core::ffi::c_ushort,
        Desc: b"TileLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x144 as ::core::ffi::c_ushort,
        Desc: b"TileOffsets\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x145 as ::core::ffi::c_ushort,
        Desc: b"TileByteCounts\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14a as ::core::ffi::c_ushort,
        Desc: b"SubIFD\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14c as ::core::ffi::c_ushort,
        Desc: b"InkSet\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14d as ::core::ffi::c_ushort,
        Desc: b"InkNames\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14e as ::core::ffi::c_ushort,
        Desc: b"NumberOfInks\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x150 as ::core::ffi::c_ushort,
        Desc: b"DotRange\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x151 as ::core::ffi::c_ushort,
        Desc: b"TargetPrinter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x152 as ::core::ffi::c_ushort,
        Desc: b"ExtraSample\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x153 as ::core::ffi::c_ushort,
        Desc: b"SampleFormat\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x154 as ::core::ffi::c_ushort,
        Desc: b"SMinSampleValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x155 as ::core::ffi::c_ushort,
        Desc: b"SMaxSampleValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x156 as ::core::ffi::c_ushort,
        Desc: b"TransferRange\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x157 as ::core::ffi::c_ushort,
        Desc: b"ClipPath\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x158 as ::core::ffi::c_ushort,
        Desc: b"XClipPathUnits\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x159 as ::core::ffi::c_ushort,
        Desc: b"YClipPathUnits\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x15a as ::core::ffi::c_ushort,
        Desc: b"Indexed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x15b as ::core::ffi::c_ushort,
        Desc: b"JPEGTables\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x15f as ::core::ffi::c_ushort,
        Desc: b"OPIProxy\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x200 as ::core::ffi::c_ushort,
        Desc: b"JPEGProc\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x201 as ::core::ffi::c_ushort,
        Desc: b"JPEGInterchangeFormat\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x202 as ::core::ffi::c_ushort,
        Desc: b"JPEGInterchangeFormatLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x203 as ::core::ffi::c_ushort,
        Desc: b"JPEGRestartInterval\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x205 as ::core::ffi::c_ushort,
        Desc: b"JPEGLosslessPredictors\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x206 as ::core::ffi::c_ushort,
        Desc: b"JPEGPointTransforms\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x207 as ::core::ffi::c_ushort,
        Desc: b"JPEGQTables\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x208 as ::core::ffi::c_ushort,
        Desc: b"JPEGDCTables\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x209 as ::core::ffi::c_ushort,
        Desc: b"JPEGACTables\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x211 as ::core::ffi::c_ushort,
        Desc: b"YCbCrCoefficients\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x212 as ::core::ffi::c_ushort,
        Desc: b"YCbCrSubSampling\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x213 as ::core::ffi::c_ushort,
        Desc: b"YCbCrPositioning\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x214 as ::core::ffi::c_ushort,
        Desc: b"ReferenceBlackWhite\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2bc as ::core::ffi::c_ushort,
        Desc: b"ExtensibleMetadataPlatform\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x301 as ::core::ffi::c_ushort,
        Desc: b"Gamma\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x302 as ::core::ffi::c_ushort,
        Desc: b"ICCProfileDescriptor\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x303 as ::core::ffi::c_ushort,
        Desc: b"SRGBRenderingIntent\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x320 as ::core::ffi::c_ushort,
        Desc: b"ImageTitle\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5001 as ::core::ffi::c_ushort,
        Desc: b"ResolutionXUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5002 as ::core::ffi::c_ushort,
        Desc: b"ResolutionYUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5003 as ::core::ffi::c_ushort,
        Desc: b"ResolutionXLengthUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5004 as ::core::ffi::c_ushort,
        Desc: b"ResolutionYLengthUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5005 as ::core::ffi::c_ushort,
        Desc: b"PrintFlags\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5006 as ::core::ffi::c_ushort,
        Desc: b"PrintFlagsVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5007 as ::core::ffi::c_ushort,
        Desc: b"PrintFlagsCrop\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5008 as ::core::ffi::c_ushort,
        Desc: b"PrintFlagsBleedWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5009 as ::core::ffi::c_ushort,
        Desc: b"PrintFlagsBleedWidthScale\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x500a as ::core::ffi::c_ushort,
        Desc: b"HalftoneLPI\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x500b as ::core::ffi::c_ushort,
        Desc: b"HalftoneLPIUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x500c as ::core::ffi::c_ushort,
        Desc: b"HalftoneDegree\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x500d as ::core::ffi::c_ushort,
        Desc: b"HalftoneShape\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x500e as ::core::ffi::c_ushort,
        Desc: b"HalftoneMisc\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x500f as ::core::ffi::c_ushort,
        Desc: b"HalftoneScreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5010 as ::core::ffi::c_ushort,
        Desc: b"JPEGQuality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5011 as ::core::ffi::c_ushort,
        Desc: b"GridSize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5012 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailFormat\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5013 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5014 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailHeight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5015 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailColorDepth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5016 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailPlanes\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5017 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailRawBytes\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5018 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailSize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5019 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailCompressedSize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x501a as ::core::ffi::c_ushort,
        Desc: b"ColorTransferFunction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x501b as ::core::ffi::c_ushort,
        Desc: b"ThumbnailData\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5020 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailImageWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5021 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailImageHeight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5022 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailBitsPerSample\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5023 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailCompression\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5024 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailPhotometricInterp\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5025 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailImageDescription\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5026 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailEquipMake\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5027 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailEquipModel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5028 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailStripOffsets\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5029 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailOrientation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x502a as ::core::ffi::c_ushort,
        Desc: b"ThumbnailSamplesPerPixel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x502b as ::core::ffi::c_ushort,
        Desc: b"ThumbnailRowsPerStrip\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x502c as ::core::ffi::c_ushort,
        Desc: b"ThumbnailStripBytesCount\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x502d as ::core::ffi::c_ushort,
        Desc: b"ThumbnailResolutionX\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x502e as ::core::ffi::c_ushort,
        Desc: b"ThumbnailResolutionY\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x502f as ::core::ffi::c_ushort,
        Desc: b"ThumbnailPlanarConfig\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5030 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailResolutionUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5031 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailTransferFunction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5032 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailSoftwareUsed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5033 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailDateTime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5034 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailArtist\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5035 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailWhitePoint\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5036 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailPrimaryChromaticities\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5037 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailYCbCrCoefficients\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5038 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailYCbCrSubsampling\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5039 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailYCbCrPositioning\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x503a as ::core::ffi::c_ushort,
        Desc: b"ThumbnailRefBlackWhite\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x503b as ::core::ffi::c_ushort,
        Desc: b"ThumbnailCopyRight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5090 as ::core::ffi::c_ushort,
        Desc: b"LuminanceTable\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5091 as ::core::ffi::c_ushort,
        Desc: b"ChrominanceTable\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5100 as ::core::ffi::c_ushort,
        Desc: b"FrameDelay\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5101 as ::core::ffi::c_ushort,
        Desc: b"LoopCount\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5110 as ::core::ffi::c_ushort,
        Desc: b"PixelUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5111 as ::core::ffi::c_ushort,
        Desc: b"PixelPerUnitX\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5112 as ::core::ffi::c_ushort,
        Desc: b"PixelPerUnitY\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5113 as ::core::ffi::c_ushort,
        Desc: b"PaletteHistogram\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1000 as ::core::ffi::c_ushort,
        Desc: b"RelatedImageFileFormat\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x800d as ::core::ffi::c_ushort,
        Desc: b"ImageID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x80e3 as ::core::ffi::c_ushort,
        Desc: b"Matteing\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x80e4 as ::core::ffi::c_ushort,
        Desc: b"DataType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x80e5 as ::core::ffi::c_ushort,
        Desc: b"ImageDepth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x80e6 as ::core::ffi::c_ushort,
        Desc: b"TileDepth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x828d as ::core::ffi::c_ushort,
        Desc: b"CFARepeatPatternDim\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x828e as ::core::ffi::c_ushort,
        Desc: b"CFAPattern\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x828f as ::core::ffi::c_ushort,
        Desc: b"BatteryLevel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8298 as ::core::ffi::c_ushort,
        Desc: b"Copyright\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x829a as ::core::ffi::c_ushort,
        Desc: b"ExposureTime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x829d as ::core::ffi::c_ushort,
        Desc: b"FNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x83bb as ::core::ffi::c_ushort,
        Desc: b"IPTC/NAA\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x84e3 as ::core::ffi::c_ushort,
        Desc: b"IT8RasterPadding\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x84e5 as ::core::ffi::c_ushort,
        Desc: b"IT8ColorTable\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8649 as ::core::ffi::c_ushort,
        Desc: b"ImageResourceInformation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8769 as ::core::ffi::c_ushort,
        Desc: b"Exif_IFD_Pointer\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8773 as ::core::ffi::c_ushort,
        Desc: b"ICC_Profile\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8822 as ::core::ffi::c_ushort,
        Desc: b"ExposureProgram\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8824 as ::core::ffi::c_ushort,
        Desc: b"SpectralSensitivity\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8825 as ::core::ffi::c_ushort,
        Desc: b"GPS_IFD_Pointer\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8827 as ::core::ffi::c_ushort,
        Desc: b"ISOSpeedRatings\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8828 as ::core::ffi::c_ushort,
        Desc: b"OECF\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9000 as ::core::ffi::c_ushort,
        Desc: b"ExifVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9003 as ::core::ffi::c_ushort,
        Desc: b"DateTimeOriginal\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9004 as ::core::ffi::c_ushort,
        Desc: b"DateTimeDigitized\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9010 as ::core::ffi::c_ushort,
        Desc: b"OffsetTime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9011 as ::core::ffi::c_ushort,
        Desc: b"OffsetTimeOriginal\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9012 as ::core::ffi::c_ushort,
        Desc: b"OffsetTimeDigitized\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9101 as ::core::ffi::c_ushort,
        Desc: b"ComponentsConfiguration\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9102 as ::core::ffi::c_ushort,
        Desc: b"CompressedBitsPerPixel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9201 as ::core::ffi::c_ushort,
        Desc: b"ShutterSpeedValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9202 as ::core::ffi::c_ushort,
        Desc: b"ApertureValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9203 as ::core::ffi::c_ushort,
        Desc: b"BrightnessValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9204 as ::core::ffi::c_ushort,
        Desc: b"ExposureBiasValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9205 as ::core::ffi::c_ushort,
        Desc: b"MaxApertureValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9206 as ::core::ffi::c_ushort,
        Desc: b"SubjectDistance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9207 as ::core::ffi::c_ushort,
        Desc: b"MeteringMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9208 as ::core::ffi::c_ushort,
        Desc: b"LightSource\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9209 as ::core::ffi::c_ushort,
        Desc: b"Flash\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x920a as ::core::ffi::c_ushort,
        Desc: b"FocalLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x920b as ::core::ffi::c_ushort,
        Desc: b"FlashEnergy\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x920c as ::core::ffi::c_ushort,
        Desc: b"SpatialFrequencyResponse\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x920d as ::core::ffi::c_ushort,
        Desc: b"Noise\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x920e as ::core::ffi::c_ushort,
        Desc: b"FocalPlaneXResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x920f as ::core::ffi::c_ushort,
        Desc: b"FocalPlaneYResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9210 as ::core::ffi::c_ushort,
        Desc: b"FocalPlaneResolutionUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9211 as ::core::ffi::c_ushort,
        Desc: b"ImageNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9212 as ::core::ffi::c_ushort,
        Desc: b"SecurityClassification\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9213 as ::core::ffi::c_ushort,
        Desc: b"ImageHistory\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9214 as ::core::ffi::c_ushort,
        Desc: b"SubjectLocation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9215 as ::core::ffi::c_ushort,
        Desc: b"ExposureIndex\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9216 as ::core::ffi::c_ushort,
        Desc: b"TIFF/EPStandardID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9217 as ::core::ffi::c_ushort,
        Desc: b"SensingMethod\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x923f as ::core::ffi::c_ushort,
        Desc: b"StoNits\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x927c as ::core::ffi::c_ushort,
        Desc: b"MakerNote\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9286 as ::core::ffi::c_ushort,
        Desc: b"UserComment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9290 as ::core::ffi::c_ushort,
        Desc: b"SubSecTime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9291 as ::core::ffi::c_ushort,
        Desc: b"SubSecTimeOriginal\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9292 as ::core::ffi::c_ushort,
        Desc: b"SubSecTimeDigitized\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x935c as ::core::ffi::c_ushort,
        Desc: b"ImageSourceData\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9c9b as ::core::ffi::c_ushort,
        Desc: b"Title\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9c9c as ::core::ffi::c_ushort,
        Desc: b"Comments\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9c9d as ::core::ffi::c_ushort,
        Desc: b"Author\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9c9e as ::core::ffi::c_ushort,
        Desc: b"Keywords\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9c9f as ::core::ffi::c_ushort,
        Desc: b"Subject\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa000 as ::core::ffi::c_ushort,
        Desc: b"FlashPixVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa001 as ::core::ffi::c_ushort,
        Desc: b"ColorSpace\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa002 as ::core::ffi::c_ushort,
        Desc: b"ExifImageWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa003 as ::core::ffi::c_ushort,
        Desc: b"ExifImageLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa004 as ::core::ffi::c_ushort,
        Desc: b"RelatedSoundFile\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa005 as ::core::ffi::c_ushort,
        Desc: b"InteroperabilityOffset\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa20b as ::core::ffi::c_ushort,
        Desc: b"FlashEnergy\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa20c as ::core::ffi::c_ushort,
        Desc: b"SpatialFrequencyResponse\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa20d as ::core::ffi::c_ushort,
        Desc: b"Noise\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa20e as ::core::ffi::c_ushort,
        Desc: b"FocalPlaneXResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa20f as ::core::ffi::c_ushort,
        Desc: b"FocalPlaneYResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa210 as ::core::ffi::c_ushort,
        Desc: b"FocalPlaneResolutionUnit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa211 as ::core::ffi::c_ushort,
        Desc: b"ImageNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa212 as ::core::ffi::c_ushort,
        Desc: b"SecurityClassification\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa213 as ::core::ffi::c_ushort,
        Desc: b"ImageHistory\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa214 as ::core::ffi::c_ushort,
        Desc: b"SubjectLocation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa215 as ::core::ffi::c_ushort,
        Desc: b"ExposureIndex\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa216 as ::core::ffi::c_ushort,
        Desc: b"TIFF/EPStandardID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa217 as ::core::ffi::c_ushort,
        Desc: b"SensingMethod\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa300 as ::core::ffi::c_ushort,
        Desc: b"FileSource\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa301 as ::core::ffi::c_ushort,
        Desc: b"SceneType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa302 as ::core::ffi::c_ushort,
        Desc: b"CFAPattern\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa401 as ::core::ffi::c_ushort,
        Desc: b"CustomRendered\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa402 as ::core::ffi::c_ushort,
        Desc: b"ExposureMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa403 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa404 as ::core::ffi::c_ushort,
        Desc: b"DigitalZoomRatio\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa405 as ::core::ffi::c_ushort,
        Desc: b"FocalLengthIn35mmFilm\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa406 as ::core::ffi::c_ushort,
        Desc: b"SceneCaptureType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa407 as ::core::ffi::c_ushort,
        Desc: b"GainControl\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa408 as ::core::ffi::c_ushort,
        Desc: b"Contrast\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa409 as ::core::ffi::c_ushort,
        Desc: b"Saturation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa40a as ::core::ffi::c_ushort,
        Desc: b"Sharpness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa40b as ::core::ffi::c_ushort,
        Desc: b"DeviceSettingDescription\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa40c as ::core::ffi::c_ushort,
        Desc: b"SubjectDistanceRange\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa420 as ::core::ffi::c_ushort,
        Desc: b"ImageUniqueID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_GPS: [tag_info_type; 34] = [
    tag_info_type {
        Tag: 0 as ::core::ffi::c_ushort,
        Desc: b"GPSVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"GPSLatitudeRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"GPSLatitude\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"GPSLongitudeRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"GPSLongitude\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5 as ::core::ffi::c_ushort,
        Desc: b"GPSAltitudeRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"GPSAltitude\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"GPSTimeStamp\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8 as ::core::ffi::c_ushort,
        Desc: b"GPSSatellites\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9 as ::core::ffi::c_ushort,
        Desc: b"GPSStatus\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa as ::core::ffi::c_ushort,
        Desc: b"GPSMeasureMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb as ::core::ffi::c_ushort,
        Desc: b"GPSDOP\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xc as ::core::ffi::c_ushort,
        Desc: b"GPSSpeedRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xd as ::core::ffi::c_ushort,
        Desc: b"GPSSpeed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe as ::core::ffi::c_ushort,
        Desc: b"GPSTrackRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf as ::core::ffi::c_ushort,
        Desc: b"GPSTrack\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10 as ::core::ffi::c_ushort,
        Desc: b"GPSImgDirectionRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11 as ::core::ffi::c_ushort,
        Desc: b"GPSImgDirection\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x12 as ::core::ffi::c_ushort,
        Desc: b"GPSMapDatum\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x13 as ::core::ffi::c_ushort,
        Desc: b"GPSDestLatitudeRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14 as ::core::ffi::c_ushort,
        Desc: b"GPSDestLatitude\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x15 as ::core::ffi::c_ushort,
        Desc: b"GPSDestLongitudeRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x16 as ::core::ffi::c_ushort,
        Desc: b"GPSDestLongitude\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x17 as ::core::ffi::c_ushort,
        Desc: b"GPSDestBearingRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x18 as ::core::ffi::c_ushort,
        Desc: b"GPSDestBearing\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x19 as ::core::ffi::c_ushort,
        Desc: b"GPSDestDistanceRef\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1a as ::core::ffi::c_ushort,
        Desc: b"GPSDestDistance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1b as ::core::ffi::c_ushort,
        Desc: b"GPSProcessingMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1c as ::core::ffi::c_ushort,
        Desc: b"GPSAreaInformation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1d as ::core::ffi::c_ushort,
        Desc: b"GPSDateStamp\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1e as ::core::ffi::c_ushort,
        Desc: b"GPSDifferential\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_IOP: [tag_info_type; 8] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"InterOperabilityIndex\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"InterOperabilityVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1000 as ::core::ffi::c_ushort,
        Desc: b"RelatedFileFormat\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1001 as ::core::ffi::c_ushort,
        Desc: b"RelatedImageWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1002 as ::core::ffi::c_ushort,
        Desc: b"RelatedImageHeight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_CANON: [tag_info_type; 11] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"ModeArray\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"ImageInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"ImageType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"FirmwareVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8 as ::core::ffi::c_ushort,
        Desc: b"ImageNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9 as ::core::ffi::c_ushort,
        Desc: b"OwnerName\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xc as ::core::ffi::c_ushort,
        Desc: b"Camera\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf as ::core::ffi::c_ushort,
        Desc: b"CustomFunctions\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_CASIO: [tag_info_type; 15] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"RecordingMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"FocusingMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"FlashMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5 as ::core::ffi::c_ushort,
        Desc: b"FlashIntensity\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"ObjectDistance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa as ::core::ffi::c_ushort,
        Desc: b"DigitalZoom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb as ::core::ffi::c_ushort,
        Desc: b"Sharpness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xc as ::core::ffi::c_ushort,
        Desc: b"Contrast\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xd as ::core::ffi::c_ushort,
        Desc: b"Saturation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14 as ::core::ffi::c_ushort,
        Desc: b"CCDSensitivity\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_FUJI: [tag_info_type; 19] = [
    tag_info_type {
        Tag: 0 as ::core::ffi::c_ushort,
        Desc: b"Version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1000 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1001 as ::core::ffi::c_ushort,
        Desc: b"Sharpness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1002 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1003 as ::core::ffi::c_ushort,
        Desc: b"Color\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1004 as ::core::ffi::c_ushort,
        Desc: b"Tone\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1010 as ::core::ffi::c_ushort,
        Desc: b"FlashMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1011 as ::core::ffi::c_ushort,
        Desc: b"FlashStrength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1020 as ::core::ffi::c_ushort,
        Desc: b"Macro\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1021 as ::core::ffi::c_ushort,
        Desc: b"FocusMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1030 as ::core::ffi::c_ushort,
        Desc: b"SlowSync\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1031 as ::core::ffi::c_ushort,
        Desc: b"PictureMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1100 as ::core::ffi::c_ushort,
        Desc: b"ContTake\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1300 as ::core::ffi::c_ushort,
        Desc: b"BlurWarning\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1301 as ::core::ffi::c_ushort,
        Desc: b"FocusWarning\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1302 as ::core::ffi::c_ushort,
        Desc: b"AEWarning \0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_NIKON: [tag_info_type; 11] = [
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"ColorMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5 as ::core::ffi::c_ushort,
        Desc: b"ImageAdjustment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"CCDSensitivity\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8 as ::core::ffi::c_ushort,
        Desc: b"Focus\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa as ::core::ffi::c_ushort,
        Desc: b"DigitalZoom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb as ::core::ffi::c_ushort,
        Desc: b"Converter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_NIKON_990: [tag_info_type; 18] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"Version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"ISOSetting\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"ColorMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"ImageSharpening\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"FocusMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8 as ::core::ffi::c_ushort,
        Desc: b"FlashSetting\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf as ::core::ffi::c_ushort,
        Desc: b"ISOSelection\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x80 as ::core::ffi::c_ushort,
        Desc: b"ImageAdjustment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x82 as ::core::ffi::c_ushort,
        Desc: b"AuxiliaryLens\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x85 as ::core::ffi::c_ushort,
        Desc: b"ManualFocusDistance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x86 as ::core::ffi::c_ushort,
        Desc: b"DigitalZoom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x88 as ::core::ffi::c_ushort,
        Desc: b"AFFocusPosition\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10 as ::core::ffi::c_ushort,
        Desc: b"DataDump\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_OLYMPUS: [tag_info_type; 11] = [
    tag_info_type {
        Tag: 0x200 as ::core::ffi::c_ushort,
        Desc: b"SpecialMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x201 as ::core::ffi::c_ushort,
        Desc: b"JPEGQuality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x202 as ::core::ffi::c_ushort,
        Desc: b"Macro\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x204 as ::core::ffi::c_ushort,
        Desc: b"DigitalZoom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x207 as ::core::ffi::c_ushort,
        Desc: b"SoftwareRelease\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x208 as ::core::ffi::c_ushort,
        Desc: b"PictureInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x209 as ::core::ffi::c_ushort,
        Desc: b"CameraId\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf00 as ::core::ffi::c_ushort,
        Desc: b"DataDump\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_SAMSUNG: [tag_info_type; 33] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"Version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x21 as ::core::ffi::c_ushort,
        Desc: b"PictureWizard\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x30 as ::core::ffi::c_ushort,
        Desc: b"LocalLocationName\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x31 as ::core::ffi::c_ushort,
        Desc: b"LocationName\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x35 as ::core::ffi::c_ushort,
        Desc: b"Preview\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x43 as ::core::ffi::c_ushort,
        Desc: b"CameraTemperature\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa001 as ::core::ffi::c_ushort,
        Desc: b"FirmwareName\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa003 as ::core::ffi::c_ushort,
        Desc: b"LensType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa004 as ::core::ffi::c_ushort,
        Desc: b"LensFirmware\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa010 as ::core::ffi::c_ushort,
        Desc: b"SensorAreas\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa011 as ::core::ffi::c_ushort,
        Desc: b"ColorSpace\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa012 as ::core::ffi::c_ushort,
        Desc: b"SmartRange\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa013 as ::core::ffi::c_ushort,
        Desc: b"ExposureBiasValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa014 as ::core::ffi::c_ushort,
        Desc: b"ISO\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa018 as ::core::ffi::c_ushort,
        Desc: b"ExposureTime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa019 as ::core::ffi::c_ushort,
        Desc: b"FNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa01a as ::core::ffi::c_ushort,
        Desc: b"FocalLengthIn35mmFormat\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa020 as ::core::ffi::c_ushort,
        Desc: b"EncryptionKey\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa021 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsUncorrected\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa022 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsAuto\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa023 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsIlluminator1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa024 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsIlluminator2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa028 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsBlack\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa030 as ::core::ffi::c_ushort,
        Desc: b"ColorMatrix\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa031 as ::core::ffi::c_ushort,
        Desc: b"ColorMatrixSRGB\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa032 as ::core::ffi::c_ushort,
        Desc: b"ColorMatrixAdobeRGB\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa040 as ::core::ffi::c_ushort,
        Desc: b"ToneCurve1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa041 as ::core::ffi::c_ushort,
        Desc: b"ToneCurve2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa042 as ::core::ffi::c_ushort,
        Desc: b"ToneCurve3\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa043 as ::core::ffi::c_ushort,
        Desc: b"ToneCurve4\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_PANASONIC: [tag_info_type; 100] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"FirmwareVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"FocusMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf as ::core::ffi::c_ushort,
        Desc: b"AFMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1a as ::core::ffi::c_ushort,
        Desc: b"ImageStabilization\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1c as ::core::ffi::c_ushort,
        Desc: b"Macro\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1f as ::core::ffi::c_ushort,
        Desc: b"ShootingMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20 as ::core::ffi::c_ushort,
        Desc: b"Audio\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x21 as ::core::ffi::c_ushort,
        Desc: b"DataDump\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x23 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalanceBias\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x24 as ::core::ffi::c_ushort,
        Desc: b"FlashBias\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x25 as ::core::ffi::c_ushort,
        Desc: b"InternalSerialNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x26 as ::core::ffi::c_ushort,
        Desc: b"ExifVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x28 as ::core::ffi::c_ushort,
        Desc: b"ColorEffect\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x29 as ::core::ffi::c_ushort,
        Desc: b"TimeSincePowerOn\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2a as ::core::ffi::c_ushort,
        Desc: b"BurstMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2b as ::core::ffi::c_ushort,
        Desc: b"SequenceNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2c as ::core::ffi::c_ushort,
        Desc: b"Contrast\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2d as ::core::ffi::c_ushort,
        Desc: b"NoiseReduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2e as ::core::ffi::c_ushort,
        Desc: b"SelfTimer\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x30 as ::core::ffi::c_ushort,
        Desc: b"Rotation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x31 as ::core::ffi::c_ushort,
        Desc: b"AFAssistLamp\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x32 as ::core::ffi::c_ushort,
        Desc: b"ColorMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x33 as ::core::ffi::c_ushort,
        Desc: b"BabyAge1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x34 as ::core::ffi::c_ushort,
        Desc: b"OpticalZoomMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x35 as ::core::ffi::c_ushort,
        Desc: b"ConversionLens\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x36 as ::core::ffi::c_ushort,
        Desc: b"TravelDay\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x39 as ::core::ffi::c_ushort,
        Desc: b"Contrast\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3a as ::core::ffi::c_ushort,
        Desc: b"WorldTimeLocation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3b as ::core::ffi::c_ushort,
        Desc: b"TextStamp1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3c as ::core::ffi::c_ushort,
        Desc: b"ProgramISO\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3d as ::core::ffi::c_ushort,
        Desc: b"AdvancedSceneType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3e as ::core::ffi::c_ushort,
        Desc: b"TextStamp2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3f as ::core::ffi::c_ushort,
        Desc: b"FacesDetected\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x40 as ::core::ffi::c_ushort,
        Desc: b"Saturation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x41 as ::core::ffi::c_ushort,
        Desc: b"Sharpness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x42 as ::core::ffi::c_ushort,
        Desc: b"FilmMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x44 as ::core::ffi::c_ushort,
        Desc: b"ColorTempKelvin\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x45 as ::core::ffi::c_ushort,
        Desc: b"BracketSettings\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x46 as ::core::ffi::c_ushort,
        Desc: b"WBAdjustAB\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x47 as ::core::ffi::c_ushort,
        Desc: b"WBAdjustGM\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x48 as ::core::ffi::c_ushort,
        Desc: b"FlashCurtain\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x49 as ::core::ffi::c_ushort,
        Desc: b"LongShutterNoiseReduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4b as ::core::ffi::c_ushort,
        Desc: b"ImageWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4c as ::core::ffi::c_ushort,
        Desc: b"ImageHeight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4d as ::core::ffi::c_ushort,
        Desc: b"AFPointPosition\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4e as ::core::ffi::c_ushort,
        Desc: b"FaceDetInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x51 as ::core::ffi::c_ushort,
        Desc: b"LensType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x52 as ::core::ffi::c_ushort,
        Desc: b"LensSerialNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x53 as ::core::ffi::c_ushort,
        Desc: b"AccessoryType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x54 as ::core::ffi::c_ushort,
        Desc: b"AccessorySerialNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x59 as ::core::ffi::c_ushort,
        Desc: b"Transform1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5d as ::core::ffi::c_ushort,
        Desc: b"IntelligentExposure\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x60 as ::core::ffi::c_ushort,
        Desc: b"LensFirmwareVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x61 as ::core::ffi::c_ushort,
        Desc: b"FaceRecInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x62 as ::core::ffi::c_ushort,
        Desc: b"FlashWarning\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x65 as ::core::ffi::c_ushort,
        Desc: b"Title\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x66 as ::core::ffi::c_ushort,
        Desc: b"BabyName\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x67 as ::core::ffi::c_ushort,
        Desc: b"Location\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x69 as ::core::ffi::c_ushort,
        Desc: b"Country\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6b as ::core::ffi::c_ushort,
        Desc: b"State\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6d as ::core::ffi::c_ushort,
        Desc: b"City\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6f as ::core::ffi::c_ushort,
        Desc: b"Landmark\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x70 as ::core::ffi::c_ushort,
        Desc: b"IntelligentResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x77 as ::core::ffi::c_ushort,
        Desc: b"BurstSheed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x79 as ::core::ffi::c_ushort,
        Desc: b"IntelligentDRange\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7c as ::core::ffi::c_ushort,
        Desc: b"ClearRetouch\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x80 as ::core::ffi::c_ushort,
        Desc: b"City2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x86 as ::core::ffi::c_ushort,
        Desc: b"ManometerPressure\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x89 as ::core::ffi::c_ushort,
        Desc: b"PhotoStyle\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8a as ::core::ffi::c_ushort,
        Desc: b"ShadingCompensation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8c as ::core::ffi::c_ushort,
        Desc: b"AccelerometerZ\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8d as ::core::ffi::c_ushort,
        Desc: b"AccelerometerX\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8e as ::core::ffi::c_ushort,
        Desc: b"AccelerometerY\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8f as ::core::ffi::c_ushort,
        Desc: b"CameraOrientation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x90 as ::core::ffi::c_ushort,
        Desc: b"RollAngle\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x91 as ::core::ffi::c_ushort,
        Desc: b"PitchAngle\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x93 as ::core::ffi::c_ushort,
        Desc: b"SweepPanoramaDirection\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x94 as ::core::ffi::c_ushort,
        Desc: b"PanoramaFieldOfView\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x96 as ::core::ffi::c_ushort,
        Desc: b"TimerRecording\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9d as ::core::ffi::c_ushort,
        Desc: b"InternalNDFilter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9e as ::core::ffi::c_ushort,
        Desc: b"HDR\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9f as ::core::ffi::c_ushort,
        Desc: b"ShutterType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa3 as ::core::ffi::c_ushort,
        Desc: b"ClearRetouchValue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xab as ::core::ffi::c_ushort,
        Desc: b"TouchAE\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe00 as ::core::ffi::c_ushort,
        Desc: b"PrintIM\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8000 as ::core::ffi::c_ushort,
        Desc: b"MakerNoteVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8001 as ::core::ffi::c_ushort,
        Desc: b"SceneMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8004 as ::core::ffi::c_ushort,
        Desc: b"WBRedLevel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8005 as ::core::ffi::c_ushort,
        Desc: b"WBGreenLevel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8006 as ::core::ffi::c_ushort,
        Desc: b"WBBlueLevel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8007 as ::core::ffi::c_ushort,
        Desc: b"FlashFired\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8008 as ::core::ffi::c_ushort,
        Desc: b"TextStamp3\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8009 as ::core::ffi::c_ushort,
        Desc: b"TextStamp4\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8010 as ::core::ffi::c_ushort,
        Desc: b"BabyAge2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8012 as ::core::ffi::c_ushort,
        Desc: b"Transform2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_DJI: [tag_info_type; 13] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"Make\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"SpeedX\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"SpeedY\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5 as ::core::ffi::c_ushort,
        Desc: b"SpeedZ\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"Pitch\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"Yaw\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8 as ::core::ffi::c_ushort,
        Desc: b"Roll\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9 as ::core::ffi::c_ushort,
        Desc: b"CameraPitch\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa as ::core::ffi::c_ushort,
        Desc: b"CameraYaw\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb as ::core::ffi::c_ushort,
        Desc: b"CameraRoll\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_SONY: [tag_info_type; 54] = [
    tag_info_type {
        Tag: 0x102 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x104 as ::core::ffi::c_ushort,
        Desc: b"FlashExposureComp\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x105 as ::core::ffi::c_ushort,
        Desc: b"Teleconverter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x112 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalanceFineTune\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x114 as ::core::ffi::c_ushort,
        Desc: b"CameraSettings\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x115 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x116 as ::core::ffi::c_ushort,
        Desc: b"ExtraInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe00 as ::core::ffi::c_ushort,
        Desc: b"PrintIM\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1000 as ::core::ffi::c_ushort,
        Desc: b"MultiBurstMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1001 as ::core::ffi::c_ushort,
        Desc: b"MultiBurstImageWidth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1002 as ::core::ffi::c_ushort,
        Desc: b"MultiBurstImageHeight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1003 as ::core::ffi::c_ushort,
        Desc: b"Panorama\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2001 as ::core::ffi::c_ushort,
        Desc: b"PreviewImage\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2002 as ::core::ffi::c_ushort,
        Desc: b"Rating\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2004 as ::core::ffi::c_ushort,
        Desc: b"Contrast\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2005 as ::core::ffi::c_ushort,
        Desc: b"Saturation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2006 as ::core::ffi::c_ushort,
        Desc: b"Sharpness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2007 as ::core::ffi::c_ushort,
        Desc: b"Brightness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2008 as ::core::ffi::c_ushort,
        Desc: b"LongExposureNoiseReduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2009 as ::core::ffi::c_ushort,
        Desc: b"HighISONoiseReduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x200a as ::core::ffi::c_ushort,
        Desc: b"AutoHDR\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3000 as ::core::ffi::c_ushort,
        Desc: b"ShotInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb000 as ::core::ffi::c_ushort,
        Desc: b"FileFormat\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb001 as ::core::ffi::c_ushort,
        Desc: b"SonyModelID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb020 as ::core::ffi::c_ushort,
        Desc: b"ColorReproduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb021 as ::core::ffi::c_ushort,
        Desc: b"ColorTemperature\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb022 as ::core::ffi::c_ushort,
        Desc: b"ColorCompensationFilter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb023 as ::core::ffi::c_ushort,
        Desc: b"SceneMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb024 as ::core::ffi::c_ushort,
        Desc: b"ZoneMatching\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb025 as ::core::ffi::c_ushort,
        Desc: b"DynamicRangeOptimizer\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb026 as ::core::ffi::c_ushort,
        Desc: b"ImageStabilization\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb027 as ::core::ffi::c_ushort,
        Desc: b"LensID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb028 as ::core::ffi::c_ushort,
        Desc: b"MinoltaMakerNote\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb029 as ::core::ffi::c_ushort,
        Desc: b"ColorMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb02b as ::core::ffi::c_ushort,
        Desc: b"FullImageSize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb02c as ::core::ffi::c_ushort,
        Desc: b"PreviewImageSize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb040 as ::core::ffi::c_ushort,
        Desc: b"Macro\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb041 as ::core::ffi::c_ushort,
        Desc: b"ExposureMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb042 as ::core::ffi::c_ushort,
        Desc: b"FocusMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb043 as ::core::ffi::c_ushort,
        Desc: b"AFMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb044 as ::core::ffi::c_ushort,
        Desc: b"AFIlluminator\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb047 as ::core::ffi::c_ushort,
        Desc: b"JPEGQuality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb048 as ::core::ffi::c_ushort,
        Desc: b"FlashLevel\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb049 as ::core::ffi::c_ushort,
        Desc: b"ReleaseMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb04a as ::core::ffi::c_ushort,
        Desc: b"SequenceNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb04b as ::core::ffi::c_ushort,
        Desc: b"AntiBlur\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb04e as ::core::ffi::c_ushort,
        Desc: b"FocusMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb04f as ::core::ffi::c_ushort,
        Desc: b"DynamicRangeOptimizer\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb050 as ::core::ffi::c_ushort,
        Desc: b"HighISONoiseReduction2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb052 as ::core::ffi::c_ushort,
        Desc: b"IntelligentAuto\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb054 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_PENTAX: [tag_info_type; 84] = [
    tag_info_type {
        Tag: 0 as ::core::ffi::c_ushort,
        Desc: b"Version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"Mode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"PreviewResolution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"PreviewLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"PreviewOffset\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5 as ::core::ffi::c_ushort,
        Desc: b"ModelID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"Date\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"Time\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9 as ::core::ffi::c_ushort,
        Desc: b"Size\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xc as ::core::ffi::c_ushort,
        Desc: b"Flash\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xd as ::core::ffi::c_ushort,
        Desc: b"Focus\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe as ::core::ffi::c_ushort,
        Desc: b"AFPoint\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf as ::core::ffi::c_ushort,
        Desc: b"AFPointInFocus\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x12 as ::core::ffi::c_ushort,
        Desc: b"ExposureTime\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x13 as ::core::ffi::c_ushort,
        Desc: b"FNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14 as ::core::ffi::c_ushort,
        Desc: b"ISO\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x16 as ::core::ffi::c_ushort,
        Desc: b"ExposureCompensation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x17 as ::core::ffi::c_ushort,
        Desc: b"MeteringMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x18 as ::core::ffi::c_ushort,
        Desc: b"AutoBracketing\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x19 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1a as ::core::ffi::c_ushort,
        Desc: b"WhiteBalanceMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1b as ::core::ffi::c_ushort,
        Desc: b"BlueBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1c as ::core::ffi::c_ushort,
        Desc: b"RedBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1d as ::core::ffi::c_ushort,
        Desc: b"FocalLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1e as ::core::ffi::c_ushort,
        Desc: b"DigitalZoom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1f as ::core::ffi::c_ushort,
        Desc: b"Saturation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20 as ::core::ffi::c_ushort,
        Desc: b"Contrast\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x21 as ::core::ffi::c_ushort,
        Desc: b"Sharpness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x22 as ::core::ffi::c_ushort,
        Desc: b"Location\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x23 as ::core::ffi::c_ushort,
        Desc: b"Hometown\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x24 as ::core::ffi::c_ushort,
        Desc: b"Destination\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x25 as ::core::ffi::c_ushort,
        Desc: b"HometownDST\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x26 as ::core::ffi::c_ushort,
        Desc: b"DestinationDST\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x27 as ::core::ffi::c_ushort,
        Desc: b"DSPFirmwareVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x28 as ::core::ffi::c_ushort,
        Desc: b"CPUFirmwareVersion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x29 as ::core::ffi::c_ushort,
        Desc: b"FrameNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2d as ::core::ffi::c_ushort,
        Desc: b"EffectiveLV\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x32 as ::core::ffi::c_ushort,
        Desc: b"ImageProcessing\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x33 as ::core::ffi::c_ushort,
        Desc: b"PictureMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x34 as ::core::ffi::c_ushort,
        Desc: b"DriveMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x37 as ::core::ffi::c_ushort,
        Desc: b"ColorSpace\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x38 as ::core::ffi::c_ushort,
        Desc: b"ImageAreaOffset\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x39 as ::core::ffi::c_ushort,
        Desc: b"RawImageSize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3e as ::core::ffi::c_ushort,
        Desc: b"PreviewImageBorders\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3f as ::core::ffi::c_ushort,
        Desc: b"LensType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x40 as ::core::ffi::c_ushort,
        Desc: b"SensitivityAdjust\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x41 as ::core::ffi::c_ushort,
        Desc: b"DigitalFilter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x47 as ::core::ffi::c_ushort,
        Desc: b"Temperature\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x48 as ::core::ffi::c_ushort,
        Desc: b"AELock\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x49 as ::core::ffi::c_ushort,
        Desc: b"NoiseReduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4d as ::core::ffi::c_ushort,
        Desc: b"FlashExposureCompensation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4f as ::core::ffi::c_ushort,
        Desc: b"ImageTone\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x50 as ::core::ffi::c_ushort,
        Desc: b"ColorTemperature\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5c as ::core::ffi::c_ushort,
        Desc: b"ShakeReduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5d as ::core::ffi::c_ushort,
        Desc: b"ShutterCount\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x69 as ::core::ffi::c_ushort,
        Desc: b"DynamicRangeExpansion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x71 as ::core::ffi::c_ushort,
        Desc: b"HighISONoiseReduction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x72 as ::core::ffi::c_ushort,
        Desc: b"AFAdjustment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x200 as ::core::ffi::c_ushort,
        Desc: b"BlackPoint\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x201 as ::core::ffi::c_ushort,
        Desc: b"WhitePoint\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x205 as ::core::ffi::c_ushort,
        Desc: b"ShotInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x206 as ::core::ffi::c_ushort,
        Desc: b"AEInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x207 as ::core::ffi::c_ushort,
        Desc: b"LensInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x208 as ::core::ffi::c_ushort,
        Desc: b"FlashInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x209 as ::core::ffi::c_ushort,
        Desc: b"AEMeteringSegments\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20a as ::core::ffi::c_ushort,
        Desc: b"FlashADump\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20b as ::core::ffi::c_ushort,
        Desc: b"FlashBDump\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20d as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsDaylight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20e as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsShade\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20f as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsCloudy\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x210 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsTungsten\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x211 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsFluorescentD\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x212 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsFluorescentN\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x213 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsFluorescentW\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x214 as ::core::ffi::c_ushort,
        Desc: b"WB_RGGBLevelsFlash\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x215 as ::core::ffi::c_ushort,
        Desc: b"CameraInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x216 as ::core::ffi::c_ushort,
        Desc: b"BatteryInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x21f as ::core::ffi::c_ushort,
        Desc: b"AFInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x222 as ::core::ffi::c_ushort,
        Desc: b"ColorInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x229 as ::core::ffi::c_ushort,
        Desc: b"SerialNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_MINOLTA: [tag_info_type; 30] = [
    tag_info_type {
        Tag: 0 as ::core::ffi::c_ushort,
        Desc: b"Version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"CameraSettingsStdOld\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"CameraSettingsStdNew\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"CameraSettings7D\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x18 as ::core::ffi::c_ushort,
        Desc: b"ImageStabilizationData\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x20 as ::core::ffi::c_ushort,
        Desc: b"WBInfoA100\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x40 as ::core::ffi::c_ushort,
        Desc: b"CompressedImageSize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x81 as ::core::ffi::c_ushort,
        Desc: b"Thumbnail\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x88 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailOffset\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x89 as ::core::ffi::c_ushort,
        Desc: b"ThumbnailLength\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x100 as ::core::ffi::c_ushort,
        Desc: b"SceneMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x101 as ::core::ffi::c_ushort,
        Desc: b"ColorMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x102 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x104 as ::core::ffi::c_ushort,
        Desc: b"FlashExposureComp\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x105 as ::core::ffi::c_ushort,
        Desc: b"Teleconverter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x107 as ::core::ffi::c_ushort,
        Desc: b"ImageStabilization\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x109 as ::core::ffi::c_ushort,
        Desc: b"RawAndJpgRecording\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10a as ::core::ffi::c_ushort,
        Desc: b"ZoneMatching\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10b as ::core::ffi::c_ushort,
        Desc: b"ColorTemperature\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10c as ::core::ffi::c_ushort,
        Desc: b"LensID\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x111 as ::core::ffi::c_ushort,
        Desc: b"ColorCompensationFilter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x112 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalanceFineTune\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x113 as ::core::ffi::c_ushort,
        Desc: b"ImageStabilizationA100\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x114 as ::core::ffi::c_ushort,
        Desc: b"CameraSettings5D\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x115 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe00 as ::core::ffi::c_ushort,
        Desc: b"PrintIM\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf00 as ::core::ffi::c_ushort,
        Desc: b"CameraSettingsZ1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_SIGMA: [tag_info_type; 26] = [
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"SerialNumber\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x3 as ::core::ffi::c_ushort,
        Desc: b"DriveMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x4 as ::core::ffi::c_ushort,
        Desc: b"ResolutionMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x5 as ::core::ffi::c_ushort,
        Desc: b"AutofocusMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x6 as ::core::ffi::c_ushort,
        Desc: b"FocusSetting\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x7 as ::core::ffi::c_ushort,
        Desc: b"WhiteBalance\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x8 as ::core::ffi::c_ushort,
        Desc: b"ExposureMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x9 as ::core::ffi::c_ushort,
        Desc: b"MeteringMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xa as ::core::ffi::c_ushort,
        Desc: b"LensRange\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xb as ::core::ffi::c_ushort,
        Desc: b"ColorSpace\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xc as ::core::ffi::c_ushort,
        Desc: b"Exposure\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xd as ::core::ffi::c_ushort,
        Desc: b"Contrast\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe as ::core::ffi::c_ushort,
        Desc: b"Shadow\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xf as ::core::ffi::c_ushort,
        Desc: b"Highlight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x10 as ::core::ffi::c_ushort,
        Desc: b"Saturation\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x11 as ::core::ffi::c_ushort,
        Desc: b"Sharpness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x12 as ::core::ffi::c_ushort,
        Desc: b"FillLight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x14 as ::core::ffi::c_ushort,
        Desc: b"ColorAdjustment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x15 as ::core::ffi::c_ushort,
        Desc: b"AdjustmentMode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x16 as ::core::ffi::c_ushort,
        Desc: b"Quality\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x17 as ::core::ffi::c_ushort,
        Desc: b"Firmware\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x18 as ::core::ffi::c_ushort,
        Desc: b"Software\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x19 as ::core::ffi::c_ushort,
        Desc: b"AutoBracket\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_KYOCERA: [tag_info_type; 5] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"FormatThumbnail\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe00 as ::core::ffi::c_ushort,
        Desc: b"PrintImageMatchingInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
static mut tag_table_VND_RICOH: [tag_info_type; 7] = [
    tag_info_type {
        Tag: 0x1 as ::core::ffi::c_ushort,
        Desc: b"MakerNoteDataType\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2 as ::core::ffi::c_ushort,
        Desc: b"Version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0xe00 as ::core::ffi::c_ushort,
        Desc: b"PrintImageMatchingInfo\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: 0x2001 as ::core::ffi::c_ushort,
        Desc: b"RicohCameraInfoMakerNoteSubIFD\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_NONE as ::core::ffi::c_ushort,
        Desc: b"No tag value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_COMPUTED_VALUE as ::core::ffi::c_ushort,
        Desc: b"Computed value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    tag_info_type {
        Tag: TAG_END_OF_LIST as ::core::ffi::c_ushort,
        Desc: b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
];
pub const REQUIRES_CUSTOM_PARSING: *mut ::core::ffi::c_void = NULL_0;
static mut maker_note_array: [maker_note_type; 21] = unsafe {
    [
        maker_note_type {
            tag_table: &raw const tag_table_VND_CANON as tag_table_type,
            make: b"Canon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: ::core::ptr::null::<::core::ffi::c_char>()
                as *mut ::core::ffi::c_char,
            id_string_len: 0 as ::core::ffi::c_int,
            offset: 0 as ::core::ffi::c_int,
            byte_order: MN_ORDER_INTEL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_CASIO as tag_table_type,
            make: b"CASIO\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: ::core::ptr::null::<::core::ffi::c_char>()
                as *mut ::core::ffi::c_char,
            id_string_len: 0 as ::core::ffi::c_int,
            offset: 0 as ::core::ffi::c_int,
            byte_order: MN_ORDER_MOTOROLA,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_FUJI as tag_table_type,
            make: b"FUJIFILM\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"FUJIFILM\x0C\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 12 as ::core::ffi::c_int,
            offset: 12 as ::core::ffi::c_int,
            byte_order: MN_ORDER_INTEL,
            offset_mode: MN_OFFSET_MAKER,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_NIKON as tag_table_type,
            make: b"NIKON\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"Nikon\0\x01\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 8 as ::core::ffi::c_int,
            offset: 8 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_NIKON_990 as tag_table_type,
            make: b"NIKON\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: ::core::ptr::null::<::core::ffi::c_char>()
                as *mut ::core::ffi::c_char,
            id_string_len: 0 as ::core::ffi::c_int,
            offset: 0 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_OLYMPUS as tag_table_type,
            make: b"OLYMPUS OPTICAL CO.,LTD\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"OLYMP\0\x01\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 8 as ::core::ffi::c_int,
            offset: 8 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_SAMSUNG as tag_table_type,
            make: b"SAMSUNG\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: ::core::ptr::null::<::core::ffi::c_char>()
                as *mut ::core::ffi::c_char,
            id_string_len: 0 as ::core::ffi::c_int,
            offset: 0 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_PANASONIC as tag_table_type,
            make: b"Panasonic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"Panasonic\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 12 as ::core::ffi::c_int,
            offset: 12 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: ::core::ptr::null::<tag_info_type>(),
            make: b"DJI\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"[ae_dbg_info:\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 13 as ::core::ffi::c_int,
            offset: 13 as ::core::ffi::c_int,
            byte_order: MN_ORDER_MOTOROLA,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_DJI as tag_table_type,
            make: b"DJI\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: ::core::ptr::null::<::core::ffi::c_char>()
                as *mut ::core::ffi::c_char,
            id_string_len: 0 as ::core::ffi::c_int,
            offset: 0 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_SONY as tag_table_type,
            make: b"SONY\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"SONY DSC \0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 12 as ::core::ffi::c_int,
            offset: 12 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_SONY as tag_table_type,
            make: b"SONY\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: ::core::ptr::null::<::core::ffi::c_char>()
                as *mut ::core::ffi::c_char,
            id_string_len: 0 as ::core::ffi::c_int,
            offset: 0 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_PENTAX as tag_table_type,
            make: b"PENTAX\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"AOC\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 6 as ::core::ffi::c_int,
            offset: 6 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_MINOLTA as tag_table_type,
            make: b"Minolta, KONICA MINOLTA\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: ::core::ptr::null::<::core::ffi::c_char>()
                as *mut ::core::ffi::c_char,
            id_string_len: 0 as ::core::ffi::c_int,
            offset: 0 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_SIGMA as tag_table_type,
            make: b"SIGMA, FOVEON\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"SIGMA\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 10 as ::core::ffi::c_int,
            offset: 10 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_SIGMA as tag_table_type,
            make: b"SIGMA, FOVEON\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"FOVEON\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 10 as ::core::ffi::c_int,
            offset: 10 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_KYOCERA as tag_table_type,
            make: b"KYOCERA, CONTAX\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"KYOCERA            \0\0\0\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            id_string_len: 22 as ::core::ffi::c_int,
            offset: 22 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_MAKER,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_RICOH as tag_table_type,
            make: b"RICOH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"Ricoh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 5 as ::core::ffi::c_int,
            offset: 5 as ::core::ffi::c_int,
            byte_order: MN_ORDER_MOTOROLA,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_RICOH as tag_table_type,
            make: b"RICOH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"RICOH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 5 as ::core::ffi::c_int,
            offset: 5 as ::core::ffi::c_int,
            byte_order: MN_ORDER_MOTOROLA,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_OLYMPUS as tag_table_type,
            make: b"AGFA\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"AGFA \0\x01\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 8 as ::core::ffi::c_int,
            offset: 8 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
        maker_note_type {
            tag_table: &raw const tag_table_VND_OLYMPUS as tag_table_type,
            make: b"EPSON\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string: b"EPSON\0\x01\0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            id_string_len: 8 as ::core::ffi::c_int,
            offset: 8 as ::core::ffi::c_int,
            byte_order: MN_ORDER_NORMAL,
            offset_mode: MN_OFFSET_NORMAL,
        },
    ]
};
unsafe extern "C" fn exif_make_tag_ht(
    mut tag_table: *const tag_info_type,
) -> *mut HashTable {
    let mut ht: *mut HashTable = malloc(::core::mem::size_of::<HashTable>() as size_t)
        as *mut HashTable;
    _zend_hash_init(ht, 0 as uint32_t, None, 1 as ::core::ffi::c_int != 0);
    while (*tag_table).Tag as ::core::ffi::c_int != TAG_END_OF_LIST {
        if zend_hash_index_add_ptr(
                ht,
                (*tag_table).Tag as zend_ulong,
                (*tag_table).Desc as *mut ::core::ffi::c_void,
            )
            .is_null()
        {
            zend_error(
                E_CORE_ERROR,
                b"Duplicate tag %x\0" as *const u8 as *const ::core::ffi::c_char,
                (*tag_table).Tag as ::core::ffi::c_int,
            );
        }
        tag_table = tag_table.offset(1);
    }
    return ht;
}
unsafe extern "C" fn exif_tag_ht_dtor(mut zv: *mut zval) {
    let mut ht: *mut HashTable = (*zv).value.ptr as *mut HashTable;
    zend_hash_destroy(ht);
    free(ht as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn exif_get_tag_ht(
    mut tag_table: *const tag_info_type,
) -> *mut HashTable {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if php_zend_type_core::ptr_is_absent(exif_globals.tag_table_cache.is_null()) {
        exif_globals.tag_table_cache = malloc(
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
        _zend_hash_init(
            exif_globals.tag_table_cache,
            0 as uint32_t,
            Some(exif_tag_ht_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
    }
    ht = zend_hash_index_find_ptr(exif_globals.tag_table_cache, tag_table as zend_ulong)
        as *mut HashTable;
    if php_zend_type_core::ptr_is_present(ht.is_null()) {
        return ht;
    }
    ht = exif_make_tag_ht(tag_table);
    zend_hash_index_add_new_ptr(
        exif_globals.tag_table_cache,
        tag_table as zend_ulong,
        ht as *mut ::core::ffi::c_void,
    );
    return ht;
}
unsafe extern "C" fn exif_get_tagname(
    mut tag_num: ::core::ffi::c_int,
    mut tag_table: tag_table_type,
) -> *mut ::core::ffi::c_char {
    return zend_hash_index_find_ptr(
        exif_get_tag_ht(tag_table as *const tag_info_type),
        tag_num as zend_ulong,
    ) as *mut ::core::ffi::c_char;
}
unsafe extern "C" fn exif_get_tagname_debug(
    mut tag_num: ::core::ffi::c_int,
    mut tag_table: tag_table_type,
) -> *mut ::core::ffi::c_char {
    let mut desc: *mut ::core::ffi::c_char = zend_hash_index_find_ptr(
        exif_get_tag_ht(tag_table as *const tag_info_type),
        tag_num as zend_ulong,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(desc.is_null()) {
        return desc;
    }
    return b"UndefinedTag\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
}
unsafe extern "C" fn exif_get_tagname_key(
    mut tag_num: ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: size_t,
    mut tag_table: tag_table_type,
) -> *mut ::core::ffi::c_char {
    let mut desc: *mut ::core::ffi::c_char = zend_hash_index_find_ptr(
        exif_get_tag_ht(tag_table as *const tag_info_type),
        tag_num as zend_ulong,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(desc.is_null()) {
        return desc;
    }
    ap_php_snprintf(
        buf,
        buf_size,
        b"UndefinedTag:0x%04X\0" as *const u8 as *const ::core::ffi::c_char,
        tag_num,
    );
    return buf;
}
unsafe extern "C" fn php_jpg_get16(
    mut value: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return (*(value as *mut uchar).offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | *(value as *mut uchar).offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int;
}
unsafe extern "C" fn php_ifd_get16u(
    mut value: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(motorola_intel) {
        return (*(value as *mut uchar).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | *(value as *mut uchar).offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
    } else {
        return (*(value as *mut uchar).offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | *(value as *mut uchar).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
    };
}
unsafe extern "C" fn php_ifd_get16s(
    mut value: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_short {
    return php_ifd_get16u(value, motorola_intel) as ::core::ffi::c_short;
}
unsafe extern "C" fn php_ifd_get32u(
    mut void_value: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_uint {
    let mut value: *mut uchar = void_value as *mut uchar;
    if php_zend_type_core::value_is_nonzero(motorola_intel) {
        return (*value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int
            | (*value.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int
            | (*value.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int
            | *value.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint
    } else {
        return (*value.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int
            | (*value.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 16 as ::core::ffi::c_int
            | (*value.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 8 as ::core::ffi::c_int
            | *value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn php_ifd_get64u(
    mut void_value: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> uint64_t {
    let mut value: *mut uchar = void_value as *mut uchar;
    if php_zend_type_core::value_is_nonzero(motorola_intel) {
        return (*value.offset(0 as ::core::ffi::c_int as isize) as uint64_t)
            << 56 as ::core::ffi::c_int
            | (*value.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
                << 48 as ::core::ffi::c_int
            | (*value.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
                << 40 as ::core::ffi::c_int
            | (*value.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
                << 32 as ::core::ffi::c_int
            | (*value.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
                << 24 as ::core::ffi::c_int
            | (*value.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
                << 16 as ::core::ffi::c_int
            | (*value.offset(6 as ::core::ffi::c_int as isize) as uint64_t)
                << 8 as ::core::ffi::c_int
            | *value.offset(7 as ::core::ffi::c_int as isize) as uint64_t
    } else {
        return (*value.offset(7 as ::core::ffi::c_int as isize) as uint64_t)
            << 56 as ::core::ffi::c_int
            | (*value.offset(6 as ::core::ffi::c_int as isize) as uint64_t)
                << 48 as ::core::ffi::c_int
            | (*value.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
                << 40 as ::core::ffi::c_int
            | (*value.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
                << 32 as ::core::ffi::c_int
            | (*value.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
                << 24 as ::core::ffi::c_int
            | (*value.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
                << 16 as ::core::ffi::c_int
            | (*value.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
                << 8 as ::core::ffi::c_int
            | *value.offset(0 as ::core::ffi::c_int as isize) as uint64_t
    };
}
unsafe extern "C" fn php_ifd_get32s(
    mut value: *mut ::core::ffi::c_void,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_uint {
    return php_ifd_get32u(value, motorola_intel) as ::core::ffi::c_int
        as ::core::ffi::c_uint;
}
unsafe extern "C" fn php_ifd_set16u(
    mut data: *mut ::core::ffi::c_char,
    mut value: ::core::ffi::c_uint,
    mut motorola_intel: ::core::ffi::c_int,
) {
    if php_zend_type_core::value_is_nonzero(motorola_intel) {
        *data.offset(0 as ::core::ffi::c_int as isize) = ((value
            & 0xff00 as ::core::ffi::c_uint) >> 8 as ::core::ffi::c_int)
            as ::core::ffi::c_char;
        *data.offset(1 as ::core::ffi::c_int as isize) = (value
            & 0xff as ::core::ffi::c_uint) as ::core::ffi::c_char;
    } else {
        *data.offset(1 as ::core::ffi::c_int as isize) = ((value
            & 0xff00 as ::core::ffi::c_uint) >> 8 as ::core::ffi::c_int)
            as ::core::ffi::c_char;
        *data.offset(0 as ::core::ffi::c_int as isize) = (value
            & 0xff as ::core::ffi::c_uint) as ::core::ffi::c_char;
    };
}
unsafe extern "C" fn php_ifd_set32u(
    mut data: *mut ::core::ffi::c_char,
    mut value: size_t,
    mut motorola_intel: ::core::ffi::c_int,
) {
    if php_zend_type_core::value_is_nonzero(motorola_intel) {
        *data.offset(0 as ::core::ffi::c_int as isize) = ((value
            & 0xff000000 as ::core::ffi::c_uint as size_t) >> 24 as ::core::ffi::c_int)
            as ::core::ffi::c_char;
        *data.offset(1 as ::core::ffi::c_int as isize) = ((value
            & 0xff0000 as ::core::ffi::c_int as size_t) >> 16 as ::core::ffi::c_int)
            as ::core::ffi::c_char;
        *data.offset(2 as ::core::ffi::c_int as isize) = ((value & 0xff00 as size_t)
            >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *data.offset(3 as ::core::ffi::c_int as isize) = (value & 0xff as size_t)
            as ::core::ffi::c_char;
    } else {
        *data.offset(3 as ::core::ffi::c_int as isize) = ((value
            & 0xff000000 as ::core::ffi::c_uint as size_t) >> 24 as ::core::ffi::c_int)
            as ::core::ffi::c_char;
        *data.offset(2 as ::core::ffi::c_int as isize) = ((value
            & 0xff0000 as ::core::ffi::c_int as size_t) >> 16 as ::core::ffi::c_int)
            as ::core::ffi::c_char;
        *data.offset(1 as ::core::ffi::c_int as isize) = ((value & 0xff00 as size_t)
            >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *data.offset(0 as ::core::ffi::c_int as isize) = (value & 0xff as size_t)
            as ::core::ffi::c_char;
    };
}
unsafe extern "C" fn php_ifd_get_float(
    mut data: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_float {
    let mut u: C2RustUnnamed_16 = C2RustUnnamed_16 { i: 0 };
    u.i = php_ifd_get32u(data as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int)
        as uint32_t;
    return u.f;
}
unsafe extern "C" fn php_ifd_get_double(
    mut data: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut u: C2RustUnnamed_15 = C2RustUnnamed_15 { i: 0 };
    u.i = php_ifd_get64u(data as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int);
    return u.f;
}
unsafe extern "C" fn exif_convert_any_format(
    mut value: *mut ::core::ffi::c_void,
    mut format: ::core::ffi::c_int,
    mut motorola_intel: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut s_den: ::core::ffi::c_int = 0;
    let mut u_den: ::core::ffi::c_uint = 0;
    match format {
        TAG_FMT_SBYTE => {
            return *(value as *mut ::core::ffi::c_schar) as ::core::ffi::c_double;
        }
        TAG_FMT_BYTE => return *(value as *mut uchar) as ::core::ffi::c_double,
        TAG_FMT_USHORT => {
            return php_ifd_get16u(value, motorola_intel) as ::core::ffi::c_double;
        }
        TAG_FMT_ULONG => {
            return php_ifd_get32u(value, motorola_intel) as ::core::ffi::c_double;
        }
        TAG_FMT_URATIONAL => {
            u_den = php_ifd_get32u(
                (value as *mut ::core::ffi::c_char)
                    .offset(4 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                motorola_intel,
            );
            if u_den == 0 as ::core::ffi::c_uint {
                return 0 as ::core::ffi::c_int as ::core::ffi::c_double
            } else {
                return php_ifd_get32u(value, motorola_intel) as ::core::ffi::c_double
                    / u_den as ::core::ffi::c_double
            }
        }
        TAG_FMT_SRATIONAL => {
            s_den = php_ifd_get32s(
                (value as *mut ::core::ffi::c_char)
                    .offset(4 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                motorola_intel,
            ) as ::core::ffi::c_int;
            if s_den == 0 as ::core::ffi::c_int {
                return 0 as ::core::ffi::c_int as ::core::ffi::c_double
            } else {
                return php_ifd_get32s(value, motorola_intel) as ::core::ffi::c_double
                    / s_den as ::core::ffi::c_double
            }
        }
        TAG_FMT_SSHORT => {
            return php_ifd_get16u(value, motorola_intel) as ::core::ffi::c_short
                as ::core::ffi::c_double;
        }
        TAG_FMT_SLONG => {
            return php_ifd_get32s(value, motorola_intel) as ::core::ffi::c_double;
        }
        TAG_FMT_SINGLE => {
            return php_ifd_get_float(value as *mut ::core::ffi::c_char)
                as ::core::ffi::c_double;
        }
        TAG_FMT_DOUBLE => return php_ifd_get_double(value as *mut ::core::ffi::c_char),
        _ => {}
    }
    return 0 as ::core::ffi::c_int as ::core::ffi::c_double;
}
unsafe extern "C" fn exif_rewrite_tag_format_to_unsigned(
    mut format: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    match format {
        TAG_FMT_SBYTE => return TAG_FMT_BYTE,
        TAG_FMT_SRATIONAL => return TAG_FMT_URATIONAL,
        TAG_FMT_SSHORT => return TAG_FMT_USHORT,
        TAG_FMT_SLONG => return TAG_FMT_ULONG,
        _ => {}
    }
    return format;
}
unsafe extern "C" fn float_to_size_t(mut x: ::core::ffi::c_float) -> size_t {
    if x < 0.0f32 || php_zend_type_core::value_is_nonzero(x.is_nan() as i32) {
        return 0 as size_t
    } else if x > SIZE_MAX as ::core::ffi::c_float {
        return SIZE_MAX as size_t
    } else {
        return x as size_t
    };
}
unsafe extern "C" fn double_to_size_t(mut x: ::core::ffi::c_double) -> size_t {
    if x < 0.0f64 || php_zend_type_core::value_is_nonzero(x.is_nan() as i32) {
        return 0 as size_t
    } else if x > SIZE_MAX as ::core::ffi::c_double {
        return SIZE_MAX as size_t
    } else {
        return x as size_t
    };
}
unsafe extern "C" fn exif_convert_any_to_int(
    mut value: *mut ::core::ffi::c_void,
    mut format: ::core::ffi::c_int,
    mut motorola_intel: ::core::ffi::c_int,
) -> size_t {
    match format {
        TAG_FMT_SBYTE => return *(value as *mut ::core::ffi::c_schar) as size_t,
        TAG_FMT_BYTE => return *(value as *mut uchar) as size_t,
        TAG_FMT_USHORT => return php_ifd_get16u(value, motorola_intel) as size_t,
        TAG_FMT_ULONG => return php_ifd_get32u(value, motorola_intel) as size_t,
        TAG_FMT_URATIONAL => {
            let mut u_den: ::core::ffi::c_uint = php_ifd_get32u(
                (value as *mut ::core::ffi::c_char)
                    .offset(4 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                motorola_intel,
            );
            if u_den == 0 as ::core::ffi::c_uint {
                return 0 as size_t
            } else {
                return php_ifd_get32u(value, motorola_intel).wrapping_div(u_den)
                    as size_t
            }
        }
        TAG_FMT_SRATIONAL => {
            let mut s_num: ::core::ffi::c_int = php_ifd_get32s(value, motorola_intel)
                as ::core::ffi::c_int;
            let mut s_den: ::core::ffi::c_int = php_ifd_get32s(
                (value as *mut ::core::ffi::c_char)
                    .offset(4 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                motorola_intel,
            ) as ::core::ffi::c_int;
            if s_den == 0 as ::core::ffi::c_int {
                return 0 as size_t
            } else if s_num == INT_MIN && s_den == -(1 as ::core::ffi::c_int) {
                return INT_MAX as size_t
            } else {
                return (s_num / s_den) as size_t
            }
        }
        TAG_FMT_SSHORT => return php_ifd_get16u(value, motorola_intel) as size_t,
        TAG_FMT_SLONG => return php_ifd_get32s(value, motorola_intel) as size_t,
        TAG_FMT_SINGLE => {
            return float_to_size_t(php_ifd_get_float(value as *mut ::core::ffi::c_char));
        }
        TAG_FMT_DOUBLE => {
            return double_to_size_t(
                php_ifd_get_double(value as *mut ::core::ffi::c_char),
            );
        }
        _ => {}
    }
    return 0 as size_t;
}
pub const SECTION_FILE: ::core::ffi::c_int = 0;
pub const SECTION_COMPUTED: ::core::ffi::c_int = 1;
pub const SECTION_ANY_TAG: ::core::ffi::c_int = 2;
pub const SECTION_IFD0: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SECTION_THUMBNAIL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SECTION_COMMENT: ::core::ffi::c_int = 5;
pub const SECTION_APP0: ::core::ffi::c_int = 6;
pub const SECTION_EXIF: ::core::ffi::c_int = 7;
pub const SECTION_FPIX: ::core::ffi::c_int = 8;
pub const SECTION_GPS: ::core::ffi::c_int = 9;
pub const SECTION_INTEROP: ::core::ffi::c_int = 10;
pub const SECTION_APP12: ::core::ffi::c_int = 11;
pub const SECTION_WINXP: ::core::ffi::c_int = 12;
pub const SECTION_MAKERNOTE: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const SECTION_COUNT: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const FOUND_FILE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << SECTION_FILE;
pub const FOUND_COMPUTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << SECTION_COMPUTED;
pub const FOUND_ANY_TAG: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << SECTION_ANY_TAG;
pub const FOUND_IFD0: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << SECTION_IFD0;
pub const FOUND_THUMBNAIL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << SECTION_THUMBNAIL;
pub const FOUND_EXIF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << SECTION_EXIF;
pub const FOUND_GPS: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << SECTION_GPS;
pub const FOUND_INTEROP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << SECTION_INTEROP;
pub const FOUND_WINXP: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << SECTION_WINXP;
pub const FOUND_MAKERNOTE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << SECTION_MAKERNOTE;
unsafe extern "C" fn exif_get_sectionname(
    mut section: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    match section {
        SECTION_FILE => return b"FILE\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_COMPUTED => {
            return b"COMPUTED\0" as *const u8 as *const ::core::ffi::c_char;
        }
        SECTION_ANY_TAG => return b"ANY_TAG\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_IFD0 => return b"IFD0\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_THUMBNAIL => {
            return b"THUMBNAIL\0" as *const u8 as *const ::core::ffi::c_char;
        }
        SECTION_COMMENT => return b"COMMENT\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_APP0 => return b"APP0\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_EXIF => return b"EXIF\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_FPIX => return b"FPIX\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_GPS => return b"GPS\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_INTEROP => return b"INTEROP\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_APP12 => return b"APP12\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_WINXP => return b"WINXP\0" as *const u8 as *const ::core::ffi::c_char,
        SECTION_MAKERNOTE => {
            return b"MAKERNOTE\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {}
    }
    return b"\0" as *const u8 as *const ::core::ffi::c_char;
}
unsafe extern "C" fn exif_get_tag_table(
    mut section: ::core::ffi::c_int,
) -> tag_table_type {
    match section {
        SECTION_FILE => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_COMPUTED => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_ANY_TAG => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_IFD0 => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_THUMBNAIL => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_COMMENT => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_APP0 => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_EXIF => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_FPIX => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_GPS => {
            return (&raw const tag_table_GPS as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_INTEROP => {
            return (&raw const tag_table_IOP as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_APP12 => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        SECTION_WINXP => {
            return (&raw const tag_table_IFD as *const tag_info_type)
                .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
        }
        _ => {}
    }
    return (&raw const tag_table_IFD as *const tag_info_type)
        .offset(0 as ::core::ffi::c_int as isize) as tag_table_type;
}
unsafe extern "C" fn exif_get_sectionlist(
    mut sectionlist: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut ml: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sections: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    i = 0 as ::core::ffi::c_int;
    while i < SECTION_COUNT {
        ml = (ml as size_t)
            .wrapping_add(strlen(exif_get_sectionname(i)).wrapping_add(2 as size_t))
            as ::core::ffi::c_int as ::core::ffi::c_int;
        i += 1;
    }
    sections = _safe_emalloc(ml as size_t, 1 as size_t, 1 as size_t)
        as *mut ::core::ffi::c_char;
    *sections.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
        as ::core::ffi::c_char;
    len = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < SECTION_COUNT {
        if sectionlist & (1 as ::core::ffi::c_int) << i != 0 {
            ap_php_snprintf(
                sections.offset(len as isize),
                (ml - len) as size_t,
                b"%s, \0" as *const u8 as *const ::core::ffi::c_char,
                exif_get_sectionname(i),
            );
            len = strlen(sections) as ::core::ffi::c_int;
        }
        i += 1;
    }
    if len > 2 as ::core::ffi::c_int {
        *sections.offset((len - 2 as ::core::ffi::c_int) as isize) = '\0' as i32
            as ::core::ffi::c_char;
    }
    return sections;
}
pub const EXIF_MAX_ERRORS: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
unsafe extern "C" fn exif_error_docref(
    mut docref: *const ::core::ffi::c_char,
    mut ImageInfo: *mut image_info_type,
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    if php_zend_type_core::ptr_is_present(ImageInfo.is_null()) {
        (*ImageInfo).num_errors += 1;
        if (*ImageInfo).num_errors > EXIF_MAX_ERRORS {
            if (*ImageInfo).num_errors == EXIF_MAX_ERRORS + 1 as ::core::ffi::c_int {
                php_error_docref(
                    docref,
                    type_0,
                    b"Further exif parsing errors have been suppressed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return;
        }
    }
    php_verror(
        docref,
        if php_zend_type_core::ptr_is_present(ImageInfo.is_null()) && php_zend_type_core::ptr_is_present((*ImageInfo).FileName.is_null()) {
            (*ImageInfo).FileName as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        type_0,
        format,
        args.clone(),
    );
}
#[inline(always)]
unsafe extern "C" fn ptr_offset_overflows(
    mut ptr: *const ::core::ffi::c_char,
    mut offset: size_t,
) -> bool {
    return (UINTPTR_MAX as uintptr_t).wrapping_sub(ptr as uintptr_t)
        < offset as uintptr_t;
}
#[inline]
unsafe extern "C" fn exif_offset_info_init(
    mut info: *mut exif_offset_info,
    mut offset_base: *mut ::core::ffi::c_char,
    mut valid_start: *mut ::core::ffi::c_char,
    mut valid_length: size_t,
) {
    (*info).offset_base = offset_base;
    (*info).valid_start = valid_start;
    (*info).valid_end = valid_start.offset(valid_length as isize);
}
#[inline]
unsafe extern "C" fn exif_offset_info_try_get(
    mut info: *const exif_offset_info,
    mut offset: size_t,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    let mut start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if ptr_offset_overflows((*info).offset_base, offset) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    start = (*info).offset_base.offset(offset as isize);
    if ptr_offset_overflows(start, length) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    end = start.offset(length as isize);
    if start < (*info).valid_start || end > (*info).valid_end {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return start;
}
#[inline]
unsafe extern "C" fn exif_offset_info_contains(
    mut info: *const exif_offset_info,
    mut start: *const ::core::ffi::c_char,
    mut length: size_t,
) -> bool {
    if ptr_offset_overflows(start, length) {
        return 0 as ::core::ffi::c_int != 0;
    }
    let mut end: *const ::core::ffi::c_char = start.offset(length as isize);
    return start >= (*info).valid_start as *const ::core::ffi::c_char
        && end <= (*info).valid_end as *const ::core::ffi::c_char;
}
unsafe extern "C" fn exif_file_sections_add(
    mut ImageInfo: *mut image_info_type,
    mut type_0: ::core::ffi::c_int,
    mut size: size_t,
    mut data: *mut uchar,
) -> ::core::ffi::c_int {
    let mut count: ::core::ffi::c_int = (*ImageInfo).file.count;
    if count == (*ImageInfo).file.alloc_count {
        let mut new_alloc_count: ::core::ffi::c_int = if (*ImageInfo).file.alloc_count
            != 0
        {
            (*ImageInfo).file.alloc_count * 2 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        };
        (*ImageInfo).file.list = _safe_erealloc(
            (*ImageInfo).file.list as *mut ::core::ffi::c_void,
            new_alloc_count as size_t,
            ::core::mem::size_of::<file_section>() as size_t,
            0 as size_t,
        ) as *mut file_section;
        (*ImageInfo).file.alloc_count = new_alloc_count;
    }
    (*(*ImageInfo).file.list.offset(count as isize)).type_0 = 0xffff
        as ::core::ffi::c_int;
    let ref mut fresh7 = (*(*ImageInfo).file.list.offset(count as isize)).data;
    *fresh7 = ::core::ptr::null_mut::<uchar>();
    (*(*ImageInfo).file.list.offset(count as isize)).size = 0 as size_t;
    (*ImageInfo).file.count = count + 1 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero(size) {
        data = ::core::ptr::null_mut::<uchar>();
    } else if php_zend_type_core::ptr_is_absent(data.is_null()) {
        data = _safe_emalloc(size, 1 as size_t, 0 as size_t) as *mut uchar;
    }
    (*(*ImageInfo).file.list.offset(count as isize)).type_0 = type_0;
    let ref mut fresh8 = (*(*ImageInfo).file.list.offset(count as isize)).data;
    *fresh8 = data;
    (*(*ImageInfo).file.list.offset(count as isize)).size = size;
    return count;
}
unsafe extern "C" fn exif_file_sections_realloc(
    mut ImageInfo: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
    mut size: size_t,
) -> ::core::ffi::c_int {
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if section_index >= (*ImageInfo).file.count {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            EXIF_ERROR_FSREALLOC,
        );
        return -(1 as ::core::ffi::c_int);
    }
    tmp = if 1 as ::core::ffi::c_int != 0 {
        _safe_ferealloc(
            (*(*ImageInfo).file.list.offset(section_index as isize)).data
                as *mut ::core::ffi::c_void,
            1 as size_t,
            size,
            0 as size_t,
        )
    } else {
        _safe_erealloc(
            (*(*ImageInfo).file.list.offset(section_index as isize)).data
                as *mut ::core::ffi::c_void,
            1 as size_t,
            size,
            0 as size_t,
        )
    };
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    let ref mut fresh6 = (*(*ImageInfo).file.list.offset(section_index as isize)).data;
    *fresh6 = tmp as *mut uchar;
    (*(*ImageInfo).file.list.offset(section_index as isize)).size = size;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_file_sections_free(mut ImageInfo: *mut image_info_type) {
    if php_zend_type_core::value_is_nonzero((*ImageInfo).file.count) {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*ImageInfo).file.count {
            if !(*(*ImageInfo).file.list.offset(i as isize)).data.is_null() {
                _efree(
                    (*(*ImageInfo).file.list.offset(i as isize)).data
                        as *mut ::core::ffi::c_void,
                );
            }
            i += 1;
        }
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).file.list.is_null()) {
        _efree((*ImageInfo).file.list as *mut ::core::ffi::c_void);
    }
    (*ImageInfo).file.count = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_alloc_image_info_data(
    mut info_list: *mut image_info_list,
) -> *mut image_info_data {
    if (*info_list).count == (*info_list).alloc_count {
        let mut new_alloc_count: ::core::ffi::c_int = if php_zend_type_core::value_is_nonzero((*info_list).alloc_count) {
            (*info_list).alloc_count * 2 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        };
        (*info_list).list = _safe_erealloc(
            (*info_list).list as *mut ::core::ffi::c_void,
            new_alloc_count as size_t,
            ::core::mem::size_of::<image_info_data>() as size_t,
            0 as size_t,
        ) as *mut image_info_data;
        (*info_list).alloc_count = new_alloc_count;
    }
    let fresh4 = (*info_list).count;
    (*info_list).count = (*info_list).count + 1;
    return (*info_list).list.offset(fresh4 as isize) as *mut image_info_data;
}
unsafe extern "C" fn exif_iif_add_value(
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut tag: ::core::ffi::c_int,
    mut format: ::core::ffi::c_int,
    mut length: size_t,
    mut value: *mut ::core::ffi::c_void,
    mut value_len: size_t,
    mut motorola_intel: ::core::ffi::c_int,
) {
    let mut idex: size_t = 0;
    let mut vptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut vptr_end: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut info_value: *mut image_info_value = ::core::ptr::null_mut::<
        image_info_value,
    >();
    let mut info_data: *mut image_info_data = ::core::ptr::null_mut::<image_info_data>();
    info_data = exif_alloc_image_info_data(
        (&raw mut (*image_info).info_list as *mut image_info_list)
            .offset(section_index as isize) as *mut image_info_list,
    );
    memset(
        info_data as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<image_info_data>() as size_t,
    );
    (*info_data).tag = tag as ::core::ffi::c_ushort;
    (*info_data).format = format as ::core::ffi::c_ushort;
    (*info_data).length = length as ::core::ffi::c_uint;
    (*info_data).name = _estrdup(name);
    info_value = &raw mut (*info_data).value;
    let mut current_block_62: u64;
    match format {
        TAG_FMT_STRING => {
            if length > value_len {
                exif_error_docref(
                    b"exif_iif_add_value\0" as *const u8 as *const ::core::ffi::c_char,
                    image_info,
                    E_WARNING,
                    b"length > value_len: %d > %zu\0" as *const u8
                        as *const ::core::ffi::c_char,
                    length,
                    value_len,
                );
                value = NULL_0;
            }
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                length = zend_strnlen(value as *const ::core::ffi::c_char, length);
                (*info_value).s = _estrndup(value as *const ::core::ffi::c_char, length);
                (*info_data).length = length as ::core::ffi::c_uint;
            } else {
                (*info_data).length = 0 as ::core::ffi::c_uint;
                (*info_value).s = _estrdup(
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            current_block_62 = 1134115459065347084;
        }
        TAG_FMT_SBYTE | TAG_FMT_BYTE => {
            current_block_62 = 11252724052741772967;
        }
        TAG_FMT_UNDEFINED => {
            current_block_62 = 7994277375802089919;
        }
        TAG_FMT_USHORT
        | TAG_FMT_ULONG
        | TAG_FMT_URATIONAL
        | TAG_FMT_SSHORT
        | TAG_FMT_SLONG
        | TAG_FMT_SRATIONAL
        | TAG_FMT_SINGLE
        | TAG_FMT_DOUBLE => {
            if php_zend_type_core::value_is_zero(length) {
                current_block_62 = 1134115459065347084;
            } else {
                if length > 1 as size_t {
                    (*info_value).list = (if 1 as ::core::ffi::c_int != 0 {
                        _safe_femalloc(
                            length,
                            ::core::mem::size_of::<image_info_value>() as size_t,
                            0 as size_t,
                        )
                    } else {
                        _safe_emalloc(
                            length,
                            ::core::mem::size_of::<image_info_value>() as size_t,
                            0 as size_t,
                        )
                    }) as *mut _image_info_value;
                    if php_zend_type_core::ptr_is_absent((*info_value).list.is_null()) {
                        (*info_data).length = 0 as ::core::ffi::c_uint;
                        return;
                    }
                } else {
                    info_value = &raw mut (*info_data).value;
                }
                vptr_end = (value as *mut ::core::ffi::c_char).offset(value_len as isize)
                    as *mut ::core::ffi::c_void;
                idex = 0 as size_t;
                vptr = value;
                while idex < length {
                    if ((vptr_end as *mut ::core::ffi::c_char)
                        .offset_from(vptr as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long)
                        < php_tiff_bytes_per_format[format as usize]
                            as ::core::ffi::c_long
                    {
                        exif_error_docref(
                            b"exif_iif_add_value\0" as *const u8
                                as *const ::core::ffi::c_char,
                            image_info,
                            E_WARNING,
                            b"Value too short\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        break;
                    } else {
                        if length > 1 as size_t {
                            info_value = (*info_data).value.list.offset(idex as isize)
                                as *mut _image_info_value as *mut image_info_value;
                        }
                        match format {
                            TAG_FMT_USHORT => {
                                (*info_value).u = php_ifd_get16u(vptr, motorola_intel)
                                    as ::core::ffi::c_uint;
                            }
                            TAG_FMT_ULONG => {
                                (*info_value).u = php_ifd_get32u(vptr, motorola_intel);
                            }
                            TAG_FMT_URATIONAL => {
                                (*info_value).ur.num = php_ifd_get32u(vptr, motorola_intel);
                                (*info_value).ur.den = php_ifd_get32u(
                                    (vptr as *mut ::core::ffi::c_char)
                                        .offset(4 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                    motorola_intel,
                                );
                            }
                            TAG_FMT_SSHORT => {
                                (*info_value).i = php_ifd_get16s(vptr, motorola_intel)
                                    as ::core::ffi::c_int;
                            }
                            TAG_FMT_SLONG => {
                                (*info_value).i = php_ifd_get32s(vptr, motorola_intel)
                                    as ::core::ffi::c_int;
                            }
                            TAG_FMT_SRATIONAL => {
                                (*info_value).sr.num = php_ifd_get32u(vptr, motorola_intel)
                                    as ::core::ffi::c_int;
                                (*info_value).sr.den = php_ifd_get32u(
                                    (vptr as *mut ::core::ffi::c_char)
                                        .offset(4 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                    motorola_intel,
                                ) as ::core::ffi::c_int;
                            }
                            TAG_FMT_SINGLE => {
                                (*info_value).f = php_ifd_get_float(
                                    vptr as *mut ::core::ffi::c_char,
                                );
                            }
                            TAG_FMT_DOUBLE => {
                                (*info_value).d = php_ifd_get_double(
                                    vptr as *mut ::core::ffi::c_char,
                                );
                            }
                            _ => {}
                        }
                        idex = idex.wrapping_add(1);
                        vptr = (vptr as *mut ::core::ffi::c_char)
                            .offset(php_tiff_bytes_per_format[format as usize] as isize)
                            as *mut ::core::ffi::c_void;
                    }
                }
                current_block_62 = 1134115459065347084;
            }
        }
        _ => {
            (*info_data).tag = TAG_FMT_UNDEFINED as ::core::ffi::c_ushort;
            current_block_62 = 11252724052741772967;
        }
    }
    match current_block_62 {
        11252724052741772967 => {
            if php_zend_type_core::value_is_zero(length) {
                current_block_62 = 1134115459065347084;
            } else {
                current_block_62 = 7994277375802089919;
            }
        }
        _ => {}
    }
    match current_block_62 {
        7994277375802089919 => {
            if length > value_len {
                exif_error_docref(
                    b"exif_iif_add_value\0" as *const u8 as *const ::core::ffi::c_char,
                    image_info,
                    E_WARNING,
                    b"length > value_len: %d > %zu\0" as *const u8
                        as *const ::core::ffi::c_char,
                    length,
                    value_len,
                );
                value = NULL_0;
            }
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                if tag == TAG_MAKER_NOTE {
                    length = zend_strnlen(value as *const ::core::ffi::c_char, length);
                }
                (*info_value).s = _estrndup(value as *const ::core::ffi::c_char, length);
                (*info_data).length = length as ::core::ffi::c_uint;
            } else {
                (*info_data).length = 0 as ::core::ffi::c_uint;
                (*info_value).s = _estrdup(
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        _ => {}
    }
    (*image_info).sections_found |= (1 as ::core::ffi::c_int) << section_index;
}
unsafe extern "C" fn exif_iif_add_tag(
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut tag: ::core::ffi::c_int,
    mut format: ::core::ffi::c_int,
    mut length: size_t,
    mut value: *mut ::core::ffi::c_void,
    mut value_len: size_t,
) {
    exif_iif_add_value(
        image_info,
        section_index,
        name,
        tag,
        format,
        length,
        value,
        value_len,
        (*image_info).motorola_intel,
    );
}
unsafe extern "C" fn exif_iif_add_int(
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut value: ::core::ffi::c_int,
) {
    let mut info_data: *mut image_info_data = exif_alloc_image_info_data(
        (&raw mut (*image_info).info_list as *mut image_info_list)
            .offset(section_index as isize) as *mut image_info_list,
    );
    (*info_data).tag = TAG_NONE as ::core::ffi::c_ushort;
    (*info_data).format = TAG_FMT_SLONG as ::core::ffi::c_ushort;
    (*info_data).length = 1 as ::core::ffi::c_uint;
    (*info_data).name = _estrdup(name);
    (*info_data).value.i = value;
    (*image_info).sections_found |= (1 as ::core::ffi::c_int) << section_index;
}
unsafe extern "C" fn exif_iif_add_str(
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        let mut info_data: *mut image_info_data = exif_alloc_image_info_data(
            (&raw mut (*image_info).info_list as *mut image_info_list)
                .offset(section_index as isize) as *mut image_info_list,
        );
        (*info_data).tag = TAG_NONE as ::core::ffi::c_ushort;
        (*info_data).format = TAG_FMT_STRING as ::core::ffi::c_ushort;
        (*info_data).length = 1 as ::core::ffi::c_uint;
        (*info_data).name = _estrdup(name);
        (*info_data).value.s = _estrdup(value);
        (*image_info).sections_found |= (1 as ::core::ffi::c_int) << section_index;
    }
}
unsafe extern "C" fn exif_iif_add_fmt(
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut value: *mut ::core::ffi::c_char,
    mut args: ...
) {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        zend_vspprintf(&raw mut tmp, 0 as size_t, value, args.clone());
        exif_iif_add_str(image_info, section_index, name, tmp);
        _efree(tmp as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn exif_iif_add_buffer(
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
    mut value: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        let mut info_data: *mut image_info_data = exif_alloc_image_info_data(
            (&raw mut (*image_info).info_list as *mut image_info_list)
                .offset(section_index as isize) as *mut image_info_list,
        );
        (*info_data).tag = TAG_NONE as ::core::ffi::c_ushort;
        (*info_data).format = TAG_FMT_UNDEFINED as ::core::ffi::c_ushort;
        (*info_data).length = length as ::core::ffi::c_uint;
        (*info_data).name = _estrdup(name);
        (*info_data).value.s = _safe_emalloc(length as size_t, 1 as size_t, 1 as size_t)
            as *mut ::core::ffi::c_char;
        memcpy(
            (*info_data).value.s as *mut ::core::ffi::c_void,
            value as *const ::core::ffi::c_void,
            length as size_t,
        );
        *(*info_data).value.s.offset(length as isize) = 0 as ::core::ffi::c_char;
        (*image_info).sections_found |= (1 as ::core::ffi::c_int) << section_index;
    }
}
unsafe extern "C" fn exif_iif_free(
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
) {
    let mut f: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if (*image_info).info_list[section_index as usize].count != 0 {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*image_info).info_list[section_index as usize].count {
            f = (*(*image_info)
                .info_list[section_index as usize]
                .list
                .offset(i as isize))
                .name as *mut ::core::ffi::c_void;
            if php_zend_type_core::ptr_is_present(f.is_null()) {
                _efree(f);
            }
            match (*(*image_info)
                .info_list[section_index as usize]
                .list
                .offset(i as isize))
                .format as ::core::ffi::c_int
            {
                TAG_FMT_USHORT
                | TAG_FMT_ULONG
                | TAG_FMT_URATIONAL
                | TAG_FMT_SSHORT
                | TAG_FMT_SLONG
                | TAG_FMT_SRATIONAL
                | TAG_FMT_SINGLE
                | TAG_FMT_DOUBLE => {
                    if (*(*image_info)
                        .info_list[section_index as usize]
                        .list
                        .offset(i as isize))
                        .length > 1 as ::core::ffi::c_uint
                    {
                        f = (*(*image_info)
                            .info_list[section_index as usize]
                            .list
                            .offset(i as isize))
                            .value
                            .list as *mut ::core::ffi::c_void;
                        if php_zend_type_core::ptr_is_present(f.is_null()) {
                            _efree(f);
                        }
                    }
                }
                TAG_FMT_UNDEFINED
                | TAG_FMT_STRING
                | TAG_FMT_SBYTE
                | TAG_FMT_BYTE
                | _ => {
                    f = (*(*image_info)
                        .info_list[section_index as usize]
                        .list
                        .offset(i as isize))
                        .value
                        .s as *mut ::core::ffi::c_void;
                    if php_zend_type_core::ptr_is_present(f.is_null()) {
                        _efree(f);
                    }
                }
            }
            i += 1;
        }
    }
    if !(*image_info).info_list[section_index as usize].list.is_null() {
        _efree(
            (*image_info).info_list[section_index as usize].list
                as *mut ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn add_assoc_image_info(
    mut value: *mut zval,
    mut sub_array: ::core::ffi::c_int,
    mut image_info: *mut image_info_type,
    mut section_index: ::core::ffi::c_int,
) -> zend_result {
    let mut current_block: u64;
    let mut idx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut unknown: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*image_info).info_list[section_index as usize].count == 0 {
        return SUCCESS;
    }
    let mut tmpi: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if php_zend_type_core::value_is_nonzero(sub_array) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut tmpi;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else {
        let mut _z1: *mut zval = &raw mut tmpi;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    's_84: loop {
        if !(i < (*image_info).info_list[section_index as usize].count) {
            current_block = 7739940392431776979;
            break;
        }
        let mut info_data: *mut image_info_data = (*(&raw mut (*image_info).info_list
            as *mut image_info_list)
            .offset(section_index as isize))
            .list
            .offset(i as isize) as *mut image_info_data;
        let mut info_value: *mut image_info_value = &raw mut (*info_data).value;
        let mut name: *const ::core::ffi::c_char = (*info_data).name;
        let mut uname: [::core::ffi::c_char; 64] = [0; 64];
        if php_zend_type_core::ptr_is_absent(name.is_null()) {
            let fresh9 = unknown;
            unknown = unknown + 1;
            ap_php_snprintf(
                &raw mut uname as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                fresh9,
            );
            name = &raw mut uname as *mut ::core::ffi::c_char;
        }
        if (*info_data).length == 0 as ::core::ffi::c_uint {
            add_assoc_null(&raw mut tmpi, name);
        } else {
            match (*info_data).format as ::core::ffi::c_int {
                TAG_FMT_STRING => {
                    let mut val: *const ::core::ffi::c_char = if !(*info_value)
                        .s
                        .is_null()
                    {
                        (*info_value).s as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    };
                    if section_index == SECTION_COMMENT {
                        let fresh10 = idx;
                        idx = idx + 1;
                        add_index_string(&raw mut tmpi, fresh10 as zend_ulong, val);
                    } else {
                        add_assoc_string(&raw mut tmpi, name, val);
                    }
                }
                TAG_FMT_URATIONAL
                | TAG_FMT_SRATIONAL
                | TAG_FMT_USHORT
                | TAG_FMT_SSHORT
                | TAG_FMT_SINGLE
                | TAG_FMT_DOUBLE
                | TAG_FMT_ULONG
                | TAG_FMT_SLONG => {
                    let mut array: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut l: ::core::ffi::c_int = (*info_data).length
                        as ::core::ffi::c_int;
                    if l > 1 as ::core::ffi::c_int {
                        let mut __arr_0: *mut zend_array = if 0 != 0 {
                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            }
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        };
                        let mut __z_0: *mut zval = &raw mut array;
                        (*__z_0).value.arr = __arr_0 as *mut zend_array;
                        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    }
                    let mut ap: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    while ap < l {
                        let mut buffer: [::core::ffi::c_char; 64] = [0; 64];
                        if l > 1 as ::core::ffi::c_int {
                            info_value = (*info_data).value.list.offset(ap as isize)
                                as *mut _image_info_value as *mut image_info_value;
                        }
                        let mut current_block_82: u64;
                        match (*info_data).format as ::core::ffi::c_int {
                            TAG_FMT_BYTE => {
                                if l > 1 as ::core::ffi::c_int {
                                    info_value = &raw mut (*info_data).value;
                                    let mut b: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                    while b < l {
                                        add_index_long(
                                            &raw mut array,
                                            b as zend_ulong,
                                            *(*info_value).s.offset(b as isize) as ::core::ffi::c_int
                                                as zend_long,
                                        );
                                        b += 1;
                                    }
                                    current_block_82 = 5687667889785024198;
                                } else {
                                    current_block_82 = 9021407064733348311;
                                }
                            }
                            TAG_FMT_USHORT | TAG_FMT_ULONG => {
                                current_block_82 = 9021407064733348311;
                            }
                            TAG_FMT_URATIONAL => {
                                ap_php_snprintf(
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                        as size_t,
                                    b"%u/%u\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*info_value).ur.num,
                                    (*info_value).ur.den,
                                );
                                if l == 1 as ::core::ffi::c_int {
                                    add_assoc_string(
                                        &raw mut tmpi,
                                        name,
                                        &raw mut buffer as *mut ::core::ffi::c_char,
                                    );
                                } else {
                                    add_index_string(
                                        &raw mut array,
                                        ap as zend_ulong,
                                        &raw mut buffer as *mut ::core::ffi::c_char,
                                    );
                                }
                                current_block_82 = 5687667889785024198;
                            }
                            TAG_FMT_SBYTE => {
                                if l > 1 as ::core::ffi::c_int {
                                    info_value = &raw mut (*info_data).value;
                                    let mut b_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                    while b_0 < l {
                                        add_index_long(
                                            &raw mut array,
                                            ap as zend_ulong,
                                            *(*info_value).s.offset(b_0 as isize) as ::core::ffi::c_int
                                                as zend_long,
                                        );
                                        b_0 += 1;
                                    }
                                    current_block_82 = 5687667889785024198;
                                } else {
                                    current_block_82 = 5851925406181799868;
                                }
                            }
                            TAG_FMT_SSHORT | TAG_FMT_SLONG => {
                                current_block_82 = 5851925406181799868;
                            }
                            TAG_FMT_SRATIONAL => {
                                ap_php_snprintf(
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                        as size_t,
                                    b"%i/%i\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*info_value).sr.num,
                                    (*info_value).sr.den,
                                );
                                if l == 1 as ::core::ffi::c_int {
                                    add_assoc_string(
                                        &raw mut tmpi,
                                        name,
                                        &raw mut buffer as *mut ::core::ffi::c_char,
                                    );
                                } else {
                                    add_index_string(
                                        &raw mut array,
                                        ap as zend_ulong,
                                        &raw mut buffer as *mut ::core::ffi::c_char,
                                    );
                                }
                                current_block_82 = 5687667889785024198;
                            }
                            TAG_FMT_SINGLE => {
                                if l == 1 as ::core::ffi::c_int {
                                    add_assoc_double(
                                        &raw mut tmpi,
                                        name,
                                        (*info_value).f as ::core::ffi::c_double,
                                    );
                                } else {
                                    add_index_double(
                                        &raw mut array,
                                        ap as zend_ulong,
                                        (*info_value).f as ::core::ffi::c_double,
                                    );
                                }
                                current_block_82 = 5687667889785024198;
                            }
                            TAG_FMT_DOUBLE => {
                                if l == 1 as ::core::ffi::c_int {
                                    add_assoc_double(&raw mut tmpi, name, (*info_value).d);
                                } else {
                                    add_index_double(
                                        &raw mut array,
                                        ap as zend_ulong,
                                        (*info_value).d,
                                    );
                                }
                                current_block_82 = 5687667889785024198;
                            }
                            _ => {
                                current_block_82 = 5687667889785024198;
                            }
                        }
                        match current_block_82 {
                            9021407064733348311 => {
                                if l == 1 as ::core::ffi::c_int {
                                    add_assoc_long(
                                        &raw mut tmpi,
                                        name,
                                        (*info_value).u as ::core::ffi::c_int as zend_long,
                                    );
                                } else {
                                    add_index_long(
                                        &raw mut array,
                                        ap as zend_ulong,
                                        (*info_value).u as ::core::ffi::c_int as zend_long,
                                    );
                                }
                            }
                            5851925406181799868 => {
                                if l == 1 as ::core::ffi::c_int {
                                    add_assoc_long(
                                        &raw mut tmpi,
                                        name,
                                        (*info_value).i as zend_long,
                                    );
                                } else {
                                    add_index_long(
                                        &raw mut array,
                                        ap as zend_ulong,
                                        (*info_value).i as zend_long,
                                    );
                                }
                            }
                            _ => {}
                        }
                        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                as ::core::ffi::c_uint) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            if l > 1 as ::core::ffi::c_int {
                                zval_ptr_dtor(&raw mut array);
                            }
                            current_block = 9969331099394599648;
                            break 's_84;
                        } else {
                            ap += 1;
                        }
                    }
                    if l > 1 as ::core::ffi::c_int {
                        add_assoc_zval(&raw mut tmpi, name, &raw mut array);
                    }
                }
                TAG_FMT_BYTE | TAG_FMT_SBYTE | TAG_FMT_UNDEFINED | _ => {
                    if php_zend_type_core::ptr_is_absent((*info_value).s.is_null()) {
                        add_assoc_stringl(
                            &raw mut tmpi,
                            name,
                            b"\0" as *const u8 as *const ::core::ffi::c_char,
                            0 as size_t,
                        );
                    } else {
                        add_assoc_stringl(
                            &raw mut tmpi,
                            name,
                            (*info_value).s,
                            (*info_data).length as size_t,
                        );
                    }
                }
            }
        }
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            current_block = 9969331099394599648;
            break;
        }
        i += 1;
    }
    match current_block {
        9969331099394599648 => {
            if php_zend_type_core::value_is_nonzero(sub_array) {
                zval_ptr_dtor(&raw mut tmpi);
            }
            return FAILURE;
        }
        _ => {
            if php_zend_type_core::value_is_nonzero(sub_array) {
                add_assoc_zval(
                    value,
                    exif_get_sectionname(section_index),
                    &raw mut tmpi,
                );
            }
            return (if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                FAILURE as ::core::ffi::c_int
            } else {
                SUCCESS as ::core::ffi::c_int
            }) as zend_result;
        }
    };
}
pub const M_SOF0: ::core::ffi::c_int = 192;
pub const M_SOF1: ::core::ffi::c_int = 193;
pub const M_SOF2: ::core::ffi::c_int = 194;
pub const M_SOF3: ::core::ffi::c_int = 195;
pub const M_SOF5: ::core::ffi::c_int = 197;
pub const M_SOF6: ::core::ffi::c_int = 198;
pub const M_SOF7: ::core::ffi::c_int = 199;
pub const M_SOF9: ::core::ffi::c_int = 201;
pub const M_SOF10: ::core::ffi::c_int = 202;
pub const M_SOF11: ::core::ffi::c_int = 203;
pub const M_SOF13: ::core::ffi::c_int = 205;
pub const M_SOF14: ::core::ffi::c_int = 206;
pub const M_SOF15: ::core::ffi::c_int = 207;
pub const M_SOI: ::core::ffi::c_int = 0xd8 as ::core::ffi::c_int;
pub const M_EOI: ::core::ffi::c_int = 217;
pub const M_SOS: ::core::ffi::c_int = 218;
pub const M_EXIF: ::core::ffi::c_int = 225;
pub const M_APP12: ::core::ffi::c_int = 236;
pub const M_COM: ::core::ffi::c_int = 254;
pub const M_PSEUDO: ::core::ffi::c_int = 0x123 as ::core::ffi::c_int;
unsafe extern "C" fn exif_process_COM(
    mut image_info: *mut image_info_type,
    mut value: *mut ::core::ffi::c_char,
    mut length: size_t,
) {
    exif_iif_add_tag(
        image_info,
        SECTION_COMMENT,
        b"Comment\0" as *const u8 as *const ::core::ffi::c_char,
        TAG_COMPUTED_VALUE,
        TAG_FMT_STRING,
        length.wrapping_sub(2 as size_t),
        value.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        length.wrapping_sub(2 as size_t),
    );
}
unsafe extern "C" fn exif_process_SOFn(
    mut Data: *mut uchar,
    mut marker: ::core::ffi::c_int,
    mut result: *mut jpeg_sof_info,
) {
    (*result).bits_per_sample = *Data.offset(2 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int;
    (*result).height = php_jpg_get16(
        Data.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
    ) as size_t;
    (*result).width = php_jpg_get16(
        Data.offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
    ) as size_t;
    (*result).num_components = *Data.offset(7 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_exif_tagname(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tag: zend_long = 0;
    let mut szTemp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tag,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    szTemp = exif_get_tagname(
        tag as ::core::ffi::c_int,
        &raw const tag_table_IFD as tag_table_type,
    );
    if php_zend_type_core::value_is_negative(tag) || php_zend_type_core::ptr_is_absent(szTemp.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = szTemp;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
unsafe extern "C" fn exif_ifd_make_value(
    mut info_data: *mut image_info_data,
    mut motorola_intel: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    let mut byte_count: size_t = 0;
    let mut value_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut info_value: *mut image_info_value = ::core::ptr::null_mut::<
        image_info_value,
    >();
    byte_count = (php_tiff_bytes_per_format[(*info_data).format as usize]
        as ::core::ffi::c_uint)
        .wrapping_mul((*info_data).length) as size_t;
    value_ptr = _safe_emalloc(
        if byte_count > 4 as size_t { byte_count } else { 4 as size_t },
        1 as size_t,
        0 as size_t,
    ) as *mut ::core::ffi::c_char;
    memset(value_ptr as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, 4 as size_t);
    if php_zend_type_core::value_is_zero((*info_data).length) {
        return value_ptr as *mut ::core::ffi::c_void;
    }
    if (*info_data).format as ::core::ffi::c_int == TAG_FMT_UNDEFINED
        || (*info_data).format as ::core::ffi::c_int == TAG_FMT_STRING
        || byte_count > 1 as size_t
            && ((*info_data).format as ::core::ffi::c_int == TAG_FMT_BYTE
                || (*info_data).format as ::core::ffi::c_int == TAG_FMT_SBYTE)
    {
        memcpy(
            value_ptr as *mut ::core::ffi::c_void,
            (*info_data).value.s as *const ::core::ffi::c_void,
            byte_count,
        );
        return value_ptr as *mut ::core::ffi::c_void;
    } else if (*info_data).format as ::core::ffi::c_int == TAG_FMT_BYTE {
        *value_ptr = (*info_data).value.u as ::core::ffi::c_char;
        return value_ptr as *mut ::core::ffi::c_void;
    } else if (*info_data).format as ::core::ffi::c_int == TAG_FMT_SBYTE {
        *value_ptr = (*info_data).value.i as ::core::ffi::c_char;
        return value_ptr as *mut ::core::ffi::c_void;
    } else {
        let mut data_ptr: *mut ::core::ffi::c_char = value_ptr;
        let mut i: size_t = 0 as size_t;
        while i < (*info_data).length as size_t {
            if (*info_data).length == 1 as ::core::ffi::c_uint {
                info_value = &raw mut (*info_data).value;
            } else {
                info_value = (*info_data).value.list.offset(i as isize)
                    as *mut _image_info_value as *mut image_info_value;
            }
            match (*info_data).format as ::core::ffi::c_int {
                TAG_FMT_USHORT => {
                    php_ifd_set16u(data_ptr, (*info_value).u, motorola_intel);
                    data_ptr = data_ptr.offset(2 as ::core::ffi::c_int as isize);
                }
                TAG_FMT_ULONG => {
                    php_ifd_set32u(data_ptr, (*info_value).u as size_t, motorola_intel);
                    data_ptr = data_ptr.offset(4 as ::core::ffi::c_int as isize);
                }
                TAG_FMT_SSHORT => {
                    php_ifd_set16u(
                        data_ptr,
                        (*info_value).i as ::core::ffi::c_uint,
                        motorola_intel,
                    );
                    data_ptr = data_ptr.offset(2 as ::core::ffi::c_int as isize);
                }
                TAG_FMT_SLONG => {
                    php_ifd_set32u(data_ptr, (*info_value).i as size_t, motorola_intel);
                    data_ptr = data_ptr.offset(4 as ::core::ffi::c_int as isize);
                }
                TAG_FMT_URATIONAL => {
                    php_ifd_set32u(
                        data_ptr,
                        (*info_value).sr.num as size_t,
                        motorola_intel,
                    );
                    php_ifd_set32u(
                        data_ptr.offset(4 as ::core::ffi::c_int as isize),
                        (*info_value).sr.den as size_t,
                        motorola_intel,
                    );
                    data_ptr = data_ptr.offset(8 as ::core::ffi::c_int as isize);
                }
                TAG_FMT_SRATIONAL => {
                    php_ifd_set32u(
                        data_ptr,
                        (*info_value).ur.num as size_t,
                        motorola_intel,
                    );
                    php_ifd_set32u(
                        data_ptr.offset(4 as ::core::ffi::c_int as isize),
                        (*info_value).ur.den as size_t,
                        motorola_intel,
                    );
                    data_ptr = data_ptr.offset(8 as ::core::ffi::c_int as isize);
                }
                TAG_FMT_SINGLE => {
                    memcpy(
                        data_ptr as *mut ::core::ffi::c_void,
                        &raw mut (*info_value).f as *const ::core::ffi::c_void,
                        4 as size_t,
                    );
                    data_ptr = data_ptr.offset(4 as ::core::ffi::c_int as isize);
                }
                TAG_FMT_DOUBLE => {
                    memcpy(
                        data_ptr as *mut ::core::ffi::c_void,
                        &raw mut (*info_value).d as *const ::core::ffi::c_void,
                        8 as size_t,
                    );
                    data_ptr = data_ptr.offset(8 as ::core::ffi::c_int as isize);
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }
    return value_ptr as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn exif_thumbnail_build(mut ImageInfo: *mut image_info_type) {
    let mut new_size: size_t = 0;
    let mut new_move: size_t = 0;
    let mut new_value: size_t = 0;
    let mut new_data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut byte_count: ::core::ffi::c_int = 0;
    let mut info_list: *mut image_info_list = ::core::ptr::null_mut::<image_info_list>();
    let mut info_data: *mut image_info_data = ::core::ptr::null_mut::<image_info_data>();
    if php_zend_type_core::value_is_zero((*ImageInfo).read_thumbnail) || php_zend_type_core::value_is_zero((*ImageInfo).Thumbnail.offset)
        || php_zend_type_core::value_is_zero((*ImageInfo).Thumbnail.size)
    {
        return;
    }
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return;
    }
    match (*ImageInfo).Thumbnail.filetype as ::core::ffi::c_uint {
        7 | 8 => {
            info_list = (&raw mut (*ImageInfo).info_list as *mut image_info_list)
                .offset(SECTION_THUMBNAIL as isize) as *mut image_info_list;
            new_size = (8 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                + (*info_list).count * 12 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int) as size_t;
            new_value = new_size;
            i = 0 as ::core::ffi::c_int;
            while i < (*info_list).count {
                info_data = (*info_list).list.offset(i as isize) as *mut image_info_data;
                byte_count = (php_tiff_bytes_per_format[(*info_data).format as usize]
                    as ::core::ffi::c_uint)
                    .wrapping_mul((*info_data).length) as ::core::ffi::c_int;
                if byte_count > 4 as ::core::ffi::c_int {
                    new_size = new_size.wrapping_add(byte_count as size_t);
                }
                i += 1;
            }
            new_move = new_size;
            new_data = _safe_erealloc(
                (*ImageInfo).Thumbnail.data as *mut ::core::ffi::c_void,
                1 as size_t,
                (*ImageInfo).Thumbnail.size,
                new_size,
            ) as *mut ::core::ffi::c_char;
            (*ImageInfo).Thumbnail.data = new_data;
            memmove(
                (*ImageInfo).Thumbnail.data.offset(new_move as isize)
                    as *mut ::core::ffi::c_void,
                (*ImageInfo).Thumbnail.data as *const ::core::ffi::c_void,
                (*ImageInfo).Thumbnail.size,
            );
            (*ImageInfo).Thumbnail.size = (*ImageInfo)
                .Thumbnail
                .size
                .wrapping_add(new_size);
            if php_zend_type_core::value_is_nonzero((*ImageInfo).motorola_intel) {
                memcpy(
                    new_data as *mut ::core::ffi::c_void,
                    b"MM\0*\0\0\0\x08\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    8 as size_t,
                );
            } else {
                memcpy(
                    new_data as *mut ::core::ffi::c_void,
                    b"II*\0\x08\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    8 as size_t,
                );
            }
            new_data = new_data.offset(8 as ::core::ffi::c_int as isize);
            php_ifd_set16u(
                new_data,
                (*info_list).count as ::core::ffi::c_uint,
                (*ImageInfo).motorola_intel,
            );
            new_data = new_data.offset(2 as ::core::ffi::c_int as isize);
            i = 0 as ::core::ffi::c_int;
            while i < (*info_list).count {
                info_data = (*info_list).list.offset(i as isize) as *mut image_info_data;
                byte_count = (php_tiff_bytes_per_format[(*info_data).format as usize]
                    as ::core::ffi::c_uint)
                    .wrapping_mul((*info_data).length) as ::core::ffi::c_int;
                if (*info_data).tag as ::core::ffi::c_int == TAG_STRIP_OFFSETS
                    || (*info_data).tag as ::core::ffi::c_int
                        == TAG_JPEG_INTERCHANGE_FORMAT
                {
                    php_ifd_set16u(
                        new_data.offset(0 as ::core::ffi::c_int as isize),
                        (*info_data).tag as ::core::ffi::c_uint,
                        (*ImageInfo).motorola_intel,
                    );
                    php_ifd_set16u(
                        new_data.offset(2 as ::core::ffi::c_int as isize),
                        TAG_FMT_ULONG as ::core::ffi::c_uint,
                        (*ImageInfo).motorola_intel,
                    );
                    php_ifd_set32u(
                        new_data.offset(4 as ::core::ffi::c_int as isize),
                        1 as size_t,
                        (*ImageInfo).motorola_intel,
                    );
                    php_ifd_set32u(
                        new_data.offset(8 as ::core::ffi::c_int as isize),
                        new_move,
                        (*ImageInfo).motorola_intel,
                    );
                } else {
                    php_ifd_set16u(
                        new_data.offset(0 as ::core::ffi::c_int as isize),
                        (*info_data).tag as ::core::ffi::c_uint,
                        (*ImageInfo).motorola_intel,
                    );
                    php_ifd_set16u(
                        new_data.offset(2 as ::core::ffi::c_int as isize),
                        (*info_data).format as ::core::ffi::c_uint,
                        (*ImageInfo).motorola_intel,
                    );
                    php_ifd_set32u(
                        new_data.offset(4 as ::core::ffi::c_int as isize),
                        (*info_data).length as size_t,
                        (*ImageInfo).motorola_intel,
                    );
                    value_ptr = exif_ifd_make_value(
                        info_data,
                        (*ImageInfo).motorola_intel,
                    );
                    if byte_count <= 4 as ::core::ffi::c_int {
                        memmove(
                            new_data.offset(8 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_void,
                            value_ptr,
                            4 as size_t,
                        );
                    } else {
                        php_ifd_set32u(
                            new_data.offset(8 as ::core::ffi::c_int as isize),
                            new_value,
                            (*ImageInfo).motorola_intel,
                        );
                        memmove(
                            (*ImageInfo).Thumbnail.data.offset(new_value as isize)
                                as *mut ::core::ffi::c_void,
                            value_ptr,
                            byte_count as size_t,
                        );
                        new_value = new_value.wrapping_add(byte_count as size_t);
                    }
                    _efree(value_ptr);
                }
                new_data = new_data.offset(12 as ::core::ffi::c_int as isize);
                i += 1;
            }
            memset(
                new_data as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                4 as size_t,
            );
        }
        2 | _ => {}
    };
}
unsafe extern "C" fn exif_thumbnail_in_file(
    mut ImageInfo: *mut image_info_type,
) -> bool {
    if (*ImageInfo).Thumbnail.size > (*ImageInfo).FileSize
        || (*ImageInfo).Thumbnail.offset
            > (*ImageInfo).FileSize.wrapping_sub((*ImageInfo).Thumbnail.size)
    {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            EXIF_ERROR_THUMBEOF,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn exif_thumbnail_extract(
    mut ImageInfo: *mut image_info_type,
    mut info: *const exif_offset_info,
) {
    if php_zend_type_core::ptr_is_present((*ImageInfo).Thumbnail.data.is_null()) {
        exif_error_docref(
            b"exif_read_data#error_mult_thumb\0" as *const u8
                as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"Multiple possible thumbnails\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*ImageInfo).read_thumbnail) {
        return;
    }
    if (*ImageInfo).Thumbnail.size >= 65536 as ::core::ffi::c_int as size_t
        || php_zend_type_core::value_is_nonpositive((*ImageInfo).Thumbnail.size)
        || php_zend_type_core::value_is_nonpositive((*ImageInfo).Thumbnail.offset)
    {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Illegal thumbnail size/offset\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut thumbnail: *mut ::core::ffi::c_char = exif_offset_info_try_get(
        info,
        (*ImageInfo).Thumbnail.offset,
        (*ImageInfo).Thumbnail.size,
    );
    if php_zend_type_core::ptr_is_absent(thumbnail.is_null()) {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            EXIF_ERROR_THUMBEOF,
        );
        return;
    }
    (*ImageInfo).Thumbnail.data = _estrndup(thumbnail, (*ImageInfo).Thumbnail.size);
    exif_thumbnail_build(ImageInfo);
}
unsafe extern "C" fn exif_process_undefined(
    mut result: *mut *mut ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
    mut byte_count: size_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(byte_count) {
        *result = _estrndup(value, byte_count);
        return byte_count.wrapping_add(1 as size_t) as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_process_string_raw(
    mut result: *mut *mut ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
    mut byte_count: size_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(byte_count) {
        *result = _safe_emalloc(byte_count, 1 as size_t, 1 as size_t)
            as *mut ::core::ffi::c_char;
        memcpy(
            *result as *mut ::core::ffi::c_void,
            value as *const ::core::ffi::c_void,
            byte_count,
        );
        *(*result).offset(byte_count as isize) = '\0' as i32 as ::core::ffi::c_char;
        return byte_count.wrapping_add(1 as size_t) as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_process_string(
    mut result: *mut *mut ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
    mut byte_count: size_t,
) -> ::core::ffi::c_int {
    byte_count = zend_strnlen(value, byte_count);
    if php_zend_type_core::value_is_positive(byte_count) {
        return exif_process_undefined(result, value, byte_count);
    }
    *result = _estrndup(b"\0" as *const u8 as *const ::core::ffi::c_char, 1 as size_t);
    return byte_count.wrapping_add(1 as size_t) as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_process_user_comment(
    mut ImageInfo: *const image_info_type,
    mut pszInfoPtr: *mut *mut ::core::ffi::c_char,
    mut pszEncoding: *mut *mut ::core::ffi::c_char,
    mut szValuePtr: *mut ::core::ffi::c_char,
    mut ByteCount: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    *pszEncoding = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if ByteCount >= 8 as ::core::ffi::c_int {
        let mut from: *const zend_encoding = ::core::ptr::null::<zend_encoding>();
        let mut to: *const zend_encoding = ::core::ptr::null::<zend_encoding>();
        if memcmp(
            szValuePtr as *const ::core::ffi::c_void,
            b"UNICODE\0\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            8 as size_t,
        ) == 0
        {
            let mut decode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            *pszEncoding = _estrdup(szValuePtr);
            szValuePtr = szValuePtr.offset(8 as ::core::ffi::c_int as isize);
            ByteCount -= 8 as ::core::ffi::c_int;
            if ByteCount >= 2 as ::core::ffi::c_int
                && memcmp(
                    szValuePtr as *const ::core::ffi::c_void,
                    b"\xFE\xFF\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    2 as size_t,
                ) == 0
            {
                decode = b"UCS-2BE\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                szValuePtr = szValuePtr.offset(2 as ::core::ffi::c_int as isize);
                ByteCount -= 2 as ::core::ffi::c_int;
            } else if ByteCount >= 2 as ::core::ffi::c_int
                && memcmp(
                    szValuePtr as *const ::core::ffi::c_void,
                    b"\xFF\xFE\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    2 as size_t,
                ) == 0
            {
                decode = b"UCS-2LE\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                szValuePtr = szValuePtr.offset(2 as ::core::ffi::c_int as isize);
                ByteCount -= 2 as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_nonzero((*ImageInfo).motorola_intel) {
                decode = (*ImageInfo).decode_unicode_be;
            } else {
                decode = (*ImageInfo).decode_unicode_le;
            }
            to = zend_multibyte_fetch_encoding((*ImageInfo).encode_unicode);
            from = zend_multibyte_fetch_encoding(decode);
            if php_zend_type_core::ptr_is_absent(to.is_null()) || php_zend_type_core::ptr_is_absent(from.is_null())
                || zend_multibyte_encoding_converter(
                    pszInfoPtr as *mut *mut ::core::ffi::c_uchar,
                    &raw mut len,
                    szValuePtr as *mut ::core::ffi::c_uchar,
                    ByteCount as size_t,
                    to,
                    from,
                ) == -(1 as ::core::ffi::c_int) as size_t
            {
                len = exif_process_string_raw(
                    pszInfoPtr,
                    szValuePtr,
                    ByteCount as size_t,
                ) as size_t;
            }
            return len as ::core::ffi::c_int;
        } else if memcmp(
            szValuePtr as *const ::core::ffi::c_void,
            b"ASCII\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            8 as size_t,
        ) == 0
        {
            *pszEncoding = _estrdup(szValuePtr);
            szValuePtr = szValuePtr.offset(8 as ::core::ffi::c_int as isize);
            ByteCount -= 8 as ::core::ffi::c_int;
        } else if memcmp(
            szValuePtr as *const ::core::ffi::c_void,
            b"JIS\0\0\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            8 as size_t,
        ) == 0
        {
            *pszEncoding = _estrdup(szValuePtr);
            szValuePtr = szValuePtr.offset(8 as ::core::ffi::c_int as isize);
            ByteCount -= 8 as ::core::ffi::c_int;
            to = zend_multibyte_fetch_encoding((*ImageInfo).encode_jis);
            from = zend_multibyte_fetch_encoding(
                if php_zend_type_core::value_is_nonzero((*ImageInfo).motorola_intel) {
                    (*ImageInfo).decode_jis_be
                } else {
                    (*ImageInfo).decode_jis_le
                },
            );
            if php_zend_type_core::ptr_is_absent(to.is_null()) || php_zend_type_core::ptr_is_absent(from.is_null())
                || zend_multibyte_encoding_converter(
                    pszInfoPtr as *mut *mut ::core::ffi::c_uchar,
                    &raw mut len,
                    szValuePtr as *mut ::core::ffi::c_uchar,
                    ByteCount as size_t,
                    to,
                    from,
                ) == -(1 as ::core::ffi::c_int) as size_t
            {
                len = exif_process_string_raw(
                    pszInfoPtr,
                    szValuePtr,
                    ByteCount as size_t,
                ) as size_t;
            }
            return len as ::core::ffi::c_int;
        } else if memcmp(
            szValuePtr as *const ::core::ffi::c_void,
            b"\0\0\0\0\0\0\0\0\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            8 as size_t,
        ) == 0
        {
            *pszEncoding = _estrdup(
                b"UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
            );
            szValuePtr = szValuePtr.offset(8 as ::core::ffi::c_int as isize);
            ByteCount -= 8 as ::core::ffi::c_int;
        }
    }
    if ByteCount > 0 as ::core::ffi::c_int {
        let mut a: ::core::ffi::c_int = ByteCount - 1 as ::core::ffi::c_int;
        while php_zend_type_core::value_is_nonzero(a)
            && *szValuePtr.offset(a as isize) as ::core::ffi::c_int == ' ' as i32
        {
            *szValuePtr.offset(a as isize) = '\0' as i32 as ::core::ffi::c_char;
            a -= 1;
        }
    }
    exif_process_string(pszInfoPtr, szValuePtr, ByteCount as size_t);
    return strlen(*pszInfoPtr) as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_process_unicode(
    mut ImageInfo: *const image_info_type,
    mut xp_field: *mut xp_field_type,
    mut tag: ::core::ffi::c_int,
    mut szValuePtr: *const ::core::ffi::c_char,
    mut ByteCount: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    (*xp_field).tag = tag;
    (*xp_field).value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if zend_multibyte_encoding_converter(
        &raw mut (*xp_field).value as *mut *mut ::core::ffi::c_uchar,
        &raw mut (*xp_field).size,
        szValuePtr as *const ::core::ffi::c_uchar,
        ByteCount as size_t,
        zend_multibyte_fetch_encoding((*ImageInfo).encode_unicode),
        zend_multibyte_fetch_encoding(
            (if php_zend_type_core::value_is_nonzero((*ImageInfo).motorola_intel) {
                (*ImageInfo).decode_unicode_be
            } else {
                (*ImageInfo).decode_unicode_le
            }),
        ),
    ) == -(1 as ::core::ffi::c_int) as size_t
    {
        (*xp_field).size = exif_process_string_raw(
            &raw mut (*xp_field).value,
            szValuePtr,
            ByteCount as size_t,
        ) as size_t;
    }
    return (*xp_field).size as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_process_IFD_in_MAKERNOTE(
    mut ImageInfo: *mut image_info_type,
    mut value_ptr: *mut ::core::ffi::c_char,
    mut value_len: ::core::ffi::c_int,
    mut info: *const exif_offset_info,
    mut displacement: size_t,
) -> bool {
    let mut section_index: ::core::ffi::c_int = SECTION_MAKERNOTE;
    let mut NumDirEntries: ::core::ffi::c_int = 0;
    let mut old_motorola_intel: ::core::ffi::c_int = 0;
    let mut maker_note: *const maker_note_type = ::core::ptr::null::<maker_note_type>();
    let mut dir_start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut new_info: exif_offset_info = exif_offset_info {
        offset_base: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        valid_start: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        valid_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut i: size_t = 0 as size_t;
    while i
        <= (::core::mem::size_of::<[maker_note_type; 21]>() as usize)
            .wrapping_div(::core::mem::size_of::<maker_note_type>() as usize)
    {
        if i
            == (::core::mem::size_of::<[maker_note_type; 21]>() as usize)
                .wrapping_div(::core::mem::size_of::<maker_note_type>() as usize)
        {
            return true_0 != 0;
        }
        maker_note = (&raw const maker_note_array as *const maker_note_type)
            .offset(i as isize);
        if !(php_zend_type_core::ptr_is_present((*maker_note).make.is_null())
            && (php_zend_type_core::ptr_is_absent((*ImageInfo).make.is_null())
                || strcmp((*maker_note).make, (*ImageInfo).make) != 0))
        {
            if !(php_zend_type_core::ptr_is_present((*maker_note).id_string.is_null())
                && value_len >= (*maker_note).id_string_len
                && strncmp(
                    (*maker_note).id_string,
                    value_ptr,
                    (*maker_note).id_string_len as size_t,
                ) != 0)
            {
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    if value_len < 2 as ::core::ffi::c_int
        || (*maker_note).offset >= value_len - 1 as ::core::ffi::c_int
    {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"IFD data too short: 0x%04X offset 0x%04X\0" as *const u8
                as *const ::core::ffi::c_char,
            value_len,
            (*maker_note).offset,
        );
        return true_0 != 0;
    }
    if php_zend_type_core::ptr_is_absent((*maker_note).tag_table.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return true_0 != 0;
    }
    dir_start = value_ptr.offset((*maker_note).offset as isize);
    (*ImageInfo).sections_found |= FOUND_MAKERNOTE;
    old_motorola_intel = (*ImageInfo).motorola_intel;
    match (*maker_note).byte_order as ::core::ffi::c_uint {
        0 => {
            (*ImageInfo).motorola_intel = 0 as ::core::ffi::c_int;
        }
        1 => {
            (*ImageInfo).motorola_intel = 1 as ::core::ffi::c_int;
        }
        2 | _ => {}
    }
    NumDirEntries = php_ifd_get16u(
        dir_start as *mut ::core::ffi::c_void,
        (*ImageInfo).motorola_intel,
    );
    if 2 as ::core::ffi::c_int + NumDirEntries * 12 as ::core::ffi::c_int > value_len {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_NOTICE,
            b"Potentially invalid endianness, trying again with different endianness before imminent failure.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*ImageInfo).motorola_intel = if (*ImageInfo).motorola_intel
            == 0 as ::core::ffi::c_int
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        NumDirEntries = php_ifd_get16u(
            dir_start as *mut ::core::ffi::c_void,
            (*ImageInfo).motorola_intel,
        );
    }
    if 2 as ::core::ffi::c_int + NumDirEntries * 12 as ::core::ffi::c_int > value_len {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"Illegal IFD size: 2 + 0x%04X*12 = 0x%04X > 0x%04X\0" as *const u8
                as *const ::core::ffi::c_char,
            NumDirEntries,
            2 as ::core::ffi::c_int + NumDirEntries * 12 as ::core::ffi::c_int,
            value_len,
        );
        return false_0 != 0;
    }
    if dir_start.offset_from(value_ptr) as ::core::ffi::c_long
        > (value_len
            - (2 as ::core::ffi::c_int + NumDirEntries * 12 as ::core::ffi::c_int))
            as ::core::ffi::c_long
    {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"Illegal IFD size: 0x%04X > 0x%04X\0" as *const u8
                as *const ::core::ffi::c_char,
            dir_start.offset_from(value_ptr) as ::core::ffi::c_long
                + (2 as ::core::ffi::c_int + NumDirEntries * 12 as ::core::ffi::c_int)
                    as ::core::ffi::c_long,
            value_len,
        );
        return false_0 != 0;
    }
    match (*maker_note).offset_mode as ::core::ffi::c_uint {
        1 => {
            exif_offset_info_init(
                &raw mut new_info,
                value_ptr,
                value_ptr,
                value_len as size_t,
            );
            info = &raw mut new_info;
        }
        0 | _ => {}
    }
    let mut de: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while de < NumDirEntries {
        let mut offset: size_t = (2 as ::core::ffi::c_int
            + 12 as ::core::ffi::c_int * de) as size_t;
        if !exif_process_IFD_TAG(
            ImageInfo,
            dir_start.offset(offset as isize),
            info,
            displacement,
            section_index,
            0 as ::core::ffi::c_int,
            (*maker_note).tag_table,
        ) {
            return false_0 != 0;
        }
        de += 1;
    }
    (*ImageInfo).motorola_intel = old_motorola_intel;
    return true_0 != 0;
}
unsafe extern "C" fn exif_process_IFD_TAG_impl(
    mut ImageInfo: *mut image_info_type,
    mut dir_entry: *mut ::core::ffi::c_char,
    mut info: *const exif_offset_info,
    mut displacement: size_t,
    mut section_index: ::core::ffi::c_int,
    mut ReadNextIFD: ::core::ffi::c_int,
    mut tag_table: tag_table_type,
) -> bool {
    let mut tag: ::core::ffi::c_uint = 0;
    let mut format: ::core::ffi::c_uint = 0;
    let mut components: ::core::ffi::c_uint = 0;
    let mut value_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tagname: [::core::ffi::c_char; 64] = [0; 64];
    let mut cbuf: [::core::ffi::c_char; 32] = [0; 32];
    let mut outside: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut byte_count: size_t = 0;
    let mut offset_val: size_t = 0;
    let mut byte_count_signed: int64_t = 0;
    tag = php_ifd_get16u(
        dir_entry as *mut ::core::ffi::c_void,
        (*ImageInfo).motorola_intel,
    ) as ::core::ffi::c_uint;
    format = php_ifd_get16u(
        dir_entry.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        (*ImageInfo).motorola_intel,
    ) as ::core::ffi::c_uint;
    components = php_ifd_get32u(
        dir_entry.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        (*ImageInfo).motorola_intel,
    );
    if php_zend_type_core::value_is_zero(format) || format > NUM_FORMATS as ::core::ffi::c_uint {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"Process tag(x%04X=%s): Illegal format code 0x%04X, suppose BYTE\0"
                as *const u8 as *const ::core::ffi::c_char,
            tag,
            exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
            format,
        );
        format = TAG_FMT_BYTE as ::core::ffi::c_uint;
    }
    byte_count_signed = components as int64_t
        * php_tiff_bytes_per_format[format as usize] as int64_t;
    if php_zend_type_core::value_is_negative(byte_count_signed) || byte_count_signed > INT32_MAX as int64_t {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"Process tag(x%04X=%s): Illegal byte_count\0" as *const u8
                as *const ::core::ffi::c_char,
            tag,
            exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
        );
        return false_0 != 0;
    }
    byte_count = byte_count_signed as size_t;
    if byte_count > 4 as size_t {
        offset_val = php_ifd_get32u(
            dir_entry.offset(8 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void,
            (*ImageInfo).motorola_intel,
        ) as size_t;
        value_ptr = exif_offset_info_try_get(info, offset_val, byte_count);
        if php_zend_type_core::ptr_is_absent(value_ptr.is_null()) {
            if byte_count > (*ImageInfo).FileSize
                || offset_val > (*ImageInfo).FileSize.wrapping_sub(byte_count)
                || (*ImageInfo).FileType as ::core::ffi::c_uint
                    != IMAGE_FILETYPE_TIFF_II as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                    && (*ImageInfo).FileType as ::core::ffi::c_uint
                        != IMAGE_FILETYPE_TIFF_MM as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    && (*ImageInfo).FileType as ::core::ffi::c_uint
                        != IMAGE_FILETYPE_JPEG as ::core::ffi::c_int
                            as ::core::ffi::c_uint
            {
                exif_error_docref(
                    b"exif_read_data#error_ifd\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ImageInfo,
                    E_WARNING,
                    b"Process tag(x%04X=%s): Illegal pointer offset(x%04X + x%04X = x%04X > x%04X)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    tag,
                    exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                    offset_val,
                    byte_count,
                    offset_val.wrapping_add(byte_count),
                    (*ImageInfo).FileSize,
                );
                return false_0 != 0;
            }
            if byte_count > ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize
            {
                value_ptr = (if 1 as ::core::ffi::c_int != 0 {
                    _safe_femalloc(byte_count, 1 as size_t, 0 as size_t)
                } else {
                    _safe_emalloc(byte_count, 1 as size_t, 0 as size_t)
                }) as *mut ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(value_ptr.is_null()) {
                    return false_0 != 0;
                }
                outside = value_ptr;
            } else {
                memset(
                    &raw mut cbuf as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                );
                value_ptr = &raw mut cbuf as *mut ::core::ffi::c_char;
            }
            let mut fpos: size_t = _php_stream_tell((*ImageInfo).infile) as size_t;
            _php_stream_seek(
                (*ImageInfo).infile,
                displacement.wrapping_add(offset_val) as zend_off_t,
                0 as ::core::ffi::c_int,
            );
            let mut fgot: size_t = _php_stream_tell((*ImageInfo).infile) as size_t;
            if fgot != displacement.wrapping_add(offset_val) {
                if php_zend_type_core::ptr_is_present(outside.is_null()) {
                    _efree(outside as *mut ::core::ffi::c_void);
                }
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"Wrong file pointer: 0x%08X != 0x%08X\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fgot,
                    displacement.wrapping_add(offset_val),
                );
                return false_0 != 0;
            }
            fgot = exif_read_from_stream_file_looped(
                (*ImageInfo).infile,
                value_ptr,
                byte_count,
            ) as size_t;
            _php_stream_seek(
                (*ImageInfo).infile,
                fpos as zend_off_t,
                0 as ::core::ffi::c_int,
            );
            if fgot != byte_count {
                if php_zend_type_core::ptr_is_present(outside.is_null()) {
                    _efree(outside as *mut ::core::ffi::c_void);
                }
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    EXIF_ERROR_FILEEOF,
                );
                return false_0 != 0;
            }
        }
    } else {
        value_ptr = dir_entry.offset(8 as ::core::ffi::c_int as isize);
        offset_val = value_ptr.offset_from((*info).offset_base) as ::core::ffi::c_long
            as size_t;
    }
    (*ImageInfo).sections_found |= FOUND_ANY_TAG;
    if section_index == SECTION_THUMBNAIL {
        if php_zend_type_core::ptr_is_absent((*ImageInfo).Thumbnail.data.is_null()) {
            if php_zend_type_core::value_is_zero(byte_count) {
                if php_zend_type_core::ptr_is_present(outside.is_null()) {
                    _efree(outside as *mut ::core::ffi::c_void);
                }
                exif_error_docref(
                    b"exif_read_data#error_ifd\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ImageInfo,
                    E_WARNING,
                    b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                        as *const ::core::ffi::c_char,
                    tag,
                    exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                );
                return false_0 != 0;
            }
            match tag {
                256 | 40962 => {
                    (*ImageInfo).Thumbnail.width = exif_convert_any_to_int(
                        value_ptr as *mut ::core::ffi::c_void,
                        exif_rewrite_tag_format_to_unsigned(
                            format as ::core::ffi::c_int,
                        ),
                        (*ImageInfo).motorola_intel,
                    );
                }
                257 | 40963 => {
                    (*ImageInfo).Thumbnail.height = exif_convert_any_to_int(
                        value_ptr as *mut ::core::ffi::c_void,
                        exif_rewrite_tag_format_to_unsigned(
                            format as ::core::ffi::c_int,
                        ),
                        (*ImageInfo).motorola_intel,
                    );
                }
                273 | 513 => {
                    (*ImageInfo).Thumbnail.offset = exif_convert_any_to_int(
                        value_ptr as *mut ::core::ffi::c_void,
                        exif_rewrite_tag_format_to_unsigned(
                            format as ::core::ffi::c_int,
                        ),
                        (*ImageInfo).motorola_intel,
                    );
                }
                279 => {
                    if (*ImageInfo).FileType as ::core::ffi::c_uint
                        == IMAGE_FILETYPE_TIFF_II as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                        || (*ImageInfo).FileType as ::core::ffi::c_uint
                            == IMAGE_FILETYPE_TIFF_MM as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                    {
                        (*ImageInfo).Thumbnail.filetype = (*ImageInfo).FileType;
                    } else {
                        (*ImageInfo).Thumbnail.filetype = IMAGE_FILETYPE_TIFF_MM;
                    }
                    (*ImageInfo).Thumbnail.size = exif_convert_any_to_int(
                        value_ptr as *mut ::core::ffi::c_void,
                        exif_rewrite_tag_format_to_unsigned(
                            format as ::core::ffi::c_int,
                        ),
                        (*ImageInfo).motorola_intel,
                    );
                }
                514 => {
                    if (*ImageInfo).Thumbnail.filetype as ::core::ffi::c_uint
                        == IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        (*ImageInfo).Thumbnail.filetype = IMAGE_FILETYPE_JPEG;
                        (*ImageInfo).Thumbnail.size = exif_convert_any_to_int(
                            value_ptr as *mut ::core::ffi::c_void,
                            exif_rewrite_tag_format_to_unsigned(
                                format as ::core::ffi::c_int,
                            ),
                            (*ImageInfo).motorola_intel,
                        );
                    }
                }
                _ => {}
            }
        }
    } else if section_index == SECTION_IFD0 || section_index == SECTION_EXIF {
        match tag {
            33432 => {
                let mut length: size_t = 0;
                if byte_count > 1 as size_t
                    && {
                        length = zend_strnlen(value_ptr, byte_count);
                        php_zend_type_core::value_is_positive(length)
                    }
                {
                    if length < byte_count.wrapping_sub(1 as size_t) {
                        if php_zend_type_core::ptr_is_present((*ImageInfo).CopyrightPhotographer.is_null()) {
                            _efree(
                                (*ImageInfo).CopyrightPhotographer
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        if php_zend_type_core::ptr_is_present((*ImageInfo).CopyrightEditor.is_null()) {
                            _efree(
                                (*ImageInfo).CopyrightEditor as *mut ::core::ffi::c_void,
                            );
                        }
                        if php_zend_type_core::ptr_is_present((*ImageInfo).Copyright.is_null()) {
                            _efree((*ImageInfo).Copyright as *mut ::core::ffi::c_void);
                        }
                        (*ImageInfo).CopyrightPhotographer = _estrdup(value_ptr);
                        (*ImageInfo).CopyrightEditor = _estrndup(
                            value_ptr
                                .offset(length as isize)
                                .offset(1 as ::core::ffi::c_int as isize),
                            byte_count.wrapping_sub(length).wrapping_sub(1 as size_t),
                        );
                        zend_spprintf(
                            &raw mut (*ImageInfo).Copyright,
                            0 as size_t,
                            b"%s, %s\0" as *const u8 as *const ::core::ffi::c_char,
                            (*ImageInfo).CopyrightPhotographer,
                            (*ImageInfo).CopyrightEditor,
                        );
                    } else {
                        if php_zend_type_core::ptr_is_present((*ImageInfo).Copyright.is_null()) {
                            _efree((*ImageInfo).Copyright as *mut ::core::ffi::c_void);
                        }
                        (*ImageInfo).Copyright = _estrndup(value_ptr, byte_count);
                    }
                }
            }
            37510 => {
                if php_zend_type_core::ptr_is_present((*ImageInfo).UserComment.is_null()) {
                    _efree((*ImageInfo).UserComment as *mut ::core::ffi::c_void);
                }
                (*ImageInfo).UserComment = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                if php_zend_type_core::ptr_is_present((*ImageInfo).UserCommentEncoding.is_null()) {
                    _efree((*ImageInfo).UserCommentEncoding as *mut ::core::ffi::c_void);
                }
                (*ImageInfo).UserCommentEncoding = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                (*ImageInfo).UserCommentLength = exif_process_user_comment(
                    ImageInfo,
                    &raw mut (*ImageInfo).UserComment,
                    &raw mut (*ImageInfo).UserCommentEncoding,
                    value_ptr,
                    byte_count as ::core::ffi::c_int,
                );
            }
            40091 | 40092 | 40093 | 40094 | 40095 => {
                let mut tmp_xp: *mut xp_field_type = _safe_erealloc(
                    (*ImageInfo).xp_fields.list as *mut ::core::ffi::c_void,
                    ((*ImageInfo).xp_fields.count + 1 as ::core::ffi::c_int) as size_t,
                    ::core::mem::size_of::<xp_field_type>() as size_t,
                    0 as size_t,
                ) as *mut xp_field_type;
                (*ImageInfo).sections_found |= FOUND_WINXP;
                (*ImageInfo).xp_fields.list = tmp_xp;
                (*ImageInfo).xp_fields.count += 1;
                exif_process_unicode(
                    ImageInfo,
                    (*ImageInfo)
                        .xp_fields
                        .list
                        .offset(
                            ((*ImageInfo).xp_fields.count - 1 as ::core::ffi::c_int)
                                as isize,
                        ) as *mut xp_field_type,
                    tag as ::core::ffi::c_int,
                    value_ptr,
                    byte_count as ::core::ffi::c_int,
                );
            }
            33437 => {
                if php_zend_type_core::value_is_zero(byte_count) {
                    if php_zend_type_core::ptr_is_present(outside.is_null()) {
                        _efree(outside as *mut ::core::ffi::c_void);
                    }
                    exif_error_docref(
                        b"exif_read_data#error_ifd\0" as *const u8
                            as *const ::core::ffi::c_char,
                        ImageInfo,
                        E_WARNING,
                        b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tag,
                        exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                    );
                    return false_0 != 0;
                }
                (*ImageInfo).ApertureFNumber = exif_convert_any_format(
                    value_ptr as *mut ::core::ffi::c_void,
                    format as ::core::ffi::c_int,
                    (*ImageInfo).motorola_intel,
                ) as ::core::ffi::c_float;
            }
            37378 | 37381 => {
                if (*ImageInfo).ApertureFNumber
                    == 0 as ::core::ffi::c_int as ::core::ffi::c_float
                {
                    if php_zend_type_core::value_is_zero(byte_count) {
                        if php_zend_type_core::ptr_is_present(outside.is_null()) {
                            _efree(outside as *mut ::core::ffi::c_void);
                        }
                        exif_error_docref(
                            b"exif_read_data#error_ifd\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ImageInfo,
                            E_WARNING,
                            b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                                as *const ::core::ffi::c_char,
                            tag,
                            exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                        );
                        return false_0 != 0;
                    }
                    (*ImageInfo).ApertureFNumber = expf(
                        (exif_convert_any_format(
                            value_ptr as *mut ::core::ffi::c_void,
                            format as ::core::ffi::c_int,
                            (*ImageInfo).motorola_intel,
                        ) * logf(2.0f32) as ::core::ffi::c_double * 0.5f64)
                            as ::core::ffi::c_float,
                    );
                }
            }
            37377 => {
                if (*ImageInfo).ExposureTime
                    == 0 as ::core::ffi::c_int as ::core::ffi::c_float
                {
                    if php_zend_type_core::value_is_zero(byte_count) {
                        if php_zend_type_core::ptr_is_present(outside.is_null()) {
                            _efree(outside as *mut ::core::ffi::c_void);
                        }
                        exif_error_docref(
                            b"exif_read_data#error_ifd\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ImageInfo,
                            E_WARNING,
                            b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                                as *const ::core::ffi::c_char,
                            tag,
                            exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                        );
                        return false_0 != 0;
                    }
                    (*ImageInfo).ExposureTime = expf(
                        (-exif_convert_any_format(
                            value_ptr as *mut ::core::ffi::c_void,
                            format as ::core::ffi::c_int,
                            (*ImageInfo).motorola_intel,
                        ) * logf(2.0f32) as ::core::ffi::c_double)
                            as ::core::ffi::c_float,
                    );
                }
            }
            33434 => {
                (*ImageInfo).ExposureTime = -(1 as ::core::ffi::c_int)
                    as ::core::ffi::c_float;
            }
            40962 => {
                if php_zend_type_core::value_is_zero(byte_count) {
                    if php_zend_type_core::ptr_is_present(outside.is_null()) {
                        _efree(outside as *mut ::core::ffi::c_void);
                    }
                    exif_error_docref(
                        b"exif_read_data#error_ifd\0" as *const u8
                            as *const ::core::ffi::c_char,
                        ImageInfo,
                        E_WARNING,
                        b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tag,
                        exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                    );
                    return false_0 != 0;
                }
                (*ImageInfo).ExifImageWidth = exif_convert_any_to_int(
                    value_ptr as *mut ::core::ffi::c_void,
                    exif_rewrite_tag_format_to_unsigned(format as ::core::ffi::c_int),
                    (*ImageInfo).motorola_intel,
                );
            }
            41486 => {
                if php_zend_type_core::value_is_zero(byte_count) {
                    if php_zend_type_core::ptr_is_present(outside.is_null()) {
                        _efree(outside as *mut ::core::ffi::c_void);
                    }
                    exif_error_docref(
                        b"exif_read_data#error_ifd\0" as *const u8
                            as *const ::core::ffi::c_char,
                        ImageInfo,
                        E_WARNING,
                        b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tag,
                        exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                    );
                    return false_0 != 0;
                }
                (*ImageInfo).FocalplaneXRes = exif_convert_any_format(
                    value_ptr as *mut ::core::ffi::c_void,
                    format as ::core::ffi::c_int,
                    (*ImageInfo).motorola_intel,
                );
            }
            37382 => {
                if php_zend_type_core::value_is_zero(byte_count) {
                    if php_zend_type_core::ptr_is_present(outside.is_null()) {
                        _efree(outside as *mut ::core::ffi::c_void);
                    }
                    exif_error_docref(
                        b"exif_read_data#error_ifd\0" as *const u8
                            as *const ::core::ffi::c_char,
                        ImageInfo,
                        E_WARNING,
                        b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tag,
                        exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                    );
                    return false_0 != 0;
                }
                (*ImageInfo).Distance = exif_convert_any_format(
                    value_ptr as *mut ::core::ffi::c_void,
                    format as ::core::ffi::c_int,
                    (*ImageInfo).motorola_intel,
                ) as ::core::ffi::c_float;
            }
            41488 => {
                if php_zend_type_core::value_is_zero(byte_count) {
                    if php_zend_type_core::ptr_is_present(outside.is_null()) {
                        _efree(outside as *mut ::core::ffi::c_void);
                    }
                    exif_error_docref(
                        b"exif_read_data#error_ifd\0" as *const u8
                            as *const ::core::ffi::c_char,
                        ImageInfo,
                        E_WARNING,
                        b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tag,
                        exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                    );
                    return false_0 != 0;
                }
                match exif_convert_any_to_int(
                    value_ptr as *mut ::core::ffi::c_void,
                    format as ::core::ffi::c_int,
                    (*ImageInfo).motorola_intel,
                ) {
                    1 => {
                        (*ImageInfo).FocalplaneUnits = 25.4f64;
                    }
                    2 => {
                        (*ImageInfo).FocalplaneUnits = 25.4f64;
                    }
                    3 => {
                        (*ImageInfo).FocalplaneUnits = 10 as ::core::ffi::c_int
                            as ::core::ffi::c_double;
                    }
                    4 => {
                        (*ImageInfo).FocalplaneUnits = 1 as ::core::ffi::c_int
                            as ::core::ffi::c_double;
                    }
                    5 => {
                        (*ImageInfo).FocalplaneUnits = 0.001f64;
                    }
                    _ => {}
                }
            }
            330 => {
                if format == TAG_FMT_IFD as ::core::ffi::c_uint {
                    exif_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        ImageInfo,
                        E_NOTICE,
                        b"Skip SUB IFD\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            271 => {
                if php_zend_type_core::ptr_is_present((*ImageInfo).make.is_null()) {
                    _efree((*ImageInfo).make as *mut ::core::ffi::c_void);
                }
                (*ImageInfo).make = _estrndup(value_ptr, byte_count);
            }
            272 => {
                if php_zend_type_core::ptr_is_present((*ImageInfo).model.is_null()) {
                    _efree((*ImageInfo).model as *mut ::core::ffi::c_void);
                }
                (*ImageInfo).model = _estrndup(value_ptr, byte_count);
            }
            37500 => {
                if !exif_process_IFD_in_MAKERNOTE(
                    ImageInfo,
                    value_ptr,
                    byte_count as ::core::ffi::c_int,
                    info,
                    displacement,
                ) {
                    if php_zend_type_core::ptr_is_present(outside.is_null()) {
                        _efree(outside as *mut ::core::ffi::c_void);
                    }
                    return false_0 != 0;
                }
            }
            34665 | 34853 | 40965 => {
                if php_zend_type_core::value_is_nonzero(ReadNextIFD) {
                    if php_zend_type_core::value_is_zero(byte_count) {
                        if php_zend_type_core::ptr_is_present(outside.is_null()) {
                            _efree(outside as *mut ::core::ffi::c_void);
                        }
                        exif_error_docref(
                            b"exif_read_data#error_ifd\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ImageInfo,
                            E_WARNING,
                            b"Process tag(x%04X=%s): Cannot be empty\0" as *const u8
                                as *const ::core::ffi::c_char,
                            tag,
                            exif_get_tagname_debug(tag as ::core::ffi::c_int, tag_table),
                        );
                        return false_0 != 0;
                    }
                    let mut Subdir_start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut sub_section_index: ::core::ffi::c_int = 0
                        as ::core::ffi::c_int;
                    match tag {
                        34665 => {
                            (*ImageInfo).sections_found |= FOUND_EXIF;
                            sub_section_index = SECTION_EXIF;
                        }
                        34853 => {
                            (*ImageInfo).sections_found |= FOUND_GPS;
                            sub_section_index = SECTION_GPS;
                        }
                        40965 => {
                            (*ImageInfo).sections_found |= FOUND_INTEROP;
                            sub_section_index = SECTION_INTEROP;
                        }
                        _ => {}
                    }
                    offset_val = php_ifd_get32u(
                        value_ptr as *mut ::core::ffi::c_void,
                        (*ImageInfo).motorola_intel,
                    ) as size_t;
                    Subdir_start = exif_offset_info_try_get(
                        info,
                        offset_val,
                        0 as size_t,
                    );
                    if php_zend_type_core::ptr_is_absent(Subdir_start.is_null()) {
                        exif_error_docref(
                            b"exif_read_data#error_ifd\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ImageInfo,
                            E_WARNING,
                            b"Illegal IFD Pointer\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        if php_zend_type_core::ptr_is_present(outside.is_null()) {
                            _efree(outside as *mut ::core::ffi::c_void);
                        }
                        return false_0 != 0;
                    }
                    if !exif_process_IFD_in_JPEG(
                        ImageInfo,
                        Subdir_start,
                        info,
                        displacement,
                        sub_section_index,
                        tag as ::core::ffi::c_int,
                    ) {
                        if php_zend_type_core::ptr_is_present(outside.is_null()) {
                            _efree(outside as *mut ::core::ffi::c_void);
                        }
                        return false_0 != 0;
                    }
                }
            }
            _ => {}
        }
    }
    exif_iif_add_tag(
        ImageInfo,
        section_index,
        exif_get_tagname_key(
            tag as ::core::ffi::c_int,
            &raw mut tagname as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
            tag_table,
        ),
        tag as ::core::ffi::c_int,
        format as ::core::ffi::c_int,
        components as size_t,
        value_ptr as *mut ::core::ffi::c_void,
        byte_count,
    );
    if php_zend_type_core::ptr_is_present(outside.is_null()) {
        _efree(outside as *mut ::core::ffi::c_void);
    }
    return true_0 != 0;
}
unsafe extern "C" fn exif_process_IFD_TAG(
    mut ImageInfo: *mut image_info_type,
    mut dir_entry: *mut ::core::ffi::c_char,
    mut info: *const exif_offset_info,
    mut displacement: size_t,
    mut section_index: ::core::ffi::c_int,
    mut ReadNextIFD: ::core::ffi::c_int,
    mut tag_table: tag_table_type,
) -> bool {
    let mut result: bool = false;
    let fresh3 = (*ImageInfo).ifd_count;
    (*ImageInfo).ifd_count = (*ImageInfo).ifd_count + 1;
    if fresh3 > MAX_IFD_TAGS {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"corrupt EXIF header: maximum IFD tag count reached\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if (*ImageInfo).ifd_nesting_level > MAX_IFD_NESTING_LEVEL {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"corrupt EXIF header: maximum directory nesting level reached\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return false_0 != 0;
    }
    (*ImageInfo).ifd_nesting_level += 1;
    result = exif_process_IFD_TAG_impl(
        ImageInfo,
        dir_entry,
        info,
        displacement,
        section_index,
        ReadNextIFD,
        tag_table,
    );
    (*ImageInfo).ifd_nesting_level -= 1;
    return result;
}
unsafe extern "C" fn exif_process_IFD_in_JPEG(
    mut ImageInfo: *mut image_info_type,
    mut dir_start: *mut ::core::ffi::c_char,
    mut info: *const exif_offset_info,
    mut displacement: size_t,
    mut section_index: ::core::ffi::c_int,
    mut tag: ::core::ffi::c_int,
) -> bool {
    let mut de: ::core::ffi::c_int = 0;
    let mut NumDirEntries: ::core::ffi::c_int = 0;
    let mut NextDirOffset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    (*ImageInfo).sections_found |= FOUND_IFD0;
    if !exif_offset_info_contains(info, dir_start, 2 as size_t) {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"Illegal IFD size\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    NumDirEntries = php_ifd_get16u(
        dir_start as *mut ::core::ffi::c_void,
        (*ImageInfo).motorola_intel,
    );
    if !exif_offset_info_contains(
        info,
        dir_start.offset(2 as ::core::ffi::c_int as isize),
        (NumDirEntries * 12 as ::core::ffi::c_int) as size_t,
    ) {
        exif_error_docref(
            b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo,
            E_WARNING,
            b"Illegal IFD size: x%04X + 2 + x%04X*12 = x%04X > x%04X\0" as *const u8
                as *const ::core::ffi::c_char,
            (dir_start as size_t)
                .wrapping_add(2 as size_t)
                .wrapping_sub((*info).valid_start as size_t) as ::core::ffi::c_int,
            NumDirEntries,
            (dir_start as size_t)
                .wrapping_add(2 as size_t)
                .wrapping_add((NumDirEntries * 12 as ::core::ffi::c_int) as size_t)
                .wrapping_sub((*info).valid_start as size_t) as ::core::ffi::c_int,
            (*info).valid_end.offset_from((*info).valid_start) as ::core::ffi::c_long,
        );
        return false_0 != 0;
    }
    de = 0 as ::core::ffi::c_int;
    while de < NumDirEntries {
        if !exif_process_IFD_TAG(
            ImageInfo,
            dir_start
                .offset(2 as ::core::ffi::c_int as isize)
                .offset((12 as ::core::ffi::c_int * de) as isize),
            info,
            displacement,
            section_index,
            1 as ::core::ffi::c_int,
            exif_get_tag_table(section_index),
        ) {
            return false_0 != 0;
        }
        de += 1;
    }
    if section_index == SECTION_THUMBNAIL {
        return true_0 != 0;
    }
    if !exif_offset_info_contains(
        info,
        dir_start
            .offset(2 as ::core::ffi::c_int as isize)
            .offset((NumDirEntries * 12 as ::core::ffi::c_int) as isize),
        4 as size_t,
    ) {
        return true_0 != 0;
    }
    if tag != TAG_EXIF_IFD_POINTER && tag != TAG_GPS_IFD_POINTER {
        NextDirOffset = php_ifd_get32u(
            dir_start
                .offset(2 as ::core::ffi::c_int as isize)
                .offset((12 as ::core::ffi::c_int * de) as isize)
                as *mut ::core::ffi::c_void,
            (*ImageInfo).motorola_intel,
        ) as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(NextDirOffset) {
        let mut next_dir_start: *mut ::core::ffi::c_char = exif_offset_info_try_get(
            info,
            NextDirOffset as size_t,
            0 as size_t,
        );
        if php_zend_type_core::ptr_is_absent(next_dir_start.is_null()) {
            exif_error_docref(
                b"exif_read_data#error_ifd\0" as *const u8 as *const ::core::ffi::c_char,
                ImageInfo,
                E_WARNING,
                b"Illegal IFD offset\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        if exif_process_IFD_in_JPEG(
            ImageInfo,
            next_dir_start,
            info,
            displacement,
            SECTION_THUMBNAIL,
            0 as ::core::ffi::c_int,
        ) {
            if (*ImageInfo).Thumbnail.filetype as ::core::ffi::c_uint
                != IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int as ::core::ffi::c_uint
                && php_zend_type_core::value_is_nonzero((*ImageInfo).Thumbnail.size) && php_zend_type_core::value_is_nonzero((*ImageInfo).Thumbnail.offset)
                && php_zend_type_core::value_is_nonzero((*ImageInfo).read_thumbnail)
            {
                exif_thumbnail_extract(ImageInfo, info);
            }
            return true_0 != 0;
        } else {
            return false_0 != 0
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn exif_process_TIFF_in_JPEG(
    mut ImageInfo: *mut image_info_type,
    mut CharBuf: *mut ::core::ffi::c_char,
    mut length: size_t,
    mut displacement: size_t,
) {
    let mut exif_value_2a: ::core::ffi::c_uint = 0;
    let mut offset_of_ifd: ::core::ffi::c_uint = 0;
    let mut info: exif_offset_info = exif_offset_info {
        offset_base: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        valid_start: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        valid_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    if length < 2 as size_t {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Missing TIFF alignment marker\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if memcmp(
        CharBuf as *const ::core::ffi::c_void,
        b"II\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        2 as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        (*ImageInfo).motorola_intel = 0 as ::core::ffi::c_int;
    } else if memcmp(
        CharBuf as *const ::core::ffi::c_void,
        b"MM\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        2 as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        (*ImageInfo).motorola_intel = 1 as ::core::ffi::c_int;
    } else {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Invalid TIFF alignment marker\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if length < 8 as size_t {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Invalid TIFF start (1)\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    exif_value_2a = php_ifd_get16u(
        CharBuf.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        (*ImageInfo).motorola_intel,
    ) as ::core::ffi::c_uint;
    offset_of_ifd = php_ifd_get32u(
        CharBuf.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        (*ImageInfo).motorola_intel,
    );
    if exif_value_2a != 0x2a as ::core::ffi::c_uint
        || offset_of_ifd < 0x8 as ::core::ffi::c_uint
    {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Invalid TIFF start (1)\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if offset_of_ifd as size_t > length {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Invalid IFD start\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*ImageInfo).sections_found |= FOUND_IFD0;
    exif_offset_info_init(&raw mut info, CharBuf, CharBuf, length);
    exif_process_IFD_in_JPEG(
        ImageInfo,
        CharBuf.offset(offset_of_ifd as isize),
        &raw mut info,
        displacement,
        SECTION_IFD0,
        0 as ::core::ffi::c_int,
    );
    if (*ImageInfo).FocalplaneXRes != 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        (*ImageInfo).CCDWidth = ((*ImageInfo).ExifImageWidth as ::core::ffi::c_double
            * (*ImageInfo).FocalplaneUnits / (*ImageInfo).FocalplaneXRes)
            as ::core::ffi::c_float;
    }
}
unsafe extern "C" fn exif_process_APP1(
    mut ImageInfo: *mut image_info_type,
    mut CharBuf: *mut ::core::ffi::c_char,
    mut length: size_t,
    mut displacement: size_t,
) {
    static mut ExifHeader: [uchar; 6] = [
        0x45 as ::core::ffi::c_int as uchar,
        0x78 as ::core::ffi::c_int as uchar,
        0x69 as ::core::ffi::c_int as uchar,
        0x66 as ::core::ffi::c_int as uchar,
        0 as ::core::ffi::c_int as uchar,
        0 as ::core::ffi::c_int as uchar,
    ];
    if length <= 8 as size_t
        || memcmp(
            CharBuf.offset(2 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_void,
            &raw const ExifHeader as *const uchar as *const ::core::ffi::c_void,
            6 as size_t,
        ) != 0
    {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Incorrect APP1 Exif Identifier Code\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    exif_process_TIFF_in_JPEG(
        ImageInfo,
        CharBuf.offset(8 as ::core::ffi::c_int as isize),
        length.wrapping_sub(8 as size_t),
        displacement.wrapping_add(8 as size_t),
    );
}
unsafe extern "C" fn exif_process_APP12(
    mut ImageInfo: *mut image_info_type,
    mut buffer: *mut ::core::ffi::c_char,
    mut length: size_t,
) {
    let mut l1: size_t = 0;
    let mut l2: size_t = 0 as size_t;
    l1 = zend_strnlen(
        buffer.offset(2 as ::core::ffi::c_int as isize),
        length.wrapping_sub(2 as size_t),
    );
    if php_zend_type_core::value_is_positive(l1) {
        exif_iif_add_tag(
            ImageInfo,
            SECTION_APP12,
            b"Company\0" as *const u8 as *const ::core::ffi::c_char,
            TAG_NONE,
            TAG_FMT_STRING,
            l1,
            buffer.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            l1,
        );
        if length > (2 as size_t).wrapping_add(l1).wrapping_add(1 as size_t) {
            l2 = zend_strnlen(
                buffer
                    .offset(2 as ::core::ffi::c_int as isize)
                    .offset(l1 as isize)
                    .offset(1 as ::core::ffi::c_int as isize),
                length
                    .wrapping_sub(2 as size_t)
                    .wrapping_sub(l1)
                    .wrapping_sub(1 as size_t),
            );
            exif_iif_add_tag(
                ImageInfo,
                SECTION_APP12,
                b"Info\0" as *const u8 as *const ::core::ffi::c_char,
                TAG_NONE,
                TAG_FMT_STRING,
                l2,
                buffer
                    .offset(2 as ::core::ffi::c_int as isize)
                    .offset(l1 as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                l2,
            );
        }
    }
}
unsafe extern "C" fn exif_scan_JPEG_header(mut ImageInfo: *mut image_info_type) -> bool {
    let mut sn: ::core::ffi::c_int = 0;
    let mut marker: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut last_marker: ::core::ffi::c_int = M_PSEUDO;
    let mut comment_correction: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ll: ::core::ffi::c_uint = 0;
    let mut lh: ::core::ffi::c_uint = 0;
    let mut Data: *mut uchar = ::core::ptr::null_mut::<uchar>();
    let mut fpos: size_t = 0;
    let mut size: size_t = 0;
    let mut got: size_t = 0;
    let mut itemlen: size_t = 0;
    let mut sof_info: jpeg_sof_info = jpeg_sof_info {
        bits_per_sample: 0,
        width: 0,
        height: 0,
        num_components: 0,
    };
    loop {
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return false_0 != 0;
        }
        if last_marker == M_COM && php_zend_type_core::value_is_nonzero(comment_correction) {
            comment_correction = 2 as ::core::ffi::c_int;
        }
        loop {
            marker = _php_stream_getc((*ImageInfo).infile);
            if marker == EOF {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    EXIF_ERROR_CORRUPT,
                );
                return false_0 != 0;
            }
            if last_marker == M_COM && comment_correction > 0 as ::core::ffi::c_int {
                if marker != 0xff as ::core::ffi::c_int {
                    marker = 0xff as ::core::ffi::c_int;
                    comment_correction -= 1;
                } else {
                    last_marker = M_PSEUDO;
                }
            }
            if !(marker == 0xff as ::core::ffi::c_int) {
                break;
            }
        }
        if last_marker == M_COM && php_zend_type_core::value_is_zero(comment_correction) {
            exif_error_docref(
                b"exif_read_data#error_mcom\0" as *const u8
                    as *const ::core::ffi::c_char,
                ImageInfo,
                E_NOTICE,
                b"Image has corrupt COM section: some software set wrong length information\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if last_marker == M_COM && php_zend_type_core::value_is_nonzero(comment_correction) {
            return php_zend_type_core::value_is_nonzero(M_EOI);
        }
        fpos = _php_stream_tell((*ImageInfo).infile) as size_t;
        lh = _php_stream_getc((*ImageInfo).infile) as ::core::ffi::c_uint;
        if lh == EOF as ::core::ffi::c_uint {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                EXIF_ERROR_CORRUPT,
            );
            return false_0 != 0;
        }
        ll = _php_stream_getc((*ImageInfo).infile) as ::core::ffi::c_uint;
        if ll == EOF as ::core::ffi::c_uint {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                EXIF_ERROR_CORRUPT,
            );
            return false_0 != 0;
        }
        itemlen = (lh << 8 as ::core::ffi::c_int | ll) as size_t;
        if itemlen < 2 as size_t {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                EXIF_ERROR_CORRUPT,
            );
            return false_0 != 0;
        }
        sn = exif_file_sections_add(
            ImageInfo,
            marker,
            itemlen,
            ::core::ptr::null_mut::<uchar>(),
        );
        Data = (*(*ImageInfo).file.list.offset(sn as isize)).data;
        *Data.offset(0 as ::core::ffi::c_int as isize) = lh as uchar;
        *Data.offset(1 as ::core::ffi::c_int as isize) = ll as uchar;
        got = exif_read_from_stream_file_looped(
            (*ImageInfo).infile,
            Data.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            itemlen.wrapping_sub(2 as size_t),
        ) as size_t;
        if got != itemlen.wrapping_sub(2 as size_t) {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"Error reading from file: got=x%04X(=%d) != itemlen-2=x%04X(=%d)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                got,
                got,
                itemlen.wrapping_sub(2 as size_t),
                itemlen.wrapping_sub(2 as size_t),
            );
            return false_0 != 0;
        }
        match marker {
            M_SOS => {
                if php_zend_type_core::value_is_nonzero((*ImageInfo).read_all) {
                    fpos = _php_stream_tell((*ImageInfo).infile) as size_t;
                    size = (*ImageInfo).FileSize.wrapping_sub(fpos);
                    sn = exif_file_sections_add(
                        ImageInfo,
                        M_PSEUDO,
                        size,
                        ::core::ptr::null_mut::<uchar>(),
                    );
                    Data = (*(*ImageInfo).file.list.offset(sn as isize)).data;
                    got = exif_read_from_stream_file_looped(
                        (*ImageInfo).infile,
                        Data as *mut ::core::ffi::c_char,
                        size,
                    ) as size_t;
                    if got != size {
                        exif_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            ImageInfo,
                            E_WARNING,
                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                            EXIF_ERROR_FILEEOF,
                        );
                        return false_0 != 0;
                    }
                }
                return true_0 != 0;
            }
            M_EOI => {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"No image in jpeg!\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return if (*ImageInfo).sections_found & !FOUND_COMPUTED != 0 {
                    true_0
                } else {
                    false_0
                } != 0;
            }
            M_COM => {
                exif_process_COM(ImageInfo, Data as *mut ::core::ffi::c_char, itemlen);
            }
            M_EXIF => {
                if php_zend_type_core::flags_are_clear((*ImageInfo).sections_found, FOUND_IFD0) {
                    exif_process_APP1(
                        ImageInfo,
                        Data as *mut ::core::ffi::c_char,
                        itemlen,
                        fpos,
                    );
                }
            }
            M_APP12 => {
                exif_process_APP12(ImageInfo, Data as *mut ::core::ffi::c_char, itemlen);
            }
            M_SOF0
            | M_SOF1
            | M_SOF2
            | M_SOF3
            | M_SOF5
            | M_SOF6
            | M_SOF7
            | M_SOF9
            | M_SOF10
            | M_SOF11
            | M_SOF13
            | M_SOF14
            | M_SOF15 => {
                if itemlen.wrapping_sub(2 as size_t) < 6 as size_t {
                    return false_0 != 0;
                }
                exif_process_SOFn(Data, marker, &raw mut sof_info);
                (*ImageInfo).Width = sof_info.width as ::core::ffi::c_int;
                (*ImageInfo).Height = sof_info.height as ::core::ffi::c_int;
                if sof_info.num_components == 3 as ::core::ffi::c_int {
                    (*ImageInfo).IsColor = 1 as ::core::ffi::c_int;
                } else {
                    (*ImageInfo).IsColor = 0 as ::core::ffi::c_int;
                }
            }
            _ => {}
        }
        last_marker = marker;
    };
}
unsafe extern "C" fn exif_scan_thumbnail(mut ImageInfo: *mut image_info_type) -> bool {
    let mut c: uchar = 0;
    let mut data: *mut uchar = (*ImageInfo).Thumbnail.data as *mut uchar;
    let mut n: ::core::ffi::c_int = 0;
    let mut marker: ::core::ffi::c_int = 0;
    let mut length: size_t = 2 as size_t;
    let mut pos: size_t = 0 as size_t;
    let mut sof_info: jpeg_sof_info = jpeg_sof_info {
        bits_per_sample: 0,
        width: 0,
        height: 0,
        num_components: 0,
    };
    if php_zend_type_core::ptr_is_absent(data.is_null()) || (*ImageInfo).Thumbnail.size < 4 as size_t {
        return false_0 != 0;
    }
    if memcmp(
        data as *const ::core::ffi::c_void,
        b"\xFF\xD8\xFF\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        3 as size_t,
    ) != 0
    {
        if php_zend_type_core::value_is_zero((*ImageInfo).Thumbnail.width) && php_zend_type_core::value_is_zero((*ImageInfo).Thumbnail.height) {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"Thumbnail is not a JPEG image\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return false_0 != 0;
    }
    loop {
        pos = pos.wrapping_add(length);
        if pos >= (*ImageInfo).Thumbnail.size {
            return false_0 != 0;
        }
        let fresh0 = pos;
        pos = pos.wrapping_add(1);
        c = *data.offset(fresh0 as isize);
        if pos >= (*ImageInfo).Thumbnail.size {
            return false_0 != 0;
        }
        if c as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            return false_0 != 0;
        }
        n = 8 as ::core::ffi::c_int;
        loop {
            let fresh1 = pos;
            pos = pos.wrapping_add(1);
            c = *data.offset(fresh1 as isize);
            if !(c as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                && {
                    let fresh2 = n;
                    n = n - 1;
                    php_zend_type_core::value_is_nonzero(fresh2)
                })
            {
                break;
            }
            if pos.wrapping_add(3 as size_t) >= (*ImageInfo).Thumbnail.size {
                return false_0 != 0;
            }
        }
        if c as ::core::ffi::c_int == 0xff as ::core::ffi::c_int {
            return false_0 != 0;
        }
        marker = c as ::core::ffi::c_int;
        if pos >= (*ImageInfo).Thumbnail.size {
            return false_0 != 0;
        }
        length = php_jpg_get16(data.offset(pos as isize) as *mut ::core::ffi::c_void)
            as size_t;
        if length > (*ImageInfo).Thumbnail.size
            || pos >= (*ImageInfo).Thumbnail.size.wrapping_sub(length)
        {
            return false_0 != 0;
        }
        match marker {
            M_SOF0
            | M_SOF1
            | M_SOF2
            | M_SOF3
            | M_SOF5
            | M_SOF6
            | M_SOF7
            | M_SOF9
            | M_SOF10
            | M_SOF11
            | M_SOF13
            | M_SOF14
            | M_SOF15 => {
                if length < 8 as size_t
                    || (*ImageInfo).Thumbnail.size.wrapping_sub(8 as size_t) < pos
                {
                    return false_0 != 0;
                }
                exif_process_SOFn(data.offset(pos as isize), marker, &raw mut sof_info);
                (*ImageInfo).Thumbnail.height = sof_info.height;
                (*ImageInfo).Thumbnail.width = sof_info.width;
                return true_0 != 0;
            }
            M_SOS | M_EOI => {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"Could not compute size of thumbnail\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            _ => {}
        }
    };
}
unsafe extern "C" fn exif_process_IFD_in_TIFF_impl(
    mut ImageInfo: *mut image_info_type,
    mut dir_offset: size_t,
    mut section_index: ::core::ffi::c_int,
) -> bool {
    let mut i: ::core::ffi::c_int = 0;
    let mut sn: ::core::ffi::c_int = 0;
    let mut num_entries: ::core::ffi::c_int = 0;
    let mut sub_section_index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dir_entry: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut ifd_size: size_t = 0;
    let mut dir_size: size_t = 0;
    let mut next_offset: size_t = 0;
    let mut entry_length: size_t = 0;
    let mut entry_value: size_t = 0 as size_t;
    let mut entry_tag: ::core::ffi::c_int = 0;
    let mut entry_type: ::core::ffi::c_int = 0;
    let mut tag_table: tag_table_type = exif_get_tag_table(section_index);
    if (*ImageInfo).FileSize >= 2 as size_t
        && (*ImageInfo).FileSize.wrapping_sub(2 as size_t) >= dir_offset
    {
        sn = exif_file_sections_add(
            ImageInfo,
            M_PSEUDO,
            2 as size_t,
            ::core::ptr::null_mut::<uchar>(),
        );
        _php_stream_seek(
            (*ImageInfo).infile,
            dir_offset as zend_off_t,
            0 as ::core::ffi::c_int,
        );
        if (exif_read_from_stream_file_looped(
            (*ImageInfo).infile,
            (*(*ImageInfo).file.list.offset(sn as isize)).data
                as *mut ::core::ffi::c_char,
            2 as size_t,
        ) != 2 as ssize_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return false_0 != 0;
        }
        num_entries = php_ifd_get16u(
            (*(*ImageInfo).file.list.offset(sn as isize)).data
                as *mut ::core::ffi::c_void,
            (*ImageInfo).motorola_intel,
        );
        dir_size = (2 as size_t)
            .wrapping_add((12 as size_t).wrapping_mul(num_entries as size_t))
            .wrapping_add(4 as size_t);
        if (*ImageInfo).FileSize >= dir_size
            && (*ImageInfo).FileSize.wrapping_sub(dir_size) >= dir_offset
        {
            if exif_file_sections_realloc(ImageInfo, sn, dir_size) != 0 {
                return false_0 != 0;
            }
            if (exif_read_from_stream_file_looped(
                (*ImageInfo).infile,
                (*(*ImageInfo).file.list.offset(sn as isize))
                    .data
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                dir_size.wrapping_sub(2 as size_t),
            ) as size_t != dir_size.wrapping_sub(2 as size_t)) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return false_0 != 0;
            }
            next_offset = php_ifd_get32u(
                (*(*ImageInfo).file.list.offset(sn as isize))
                    .data
                    .offset(dir_size as isize)
                    .offset(-(4 as ::core::ffi::c_int as isize))
                    as *mut ::core::ffi::c_void,
                (*ImageInfo).motorola_intel,
            ) as size_t;
            ifd_size = dir_size;
            i = 0 as ::core::ffi::c_int;
            while i < num_entries {
                dir_entry = (*(*ImageInfo).file.list.offset(sn as isize))
                    .data
                    .offset(2 as ::core::ffi::c_int as isize)
                    .offset((i * 12 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_uchar;
                entry_tag = php_ifd_get16u(
                    dir_entry.offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    (*ImageInfo).motorola_intel,
                );
                entry_type = php_ifd_get16u(
                    dir_entry.offset(2 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    (*ImageInfo).motorola_intel,
                );
                if entry_type > NUM_FORMATS {
                    exif_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        ImageInfo,
                        E_NOTICE,
                        b"Read from TIFF: tag(0x%04X,%12s): Illegal format code 0x%04X, switching to BYTE\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        entry_tag,
                        exif_get_tagname_debug(entry_tag, tag_table),
                        entry_type,
                    );
                    entry_type = TAG_FMT_BYTE;
                }
                entry_length = php_ifd_get32u(
                        dir_entry.offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        (*ImageInfo).motorola_intel,
                    )
                    .wrapping_mul(
                        php_tiff_bytes_per_format[entry_type as usize]
                            as ::core::ffi::c_uint,
                    ) as size_t;
                if entry_length <= 4 as size_t {
                    match entry_type {
                        TAG_FMT_USHORT => {
                            entry_value = php_ifd_get16u(
                                dir_entry.offset(8 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_void,
                                (*ImageInfo).motorola_intel,
                            ) as size_t;
                        }
                        TAG_FMT_SSHORT => {
                            entry_value = php_ifd_get16s(
                                dir_entry.offset(8 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_void,
                                (*ImageInfo).motorola_intel,
                            ) as size_t;
                        }
                        TAG_FMT_ULONG => {
                            entry_value = php_ifd_get32u(
                                dir_entry.offset(8 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_void,
                                (*ImageInfo).motorola_intel,
                            ) as size_t;
                        }
                        TAG_FMT_SLONG => {
                            entry_value = php_ifd_get32s(
                                dir_entry.offset(8 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_void,
                                (*ImageInfo).motorola_intel,
                            ) as size_t;
                        }
                        _ => {}
                    }
                    match entry_tag {
                        TAG_IMAGEWIDTH | TAG_COMP_IMAGE_WIDTH => {
                            (*ImageInfo).Width = entry_value as ::core::ffi::c_int;
                        }
                        TAG_IMAGEHEIGHT | TAG_COMP_IMAGE_HEIGHT => {
                            (*ImageInfo).Height = entry_value as ::core::ffi::c_int;
                        }
                        TAG_PHOTOMETRIC_INTERPRETATION => {
                            match entry_value {
                                0 | 1 | 4 => {
                                    (*ImageInfo).IsColor = 0 as ::core::ffi::c_int;
                                }
                                2 | 3 | 5 | 6 | 8 => {
                                    (*ImageInfo).IsColor = 1 as ::core::ffi::c_int;
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                } else {
                    let mut entry_offset: size_t = php_ifd_get32u(
                        dir_entry.offset(8 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        (*ImageInfo).motorola_intel,
                    ) as size_t;
                    if entry_offset.wrapping_add(entry_length)
                        > dir_offset.wrapping_add(ifd_size)
                        && entry_offset == dir_offset.wrapping_add(ifd_size)
                    {
                        ifd_size = entry_offset
                            .wrapping_add(entry_length)
                            .wrapping_sub(dir_offset);
                    }
                }
                i += 1;
            }
            if (*ImageInfo).FileSize
                >= (*(*ImageInfo).file.list.offset(sn as isize)).size
                && (*ImageInfo)
                    .FileSize
                    .wrapping_sub((*(*ImageInfo).file.list.offset(sn as isize)).size)
                    >= dir_offset
            {
                if ifd_size > dir_size {
                    if (*ImageInfo).FileSize < ifd_size
                        || dir_offset > (*ImageInfo).FileSize.wrapping_sub(ifd_size)
                    {
                        exif_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            ImageInfo,
                            E_WARNING,
                            b"Error in TIFF: filesize(x%04X) less than size of IFD(x%04X + x%04X)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*ImageInfo).FileSize,
                            dir_offset,
                            ifd_size,
                        );
                        return false_0 != 0;
                    }
                    if exif_file_sections_realloc(ImageInfo, sn, ifd_size) != 0 {
                        return false_0 != 0;
                    }
                    exif_read_from_stream_file_looped(
                        (*ImageInfo).infile,
                        (*(*ImageInfo).file.list.offset(sn as isize))
                            .data
                            .offset(dir_size as isize) as *mut ::core::ffi::c_char,
                        ifd_size.wrapping_sub(dir_size),
                    );
                }
                i = 0 as ::core::ffi::c_int;
                while i < num_entries {
                    dir_entry = (*(*ImageInfo).file.list.offset(sn as isize))
                        .data
                        .offset(2 as ::core::ffi::c_int as isize)
                        .offset((i * 12 as ::core::ffi::c_int) as isize)
                        as *mut ::core::ffi::c_uchar;
                    entry_tag = php_ifd_get16u(
                        dir_entry.offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        (*ImageInfo).motorola_intel,
                    );
                    entry_type = php_ifd_get16u(
                        dir_entry.offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        (*ImageInfo).motorola_intel,
                    );
                    if entry_tag == TAG_EXIF_IFD_POINTER
                        || entry_tag == TAG_INTEROP_IFD_POINTER
                        || entry_tag == TAG_GPS_IFD_POINTER || entry_tag == TAG_SUB_IFD
                    {
                        match entry_tag {
                            TAG_EXIF_IFD_POINTER => {
                                (*ImageInfo).sections_found |= FOUND_EXIF;
                                sub_section_index = SECTION_EXIF;
                            }
                            TAG_GPS_IFD_POINTER => {
                                (*ImageInfo).sections_found |= FOUND_GPS;
                                sub_section_index = SECTION_GPS;
                            }
                            TAG_INTEROP_IFD_POINTER => {
                                (*ImageInfo).sections_found |= FOUND_INTEROP;
                                sub_section_index = SECTION_INTEROP;
                            }
                            TAG_SUB_IFD => {
                                (*ImageInfo).sections_found |= FOUND_THUMBNAIL;
                                sub_section_index = SECTION_THUMBNAIL;
                            }
                            _ => {}
                        }
                        let mut entry_offset_0: size_t = php_ifd_get32u(
                            dir_entry.offset(8 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_void,
                            (*ImageInfo).motorola_intel,
                        ) as size_t;
                        exif_process_IFD_in_TIFF(
                            ImageInfo,
                            entry_offset_0,
                            sub_section_index,
                        );
                        if section_index != SECTION_THUMBNAIL && entry_tag == TAG_SUB_IFD
                        {
                            if (*ImageInfo).Thumbnail.filetype as ::core::ffi::c_uint
                                != IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int
                                    as ::core::ffi::c_uint && php_zend_type_core::value_is_nonzero((*ImageInfo).Thumbnail.size)
                                && php_zend_type_core::value_is_nonzero((*ImageInfo).Thumbnail.offset)
                                && php_zend_type_core::value_is_nonzero((*ImageInfo).read_thumbnail)
                            {
                                if php_zend_type_core::ptr_is_absent((*ImageInfo).Thumbnail.data.is_null())
                                    && exif_thumbnail_in_file(ImageInfo) as ::core::ffi::c_int
                                        != 0
                                {
                                    (*ImageInfo).Thumbnail.data = (if 1 as ::core::ffi::c_int
                                        != 0
                                    {
                                        _safe_femalloc(
                                            (*ImageInfo).Thumbnail.size,
                                            1 as size_t,
                                            0 as size_t,
                                        )
                                    } else {
                                        _safe_emalloc(
                                            (*ImageInfo).Thumbnail.size,
                                            1 as size_t,
                                            0 as size_t,
                                        )
                                    }) as *mut ::core::ffi::c_char;
                                    if php_zend_type_core::ptr_is_absent((*ImageInfo).Thumbnail.data.is_null()) {
                                        return false_0 != 0;
                                    }
                                    _php_stream_seek(
                                        (*ImageInfo).infile,
                                        (*ImageInfo).Thumbnail.offset as zend_off_t,
                                        0 as ::core::ffi::c_int,
                                    );
                                    let mut fgot: size_t = exif_read_from_stream_file_looped(
                                        (*ImageInfo).infile,
                                        (*ImageInfo).Thumbnail.data,
                                        (*ImageInfo).Thumbnail.size,
                                    ) as size_t;
                                    if fgot != (*ImageInfo).Thumbnail.size {
                                        exif_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            ImageInfo,
                                            E_WARNING,
                                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                            EXIF_ERROR_THUMBEOF,
                                        );
                                        _efree(
                                            (*ImageInfo).Thumbnail.data as *mut ::core::ffi::c_void,
                                        );
                                        (*ImageInfo).Thumbnail.data = ::core::ptr::null_mut::<
                                            ::core::ffi::c_char,
                                        >();
                                    } else {
                                        exif_thumbnail_build(ImageInfo);
                                    }
                                }
                            }
                        }
                    } else {
                        let mut info: exif_offset_info = exif_offset_info {
                            offset_base: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            valid_start: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            valid_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        };
                        exif_offset_info_init(
                            &raw mut info,
                            (*(*ImageInfo).file.list.offset(sn as isize))
                                .data
                                .offset(-(dir_offset as isize)) as *mut ::core::ffi::c_char,
                            (*(*ImageInfo).file.list.offset(sn as isize)).data
                                as *mut ::core::ffi::c_char,
                            ifd_size,
                        );
                        if !exif_process_IFD_TAG(
                            ImageInfo,
                            dir_entry as *mut ::core::ffi::c_char,
                            &raw mut info,
                            0 as size_t,
                            section_index,
                            0 as ::core::ffi::c_int,
                            tag_table,
                        ) {
                            return false_0 != 0;
                        }
                    }
                    i += 1;
                }
                if php_zend_type_core::value_is_nonzero(next_offset) && section_index != SECTION_THUMBNAIL {
                    exif_process_IFD_in_TIFF(ImageInfo, next_offset, SECTION_THUMBNAIL);
                    if php_zend_type_core::ptr_is_absent((*ImageInfo).Thumbnail.data.is_null())
                        && php_zend_type_core::value_is_nonzero((*ImageInfo).Thumbnail.offset)
                        && php_zend_type_core::value_is_nonzero((*ImageInfo).Thumbnail.size)
                        && php_zend_type_core::value_is_nonzero((*ImageInfo).read_thumbnail)
                        && php_zend_type_core::value_is_nonzero(exif_thumbnail_in_file(ImageInfo) as ::core::ffi::c_int)
                    {
                        (*ImageInfo).Thumbnail.data = (if 1 as ::core::ffi::c_int != 0 {
                            _safe_femalloc(
                                (*ImageInfo).Thumbnail.size,
                                1 as size_t,
                                0 as size_t,
                            )
                        } else {
                            _safe_emalloc(
                                (*ImageInfo).Thumbnail.size,
                                1 as size_t,
                                0 as size_t,
                            )
                        }) as *mut ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_absent((*ImageInfo).Thumbnail.data.is_null()) {
                            return false_0 != 0;
                        }
                        _php_stream_seek(
                            (*ImageInfo).infile,
                            (*ImageInfo).Thumbnail.offset as zend_off_t,
                            0 as ::core::ffi::c_int,
                        );
                        let mut fgot_0: size_t = exif_read_from_stream_file_looped(
                            (*ImageInfo).infile,
                            (*ImageInfo).Thumbnail.data,
                            (*ImageInfo).Thumbnail.size,
                        ) as size_t;
                        if fgot_0 != (*ImageInfo).Thumbnail.size {
                            exif_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                ImageInfo,
                                E_WARNING,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                EXIF_ERROR_THUMBEOF,
                            );
                            _efree(
                                (*ImageInfo).Thumbnail.data as *mut ::core::ffi::c_void,
                            );
                            (*ImageInfo).Thumbnail.data = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                        } else {
                            exif_thumbnail_build(ImageInfo);
                        }
                    }
                }
                return true_0 != 0;
            } else {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"Error in TIFF: filesize(x%04X) less than size of IFD(x%04X)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*ImageInfo).FileSize,
                    dir_offset
                        .wrapping_add((*(*ImageInfo).file.list.offset(sn as isize)).size),
                );
                return false_0 != 0;
            }
        } else {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"Error in TIFF: filesize(x%04X) less than size of IFD dir(x%04X)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*ImageInfo).FileSize,
                dir_offset.wrapping_add(dir_size),
            );
            return false_0 != 0;
        }
    } else {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Error in TIFF: filesize(x%04X) less than start of IFD dir(x%04X)\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*ImageInfo).FileSize,
            dir_offset.wrapping_add(2 as size_t),
        );
        return false_0 != 0;
    };
}
unsafe extern "C" fn exif_process_IFD_in_TIFF(
    mut ImageInfo: *mut image_info_type,
    mut dir_offset: size_t,
    mut section_index: ::core::ffi::c_int,
) -> bool {
    let mut result: bool = false;
    let fresh5 = (*ImageInfo).ifd_count;
    (*ImageInfo).ifd_count = (*ImageInfo).ifd_count + 1;
    if fresh5 > MAX_IFD_TAGS {
        return false_0 != 0;
    }
    if (*ImageInfo).ifd_nesting_level > MAX_IFD_NESTING_LEVEL {
        return false_0 != 0;
    }
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return false_0 != 0;
    }
    (*ImageInfo).ifd_nesting_level += 1;
    result = exif_process_IFD_in_TIFF_impl(ImageInfo, dir_offset, section_index);
    (*ImageInfo).ifd_nesting_level -= 1;
    return result;
}
unsafe extern "C" fn exif_isobmff_parse_box(
    mut buf: *mut ::core::ffi::c_uchar,
    mut box_0: *mut isobmff_box_type,
) -> ::core::ffi::c_int {
    (*box_0).size = php_ifd_get32u(
        buf as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
    ) as uint64_t;
    buf = buf.offset(4 as ::core::ffi::c_int as isize);
    (*box_0).type_0 = php_ifd_get32u(
        buf as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
    ) as uint32_t;
    if php_zend_type_core::value_is_not_one((*box_0).size) {
        return 8 as ::core::ffi::c_int;
    }
    buf = buf.offset(4 as ::core::ffi::c_int as isize);
    (*box_0).size = php_ifd_get64u(
        buf as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
    );
    return 16 as ::core::ffi::c_int;
}
unsafe extern "C" fn exif_isobmff_parse_meta(
    mut data: *mut ::core::ffi::c_uchar,
    mut end: *mut ::core::ffi::c_uchar,
    mut pos: *mut isobmff_item_pos_type,
) {
    let mut box_0: isobmff_box_type = isobmff_box_type {
        size: 0,
        type_0: 0,
    };
    let mut item: isobmff_box_type = isobmff_box_type {
        size: 0,
        type_0: 0,
    };
    let mut p: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut header_size: ::core::ffi::c_int = 0;
    let mut exif_id: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut version: ::core::ffi::c_int = 0;
    let mut item_count: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut remain: size_t = 0;
    let mut box_offset: *mut ::core::ffi::c_uchar = data
        .offset(4 as ::core::ffi::c_int as isize);
    while box_offset < end.offset(-(16 as ::core::ffi::c_int as isize)) {
        header_size = exif_isobmff_parse_box(box_offset, &raw mut box_0);
        if box_0.size < header_size as uint64_t {
            return;
        }
        p = box_offset;
        remain = end.offset_from(p) as ::core::ffi::c_long as size_t;
        if box_0.type_0
            == (::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(*b"iinf\0")[0 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"iinf\0")[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as uint32_t
                | ((::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"iinf\0")[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint32_t
                | ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"iinf\0")[3 as ::core::ffi::c_int as usize] as uint32_t
        {
            if remain < (header_size + 4 as ::core::ffi::c_int) as size_t {
                return;
            }
            remain = remain
                .wrapping_sub((header_size + 4 as ::core::ffi::c_int) as size_t);
            p = p.offset((header_size + 4 as ::core::ffi::c_int) as isize);
            version = *p.offset(-(4 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int;
            if version < 2 as ::core::ffi::c_int {
                if remain < 2 as size_t {
                    return;
                }
                remain = remain.wrapping_sub(2 as size_t);
                p = p.offset(2 as ::core::ffi::c_int as isize);
                item_count = php_ifd_get16u(
                    p.offset(-(2 as ::core::ffi::c_int as isize))
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                );
            } else {
                if remain < 4 as size_t {
                    return;
                }
                remain = remain.wrapping_sub(4 as size_t);
                p = p.offset(4 as ::core::ffi::c_int as isize);
                item_count = php_ifd_get32u(
                    p.offset(-(4 as ::core::ffi::c_int as isize))
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int;
            }
            i = 0 as ::core::ffi::c_int;
            while i < item_count && p < end.offset(-(20 as ::core::ffi::c_int as isize))
            {
                header_size = exif_isobmff_parse_box(p, &raw mut item);
                if item.size < header_size as uint64_t {
                    return;
                }
                if remain < (header_size + 12 as ::core::ffi::c_int) as size_t {
                    return;
                }
                if memcmp(
                    p
                        .offset(header_size as isize)
                        .offset(8 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    b"Exif\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                ) == 0
                {
                    exif_id = php_ifd_get16u(
                        p
                            .offset(header_size as isize)
                            .offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                    );
                    break;
                } else {
                    if remain < item.size as size_t {
                        return;
                    }
                    remain = (remain as ::core::ffi::c_ulong)
                        .wrapping_sub(item.size as ::core::ffi::c_ulong) as size_t
                        as size_t;
                    p = p.offset(item.size as isize);
                    i += 1;
                }
            }
            if exif_id < 0 as ::core::ffi::c_int {
                break;
            }
        } else if box_0.type_0
            == (::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(*b"iloc\0")[0 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"iloc\0")[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as uint32_t
                | ((::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"iloc\0")[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint32_t
                | ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"iloc\0")[3 as ::core::ffi::c_int as usize] as uint32_t
        {
            if remain < (header_size + 6 as ::core::ffi::c_int) as size_t {
                return;
            }
            remain = remain
                .wrapping_sub((header_size + 6 as ::core::ffi::c_int) as size_t);
            p = p.offset((header_size + 6 as ::core::ffi::c_int) as isize);
            version = *p.offset(-(6 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int;
            if version < 2 as ::core::ffi::c_int {
                if remain < 2 as size_t {
                    return;
                }
                remain = remain.wrapping_sub(2 as size_t);
                p = p.offset(2 as ::core::ffi::c_int as isize);
                item_count = php_ifd_get16u(
                    p.offset(-(2 as ::core::ffi::c_int as isize))
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                );
            } else {
                if remain < 4 as size_t {
                    return;
                }
                remain = remain.wrapping_sub(4 as size_t);
                p = p.offset(4 as ::core::ffi::c_int as isize);
                item_count = php_ifd_get32u(
                    p.offset(-(4 as ::core::ffi::c_int as isize))
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int;
            }
            i = 0 as ::core::ffi::c_int;
            while i < item_count && p < end.offset(-(16 as ::core::ffi::c_int as isize))
            {
                if php_ifd_get16u(p as *mut ::core::ffi::c_void, 1 as ::core::ffi::c_int)
                    == exif_id
                {
                    (*pos).offset = php_ifd_get32u(
                        p.offset(8 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                    ) as uint32_t;
                    (*pos).size = php_ifd_get32u(
                        p.offset(12 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                    ) as uint32_t;
                    break;
                } else {
                    i += 1;
                    p = p.offset(16 as ::core::ffi::c_int as isize);
                }
            }
            break;
        }
        if end.offset(-(16 as ::core::ffi::c_int as isize)).offset_from(box_offset)
            as ::core::ffi::c_long as uint64_t <= box_0.size
        {
            break;
        }
        box_offset = box_offset.offset(box_0.size as isize);
    }
}
unsafe extern "C" fn exif_scan_HEIF_header(
    mut ImageInfo: *mut image_info_type,
    mut buf: *mut ::core::ffi::c_uchar,
) -> bool {
    let mut box_0: isobmff_box_type = isobmff_box_type {
        size: 0,
        type_0: 0,
    };
    let mut pos: isobmff_item_pos_type = isobmff_item_pos_type {
        offset: 0,
        size: 0,
    };
    let mut data: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut limit: uint64_t = 0;
    let mut box_header_size: ::core::ffi::c_int = 0;
    let mut remain: ::core::ffi::c_int = 0;
    let mut ret: bool = false_0 != 0;
    let mut offset: size_t = php_ifd_get32u(
        buf as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
    ) as size_t;
    while (*ImageInfo).FileSize.wrapping_sub(16 as size_t) > offset {
        if _php_stream_seek(
            (*ImageInfo).infile,
            offset as zend_off_t,
            0 as ::core::ffi::c_int,
        ) < 0 as ::core::ffi::c_int
            || exif_read_from_stream_file_looped(
                (*ImageInfo).infile,
                buf as *mut ::core::ffi::c_char,
                16 as size_t,
            ) != 16 as ssize_t
        {
            break;
        }
        box_header_size = exif_isobmff_parse_box(buf, &raw mut box_0);
        if box_0.size < box_header_size as uint64_t {
            break;
        }
        if box_0.type_0
            == (::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(*b"meta\0")[0 as ::core::ffi::c_int as usize] as uint32_t)
                << 24 as ::core::ffi::c_int
                | ((::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"meta\0")[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as uint32_t
                | ((::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"meta\0")[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint32_t
                | ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(*b"meta\0")[3 as ::core::ffi::c_int as usize] as uint32_t
        {
            limit = box_0.size.wrapping_sub(box_header_size as uint64_t);
            if limit < 36 as uint64_t || limit > (*ImageInfo).FileSize as uint64_t {
                break;
            }
            data = (if 0 != 0 {
                if limit <= 8 as uint64_t {
                    _emalloc_8()
                } else if limit <= 16 as uint64_t {
                    _emalloc_16()
                } else if limit <= 24 as uint64_t {
                    _emalloc_24()
                } else if limit <= 32 as uint64_t {
                    _emalloc_32()
                } else if limit <= 40 as uint64_t {
                    _emalloc_40()
                } else if limit <= 48 as uint64_t {
                    _emalloc_48()
                } else if limit <= 56 as uint64_t {
                    _emalloc_56()
                } else if limit <= 64 as uint64_t {
                    _emalloc_64()
                } else if limit <= 80 as uint64_t {
                    _emalloc_80()
                } else if limit <= 96 as uint64_t {
                    _emalloc_96()
                } else if limit <= 112 as uint64_t {
                    _emalloc_112()
                } else if limit <= 128 as uint64_t {
                    _emalloc_128()
                } else if limit <= 160 as uint64_t {
                    _emalloc_160()
                } else if limit <= 192 as uint64_t {
                    _emalloc_192()
                } else if limit <= 224 as uint64_t {
                    _emalloc_224()
                } else if limit <= 256 as uint64_t {
                    _emalloc_256()
                } else if limit <= 320 as uint64_t {
                    _emalloc_320()
                } else if limit <= 384 as uint64_t {
                    _emalloc_384()
                } else if limit <= 448 as uint64_t {
                    _emalloc_448()
                } else if limit <= 512 as uint64_t {
                    _emalloc_512()
                } else if limit <= 640 as uint64_t {
                    _emalloc_640()
                } else if limit <= 768 as uint64_t {
                    _emalloc_768()
                } else if limit <= 896 as uint64_t {
                    _emalloc_896()
                } else if limit <= 1024 as uint64_t {
                    _emalloc_1024()
                } else if limit <= 1280 as uint64_t {
                    _emalloc_1280()
                } else if limit <= 1536 as uint64_t {
                    _emalloc_1536()
                } else if limit <= 1792 as uint64_t {
                    _emalloc_1792()
                } else if limit <= 2048 as uint64_t {
                    _emalloc_2048()
                } else if limit <= 2560 as uint64_t {
                    _emalloc_2560()
                } else if limit <= 3072 as uint64_t {
                    _emalloc_3072()
                } else if limit <= ZEND_MM_MAX_LARGE_SIZE as uint64_t {
                    _emalloc_large(limit as size_t)
                } else {
                    _emalloc_huge(limit as size_t)
                }
            } else {
                _emalloc(limit as size_t)
            }) as *mut ::core::ffi::c_uchar;
            remain = 16 as ::core::ffi::c_int - box_header_size;
            if php_zend_type_core::value_is_nonzero(remain) {
                memcpy(
                    data as *mut ::core::ffi::c_void,
                    buf.offset(box_header_size as isize) as *const ::core::ffi::c_void,
                    remain as size_t,
                );
            }
            memset(
                &raw mut pos as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<isobmff_item_pos_type>() as size_t,
            );
            if exif_read_from_stream_file_looped(
                (*ImageInfo).infile,
                data.offset(remain as isize) as *mut ::core::ffi::c_char,
                (limit as size_t).wrapping_sub(remain as size_t),
            ) as uint64_t == limit.wrapping_sub(remain as uint64_t)
            {
                exif_isobmff_parse_meta(data, data.offset(limit as isize), &raw mut pos);
            }
            if pos.size >= 2 as uint32_t && (pos.size as size_t) < (*ImageInfo).FileSize
                && (*ImageInfo).FileSize.wrapping_sub(pos.size as size_t)
                    >= pos.offset as size_t
                && _php_stream_seek(
                    (*ImageInfo).infile,
                    pos.offset.wrapping_add(2 as uint32_t) as zend_off_t,
                    0 as ::core::ffi::c_int,
                ) >= 0 as ::core::ffi::c_int
            {
                if limit >= pos.size.wrapping_sub(2 as uint32_t) as uint64_t {
                    limit = pos.size.wrapping_sub(2 as uint32_t) as uint64_t;
                } else {
                    limit = pos.size.wrapping_sub(2 as uint32_t) as uint64_t;
                    _efree(data as *mut ::core::ffi::c_void);
                    data = (if 0 != 0 {
                        if limit <= 8 as uint64_t {
                            _emalloc_8()
                        } else if limit <= 16 as uint64_t {
                            _emalloc_16()
                        } else if limit <= 24 as uint64_t {
                            _emalloc_24()
                        } else if limit <= 32 as uint64_t {
                            _emalloc_32()
                        } else if limit <= 40 as uint64_t {
                            _emalloc_40()
                        } else if limit <= 48 as uint64_t {
                            _emalloc_48()
                        } else if limit <= 56 as uint64_t {
                            _emalloc_56()
                        } else if limit <= 64 as uint64_t {
                            _emalloc_64()
                        } else if limit <= 80 as uint64_t {
                            _emalloc_80()
                        } else if limit <= 96 as uint64_t {
                            _emalloc_96()
                        } else if limit <= 112 as uint64_t {
                            _emalloc_112()
                        } else if limit <= 128 as uint64_t {
                            _emalloc_128()
                        } else if limit <= 160 as uint64_t {
                            _emalloc_160()
                        } else if limit <= 192 as uint64_t {
                            _emalloc_192()
                        } else if limit <= 224 as uint64_t {
                            _emalloc_224()
                        } else if limit <= 256 as uint64_t {
                            _emalloc_256()
                        } else if limit <= 320 as uint64_t {
                            _emalloc_320()
                        } else if limit <= 384 as uint64_t {
                            _emalloc_384()
                        } else if limit <= 448 as uint64_t {
                            _emalloc_448()
                        } else if limit <= 512 as uint64_t {
                            _emalloc_512()
                        } else if limit <= 640 as uint64_t {
                            _emalloc_640()
                        } else if limit <= 768 as uint64_t {
                            _emalloc_768()
                        } else if limit <= 896 as uint64_t {
                            _emalloc_896()
                        } else if limit <= 1024 as uint64_t {
                            _emalloc_1024()
                        } else if limit <= 1280 as uint64_t {
                            _emalloc_1280()
                        } else if limit <= 1536 as uint64_t {
                            _emalloc_1536()
                        } else if limit <= 1792 as uint64_t {
                            _emalloc_1792()
                        } else if limit <= 2048 as uint64_t {
                            _emalloc_2048()
                        } else if limit <= 2560 as uint64_t {
                            _emalloc_2560()
                        } else if limit <= 3072 as uint64_t {
                            _emalloc_3072()
                        } else if limit <= ZEND_MM_MAX_LARGE_SIZE as uint64_t {
                            _emalloc_large(limit as size_t)
                        } else {
                            _emalloc_huge(limit as size_t)
                        }
                    } else {
                        _emalloc(limit as size_t)
                    }) as *mut ::core::ffi::c_uchar;
                }
                if exif_read_from_stream_file_looped(
                    (*ImageInfo).infile,
                    data as *mut ::core::ffi::c_char,
                    limit as size_t,
                ) as uint64_t == limit
                {
                    exif_process_APP1(
                        ImageInfo,
                        data as *mut ::core::ffi::c_char,
                        limit as size_t,
                        pos.offset.wrapping_add(2 as uint32_t) as size_t,
                    );
                    ret = true_0 != 0;
                }
            }
            _efree(data as *mut ::core::ffi::c_void);
            break;
        } else {
            if offset.wrapping_add(box_0.size as size_t) < offset {
                break;
            }
            offset = (offset as ::core::ffi::c_ulong)
                .wrapping_add(box_0.size as ::core::ffi::c_ulong) as size_t as size_t;
        }
    }
    return ret;
}
unsafe extern "C" fn exif_scan_FILE_header(mut ImageInfo: *mut image_info_type) -> bool {
    let mut file_header: [::core::ffi::c_uchar; 16] = [0; 16];
    (*ImageInfo).FileType = IMAGE_FILETYPE_UNKNOWN;
    if ((*ImageInfo).FileSize < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"File too small (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            (*ImageInfo).FileSize,
        );
        return false_0 != 0;
    }
    _php_stream_seek((*ImageInfo).infile, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    if exif_read_from_stream_file_looped(
        (*ImageInfo).infile,
        &raw mut file_header as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
        2 as size_t,
    ) != 2 as ssize_t
    {
        return false_0 != 0;
    }
    if file_header[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        == 0xff as ::core::ffi::c_int
        && file_header[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == M_SOI
    {
        (*ImageInfo).FileType = IMAGE_FILETYPE_JPEG;
        if exif_scan_JPEG_header(ImageInfo) {
            return true_0 != 0
        } else {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"Invalid JPEG file\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    } else if (*ImageInfo).FileSize >= 8 as size_t {
        if exif_read_from_stream_file_looped(
            (*ImageInfo).infile,
            (&raw mut file_header as *mut ::core::ffi::c_uchar)
                .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            6 as size_t,
        ) != 6 as ssize_t
        {
            return false_0 != 0;
        }
        if memcmp(
            &raw mut file_header as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            b"II*\0\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            (*ImageInfo).FileType = IMAGE_FILETYPE_TIFF_II;
            (*ImageInfo).motorola_intel = 0 as ::core::ffi::c_int;
            (*ImageInfo).sections_found |= FOUND_IFD0;
            if exif_process_IFD_in_TIFF(
                ImageInfo,
                php_ifd_get32u(
                    (&raw mut file_header as *mut ::core::ffi::c_uchar)
                        .offset(4 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    (*ImageInfo).motorola_intel,
                ) as size_t,
                SECTION_IFD0,
            ) {
                return true_0 != 0
            } else {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"Invalid TIFF file\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
        } else if memcmp(
            &raw mut file_header as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            b"MM\0*\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            (*ImageInfo).FileType = IMAGE_FILETYPE_TIFF_MM;
            (*ImageInfo).motorola_intel = 1 as ::core::ffi::c_int;
            (*ImageInfo).sections_found |= FOUND_IFD0;
            if exif_process_IFD_in_TIFF(
                ImageInfo,
                php_ifd_get32u(
                    (&raw mut file_header as *mut ::core::ffi::c_uchar)
                        .offset(4 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    (*ImageInfo).motorola_intel,
                ) as size_t,
                SECTION_IFD0,
            ) {
                return true_0 != 0
            } else {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"Invalid TIFF file\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
        } else if (*ImageInfo).FileSize > 16 as size_t
            && memcmp(
                (&raw mut file_header as *mut ::core::ffi::c_uchar)
                    .offset(4 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                b"ftyp\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
            && exif_read_from_stream_file_looped(
                (*ImageInfo).infile,
                (&raw mut file_header as *mut ::core::ffi::c_uchar)
                    .offset(8 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                4 as size_t,
            ) == 4 as ssize_t
            && (memcmp(
                (&raw mut file_header as *mut ::core::ffi::c_uchar)
                    .offset(8 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                b"heic\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                || memcmp(
                    (&raw mut file_header as *mut ::core::ffi::c_uchar)
                        .offset(8 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    b"heix\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                ) == 0
                || memcmp(
                    (&raw mut file_header as *mut ::core::ffi::c_uchar)
                        .offset(8 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    b"mif1\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                ) == 0)
        {
            if exif_scan_HEIF_header(
                ImageInfo,
                &raw mut file_header as *mut ::core::ffi::c_uchar,
            ) {
                (*ImageInfo).FileType = IMAGE_FILETYPE_HEIF;
                return true_0 != 0;
            } else {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"Invalid HEIF file\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
        } else {
            exif_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ImageInfo,
                E_WARNING,
                b"File not supported\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn exif_discard_imageinfo(mut ImageInfo: *mut image_info_type) {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present((*ImageInfo).FileName.is_null()) {
        _efree((*ImageInfo).FileName as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).UserComment.is_null()) {
        _efree((*ImageInfo).UserComment as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).UserCommentEncoding.is_null()) {
        _efree((*ImageInfo).UserCommentEncoding as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).Copyright.is_null()) {
        _efree((*ImageInfo).Copyright as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).CopyrightPhotographer.is_null()) {
        _efree((*ImageInfo).CopyrightPhotographer as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).CopyrightEditor.is_null()) {
        _efree((*ImageInfo).CopyrightEditor as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).Thumbnail.data.is_null()) {
        _efree((*ImageInfo).Thumbnail.data as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).encode_unicode.is_null()) {
        _efree((*ImageInfo).encode_unicode as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).decode_unicode_be.is_null()) {
        _efree((*ImageInfo).decode_unicode_be as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).decode_unicode_le.is_null()) {
        _efree((*ImageInfo).decode_unicode_le as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).encode_jis.is_null()) {
        _efree((*ImageInfo).encode_jis as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).decode_jis_be.is_null()) {
        _efree((*ImageInfo).decode_jis_be as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).decode_jis_le.is_null()) {
        _efree((*ImageInfo).decode_jis_le as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).make.is_null()) {
        _efree((*ImageInfo).make as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).model.is_null()) {
        _efree((*ImageInfo).model as *mut ::core::ffi::c_void);
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*ImageInfo).xp_fields.count {
        if !(*(*ImageInfo).xp_fields.list.offset(i as isize)).value.is_null() {
            _efree(
                (*(*ImageInfo).xp_fields.list.offset(i as isize)).value
                    as *mut ::core::ffi::c_void,
            );
        }
        i += 1;
    }
    if php_zend_type_core::ptr_is_present((*ImageInfo).xp_fields.list.is_null()) {
        _efree((*ImageInfo).xp_fields.list as *mut ::core::ffi::c_void);
    }
    i = 0 as ::core::ffi::c_int;
    while i < SECTION_COUNT {
        exif_iif_free(ImageInfo, i);
        i += 1;
    }
    exif_file_sections_free(ImageInfo);
    memset(
        ImageInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<image_info_type>() as size_t,
    );
}
unsafe extern "C" fn exif_read_from_impl(
    mut ImageInfo: *mut image_info_type,
    mut stream: *mut php_stream,
    mut read_thumbnail: ::core::ffi::c_int,
    mut read_all: ::core::ffi::c_int,
) -> bool {
    let mut ret: bool = false;
    let mut st: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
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
    };
    memset(
        ImageInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<image_info_type>() as size_t,
    );
    (*ImageInfo).motorola_intel = -(1 as ::core::ffi::c_int);
    (*ImageInfo).infile = stream;
    (*ImageInfo).FileName = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*(*ImageInfo).infile).ops
        == &raw mut php_stream_stdio_ops as *const php_stream_ops
    {
        if php_zend_type_core::ptr_is_present((*stream).orig_path.is_null())
            && stat((*stream).orig_path, &raw mut st) >= 0 as ::core::ffi::c_int
        {
            let mut base: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            if st.st_mode & S_IFMT as __mode_t != S_IFREG as __mode_t {
                exif_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ImageInfo,
                    E_WARNING,
                    b"Not a file\0" as *const u8 as *const ::core::ffi::c_char,
                );
                (*ImageInfo).infile = ::core::ptr::null_mut::<php_stream>();
                return false_0 != 0;
            }
            base = php_basename(
                (*stream).orig_path,
                strlen((*stream).orig_path),
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
            );
            (*ImageInfo).FileName = _estrndup(
                &raw mut (*base).val as *mut ::core::ffi::c_char,
                (*base).len,
            );
            zend_string_release_ex(
                base as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*ImageInfo).FileDateTime = st.st_mtim.tv_sec as time_t;
            (*ImageInfo).FileSize = st.st_size as size_t;
        }
    } else if php_zend_type_core::value_is_zero((*ImageInfo).FileSize) {
        _php_stream_seek((*ImageInfo).infile, 0 as zend_off_t, 2 as ::core::ffi::c_int);
        (*ImageInfo).FileSize = _php_stream_tell((*ImageInfo).infile) as size_t;
        _php_stream_seek((*ImageInfo).infile, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    }
    (*ImageInfo).read_thumbnail = read_thumbnail;
    (*ImageInfo).read_all = read_all;
    (*ImageInfo).Thumbnail.filetype = IMAGE_FILETYPE_UNKNOWN;
    (*ImageInfo).encode_unicode = _estrdup(exif_globals.encode_unicode);
    (*ImageInfo).decode_unicode_be = _estrdup(exif_globals.decode_unicode_be);
    (*ImageInfo).decode_unicode_le = _estrdup(exif_globals.decode_unicode_le);
    (*ImageInfo).encode_jis = _estrdup(exif_globals.encode_jis);
    (*ImageInfo).decode_jis_be = _estrdup(exif_globals.decode_jis_be);
    (*ImageInfo).decode_jis_le = _estrdup(exif_globals.decode_jis_le);
    (*ImageInfo).ifd_nesting_level = 0 as ::core::ffi::c_int;
    (*ImageInfo).ifd_count = 0 as ::core::ffi::c_int;
    (*ImageInfo).num_errors = 0 as ::core::ffi::c_int;
    ret = exif_scan_FILE_header(ImageInfo);
    return ret;
}
unsafe extern "C" fn exif_read_from_stream(
    mut ImageInfo: *mut image_info_type,
    mut stream: *mut php_stream,
    mut read_thumbnail: ::core::ffi::c_int,
    mut read_all: ::core::ffi::c_int,
) -> bool {
    let mut ret: bool = false;
    let mut old_pos: off_t = _php_stream_tell(stream) as off_t;
    if php_zend_type_core::value_is_nonzero(old_pos) {
        _php_stream_seek(stream, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    }
    ret = exif_read_from_impl(ImageInfo, stream, read_thumbnail, read_all);
    if php_zend_type_core::value_is_nonzero(old_pos) {
        _php_stream_seek(stream, old_pos as zend_off_t, 0 as ::core::ffi::c_int);
    }
    return ret;
}
unsafe extern "C" fn exif_read_from_file(
    mut ImageInfo: *mut image_info_type,
    mut FileName: *const ::core::ffi::c_char,
    mut read_thumbnail: ::core::ffi::c_int,
    mut read_all: ::core::ffi::c_int,
) -> bool {
    let mut ret: bool = false;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    stream = _php_stream_open_wrapper_ex(
        FileName,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x10 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        memset(
            &raw mut ImageInfo as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<*mut image_info_type>() as size_t,
        );
        exif_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ImageInfo,
            E_WARNING,
            b"Unable to open file\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    ret = exif_read_from_stream(ImageInfo, stream, read_thumbnail, read_all);
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zif_exif_read_data(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z_sections_needed: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut sub_arrays: bool = 0 as ::core::ffi::c_int != 0;
    let mut read_thumbnail: bool = 0 as ::core::ffi::c_int != 0;
    let mut read_all: bool = 0 as ::core::ffi::c_int != 0;
    let mut stream: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ret: bool = false;
    let mut i: ::core::ffi::c_int = 0;
    let mut sections_needed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ImageInfo: image_info_type = image_info_type {
        infile: ::core::ptr::null_mut::<php_stream>(),
        FileName: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        FileDateTime: 0,
        FileSize: 0,
        FileType: IMAGE_FILETYPE_UNKNOWN,
        Height: 0,
        Width: 0,
        IsColor: 0,
        make: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        model: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ApertureFNumber: 0.,
        ExposureTime: 0.,
        FocalplaneUnits: 0.,
        CCDWidth: 0.,
        FocalplaneXRes: 0.,
        ExifImageWidth: 0,
        FocalLength: 0.,
        Distance: 0.,
        motorola_intel: 0,
        UserComment: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        UserCommentLength: 0,
        UserCommentEncoding: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        encode_unicode: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_unicode_be: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_unicode_le: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        encode_jis: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_jis_be: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_jis_le: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        Copyright: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        CopyrightPhotographer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        CopyrightEditor: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        xp_fields: xp_field_list {
            count: 0,
            list: ::core::ptr::null_mut::<xp_field_type>(),
        },
        Thumbnail: thumbnail_data {
            filetype: IMAGE_FILETYPE_UNKNOWN,
            width: 0,
            height: 0,
            size: 0,
            offset: 0,
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        sections_found: 0,
        info_list: [image_info_list {
            count: 0,
            alloc_count: 0,
            list: ::core::ptr::null_mut::<image_info_data>(),
        }; 14],
        read_thumbnail: 0,
        read_all: 0,
        ifd_nesting_level: 0,
        ifd_count: 0,
        num_errors: 0,
        file: file_section_list {
            count: 0,
            alloc_count: 0,
            list: ::core::ptr::null_mut::<file_section>(),
        },
    };
    let mut sections_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_128: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_128 = 18201902862271706575;
            } else {
                current_block_128 = 2668756484064249700;
            }
        } else {
            current_block_128 = 2668756484064249700;
        }
        match current_block_128 {
            18201902862271706575 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                );
                _optional = 1 as ::core::ffi::c_int != 0;
                _i = _i.wrapping_add(1);
                if _optional {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_128 = 18201902862271706575;
                    } else {
                        current_block_128 = 13460095289871124136;
                    }
                } else {
                    current_block_128 = 13460095289871124136;
                }
                match current_block_128 {
                    18201902862271706575 => {}
                    _ => {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_str(
                            _arg,
                            &raw mut z_sections_needed,
                            1 as ::core::ffi::c_int != 0,
                            _i,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        } else {
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_128 = 18201902862271706575;
                                } else {
                                    current_block_128 = 13723035087248630346;
                                }
                            } else {
                                current_block_128 = 13723035087248630346;
                            }
                            match current_block_128 {
                                18201902862271706575 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_bool(
                                        _arg,
                                        &raw mut sub_arrays,
                                        &raw mut _dummy,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_BOOL as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_128 = 18201902862271706575;
                                            } else {
                                                current_block_128 = 2652804691515851435;
                                            }
                                        } else {
                                            current_block_128 = 2652804691515851435;
                                        }
                                        match current_block_128 {
                                            18201902862271706575 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_bool(
                                                    _arg,
                                                    &raw mut read_thumbnail,
                                                    &raw mut _dummy,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_BOOL as ::core::ffi::c_int
                                                    }) as zend_expected_type;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    memset(
        &raw mut ImageInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<image_info_type>() as size_t,
    );
    if php_zend_type_core::ptr_is_present(z_sections_needed.is_null()) {
        zend_spprintf(
            &raw mut sections_str,
            0 as size_t,
            b",%s,\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*z_sections_needed).val as *mut ::core::ffi::c_char,
        );
        let mut s: *mut ::core::ffi::c_char = sections_str;
        loop {
            s = s.offset(1);
            if !(*s != 0) {
                break;
            }
            if *s as ::core::ffi::c_int == ' ' as i32 {
                *s = ',' as i32 as ::core::ffi::c_char;
            }
        }
        i = 0 as ::core::ffi::c_int;
        while i < SECTION_COUNT {
            let mut tmp: [::core::ffi::c_char; 64] = [0; 64];
            ap_php_snprintf(
                &raw mut tmp as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
                b",%s,\0" as *const u8 as *const ::core::ffi::c_char,
                exif_get_sectionname(i),
            );
            if !strstr(sections_str, &raw mut tmp as *mut ::core::ffi::c_char).is_null()
            {
                sections_needed |= (1 as ::core::ffi::c_int) << i;
            }
            i += 1;
        }
        if php_zend_type_core::ptr_is_present(sections_str.is_null()) {
            _efree(sections_str as *mut ::core::ffi::c_void);
        }
    }
    if zval_get_type(stream) as ::core::ffi::c_int == IS_RESOURCE {
        let mut p_stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        p_stream = zend_fetch_resource2(
            (*stream).value.res,
            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_absent(p_stream.is_null()) {
            return;
        }
        ret = exif_read_from_stream(
            &raw mut ImageInfo,
            p_stream,
            read_thumbnail as ::core::ffi::c_int,
            read_all as ::core::ffi::c_int,
        );
    } else {
        if !try_convert_to_string(stream as *mut zval) {
            return;
        }
        if (*(*stream).value.str_0).len == 0 {
            zend_argument_must_not_be_empty_error(1 as uint32_t);
            return;
        }
        if zend_str_has_nul_byte((*stream).value.str_0) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            zend_argument_value_error(
                1 as uint32_t,
                b"must not contain any null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        ret = exif_read_from_file(
            &raw mut ImageInfo,
            &raw mut (*(*stream).value.str_0).val as *mut ::core::ffi::c_char,
            read_thumbnail as ::core::ffi::c_int,
            read_all as ::core::ffi::c_int,
        );
    }
    sections_str = exif_get_sectionlist(ImageInfo.sections_found);
    ImageInfo.sections_found |= FOUND_COMPUTED | FOUND_FILE;
    if ret as ::core::ffi::c_int == false_0
        || php_zend_type_core::value_is_nonzero(sections_needed) && sections_needed & ImageInfo.sections_found == 0
    {
        exif_discard_imageinfo(&raw mut ImageInfo);
        if php_zend_type_core::ptr_is_present(sections_str.is_null()) {
            _efree(sections_str as *mut ::core::ffi::c_void);
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr_3: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.arr = __arr_3 as *mut zend_array;
    (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
    exif_iif_add_str(
        &raw mut ImageInfo,
        SECTION_FILE,
        b"FileName\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.FileName,
    );
    exif_iif_add_int(
        &raw mut ImageInfo,
        SECTION_FILE,
        b"FileDateTime\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.FileDateTime as ::core::ffi::c_int,
    );
    exif_iif_add_int(
        &raw mut ImageInfo,
        SECTION_FILE,
        b"FileSize\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.FileSize as ::core::ffi::c_int,
    );
    exif_iif_add_int(
        &raw mut ImageInfo,
        SECTION_FILE,
        b"FileType\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.FileType as ::core::ffi::c_int,
    );
    exif_iif_add_str(
        &raw mut ImageInfo,
        SECTION_FILE,
        b"MimeType\0" as *const u8 as *const ::core::ffi::c_char,
        php_image_type_to_mime_type(ImageInfo.FileType as ::core::ffi::c_int),
    );
    exif_iif_add_str(
        &raw mut ImageInfo,
        SECTION_FILE,
        b"SectionsFound\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(sections_str.is_null()) {
            sections_str as *const ::core::ffi::c_char
        } else {
            b"NONE\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if ImageInfo.Width > 0 as ::core::ffi::c_int
        && ImageInfo.Height > 0 as ::core::ffi::c_int
    {
        exif_iif_add_fmt(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"html\0" as *const u8 as *const ::core::ffi::c_char,
            b"width=\"%d\" height=\"%d\"\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            ImageInfo.Width,
            ImageInfo.Height,
        );
        exif_iif_add_int(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"Height\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo.Height,
        );
        exif_iif_add_int(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"Width\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo.Width,
        );
    }
    exif_iif_add_int(
        &raw mut ImageInfo,
        SECTION_COMPUTED,
        b"IsColor\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.IsColor,
    );
    if ImageInfo.motorola_intel != -(1 as ::core::ffi::c_int) {
        exif_iif_add_int(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"ByteOrderMotorola\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo.motorola_intel,
        );
    }
    if ImageInfo.FocalLength != 0. {
        exif_iif_add_fmt(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"FocalLength\0" as *const u8 as *const ::core::ffi::c_char,
            b"%4.1Fmm\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            ImageInfo.FocalLength as ::core::ffi::c_double,
        );
        if ImageInfo.CCDWidth != 0. {
            exif_iif_add_fmt(
                &raw mut ImageInfo,
                SECTION_COMPUTED,
                b"35mmFocalLength\0" as *const u8 as *const ::core::ffi::c_char,
                b"%dmm\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ((ImageInfo.FocalLength / ImageInfo.CCDWidth
                    * 35 as ::core::ffi::c_int as ::core::ffi::c_float)
                    as ::core::ffi::c_double + 0.5f64) as ::core::ffi::c_int,
            );
        }
    }
    if ImageInfo.CCDWidth != 0. {
        exif_iif_add_fmt(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"CCDWidth\0" as *const u8 as *const ::core::ffi::c_char,
            b"%dmm\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            ImageInfo.CCDWidth as ::core::ffi::c_int,
        );
    }
    if ImageInfo.ExposureTime > 0 as ::core::ffi::c_int as ::core::ffi::c_float {
        let mut recip_exposure_time: ::core::ffi::c_float = 0.5f32
            + 1.0f32 / ImageInfo.ExposureTime;
        if ImageInfo.ExposureTime as ::core::ffi::c_double <= 0.5f64
            && recip_exposure_time < INT_MAX as ::core::ffi::c_float
        {
            exif_iif_add_fmt(
                &raw mut ImageInfo,
                SECTION_COMPUTED,
                b"ExposureTime\0" as *const u8 as *const ::core::ffi::c_char,
                b"%0.3F s (1/%d)\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ImageInfo.ExposureTime as ::core::ffi::c_double,
                recip_exposure_time as ::core::ffi::c_int,
            );
        } else {
            exif_iif_add_fmt(
                &raw mut ImageInfo,
                SECTION_COMPUTED,
                b"ExposureTime\0" as *const u8 as *const ::core::ffi::c_char,
                b"%0.3F s\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ImageInfo.ExposureTime as ::core::ffi::c_double,
            );
        }
    }
    if ImageInfo.ApertureFNumber != 0. {
        exif_iif_add_fmt(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"ApertureFNumber\0" as *const u8 as *const ::core::ffi::c_char,
            b"f/%.1F\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            ImageInfo.ApertureFNumber as ::core::ffi::c_double,
        );
    }
    if ImageInfo.Distance != 0. {
        if ImageInfo.Distance < 0 as ::core::ffi::c_int as ::core::ffi::c_float {
            exif_iif_add_str(
                &raw mut ImageInfo,
                SECTION_COMPUTED,
                b"FocusDistance\0" as *const u8 as *const ::core::ffi::c_char,
                b"Infinite\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            exif_iif_add_fmt(
                &raw mut ImageInfo,
                SECTION_COMPUTED,
                b"FocusDistance\0" as *const u8 as *const ::core::ffi::c_char,
                b"%0.2Fm\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ImageInfo.Distance as ::core::ffi::c_double,
            );
        }
    }
    if php_zend_type_core::ptr_is_present(ImageInfo.UserComment.is_null()) {
        exif_iif_add_buffer(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"UserComment\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo.UserCommentLength,
            ImageInfo.UserComment,
        );
        if php_zend_type_core::ptr_is_present(ImageInfo.UserCommentEncoding.is_null())
            && strlen(ImageInfo.UserCommentEncoding) != 0
        {
            exif_iif_add_str(
                &raw mut ImageInfo,
                SECTION_COMPUTED,
                b"UserCommentEncoding\0" as *const u8 as *const ::core::ffi::c_char,
                ImageInfo.UserCommentEncoding,
            );
        }
    }
    exif_iif_add_str(
        &raw mut ImageInfo,
        SECTION_COMPUTED,
        b"Copyright\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.Copyright,
    );
    exif_iif_add_str(
        &raw mut ImageInfo,
        SECTION_COMPUTED,
        b"Copyright.Photographer\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.CopyrightPhotographer,
    );
    exif_iif_add_str(
        &raw mut ImageInfo,
        SECTION_COMPUTED,
        b"Copyright.Editor\0" as *const u8 as *const ::core::ffi::c_char,
        ImageInfo.CopyrightEditor,
    );
    i = 0 as ::core::ffi::c_int;
    while i < ImageInfo.xp_fields.count {
        exif_iif_add_str(
            &raw mut ImageInfo,
            SECTION_WINXP,
            exif_get_tagname_debug(
                (*ImageInfo.xp_fields.list.offset(i as isize)).tag,
                exif_get_tag_table(SECTION_WINXP),
            ),
            (*ImageInfo.xp_fields.list.offset(i as isize)).value,
        );
        i += 1;
    }
    if php_zend_type_core::value_is_nonzero(ImageInfo.Thumbnail.size) {
        if read_thumbnail {
            exif_iif_add_tag(
                &raw mut ImageInfo,
                SECTION_THUMBNAIL,
                b"THUMBNAIL\0" as *const u8 as *const ::core::ffi::c_char,
                TAG_NONE,
                TAG_FMT_UNDEFINED,
                ImageInfo.Thumbnail.size,
                ImageInfo.Thumbnail.data as *mut ::core::ffi::c_void,
                ImageInfo.Thumbnail.size,
            );
        }
        if php_zend_type_core::value_is_zero(ImageInfo.Thumbnail.width) || php_zend_type_core::value_is_zero(ImageInfo.Thumbnail.height) {
            exif_scan_thumbnail(&raw mut ImageInfo);
        }
        exif_iif_add_int(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"Thumbnail.FileType\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo.Thumbnail.filetype as ::core::ffi::c_int,
        );
        exif_iif_add_str(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"Thumbnail.MimeType\0" as *const u8 as *const ::core::ffi::c_char,
            php_image_type_to_mime_type(
                ImageInfo.Thumbnail.filetype as ::core::ffi::c_int,
            ) as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::value_is_nonzero(ImageInfo.Thumbnail.width) && php_zend_type_core::value_is_nonzero(ImageInfo.Thumbnail.height) {
        exif_iif_add_int(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"Thumbnail.Height\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo.Thumbnail.height as ::core::ffi::c_int,
        );
        exif_iif_add_int(
            &raw mut ImageInfo,
            SECTION_COMPUTED,
            b"Thumbnail.Width\0" as *const u8 as *const ::core::ffi::c_char,
            ImageInfo.Thumbnail.width as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_present(sections_str.is_null()) {
        _efree(sections_str as *mut ::core::ffi::c_void);
    }
    if (add_assoc_image_info(
        return_value,
        sub_arrays as ::core::ffi::c_int,
        &raw mut ImageInfo,
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            1 as ::core::ffi::c_int,
            &raw mut ImageInfo,
            1 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            2 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            3 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            1 as ::core::ffi::c_int,
            &raw mut ImageInfo,
            4 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            1 as ::core::ffi::c_int,
            &raw mut ImageInfo,
            5 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            7 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            9 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            8 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            11 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            12 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || add_assoc_image_info(
            return_value,
            sub_arrays as ::core::ffi::c_int,
            &raw mut ImageInfo,
            13 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        exif_discard_imageinfo(&raw mut ImageInfo);
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    } else {
        exif_discard_imageinfo(&raw mut ImageInfo);
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_exif_thumbnail(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ret: bool = false;
    let mut ImageInfo: image_info_type = image_info_type {
        infile: ::core::ptr::null_mut::<php_stream>(),
        FileName: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        FileDateTime: 0,
        FileSize: 0,
        FileType: IMAGE_FILETYPE_UNKNOWN,
        Height: 0,
        Width: 0,
        IsColor: 0,
        make: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        model: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ApertureFNumber: 0.,
        ExposureTime: 0.,
        FocalplaneUnits: 0.,
        CCDWidth: 0.,
        FocalplaneXRes: 0.,
        ExifImageWidth: 0,
        FocalLength: 0.,
        Distance: 0.,
        motorola_intel: 0,
        UserComment: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        UserCommentLength: 0,
        UserCommentEncoding: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        encode_unicode: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_unicode_be: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_unicode_le: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        encode_jis: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_jis_be: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        decode_jis_le: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        Copyright: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        CopyrightPhotographer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        CopyrightEditor: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        xp_fields: xp_field_list {
            count: 0,
            list: ::core::ptr::null_mut::<xp_field_type>(),
        },
        Thumbnail: thumbnail_data {
            filetype: IMAGE_FILETYPE_UNKNOWN,
            width: 0,
            height: 0,
            size: 0,
            offset: 0,
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        sections_found: 0,
        info_list: [image_info_list {
            count: 0,
            alloc_count: 0,
            list: ::core::ptr::null_mut::<image_info_data>(),
        }; 14],
        read_thumbnail: 0,
        read_all: 0,
        ifd_nesting_level: 0,
        ifd_count: 0,
        num_errors: 0,
        file: file_section_list {
            count: 0,
            alloc_count: 0,
            list: ::core::ptr::null_mut::<file_section>(),
        },
    };
    let mut stream: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_width: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_height: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_imagetype: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_125: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_125 = 6407515180622463684;
            } else {
                current_block_125 = 12147880666119273379;
            }
        } else {
            current_block_125 = 12147880666119273379;
        }
        match current_block_125 {
            6407515180622463684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                );
                _optional = 1 as ::core::ffi::c_int != 0;
                _i = _i.wrapping_add(1);
                if _optional {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_125 = 6407515180622463684;
                    } else {
                        current_block_125 = 12497913735442871383;
                    }
                } else {
                    current_block_125 = 12497913735442871383;
                }
                match current_block_125 {
                    6407515180622463684 => {}
                    _ => {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        zend_parse_arg_zval_deref(
                            _arg,
                            &raw mut z_width,
                            0 as ::core::ffi::c_int != 0,
                        );
                        _i = _i.wrapping_add(1);
                        if _optional {
                            if (_i > _num_args) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_125 = 6407515180622463684;
                            } else {
                                current_block_125 = 5873035170358615968;
                            }
                        } else {
                            current_block_125 = 5873035170358615968;
                        }
                        match current_block_125 {
                            6407515180622463684 => {}
                            _ => {
                                _real_arg = _real_arg.offset(1);
                                _arg = _real_arg;
                                zend_parse_arg_zval_deref(
                                    _arg,
                                    &raw mut z_height,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_125 = 6407515180622463684;
                                    } else {
                                        current_block_125 = 4899250571165509867;
                                    }
                                } else {
                                    current_block_125 = 4899250571165509867;
                                }
                                match current_block_125 {
                                    6407515180622463684 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        zend_parse_arg_zval_deref(
                                            _arg,
                                            &raw mut z_imagetype,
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    memset(
        &raw mut ImageInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<image_info_type>() as size_t,
    );
    if zval_get_type(stream) as ::core::ffi::c_int == IS_RESOURCE {
        let mut p_stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        p_stream = zend_fetch_resource2(
            (*stream).value.res,
            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_absent(p_stream.is_null()) {
            return;
        }
        ret = exif_read_from_stream(
            &raw mut ImageInfo,
            p_stream,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        if !try_convert_to_string(stream as *mut zval) {
            return;
        }
        if (*(*stream).value.str_0).len == 0 {
            zend_argument_must_not_be_empty_error(1 as uint32_t);
            return;
        }
        if zend_str_has_nul_byte((*stream).value.str_0) {
            zend_argument_value_error(
                1 as uint32_t,
                b"must not contain any null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        ret = exif_read_from_file(
            &raw mut ImageInfo,
            &raw mut (*(*stream).value.str_0).val as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if ret as ::core::ffi::c_int == false_0 {
        exif_discard_imageinfo(&raw mut ImageInfo);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(ImageInfo.Thumbnail.data.is_null()) || php_zend_type_core::value_is_zero(ImageInfo.Thumbnail.size) {
        exif_discard_imageinfo(&raw mut ImageInfo);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ZVAL_FSTRINGL(return_value, ImageInfo.Thumbnail.data, ImageInfo.Thumbnail.size);
    if (php_zend_type_core::ptr_is_present(z_width.is_null()) || php_zend_type_core::ptr_is_present(z_height.is_null()))
        && (php_zend_type_core::value_is_zero(ImageInfo.Thumbnail.width) || php_zend_type_core::value_is_zero(ImageInfo.Thumbnail.height))
    {
        if !exif_scan_thumbnail(&raw mut ImageInfo) {
            ImageInfo.Thumbnail.height = 0 as size_t;
            ImageInfo.Thumbnail.width = ImageInfo.Thumbnail.height;
        }
    }
    if php_zend_type_core::ptr_is_present(z_width.is_null()) {
        let mut current_block_200: u64;
        let mut _zv_3: *mut zval = z_width;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv_3) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            let mut ref_0: *mut zend_reference = (*_zv_3).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_try_assign_typed_ref_long(
                    ref_0,
                    ImageInfo.Thumbnail.width as zend_long,
                );
                current_block_200 = 17418136423408909163;
            } else {
                _zv_3 = &raw mut (*ref_0).val as *mut zval;
                current_block_200 = 3414715837273685534;
            }
        } else {
            current_block_200 = 3414715837273685534;
        }
        match current_block_200 {
            3414715837273685534 => {
                zval_ptr_safe_dtor(_zv_3 as *mut zval);
                let mut __z_3: *mut zval = _zv_3;
                (*__z_3).value.lval = ImageInfo.Thumbnail.width as zend_long;
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
    if php_zend_type_core::ptr_is_present(z_height.is_null()) {
        let mut current_block_213: u64;
        let mut _zv_4: *mut zval = z_height;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv_4) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            let mut ref_1: *mut zend_reference = (*_zv_4).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_try_assign_typed_ref_long(
                    ref_1,
                    ImageInfo.Thumbnail.height as zend_long,
                );
                current_block_213 = 8190651249203672769;
            } else {
                _zv_4 = &raw mut (*ref_1).val as *mut zval;
                current_block_213 = 2744454245025356400;
            }
        } else {
            current_block_213 = 2744454245025356400;
        }
        match current_block_213 {
            2744454245025356400 => {
                zval_ptr_safe_dtor(_zv_4 as *mut zval);
                let mut __z_4: *mut zval = _zv_4;
                (*__z_4).value.lval = ImageInfo.Thumbnail.height as zend_long;
                (*__z_4).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
    if php_zend_type_core::ptr_is_present(z_imagetype.is_null()) {
        let mut current_block_226: u64;
        let mut _zv_5: *mut zval = z_imagetype;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv_5) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            let mut ref_2: *mut zend_reference = (*_zv_5).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_try_assign_typed_ref_long(
                    ref_2,
                    ImageInfo.Thumbnail.filetype as zend_long,
                );
                current_block_226 = 8120009455218959897;
            } else {
                _zv_5 = &raw mut (*ref_2).val as *mut zval;
                current_block_226 = 8672804474533504599;
            }
        } else {
            current_block_226 = 8672804474533504599;
        }
        match current_block_226 {
            8672804474533504599 => {
                zval_ptr_safe_dtor(_zv_5 as *mut zval);
                let mut __z_5: *mut zval = _zv_5;
                (*__z_5).value.lval = ImageInfo.Thumbnail.filetype as zend_long;
                (*__z_5).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
    exif_discard_imageinfo(&raw mut ImageInfo);
}
#[no_mangle]
pub unsafe extern "C" fn zif_exif_imagetype(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut imagefile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut imagefile_len: size_t = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut itype: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut imagefile,
        &raw mut imagefile_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    stream = _php_stream_open_wrapper_ex(
        imagefile,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    itype = php_getimagetype(
        stream,
        imagefile,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
    );
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    if itype == IMAGE_FILETYPE_UNKNOWN as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = itype as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    };
}
static mut arginfo_exif_tagname: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_exif_read_data: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_exif_thumbnail: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_exif_imagetype: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
pub static mut ext_functions: [zend_function_entry; 5] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
unsafe extern "C" fn register_exif_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"EXIF_USE_MBSTRING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        zend_hash_str_exists(
            &raw mut module_registry,
            b"mbstring\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const PHP_EXIF_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"exif.encode_unicode\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateEncode
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut exif_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"ISO-8859-15\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"exif.decode_unicode_motorola\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDecode
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut exif_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"UCS-2BE\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"exif.decode_unicode_intel\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDecode
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut exif_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"UCS-2LE\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"exif.encode_jis\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateEncode
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut exif_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"exif.decode_jis_motorola\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDecode
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 32 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut exif_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"JIS\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"exif.decode_jis_intel\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDecode
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 40 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut exif_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"JIS\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_0,
            mh_arg2: NULL_0,
            mh_arg3: NULL_0,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"exif_tagname\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_exif_tagname
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_exif_tagname as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"exif_read_data\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_exif_read_data
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_exif_read_data
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"exif_thumbnail\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_exif_thumbnail
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_exif_thumbnail
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"exif_imagetype\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_exif_imagetype
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_exif_imagetype
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_exif_imagetype = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_exif_thumbnail = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"file\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"width\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"height\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"image_type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_exif_read_data = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"file\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"required_sections\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"as_arrays\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"false\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"read_thumbnail\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"false\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_exif_tagname = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
