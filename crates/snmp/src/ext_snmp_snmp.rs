// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static std_object_handlers: zend_object_handlers;
    fn zend_get_property_info(
        ce: *const zend_class_entry,
        member: *mut zend_string,
        silent: ::core::ffi::c_int,
    ) -> *mut _zend_property_info;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_get_property_ptr_ptr(
        object: *mut zend_object,
        member: *mut zend_string,
        type_0: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn zend_std_read_property(
        object: *mut zend_object,
        member: *mut zend_string,
        type_0: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
        rv: *mut zval,
    ) -> *mut zval;
    fn zend_std_write_property(
        object: *mut zend_object,
        member: *mut zend_string,
        value: *mut zval,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn zend_std_has_property(
        object: *mut zend_object,
        member: *mut zend_string,
        has_set_exists: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        property: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_property_info;
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_class_constant;
    fn object_init(arg: *mut zval);
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_property_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        l: zend_long,
    );
    fn add_property_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn zend_wrong_parameters_none_error();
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
    fn zend_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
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
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn convert_to_boolean(op: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_reset_lc_ctype_locale();
    static mut executor_globals: zend_executor_globals;
    fn zend_verify_property_type(
        info: *const zend_property_info,
        property: *mut zval,
        strict: bool,
    ) -> bool;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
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
    fn ap_php_vsnprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn snmp_add_null_var(
        pdu: *mut netsnmp_pdu,
        name: *const oid,
        name_length: size_t,
    ) -> *mut netsnmp_variable_list;
    fn snprint_value(
        buf: *mut ::core::ffi::c_char,
        buf_len: size_t,
        objid: *const oid,
        objidlen: size_t,
        variable: *const netsnmp_variable_list,
    ) -> ::core::ffi::c_int;
    fn snmp_pdu_create(type_0: ::core::ffi::c_int) -> *mut netsnmp_pdu;
    fn snmp_fix_pdu(pdu: *mut netsnmp_pdu, idx: ::core::ffi::c_int) -> *mut netsnmp_pdu;
    fn snmp_free_pdu(pdu: *mut netsnmp_pdu);
    fn snmp_error(
        sess: *mut netsnmp_session,
        clib_errorno: *mut ::core::ffi::c_int,
        snmp_errorno: *mut ::core::ffi::c_int,
        errstring: *mut *mut ::core::ffi::c_char,
    );
    fn snmp_api_errstring(
        snmp_errorno: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn snmp_errstring(snmp_errorno: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn shutdown_snmp_logging();
    fn netsnmp_register_loghandler(
        type_0: ::core::ffi::c_int,
        pri: ::core::ffi::c_int,
    ) -> *mut netsnmp_log_handler;
    fn snmp_oid_compare(
        _: *const oid,
        _: size_t,
        _: *const oid,
        _: size_t,
    ) -> ::core::ffi::c_int;
    fn init_snmp(_: *const ::core::ffi::c_char);
    fn snmp_shutdown(type_0: *const ::core::ffi::c_char);
    fn snmp_add_var(
        _: *mut netsnmp_pdu,
        _: *const oid,
        _: size_t,
        _: ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn snmp_sess_init(_: *mut netsnmp_session);
    fn snmp_open(_: *mut netsnmp_session) -> *mut netsnmp_session;
    fn snmp_close(_: *mut netsnmp_session) -> ::core::ffi::c_int;
    fn snmp_synch_response(
        _: *mut netsnmp_session,
        _: *mut netsnmp_pdu,
        _: *mut *mut netsnmp_pdu,
    ) -> ::core::ffi::c_int;
    fn php_network_getaddresses(
        host: *const ::core::ffi::c_char,
        socktype: ::core::ffi::c_int,
        sal: *mut *mut *mut sockaddr,
        error_string: *mut *mut zend_string,
    ) -> ::core::ffi::c_int;
    fn php_network_freeaddresses(sal: *mut *mut sockaddr);
    fn snmp_hex_to_binary(
        buf: *mut *mut u_char,
        buf_len: *mut size_t,
        offset: *mut size_t,
        allow_realloc: ::core::ffi::c_int,
        hex: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn printU64(_: *mut ::core::ffi::c_char, _: *const counter64);
    fn printI64(_: *mut ::core::ffi::c_char, _: *const counter64);
    fn read_mib(_: *const ::core::ffi::c_char) -> *mut tree;
    fn snmp_parse_oid(
        _: *const ::core::ffi::c_char,
        _: *mut oid,
        _: *mut size_t,
    ) -> *mut oid;
    fn snprint_objid(
        buf: *mut ::core::ffi::c_char,
        buf_len: size_t,
        objid: *const oid,
        objidlen: size_t,
    ) -> ::core::ffi::c_int;
    fn netsnmp_get_version() -> *const ::core::ffi::c_char;
    fn netsnmp_ds_set_boolean(
        storeid: ::core::ffi::c_int,
        which: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn netsnmp_ds_get_boolean(
        storeid: ::core::ffi::c_int,
        which: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn netsnmp_ds_set_int(
        storeid: ::core::ffi::c_int,
        which: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn netsnmp_ds_get_int(
        storeid: ::core::ffi::c_int,
        which: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut usmHMACMD5AuthProtocol: [oid; 10];
    static mut usmHMACSHA1AuthProtocol: [oid; 10];
    static mut usmHMAC192SHA256AuthProtocol: [oid; 10];
    static mut usmHMAC384SHA512AuthProtocol: [oid; 10];
    static mut usmDESPrivProtocol: [oid; 10];
    static mut usmAESPrivProtocol: [oid; 10];
    fn generate_Ku(
        hashtype: *const oid,
        hashtype_len: u_int,
        P: *const u_char,
        pplen: size_t,
        Ku: *mut u_char,
        kulen: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut spl_ce_RuntimeException: *mut zend_class_entry;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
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
pub type __u_char = ::core::ffi::c_uchar;
pub type __u_short = ::core::ffi::c_ushort;
pub type __u_int = ::core::ffi::c_uint;
pub type __u_long = ::core::ffi::c_ulong;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __socklen_t = ::core::ffi::c_uint;
pub type u_char = __u_char;
pub type u_short = __u_short;
pub type u_int = __u_int;
pub type u_long = __u_long;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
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
pub type socklen_t = __socklen_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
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
pub type __socket_type = ::core::ffi::c_uint;
pub const SOCK_NONBLOCK: __socket_type = 2048;
pub const SOCK_CLOEXEC: __socket_type = 524288;
pub const SOCK_PACKET: __socket_type = 10;
pub const SOCK_DCCP: __socket_type = 6;
pub const SOCK_SEQPACKET: __socket_type = 5;
pub const SOCK_RDM: __socket_type = 4;
pub const SOCK_RAW: __socket_type = 3;
pub const SOCK_DGRAM: __socket_type = 2;
pub const SOCK_STREAM: __socket_type = 1;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in6 {
    pub sin6_family: sa_family_t,
    pub sin6_port: in_port_t,
    pub sin6_flowinfo: uint32_t,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __in6_u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub __u6_addr8: [uint8_t; 16],
    pub __u6_addr16: [uint16_t; 8],
    pub __u6_addr32: [uint32_t; 4],
}
pub type in_port_t = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: in_port_t,
    pub sin_addr: in_addr,
    pub sin_zero: [::core::ffi::c_uchar; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in_addr {
    pub s_addr: in_addr_t,
}
pub type in_addr_t = uint32_t;
pub type zend_snmp_globals = _zend_snmp_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_snmp_globals {
    pub valueretrieval: ::core::ffi::c_int,
}
pub type php_snmp_write_t = Option<
    unsafe extern "C" fn(*mut php_snmp_object, *mut zval) -> ::core::ffi::c_int,
>;
pub type php_snmp_object = _php_snmp_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_snmp_object {
    pub session: *mut snmp_session,
    pub max_oids: ::core::ffi::c_int,
    pub valueretrieval: ::core::ffi::c_int,
    pub quick_print: ::core::ffi::c_int,
    pub enum_print: ::core::ffi::c_int,
    pub oid_output_format: ::core::ffi::c_int,
    pub snmp_errno: ::core::ffi::c_int,
    pub oid_increasing_check: ::core::ffi::c_int,
    pub exceptions_enabled: ::core::ffi::c_int,
    pub snmp_errstr: [::core::ffi::c_char; 256],
    pub zo: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct snmp_session {
    pub version: ::core::ffi::c_long,
    pub retries: ::core::ffi::c_int,
    pub timeout: ::core::ffi::c_long,
    pub flags: u_long,
    pub subsession: *mut snmp_session,
    pub next: *mut snmp_session,
    pub peername: *mut ::core::ffi::c_char,
    pub remote_port: u_short,
    pub localname: *mut ::core::ffi::c_char,
    pub local_port: u_short,
    pub authenticator: Option<
        unsafe extern "C" fn(
            *mut u_char,
            *mut size_t,
            *mut u_char,
            size_t,
        ) -> *mut u_char,
    >,
    pub callback: netsnmp_callback,
    pub callback_magic: *mut ::core::ffi::c_void,
    pub s_errno: ::core::ffi::c_int,
    pub s_snmp_errno: ::core::ffi::c_int,
    pub sessid: ::core::ffi::c_long,
    pub community: *mut u_char,
    pub community_len: size_t,
    pub rcvMsgMaxSize: size_t,
    pub sndMsgMaxSize: size_t,
    pub isAuthoritative: u_char,
    pub contextEngineID: *mut u_char,
    pub contextEngineIDLen: size_t,
    pub engineBoots: u_int,
    pub engineTime: u_int,
    pub contextName: *mut ::core::ffi::c_char,
    pub contextNameLen: size_t,
    pub securityEngineID: *mut u_char,
    pub securityEngineIDLen: size_t,
    pub securityName: *mut ::core::ffi::c_char,
    pub securityNameLen: size_t,
    pub securityAuthProto: *mut oid,
    pub securityAuthProtoLen: size_t,
    pub securityAuthKey: [u_char; 64],
    pub securityAuthKeyLen: size_t,
    pub securityAuthLocalKey: *mut u_char,
    pub securityAuthLocalKeyLen: size_t,
    pub securityPrivProto: *mut oid,
    pub securityPrivProtoLen: size_t,
    pub securityPrivKey: [u_char; 64],
    pub securityPrivKeyLen: size_t,
    pub securityPrivLocalKey: *mut u_char,
    pub securityPrivLocalKeyLen: size_t,
    pub securityModel: ::core::ffi::c_int,
    pub securityLevel: ::core::ffi::c_int,
    pub paramName: *mut ::core::ffi::c_char,
    pub trap_stats: *mut netsnmp_trap_stats,
    pub securityInfo: *mut ::core::ffi::c_void,
    pub transport_configuration: *mut netsnmp_container_s,
    pub myvoid: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct netsnmp_container_s {
    pub container_data: *mut ::core::ffi::c_void,
    pub get_size: Option<netsnmp_container_size>,
    pub init: Option<netsnmp_container_rc>,
    pub cfree: Option<netsnmp_container_rc>,
    pub insert: Option<netsnmp_container_op>,
    pub insert_before: Option<netsnmp_container_da_op>,
    pub insert_after: Option<netsnmp_container_da_op>,
    pub remove: Option<netsnmp_container_op>,
    pub remove_at: Option<netsnmp_container_da_op_rtn>,
    pub release: Option<netsnmp_container_op>,
    pub free_item: Option<netsnmp_container_obj_func>,
    pub find: Option<netsnmp_container_rtn>,
    pub find_next: Option<netsnmp_container_rtn>,
    pub get_at: Option<netsnmp_container_da_op_rtn>,
    pub get_subset: Option<netsnmp_container_set>,
    pub get_iterator: Option<netsnmp_container_it>,
    pub for_each: Option<netsnmp_container_func>,
    pub clear: Option<netsnmp_container_func>,
    pub insert_filter: Option<netsnmp_container_op>,
    pub duplicate: Option<netsnmp_container_mod_op>,
    pub compare: Option<netsnmp_container_compare>,
    pub ncompare: Option<netsnmp_container_compare>,
    pub options: Option<netsnmp_container_option>,
    pub container_name: *mut ::core::ffi::c_char,
    pub sync: u_long,
    pub flags: u_int,
    pub next: *mut netsnmp_container_s,
    pub prev: *mut netsnmp_container_s,
}
pub type netsnmp_container_option = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    ::core::ffi::c_int,
    u_int,
) -> ::core::ffi::c_int;
pub type netsnmp_container_compare = unsafe extern "C" fn(
    *const ::core::ffi::c_void,
    *const ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type netsnmp_container_mod_op = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    *mut ::core::ffi::c_void,
    u_int,
) -> *mut netsnmp_container_s;
pub type netsnmp_container_op = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    *const ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type netsnmp_container_func = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    Option<netsnmp_container_obj_func>,
    *mut ::core::ffi::c_void,
) -> ();
pub type netsnmp_container_obj_func = unsafe extern "C" fn(
    *mut ::core::ffi::c_void,
    *mut ::core::ffi::c_void,
) -> ();
pub type netsnmp_container_it = unsafe extern "C" fn(
    *mut netsnmp_container_s,
) -> *mut netsnmp_iterator_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct netsnmp_iterator_s {
    pub container: *mut netsnmp_container,
    pub sync: u_long,
    pub reset: Option<netsnmp_iterator_rc>,
    pub release: Option<netsnmp_iterator_rc>,
    pub first: Option<netsnmp_iterator_rtn>,
    pub curr: Option<netsnmp_iterator_rtn>,
    pub last: Option<netsnmp_iterator_rtn>,
    pub next: Option<netsnmp_iterator_rtn>,
    pub remove: Option<netsnmp_iterator_rc>,
}
pub type netsnmp_iterator_rc = unsafe extern "C" fn(
    *mut netsnmp_iterator_s,
) -> ::core::ffi::c_int;
pub type netsnmp_iterator_rtn = unsafe extern "C" fn(
    *mut netsnmp_iterator_s,
) -> *mut ::core::ffi::c_void;
pub type netsnmp_container = netsnmp_container_s;
pub type netsnmp_container_set = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    *mut ::core::ffi::c_void,
) -> *mut netsnmp_void_array;
pub type netsnmp_void_array = netsnmp_void_array_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct netsnmp_void_array_s {
    pub size: size_t,
    pub array: *mut *mut ::core::ffi::c_void,
}
pub type netsnmp_container_da_op_rtn = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    size_t,
    *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type netsnmp_container_rtn = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    *const ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void;
pub type netsnmp_container_da_op = unsafe extern "C" fn(
    *mut netsnmp_container_s,
    size_t,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type netsnmp_container_rc = unsafe extern "C" fn(
    *mut netsnmp_container_s,
) -> ::core::ffi::c_int;
pub type netsnmp_container_size = unsafe extern "C" fn(
    *mut netsnmp_container_s,
) -> size_t;
pub type netsnmp_trap_stats = netsnmp_trap_stats_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct netsnmp_trap_stats_s {
    pub sent_count: u_long,
    pub sent_last_sent: u_long,
    pub sent_fail_count: u_long,
    pub sent_last_fail: u_long,
    pub ack_count: u_long,
    pub ack_last_rcvd: u_long,
    pub sec_err_count: u_long,
    pub sec_err_last: u_long,
    pub timeouts: u_long,
    pub sent_last_timeout: u_long,
}
pub type oid = ::core::ffi::c_ulong;
pub type netsnmp_callback = Option<
    unsafe extern "C" fn(
        ::core::ffi::c_int,
        *mut netsnmp_session,
        ::core::ffi::c_int,
        *mut netsnmp_pdu,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type netsnmp_pdu = snmp_pdu;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct snmp_pdu {
    pub version: ::core::ffi::c_long,
    pub command: ::core::ffi::c_int,
    pub reqid: ::core::ffi::c_long,
    pub msgid: ::core::ffi::c_long,
    pub transid: ::core::ffi::c_long,
    pub sessid: ::core::ffi::c_long,
    pub errstat: ::core::ffi::c_long,
    pub errindex: ::core::ffi::c_long,
    pub time: u_long,
    pub flags: u_long,
    pub securityModel: ::core::ffi::c_int,
    pub securityLevel: ::core::ffi::c_int,
    pub msgParseModel: ::core::ffi::c_int,
    pub msgMaxSize: ::core::ffi::c_long,
    pub transport_data: *mut ::core::ffi::c_void,
    pub transport_data_length: ::core::ffi::c_int,
    pub tDomain: *const oid,
    pub tDomainLen: size_t,
    pub variables: *mut netsnmp_variable_list,
    pub community: *mut u_char,
    pub community_len: size_t,
    pub enterprise: *mut oid,
    pub enterprise_length: size_t,
    pub trap_type: ::core::ffi::c_long,
    pub specific_type: ::core::ffi::c_long,
    pub agent_addr: [::core::ffi::c_uchar; 4],
    pub contextEngineID: *mut u_char,
    pub contextEngineIDLen: size_t,
    pub contextName: *mut ::core::ffi::c_char,
    pub contextNameLen: size_t,
    pub securityEngineID: *mut u_char,
    pub securityEngineIDLen: size_t,
    pub securityName: *mut ::core::ffi::c_char,
    pub securityNameLen: size_t,
    pub priority: ::core::ffi::c_int,
    pub range_subid: ::core::ffi::c_int,
    pub securityStateRef: *mut ::core::ffi::c_void,
}
pub type netsnmp_variable_list = variable_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct variable_list {
    pub next_variable: *mut variable_list,
    pub name: *mut oid,
    pub name_length: size_t,
    pub type_0: u_char,
    pub val: netsnmp_vardata,
    pub val_len: size_t,
    pub name_loc: [oid; 128],
    pub buf: [u_char; 40],
    pub data: *mut ::core::ffi::c_void,
    pub dataFreeHook: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub index: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union netsnmp_vardata {
    pub integer: *mut ::core::ffi::c_long,
    pub string: *mut u_char,
    pub objid: *mut oid,
    pub bitstring: *mut u_char,
    pub counter64: *mut counter64,
    pub floatVal: *mut ::core::ffi::c_float,
    pub doubleVal: *mut ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct counter64 {
    pub high: u_long,
    pub low: u_long,
}
pub type netsnmp_session = snmp_session;
pub type php_snmp_prop_handler = _ptp_snmp_prop_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ptp_snmp_prop_handler {
    pub name: *const ::core::ffi::c_char,
    pub name_length: size_t,
    pub read_func: php_snmp_read_t,
    pub write_func: php_snmp_write_t,
}
pub type php_snmp_read_t = Option<
    unsafe extern "C" fn(*mut php_snmp_object, *mut zval) -> ::core::ffi::c_int,
>;
pub type php_snmp_session = snmp_session;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct objid_query {
    pub count: ::core::ffi::c_int,
    pub offset: ::core::ffi::c_int,
    pub step: ::core::ffi::c_int,
    pub errstat: zend_long,
    pub errindex: zend_long,
    pub valueretrieval: ::core::ffi::c_int,
    pub array_output: bool,
    pub oid_increasing_check: bool,
    pub vars: *mut snmpobjarg,
}
pub type snmpobjarg = _snmpobjarg;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _snmpobjarg {
    pub oid: *mut ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
    pub name: [oid; 128],
    pub name_length: size_t,
}
pub type netsnmp_log_handler = netsnmp_log_handler_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct netsnmp_log_handler_s {
    pub enabled: ::core::ffi::c_int,
    pub priority: ::core::ffi::c_int,
    pub pri_max: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub token: *const ::core::ffi::c_char,
    pub handler: Option<NetsnmpLogHandler>,
    pub imagic: ::core::ffi::c_int,
    pub magic: *mut ::core::ffi::c_void,
    pub next: *mut netsnmp_log_handler,
    pub prev: *mut netsnmp_log_handler,
}
pub type NetsnmpLogHandler = unsafe extern "C" fn(
    *mut netsnmp_log_handler,
    ::core::ffi::c_int,
    *const ::core::ffi::c_char,
) -> ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tree {
    pub child_list: *mut tree,
    pub next_peer: *mut tree,
    pub next: *mut tree,
    pub parent: *mut tree,
    pub label: *mut ::core::ffi::c_char,
    pub subid: u_long,
    pub modid: ::core::ffi::c_int,
    pub number_modules: ::core::ffi::c_int,
    pub module_list: *mut ::core::ffi::c_int,
    pub tc_index: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub access: ::core::ffi::c_int,
    pub status: ::core::ffi::c_int,
    pub enums: *mut enum_list,
    pub ranges: *mut range_list,
    pub indexes: *mut index_list,
    pub augments: *mut ::core::ffi::c_char,
    pub varbinds: *mut varbind_list,
    pub hint: *mut ::core::ffi::c_char,
    pub units: *mut ::core::ffi::c_char,
    pub printomat: Option<
        unsafe extern "C" fn(
            *mut *mut u_char,
            *mut size_t,
            *mut size_t,
            ::core::ffi::c_int,
            *const netsnmp_variable_list,
            *const enum_list,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub printer: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_char,
            *const netsnmp_variable_list,
            *const enum_list,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> (),
    >,
    pub description: *mut ::core::ffi::c_char,
    pub reference: *mut ::core::ffi::c_char,
    pub reported: ::core::ffi::c_int,
    pub defaultValue: *mut ::core::ffi::c_char,
    pub parseErrorString: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct enum_list {
    pub next: *mut enum_list,
    pub value: ::core::ffi::c_int,
    pub label: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct varbind_list {
    pub next: *mut varbind_list,
    pub vblabel: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct index_list {
    pub next: *mut index_list,
    pub ilabel: *mut ::core::ffi::c_char,
    pub isimplied: ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct range_list {
    pub next: *mut range_list,
    pub low: ::core::ffi::c_int,
    pub high: ::core::ffi::c_int,
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint = ((1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int)
    .wrapping_sub(1 as ::core::ffi::c_uint);
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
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
pub const ZEND_PROPERTY_ISSET: ::core::ffi::c_int = 0;
pub const ZEND_PROPERTY_EXISTS: ::core::ffi::c_int = 2;
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_STRICT_TYPES: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const BP_VAR_IS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn add_property_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_property_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_property_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_property_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num)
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
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
    return NULL_0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = zend_string_copy(
            (*op).value.str_0 as *mut zend_string,
        ) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_properties_size(
    mut ce: *mut zend_class_entry,
) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t)
        .wrapping_mul(
            ((*ce).default_properties_count
                - (if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                    0 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                })) as size_t,
        );
}
#[inline(always)]
unsafe extern "C" fn zend_object_alloc(
    mut obj_size: size_t,
    mut ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let mut obj: *mut ::core::ffi::c_void = if 0 != 0 {
        if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 8 as size_t {
            _emalloc_8()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 16 as size_t
        {
            _emalloc_16()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 24 as size_t
        {
            _emalloc_24()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 32 as size_t
        {
            _emalloc_32()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 40 as size_t
        {
            _emalloc_40()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 48 as size_t
        {
            _emalloc_48()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 56 as size_t
        {
            _emalloc_56()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 64 as size_t
        {
            _emalloc_64()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 80 as size_t
        {
            _emalloc_80()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 96 as size_t
        {
            _emalloc_96()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 112 as size_t
        {
            _emalloc_112()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 128 as size_t
        {
            _emalloc_128()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 160 as size_t
        {
            _emalloc_160()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 192 as size_t
        {
            _emalloc_192()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 224 as size_t
        {
            _emalloc_224()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 256 as size_t
        {
            _emalloc_256()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 320 as size_t
        {
            _emalloc_320()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 384 as size_t
        {
            _emalloc_384()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 448 as size_t
        {
            _emalloc_448()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 512 as size_t
        {
            _emalloc_512()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 640 as size_t
        {
            _emalloc_640()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 768 as size_t
        {
            _emalloc_768()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 896 as size_t
        {
            _emalloc_896()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(obj_size.wrapping_add(zend_object_properties_size(ce)))
        } else {
            _emalloc_huge(obj_size.wrapping_add(zend_object_properties_size(ce)))
        }
    } else {
        _emalloc(obj_size.wrapping_add(zend_object_properties_size(ce)))
    };
    memset(
        obj,
        0 as ::core::ffi::c_int,
        obj_size.wrapping_sub(::core::mem::size_of::<zend_object>() as size_t),
    );
    return obj;
}
pub const LOG_ERR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
#[no_mangle]
pub static mut snmp_globals: zend_snmp_globals = _zend_snmp_globals {
    valueretrieval: 0,
};
static mut objid_mib: [oid; 6] = [
    1 as ::core::ffi::c_int as oid,
    3 as ::core::ffi::c_int as oid,
    6 as ::core::ffi::c_int as oid,
    1 as ::core::ffi::c_int as oid,
    2 as ::core::ffi::c_int as oid,
    1 as ::core::ffi::c_int as oid,
];
static mut php_snmp_object_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
#[no_mangle]
pub static mut php_snmp_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub static mut php_snmp_exception_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut php_snmp_properties: HashTable = _zend_array {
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
pub const SNMP_CMD_GET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const SNMP_CMD_GETNEXT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const SNMP_CMD_SET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const SNMP_CMD_WALK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const SNMP_NUMERIC_KEYS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const SNMP_ORIGINAL_NAMES_AS_KEYS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_int;
pub const SNMP_USE_SUFFIX_AS_KEYS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
pub unsafe extern "C" fn zm_globals_ctor_snmp(mut snmp_globals_0: *mut zend_snmp_globals) {
    (*snmp_globals_0).valueretrieval = SNMP_VALUE_LIBRARY;
}
unsafe extern "C" fn snmp_session_free(mut session: *mut *mut php_snmp_session) {
    if php_zend_type_core::ptr_is_present((*session).is_null()) {
        if !(**session).peername.is_null() {
            _efree((**session).peername as *mut ::core::ffi::c_void);
            (**session).peername = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if !(**session).community.is_null() {
            _efree((**session).community as *mut ::core::ffi::c_void);
            (**session).community = ::core::ptr::null_mut::<u_char>();
        }
        if !(**session).securityName.is_null() {
            _efree((**session).securityName as *mut ::core::ffi::c_void);
            (**session).securityName = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if !(**session).contextEngineID.is_null() {
            _efree((**session).contextEngineID as *mut ::core::ffi::c_void);
            (**session).contextEngineID = ::core::ptr::null_mut::<u_char>();
        }
        if !(**session).contextName.is_null() {
            _efree((**session).contextName as *mut ::core::ffi::c_void);
            (**session).contextName = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        _efree(*session as *mut ::core::ffi::c_void);
        *session = ::core::ptr::null_mut::<php_snmp_session>();
    }
}
unsafe extern "C" fn php_snmp_object_free_storage(mut object: *mut zend_object) {
    let mut intern: *mut php_snmp_object = php_snmp_fetch_object(object);
    snmp_session_free(&raw mut (*intern).session);
    zend_object_std_dtor(&raw mut (*intern).zo);
}
unsafe extern "C" fn php_snmp_object_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_snmp_object = ::core::ptr::null_mut::<php_snmp_object>();
    intern = zend_object_alloc(
        ::core::mem::size_of::<php_snmp_object>() as size_t,
        class_type,
    ) as *mut php_snmp_object;
    zend_object_std_init(&raw mut (*intern).zo, class_type);
    object_properties_init(&raw mut (*intern).zo, class_type);
    return &raw mut (*intern).zo;
}
unsafe extern "C" fn php_snmp_error(
    mut object: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut snmp_object: *mut php_snmp_object = ::core::ptr::null_mut::<
        php_snmp_object,
    >();
    if php_zend_type_core::ptr_is_present(object.is_null()) {
        snmp_object = php_snmp_fetch_object((*object).value.obj as *mut zend_object);
        if type_0 == PHP_SNMP_ERRNO_NOERROR {
            memset(
                &raw mut (*snmp_object).snmp_errstr as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            );
        } else {
            ap_php_vsnprintf(
                &raw mut (*snmp_object).snmp_errstr as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t)
                    .wrapping_sub(1 as size_t),
                format,
                args.clone(),
            );
        }
        (*snmp_object).snmp_errno = type_0;
    }
    if type_0 == PHP_SNMP_ERRNO_NOERROR {
        return;
    }
    if php_zend_type_core::ptr_is_present(object.is_null()) && (*snmp_object).exceptions_enabled & type_0 != 0 {
        zend_throw_exception_ex(
            php_snmp_exception_ce,
            type_0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*snmp_object).snmp_errstr as *mut ::core::ffi::c_char,
        );
    } else {
        php_verror(
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            E_WARNING,
            format,
            args.clone(),
        );
    };
}
unsafe extern "C" fn php_snmp_getvalue(
    mut vars: *mut variable_list,
    mut snmpval: *mut zval,
    mut valueretrieval: ::core::ffi::c_int,
) {
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut sbuf: [::core::ffi::c_char; 512] = [0; 512];
    let mut buf: *mut ::core::ffi::c_char = (&raw mut sbuf as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
    let mut dbuf: *mut ::core::ffi::c_char = NULL_1 as *mut ::core::ffi::c_char;
    let mut buflen: ::core::ffi::c_int = (::core::mem::size_of::<
        [::core::ffi::c_char; 512],
    >() as usize)
        .wrapping_sub(1 as usize) as ::core::ffi::c_int;
    let mut val_len: ::core::ffi::c_int = (*vars).val_len as ::core::ffi::c_int;
    while php_zend_type_core::flags_are_clear(valueretrieval, SNMP_VALUE_PLAIN) {
        *buf = '\0' as i32 as ::core::ffi::c_char;
        if !(snprint_value(
            buf,
            buflen as size_t,
            (*vars).name,
            (*vars).name_length,
            vars,
        ) == -(1 as ::core::ffi::c_int))
        {
            break;
        }
        if val_len > 512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"snprint_value() asks for a buffer more than 512k, Net-SNMP bug?\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            break;
        } else {
            val_len *= 2 as ::core::ffi::c_int;
            if buf == dbuf {
                dbuf = _erealloc(
                    dbuf as *mut ::core::ffi::c_void,
                    (val_len + 1 as ::core::ffi::c_int) as size_t,
                ) as *mut ::core::ffi::c_char;
            } else {
                dbuf = (if 0 != 0 {
                    if val_len + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                        _emalloc_8()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 16 as ::core::ffi::c_int
                    {
                        _emalloc_16()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 24 as ::core::ffi::c_int
                    {
                        _emalloc_24()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 32 as ::core::ffi::c_int
                    {
                        _emalloc_32()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 40 as ::core::ffi::c_int
                    {
                        _emalloc_40()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 48 as ::core::ffi::c_int
                    {
                        _emalloc_48()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 56 as ::core::ffi::c_int
                    {
                        _emalloc_56()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 64 as ::core::ffi::c_int
                    {
                        _emalloc_64()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 80 as ::core::ffi::c_int
                    {
                        _emalloc_80()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 96 as ::core::ffi::c_int
                    {
                        _emalloc_96()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 112 as ::core::ffi::c_int
                    {
                        _emalloc_112()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 128 as ::core::ffi::c_int
                    {
                        _emalloc_128()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 160 as ::core::ffi::c_int
                    {
                        _emalloc_160()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 192 as ::core::ffi::c_int
                    {
                        _emalloc_192()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 224 as ::core::ffi::c_int
                    {
                        _emalloc_224()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 256 as ::core::ffi::c_int
                    {
                        _emalloc_256()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 320 as ::core::ffi::c_int
                    {
                        _emalloc_320()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 384 as ::core::ffi::c_int
                    {
                        _emalloc_384()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 448 as ::core::ffi::c_int
                    {
                        _emalloc_448()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 512 as ::core::ffi::c_int
                    {
                        _emalloc_512()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 640 as ::core::ffi::c_int
                    {
                        _emalloc_640()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 768 as ::core::ffi::c_int
                    {
                        _emalloc_768()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 896 as ::core::ffi::c_int
                    {
                        _emalloc_896()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 1024 as ::core::ffi::c_int
                    {
                        _emalloc_1024()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 1280 as ::core::ffi::c_int
                    {
                        _emalloc_1280()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 1536 as ::core::ffi::c_int
                    {
                        _emalloc_1536()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 1792 as ::core::ffi::c_int
                    {
                        _emalloc_1792()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 2048 as ::core::ffi::c_int
                    {
                        _emalloc_2048()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 2560 as ::core::ffi::c_int
                    {
                        _emalloc_2560()
                    } else if val_len + 1 as ::core::ffi::c_int
                        <= 3072 as ::core::ffi::c_int
                    {
                        _emalloc_3072()
                    } else if (val_len + 1 as ::core::ffi::c_int) as size_t
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large((val_len + 1 as ::core::ffi::c_int) as size_t)
                    } else {
                        _emalloc_huge((val_len + 1 as ::core::ffi::c_int) as size_t)
                    }
                } else {
                    _emalloc((val_len + 1 as ::core::ffi::c_int) as size_t)
                }) as *mut ::core::ffi::c_char;
            }
            buf = dbuf;
            buflen = val_len;
        }
    }
    if php_zend_type_core::flags_any_set(valueretrieval, SNMP_VALUE_PLAIN) && val_len > buflen {
        dbuf = (if 0 != 0 {
            if val_len + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if val_len + 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if val_len + 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if val_len + 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if val_len + 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if val_len + 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if val_len + 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if val_len + 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if val_len + 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if val_len + 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if val_len + 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if val_len + 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if val_len + 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if val_len + 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if val_len + 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if val_len + 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if val_len + 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if val_len + 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if val_len + 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if val_len + 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if val_len + 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if val_len + 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if val_len + 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if val_len + 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if val_len + 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if val_len + 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if val_len + 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if val_len + 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if val_len + 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if val_len + 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if (val_len + 1 as ::core::ffi::c_int) as size_t
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large((val_len + 1 as ::core::ffi::c_int) as size_t)
            } else {
                _emalloc_huge((val_len + 1 as ::core::ffi::c_int) as size_t)
            }
        } else {
            _emalloc((val_len + 1 as ::core::ffi::c_int) as size_t)
        }) as *mut ::core::ffi::c_char;
        buf = dbuf;
        buflen = val_len;
    }
    if php_zend_type_core::flags_any_set(valueretrieval, SNMP_VALUE_PLAIN) {
        *buf = 0 as ::core::ffi::c_char;
        match (*vars).type_0 as ::core::ffi::c_int {
            3 => {
                let mut __z: *mut zval = &raw mut val;
                let mut __s: *mut zend_string = zend_string_init(
                    (*vars).val.bitstring as *mut ::core::ffi::c_char,
                    (*vars).val_len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            }
            4 | 68 => {
                let mut __z_0: *mut zval = &raw mut val;
                let mut __s_0: *mut zend_string = zend_string_init(
                    (*vars).val.string as *mut ::core::ffi::c_char,
                    (*vars).val_len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            }
            5 => {
                val.u1.type_info = IS_NULL as uint32_t;
            }
            6 => {
                snprint_objid(
                    buf,
                    buflen as size_t,
                    (*vars).val.objid,
                    (*vars).val_len.wrapping_div(::core::mem::size_of::<oid>() as size_t),
                );
                let mut _s: *const ::core::ffi::c_char = buf;
                let mut __z_1: *mut zval = &raw mut val;
                let mut __s_1: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            }
            64 => {
                ap_php_snprintf(
                    buf,
                    buflen as size_t,
                    b"%d.%d.%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*vars).val.string.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int,
                    *(*vars).val.string.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int,
                    *(*vars).val.string.offset(2 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int,
                    *(*vars).val.string.offset(3 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int,
                );
                *buf.offset(buflen as isize) = 0 as ::core::ffi::c_char;
                let mut _s_0: *const ::core::ffi::c_char = buf;
                let mut __z_2: *mut zval = &raw mut val;
                let mut __s_2: *mut zend_string = zend_string_init(
                    _s_0,
                    strlen(_s_0),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            }
            65 | 66 | 67 | 71 => {
                ap_php_snprintf(
                    buf,
                    buflen as size_t,
                    b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*vars).val.integer,
                );
                *buf.offset(buflen as isize) = 0 as ::core::ffi::c_char;
                let mut _s_1: *const ::core::ffi::c_char = buf;
                let mut __z_3: *mut zval = &raw mut val;
                let mut __s_3: *mut zend_string = zend_string_init(
                    _s_1,
                    strlen(_s_1),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_3).value.str_0 = __s_3 as *mut zend_string;
                (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            }
            2 => {
                ap_php_snprintf(
                    buf,
                    buflen as size_t,
                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*vars).val.integer,
                );
                *buf.offset(buflen as isize) = 0 as ::core::ffi::c_char;
                let mut _s_2: *const ::core::ffi::c_char = buf;
                let mut __z_4: *mut zval = &raw mut val;
                let mut __s_4: *mut zend_string = zend_string_init(
                    _s_2,
                    strlen(_s_2),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_4).value.str_0 = __s_4 as *mut zend_string;
                (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
            }
            120 => {
                ap_php_snprintf(
                    buf,
                    buflen as size_t,
                    b"%f\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*vars).val.floatVal as ::core::ffi::c_double,
                );
                let mut _s_3: *const ::core::ffi::c_char = buf;
                let mut __z_5: *mut zval = &raw mut val;
                let mut __s_5: *mut zend_string = zend_string_init(
                    _s_3,
                    strlen(_s_3),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_5).value.str_0 = __s_5 as *mut zend_string;
                (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
            }
            121 => {
                ap_php_snprintf(
                    buf,
                    buflen as size_t,
                    b"%f\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*vars).val.doubleVal,
                );
                let mut _s_4: *const ::core::ffi::c_char = buf;
                let mut __z_6: *mut zval = &raw mut val;
                let mut __s_6: *mut zend_string = zend_string_init(
                    _s_4,
                    strlen(_s_4),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_6).value.str_0 = __s_6 as *mut zend_string;
                (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
            }
            122 => {
                printI64(buf, (*vars).val.counter64);
                let mut _s_5: *const ::core::ffi::c_char = buf;
                let mut __z_7: *mut zval = &raw mut val;
                let mut __s_7: *mut zend_string = zend_string_init(
                    _s_5,
                    strlen(_s_5),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_7).value.str_0 = __s_7 as *mut zend_string;
                (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
            }
            123 | 70 => {
                printU64(buf, (*vars).val.counter64);
                let mut _s_6: *const ::core::ffi::c_char = buf;
                let mut __z_8: *mut zval = &raw mut val;
                let mut __s_8: *mut zend_string = zend_string_init(
                    _s_6,
                    strlen(_s_6),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_8).value.str_0 = __s_8 as *mut zend_string;
                (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
            }
            _ => {
                let mut _s_7: *const ::core::ffi::c_char = b"Unknown value type\0"
                    as *const u8 as *const ::core::ffi::c_char;
                let mut __z_9: *mut zval = &raw mut val;
                let mut __s_9: *mut zend_string = zend_string_init(
                    _s_7,
                    strlen(_s_7),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_9).value.str_0 = __s_9 as *mut zend_string;
                (*__z_9).u1.type_info = IS_STRING_EX as uint32_t;
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unknown value type: %u\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*vars).type_0 as ::core::ffi::c_int,
                );
            }
        }
    } else {
        let mut _s_8: *const ::core::ffi::c_char = buf;
        let mut __z_10: *mut zval = &raw mut val;
        let mut __s_10: *mut zend_string = zend_string_init(
            _s_8,
            strlen(_s_8),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_10).value.str_0 = __s_10 as *mut zend_string;
        (*__z_10).u1.type_info = IS_STRING_EX as uint32_t;
    }
    if php_zend_type_core::flags_any_set(valueretrieval, SNMP_VALUE_OBJECT) {
        object_init(snmpval);
        add_property_long(
            snmpval,
            b"type\0" as *const u8 as *const ::core::ffi::c_char,
            (*vars).type_0 as zend_long,
        );
        add_property_zval(
            snmpval,
            b"value\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut val,
        );
    } else {
        let mut _z1: *mut zval = snmpval;
        let mut _z2: *const zval = &raw mut val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
    zval_ptr_dtor(&raw mut val);
    if php_zend_type_core::ptr_is_present(dbuf.is_null()) {
        _efree(dbuf as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn php_snmp_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut st: ::core::ffi::c_int,
    mut session: *mut snmp_session,
    mut objid_query: *mut objid_query,
) {
    let mut ss: *mut snmp_session = ::core::ptr::null_mut::<snmp_session>();
    let mut pdu: *mut snmp_pdu = ::core::ptr::null_mut::<snmp_pdu>();
    let mut response: *mut snmp_pdu = ::core::ptr::null_mut::<snmp_pdu>();
    let mut vars: *mut variable_list = ::core::ptr::null_mut::<variable_list>();
    let mut root: [oid; 128] = [0; 128];
    let mut rootlen: size_t = 0 as size_t;
    let mut status: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut found: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 2048] = [0; 2048];
    let mut buf2: [::core::ffi::c_char; 2048] = [0; 2048];
    let mut keepwalking: bool = true_0 != 0;
    let mut err: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut snmpval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut snmp_errno: ::core::ffi::c_int = 0;
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
    php_snmp_error(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
        PHP_SNMP_ERRNO_NOERROR,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK) {
        memcpy(
            &raw mut root as *mut oid as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            &raw mut (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize)).name
                as *mut oid as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize))
                .name_length
                .wrapping_mul(::core::mem::size_of::<oid>() as size_t),
        );
        rootlen = (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize))
            .name_length;
        (*objid_query).offset = (*objid_query).count;
    }
    ss = snmp_open(session as *mut netsnmp_session) as *mut snmp_session;
    if php_zend_type_core::ptr_is_absent(ss.is_null()) {
        snmp_error(
            session as *mut netsnmp_session,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
            &raw mut err,
        );
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Could not open snmp connection: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            err,
        );
        free(err as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) && (*objid_query).count > (*objid_query).step {
        php_snmp_error(
            if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == IS_OBJECT
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            },
            PHP_SNMP_ERRNO_MULTIPLE_SET_QUERIES,
            b"Cannot fit all OIDs for SET query into one packet, using multiple queries\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut current_block_227: u64;
    's_111: while keepwalking {
        keepwalking = false_0 != 0;
        if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK) {
            if (*session).version == SNMP_VERSION_1 as ::core::ffi::c_long {
                pdu = snmp_pdu_create(SNMP_MSG_GETNEXT as ::core::ffi::c_int)
                    as *mut snmp_pdu;
            } else {
                pdu = snmp_pdu_create(SNMP_MSG_GETBULK as ::core::ffi::c_int)
                    as *mut snmp_pdu;
                (*pdu).errstat = (*objid_query).errstat as ::core::ffi::c_long;
                (*pdu).errindex = (*objid_query).errindex as ::core::ffi::c_long;
            }
            snmp_add_null_var(
                pdu as *mut netsnmp_pdu,
                &raw mut (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize))
                    .name as *mut oid,
                (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize))
                    .name_length,
            );
        } else {
            if php_zend_type_core::flags_any_set(st, SNMP_CMD_GET) {
                pdu = snmp_pdu_create(SNMP_MSG_GET as ::core::ffi::c_int)
                    as *mut snmp_pdu;
            } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_GETNEXT) {
                pdu = snmp_pdu_create(SNMP_MSG_GETNEXT as ::core::ffi::c_int)
                    as *mut snmp_pdu;
            } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
                pdu = snmp_pdu_create(SNMP_MSG_SET as ::core::ffi::c_int)
                    as *mut snmp_pdu;
            } else {
                snmp_close(ss as *mut netsnmp_session);
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_ERROR,
                    b"Unknown SNMP command (internals)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            count = 0 as ::core::ffi::c_int;
            while (*objid_query).offset < (*objid_query).count
                && count < (*objid_query).step
            {
                if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
                    snmp_errno = snmp_add_var(
                        pdu as *mut netsnmp_pdu,
                        &raw mut (*(*objid_query)
                            .vars
                            .offset((*objid_query).offset as isize))
                            .name as *mut oid,
                        (*(*objid_query).vars.offset((*objid_query).offset as isize))
                            .name_length,
                        (*(*objid_query).vars.offset((*objid_query).offset as isize))
                            .type_0,
                        (*(*objid_query).vars.offset((*objid_query).offset as isize))
                            .value,
                    );
                    if php_zend_type_core::value_is_nonzero(snmp_errno) {
                        snprint_objid(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                as size_t,
                            &raw mut (*(*objid_query)
                                .vars
                                .offset((*objid_query).offset as isize))
                                .name as *mut oid,
                            (*(*objid_query).vars.offset((*objid_query).offset as isize))
                                .name_length,
                        );
                        php_snmp_error(
                            if zval_get_type(&raw mut (*execute_data).This)
                                as ::core::ffi::c_int == IS_OBJECT
                            {
                                &raw mut (*execute_data).This
                            } else {
                                ::core::ptr::null_mut::<zval>()
                            },
                            PHP_SNMP_ERRNO_OID_PARSING_ERROR,
                            b"Could not add variable: OID='%s' type='%c' value='%s': %s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            (*(*objid_query).vars.offset((*objid_query).offset as isize))
                                .type_0 as ::core::ffi::c_int,
                            (*(*objid_query).vars.offset((*objid_query).offset as isize))
                                .value,
                            snmp_api_errstring(snmp_errno),
                        );
                        snmp_free_pdu(pdu as *mut netsnmp_pdu);
                        snmp_close(ss as *mut netsnmp_session);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                } else {
                    snmp_add_null_var(
                        pdu as *mut netsnmp_pdu,
                        &raw mut (*(*objid_query)
                            .vars
                            .offset((*objid_query).offset as isize))
                            .name as *mut oid,
                        (*(*objid_query).vars.offset((*objid_query).offset as isize))
                            .name_length,
                    );
                }
                (*objid_query).offset += 1;
                count += 1;
            }
            if php_zend_type_core::ptr_is_absent((*pdu).variables.is_null()) {
                snmp_free_pdu(pdu as *mut netsnmp_pdu);
                snmp_close(ss as *mut netsnmp_session);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        loop {
            status = snmp_synch_response(
                ss as *mut netsnmp_session,
                pdu as *mut netsnmp_pdu,
                &raw mut response,
            );
            if status == STAT_SUCCESS {
                if (*response).errstat == SNMP_ERR_NOERROR as ::core::ffi::c_long {
                    if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
                        current_block_227 = 7178192492338286402;
                        break;
                    } else {
                        current_block_227 = 993425571616822999;
                        break;
                    }
                } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK)
                    && (*response).errstat == SNMP_ERR_TOOBIG as ::core::ffi::c_long
                    && (*objid_query).errindex > 1 as zend_long
                {
                    (*objid_query).errindex /= 2 as zend_long;
                    snmp_free_pdu(response as *mut netsnmp_pdu);
                    keepwalking = true_0 != 0;
                    continue 's_111;
                } else {
                    if !(php_zend_type_core::flags_are_clear(st, SNMP_CMD_WALK)
                        || (*response).errstat
                            != SNMP_ERR_NOSUCHNAME as ::core::ffi::c_long
                        || zval_get_type(return_value) as ::core::ffi::c_int == IS_TRUE
                        || zval_get_type(return_value) as ::core::ffi::c_int == IS_FALSE)
                    {
                        current_block_227 = 3166194604430448652;
                        break;
                    }
                    count = 1 as ::core::ffi::c_int;
                    vars = (*response).variables as *mut variable_list;
                    while php_zend_type_core::ptr_is_present(vars.is_null())
                        && count as ::core::ffi::c_long != (*response).errindex
                    {
                        vars = (*vars).next_variable;
                        count += 1;
                    }
                    if st & (SNMP_CMD_GET | SNMP_CMD_GETNEXT) != 0
                        && (*response).errstat == SNMP_ERR_TOOBIG as ::core::ffi::c_long
                        && (*objid_query).step > 1 as ::core::ffi::c_int
                    {
                        (*objid_query).offset = if (*objid_query).offset
                            > (*objid_query).step
                        {
                            (*objid_query).offset - (*objid_query).step
                        } else {
                            0 as ::core::ffi::c_int
                        };
                        (*objid_query).step /= 2 as ::core::ffi::c_int;
                        snmp_free_pdu(response as *mut netsnmp_pdu);
                        keepwalking = true_0 != 0;
                        continue 's_111;
                    } else {
                        if php_zend_type_core::ptr_is_present(vars.is_null()) {
                            snprint_objid(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                    as size_t,
                                (*vars).name,
                                (*vars).name_length,
                            );
                            php_snmp_error(
                                if zval_get_type(&raw mut (*execute_data).This)
                                    as ::core::ffi::c_int == IS_OBJECT
                                {
                                    &raw mut (*execute_data).This
                                } else {
                                    ::core::ptr::null_mut::<zval>()
                                },
                                PHP_SNMP_ERRNO_ERROR_IN_REPLY,
                                b"Error in packet at '%s': %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                snmp_errstring((*response).errstat as ::core::ffi::c_int),
                            );
                        } else {
                            php_snmp_error(
                                if zval_get_type(&raw mut (*execute_data).This)
                                    as ::core::ffi::c_int == IS_OBJECT
                                {
                                    &raw mut (*execute_data).This
                                } else {
                                    ::core::ptr::null_mut::<zval>()
                                },
                                PHP_SNMP_ERRNO_ERROR_IN_REPLY,
                                b"Error in packet at %u object_id: %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*response).errindex,
                                snmp_errstring((*response).errstat as ::core::ffi::c_int),
                            );
                        }
                        if !(st & (SNMP_CMD_GET | SNMP_CMD_GETNEXT) != 0) {
                            current_block_227 = 2413388577390654262;
                            break;
                        }
                        pdu = snmp_fix_pdu(
                            response as *mut netsnmp_pdu,
                            (if php_zend_type_core::flags_any_set(st, SNMP_CMD_GET) {
                                SNMP_MSG_GET
                            } else {
                                SNMP_MSG_GETNEXT
                            }) as ::core::ffi::c_int,
                        ) as *mut snmp_pdu;
                        if php_zend_type_core::ptr_is_absent(pdu.is_null()) {
                            current_block_227 = 2413388577390654262;
                            break;
                        }
                        snmp_free_pdu(response as *mut netsnmp_pdu);
                    }
                }
            } else if status == STAT_TIMEOUT {
                php_snmp_error(
                    if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                        == IS_OBJECT
                    {
                        &raw mut (*execute_data).This
                    } else {
                        ::core::ptr::null_mut::<zval>()
                    },
                    PHP_SNMP_ERRNO_TIMEOUT,
                    b"No response from %s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*session).peername,
                );
                if (*objid_query).array_output {
                    zval_ptr_dtor(return_value as *mut zval);
                }
                snmp_close(ss as *mut netsnmp_session);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            } else {
                snmp_error(
                    ss as *mut netsnmp_session,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    &raw mut err,
                );
                php_snmp_error(
                    if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                        == IS_OBJECT
                    {
                        &raw mut (*execute_data).This
                    } else {
                        ::core::ptr::null_mut::<zval>()
                    },
                    PHP_SNMP_ERRNO_GENERIC,
                    b"Fatal error: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    err,
                );
                free(err as *mut ::core::ffi::c_void);
                if (*objid_query).array_output {
                    zval_ptr_dtor(return_value as *mut zval);
                }
                snmp_close(ss as *mut netsnmp_session);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        match current_block_227 {
            2413388577390654262 => {
                snmp_free_pdu(response as *mut netsnmp_pdu);
                snmp_close(ss as *mut netsnmp_session);
                if (*objid_query).array_output {
                    zval_ptr_dtor(return_value as *mut zval);
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            7178192492338286402 => {
                if (*objid_query).offset < (*objid_query).count {
                    keepwalking = true_0 != 0;
                    snmp_free_pdu(response as *mut netsnmp_pdu);
                    continue;
                } else {
                    snmp_free_pdu(response as *mut netsnmp_pdu);
                    snmp_close(ss as *mut netsnmp_session);
                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                    return;
                }
            }
            993425571616822999 => {
                vars = (*response).variables as *mut variable_list;
                while php_zend_type_core::ptr_is_present(vars.is_null()) {
                    if (*vars).type_0 as ::core::ffi::c_uint == SNMP_ENDOFMIBVIEW
                        || (*vars).type_0 as ::core::ffi::c_uint == SNMP_NOSUCHOBJECT
                        || (*vars).type_0 as ::core::ffi::c_uint == SNMP_NOSUCHINSTANCE
                    {
                        if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK)
                            && zval_get_type(return_value) as ::core::ffi::c_int
                                == IS_ARRAY
                        {
                            break;
                        }
                        snprint_objid(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                as size_t,
                            (*vars).name,
                            (*vars).name_length,
                        );
                        snprint_value(
                            &raw mut buf2 as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                as size_t,
                            (*vars).name,
                            (*vars).name_length,
                            vars,
                        );
                        php_snmp_error(
                            if zval_get_type(&raw mut (*execute_data).This)
                                as ::core::ffi::c_int == IS_OBJECT
                            {
                                &raw mut (*execute_data).This
                            } else {
                                ::core::ptr::null_mut::<zval>()
                            },
                            PHP_SNMP_ERRNO_ERROR_IN_REPLY,
                            b"Error in packet at '%s': %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            &raw mut buf2 as *mut ::core::ffi::c_char,
                        );
                    } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK)
                        && ((*vars).name_length < rootlen
                            || memcmp(
                                &raw mut root as *mut oid as *const ::core::ffi::c_void,
                                (*vars).name as *const ::core::ffi::c_void,
                                rootlen
                                    .wrapping_mul(::core::mem::size_of::<oid>() as size_t),
                            ) != 0)
                    {
                        if zval_get_type(return_value) as ::core::ffi::c_int == IS_ARRAY
                        {
                            keepwalking = false_0 != 0;
                        } else {
                            st |= SNMP_CMD_GET;
                            st ^= SNMP_CMD_WALK;
                            (*objid_query).offset = 0 as ::core::ffi::c_int;
                            keepwalking = true_0 != 0;
                        }
                        break;
                    } else {
                        snmpval.u1.type_info = IS_NULL as uint32_t;
                        php_snmp_getvalue(
                            vars,
                            &raw mut snmpval,
                            (*objid_query).valueretrieval,
                        );
                        if (*objid_query).array_output {
                            if zval_get_type(return_value) as ::core::ffi::c_int
                                == IS_TRUE
                                || zval_get_type(return_value) as ::core::ffi::c_int
                                    == IS_FALSE
                            {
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
                            }
                            if php_zend_type_core::flags_any_set(st, SNMP_NUMERIC_KEYS) {
                                add_next_index_zval(return_value, &raw mut snmpval);
                            } else if php_zend_type_core::flags_any_set(st, SNMP_ORIGINAL_NAMES_AS_KEYS)
                                && php_zend_type_core::flags_any_set(st, SNMP_CMD_GET)
                            {
                                found = 0 as ::core::ffi::c_int;
                                count = 0 as ::core::ffi::c_int;
                                while count < (*objid_query).count {
                                    if (*(*objid_query).vars.offset(count as isize)).name_length
                                        == (*vars).name_length
                                        && snmp_oid_compare(
                                            &raw mut (*(*objid_query).vars.offset(count as isize)).name
                                                as *mut oid,
                                            (*(*objid_query).vars.offset(count as isize)).name_length,
                                            (*vars).name,
                                            (*vars).name_length,
                                        ) == 0 as ::core::ffi::c_int
                                    {
                                        found = 1 as ::core::ffi::c_int;
                                        (*(*objid_query).vars.offset(count as isize)).name_length = 0
                                            as size_t;
                                        break;
                                    } else {
                                        count += 1;
                                    }
                                }
                                if php_zend_type_core::value_is_nonzero(found) {
                                    add_assoc_zval(
                                        return_value,
                                        (*(*objid_query).vars.offset(count as isize)).oid,
                                        &raw mut snmpval,
                                    );
                                } else {
                                    snprint_objid(
                                        &raw mut buf2 as *mut ::core::ffi::c_char,
                                        ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                            as size_t,
                                        (*vars).name,
                                        (*vars).name_length,
                                    );
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Could not find original OID name for '%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut buf2 as *mut ::core::ffi::c_char,
                                    );
                                }
                            } else if php_zend_type_core::flags_any_set(st, SNMP_USE_SUFFIX_AS_KEYS)
                                && php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK)
                            {
                                snprint_objid(
                                    &raw mut buf2 as *mut ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                        as size_t,
                                    (*vars).name,
                                    (*vars).name_length,
                                );
                                if rootlen <= (*vars).name_length
                                    && snmp_oid_compare(
                                        &raw mut root as *mut oid,
                                        rootlen,
                                        (*vars).name,
                                        rootlen,
                                    ) == 0 as ::core::ffi::c_int
                                {
                                    buf2[0 as ::core::ffi::c_int as usize] = '\0' as i32
                                        as ::core::ffi::c_char;
                                    count = rootlen as ::core::ffi::c_int;
                                    while (count as size_t) < (*vars).name_length {
                                        ap_php_snprintf(
                                            &raw mut buf as *mut ::core::ffi::c_char,
                                            ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                                as size_t,
                                            b"%lu.\0" as *const u8 as *const ::core::ffi::c_char,
                                            *(*vars).name.offset(count as isize),
                                        );
                                        strcat(
                                            &raw mut buf2 as *mut ::core::ffi::c_char,
                                            &raw mut buf as *mut ::core::ffi::c_char,
                                        );
                                        count += 1;
                                    }
                                    buf2[strlen(&raw mut buf2 as *mut ::core::ffi::c_char)
                                        .wrapping_sub(1 as size_t) as usize] = '\0' as i32
                                        as ::core::ffi::c_char;
                                }
                                add_assoc_zval(
                                    return_value,
                                    &raw mut buf2 as *mut ::core::ffi::c_char,
                                    &raw mut snmpval,
                                );
                            } else {
                                snprint_objid(
                                    &raw mut buf2 as *mut ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                        as size_t,
                                    (*vars).name,
                                    (*vars).name_length,
                                );
                                add_assoc_zval(
                                    return_value,
                                    &raw mut buf2 as *mut ::core::ffi::c_char,
                                    &raw mut snmpval,
                                );
                            }
                            if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK) {
                                if (*objid_query).oid_increasing_check as ::core::ffi::c_int
                                    != 0
                                    && snmp_oid_compare(
                                        &raw mut (*(*objid_query)
                                            .vars
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .name as *mut oid,
                                        (*(*objid_query)
                                            .vars
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .name_length,
                                        (*vars).name,
                                        (*vars).name_length,
                                    ) >= 0 as ::core::ffi::c_int
                                {
                                    snprint_objid(
                                        &raw mut buf2 as *mut ::core::ffi::c_char,
                                        ::core::mem::size_of::<[::core::ffi::c_char; 2048]>()
                                            as size_t,
                                        (*vars).name,
                                        (*vars).name_length,
                                    );
                                    php_snmp_error(
                                        if zval_get_type(&raw mut (*execute_data).This)
                                            as ::core::ffi::c_int == IS_OBJECT
                                        {
                                            &raw mut (*execute_data).This
                                        } else {
                                            ::core::ptr::null_mut::<zval>()
                                        },
                                        PHP_SNMP_ERRNO_OID_NOT_INCREASING,
                                        b"Error: OID not increasing: %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut buf2 as *mut ::core::ffi::c_char,
                                    );
                                    keepwalking = false_0 != 0;
                                } else {
                                    memcpy(
                                        &raw mut (*(*objid_query)
                                            .vars
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .name as *mut oid as *mut ::core::ffi::c_char
                                            as *mut ::core::ffi::c_void,
                                        (*vars).name as *mut ::core::ffi::c_char
                                            as *const ::core::ffi::c_void,
                                        (*vars)
                                            .name_length
                                            .wrapping_mul(::core::mem::size_of::<oid>() as size_t),
                                    );
                                    (*(*objid_query)
                                        .vars
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .name_length = (*vars).name_length;
                                    keepwalking = true_0 != 0;
                                }
                            }
                        } else {
                            let mut _z1: *mut zval = return_value;
                            let mut _z2: *const zval = &raw mut snmpval;
                            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                            let mut _t: uint32_t = (*_z2).u1.type_info;
                            (*_z1).value.counted = _gc;
                            (*_z1).u1.type_info = _t;
                            break;
                        }
                    }
                    vars = (*vars).next_variable;
                }
                if (*objid_query).offset < (*objid_query).count {
                    keepwalking = true_0 != 0;
                }
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_present(response.is_null()) {
            snmp_free_pdu(response as *mut netsnmp_pdu);
        }
    }
    snmp_close(ss as *mut netsnmp_session);
}
unsafe extern "C" fn php_snmp_zend_string_release_from_char_pointer(
    mut ptr: *mut ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        let mut pptr: *mut zend_string = ptr
            .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut zend_string;
        zend_string_release(pptr as *mut zend_string);
    }
}
unsafe extern "C" fn php_free_objid_query(
    mut objid_query: *mut objid_query,
    mut oid_ht: *mut HashTable,
    mut value_ht: *const HashTable,
    mut st: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_present(oid_ht.is_null()) {
        let mut count: uint32_t = zend_hash_num_elements(oid_ht);
        let mut i: uint32_t = 0 as uint32_t;
        while i < count {
            let mut arg: *mut snmpobjarg = (*objid_query).vars.offset(i as isize)
                as *mut snmpobjarg;
            if php_zend_type_core::ptr_is_absent((*arg).oid.is_null()) {
                break;
            }
            if php_zend_type_core::ptr_is_present(value_ht.is_null()) {
                php_snmp_zend_string_release_from_char_pointer((*arg).value);
            }
            php_snmp_zend_string_release_from_char_pointer((*arg).oid);
            i = i.wrapping_add(1);
        }
    }
    _efree((*objid_query).vars as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn php_snmp_parse_oid(
    mut object: *mut zval,
    mut st: ::core::ffi::c_int,
    mut objid_query: *mut objid_query,
    mut oid_str: *mut zend_string,
    mut oid_ht: *mut HashTable,
    mut type_str: *mut zend_string,
    mut type_ht: *mut HashTable,
    mut value_str: *mut zend_string,
    mut value_ht: *mut HashTable,
) -> bool {
    let mut pptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut idx_type: uint32_t = 0 as uint32_t;
    let mut idx_value: uint32_t = 0 as uint32_t;
    let mut tmp_oid: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp_type: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp_value: *mut zval = ::core::ptr::null_mut::<zval>();
    (*objid_query).count = 0 as ::core::ffi::c_int;
    (*objid_query).array_output = php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK);
    if php_zend_type_core::ptr_is_present(oid_str.is_null()) {
        (*objid_query).vars = (if 0 != 0 {
            if ::core::mem::size_of::<snmpobjarg>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<snmpobjarg>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<snmpobjarg>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<snmpobjarg>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<snmpobjarg>() as size_t)
        }) as *mut snmpobjarg;
        let ref mut fresh1 = (*(*objid_query).vars.offset((*objid_query).count as isize))
            .oid;
        *fresh1 = &raw mut (*oid_str).val as *mut ::core::ffi::c_char;
        if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
            if php_zend_type_core::ptr_is_present(type_ht.is_null()) {
                zend_type_error(
                    b"Type must be of type string when object ID is a string\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                _efree((*objid_query).vars as *mut ::core::ffi::c_void);
                return false_0 != 0;
            }
            if php_zend_type_core::ptr_is_present(value_ht.is_null()) {
                zend_type_error(
                    b"Value must be of type string when object ID is a string\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                _efree((*objid_query).vars as *mut ::core::ffi::c_void);
                return false_0 != 0;
            }
            if php_zend_type_core::value_is_not_one((*type_str).len) {
                zend_value_error(
                    b"Type must be a single character\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                _efree((*objid_query).vars as *mut ::core::ffi::c_void);
                return false_0 != 0;
            }
            pptr = &raw mut (*type_str).val as *mut ::core::ffi::c_char;
            (*(*objid_query).vars.offset((*objid_query).count as isize)).type_0 = *pptr;
            let ref mut fresh2 = (*(*objid_query)
                .vars
                .offset((*objid_query).count as isize))
                .value;
            *fresh2 = &raw mut (*value_str).val as *mut ::core::ffi::c_char;
        }
        (*objid_query).count += 1;
    } else if php_zend_type_core::ptr_is_present(oid_ht.is_null()) {
        if zend_hash_num_elements(oid_ht) == 0 as uint32_t {
            zend_value_error(
                b"Array of object IDs must not be empty\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        (*objid_query).vars = _safe_emalloc(
            ::core::mem::size_of::<snmpobjarg>() as size_t,
            zend_hash_num_elements(oid_ht) as size_t,
            0 as size_t,
        ) as *mut snmpobjarg;
        memset(
            (*objid_query).vars as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<snmpobjarg>() as size_t)
                .wrapping_mul(zend_hash_num_elements(oid_ht) as size_t),
        );
        (*objid_query).array_output = php_zend_type_core::flags_are_clear(st, SNMP_CMD_SET);
        let mut __ht: *const HashTable = oid_ht;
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
        while php_zend_type_core::value_is_positive(_count) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp_oid = _z;
                let mut tmp: *mut zend_string = zval_try_get_string(
                    tmp_oid as *mut zval,
                );
                if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                    php_free_objid_query(objid_query, oid_ht, value_ht, st);
                    return false_0 != 0;
                }
                let ref mut fresh3 = (*(*objid_query)
                    .vars
                    .offset((*objid_query).count as isize))
                    .oid;
                *fresh3 = &raw mut (*tmp).val as *mut ::core::ffi::c_char;
                if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
                    if php_zend_type_core::ptr_is_present(type_str.is_null()) {
                        pptr = &raw mut (*type_str).val as *mut ::core::ffi::c_char;
                        (*(*objid_query).vars.offset((*objid_query).count as isize))
                            .type_0 = *pptr;
                    } else if php_zend_type_core::ptr_is_present(type_ht.is_null()) {
                        if php_zend_type_core::flags_any_set((*type_ht).u.flags, HASH_FLAG_PACKED as uint32_t)
                        {
                            while idx_type < (*type_ht).nNumUsed {
                                tmp_type = (*type_ht)
                                    .c2rust_unnamed
                                    .arPacked
                                    .offset(idx_type as isize) as *mut zval as *mut zval;
                                if zval_get_type(tmp_type) as ::core::ffi::c_int != IS_UNDEF
                                {
                                    break;
                                }
                                idx_type = idx_type.wrapping_add(1);
                            }
                        } else {
                            while idx_type < (*type_ht).nNumUsed {
                                tmp_type = &raw mut (*(*type_ht)
                                    .c2rust_unnamed
                                    .arData
                                    .offset(idx_type as isize))
                                    .val as *mut zval;
                                if zval_get_type(tmp_type) as ::core::ffi::c_int != IS_UNDEF
                                {
                                    break;
                                }
                                idx_type = idx_type.wrapping_add(1);
                            }
                        }
                        if idx_type < (*type_ht).nNumUsed {
                            let mut type_0: *mut zend_string = zval_try_get_string(
                                tmp_type as *mut zval,
                            );
                            if php_zend_type_core::ptr_is_absent(type_0.is_null()) {
                                php_free_objid_query(objid_query, oid_ht, value_ht, st);
                                return false_0 != 0;
                            }
                            let mut len: size_t = (*type_0).len;
                            let mut ptype: ::core::ffi::c_char = *(&raw mut (*type_0).val
                                as *mut ::core::ffi::c_char);
                            zend_string_release(type_0 as *mut zend_string);
                            if php_zend_type_core::value_is_not_one(len) {
                                zend_value_error(
                                    b"Type must be a single character\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                php_free_objid_query(objid_query, oid_ht, value_ht, st);
                                return false_0 != 0;
                            }
                            (*(*objid_query).vars.offset((*objid_query).count as isize))
                                .type_0 = ptype;
                            idx_type = idx_type.wrapping_add(1);
                        } else {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"'%s': no type set\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*tmp).val as *mut ::core::ffi::c_char,
                            );
                            php_free_objid_query(objid_query, oid_ht, value_ht, st);
                            return false_0 != 0;
                        }
                    }
                    if php_zend_type_core::ptr_is_present(value_str.is_null()) {
                        let ref mut fresh4 = (*(*objid_query)
                            .vars
                            .offset((*objid_query).count as isize))
                            .value;
                        *fresh4 = &raw mut (*value_str).val as *mut ::core::ffi::c_char;
                    } else if php_zend_type_core::ptr_is_present(value_ht.is_null()) {
                        if php_zend_type_core::flags_any_set((*value_ht).u.flags, HASH_FLAG_PACKED as uint32_t)
                        {
                            while idx_value < (*value_ht).nNumUsed {
                                tmp_value = (*value_ht)
                                    .c2rust_unnamed
                                    .arPacked
                                    .offset(idx_value as isize) as *mut zval as *mut zval;
                                if zval_get_type(tmp_value) as ::core::ffi::c_int
                                    != IS_UNDEF
                                {
                                    break;
                                }
                                idx_value = idx_value.wrapping_add(1);
                            }
                        } else {
                            while idx_value < (*value_ht).nNumUsed {
                                tmp_value = &raw mut (*(*value_ht)
                                    .c2rust_unnamed
                                    .arData
                                    .offset(idx_value as isize))
                                    .val as *mut zval;
                                if zval_get_type(tmp_value) as ::core::ffi::c_int
                                    != IS_UNDEF
                                {
                                    break;
                                }
                                idx_value = idx_value.wrapping_add(1);
                            }
                        }
                        if idx_value < (*value_ht).nNumUsed {
                            let mut tmp_0: *mut zend_string = zval_try_get_string(
                                tmp_value as *mut zval,
                            );
                            if php_zend_type_core::ptr_is_absent(tmp_0.is_null()) {
                                php_free_objid_query(objid_query, oid_ht, value_ht, st);
                                return false_0 != 0;
                            }
                            let ref mut fresh5 = (*(*objid_query)
                                .vars
                                .offset((*objid_query).count as isize))
                                .value;
                            *fresh5 = &raw mut (*tmp_0).val as *mut ::core::ffi::c_char;
                            idx_value = idx_value.wrapping_add(1);
                        } else {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"'%s': no value set\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*tmp).val as *mut ::core::ffi::c_char,
                            );
                            php_free_objid_query(objid_query, oid_ht, value_ht, st);
                            return false_0 != 0;
                        }
                    }
                }
                (*objid_query).count += 1;
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK) {
        if (*objid_query).count > 1 as ::core::ffi::c_int {
            php_snmp_error(
                object,
                PHP_SNMP_ERRNO_OID_PARSING_ERROR,
                b"Multi OID walks are not supported!\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            php_free_objid_query(objid_query, oid_ht, value_ht, st);
            return false_0 != 0;
        }
        (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize)).name_length = MAX_NAME_LEN
            as size_t;
        if strlen((*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize)).oid)
            != 0
        {
            if snmp_parse_oid(
                    (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize)).oid,
                    &raw mut (*(*objid_query)
                        .vars
                        .offset(0 as ::core::ffi::c_int as isize))
                        .name as *mut oid,
                    &raw mut (*(*objid_query)
                        .vars
                        .offset(0 as ::core::ffi::c_int as isize))
                        .name_length,
                )
                .is_null()
            {
                php_snmp_error(
                    object,
                    PHP_SNMP_ERRNO_OID_PARSING_ERROR,
                    b"Invalid object identifier: %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize)).oid,
                );
                php_free_objid_query(objid_query, oid_ht, value_ht, st);
                return false_0 != 0;
            }
        } else {
            memmove(
                &raw mut (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize))
                    .name as *mut oid as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw const objid_mib as *const oid as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[oid; 6]>() as size_t,
            );
            (*(*objid_query).vars.offset(0 as ::core::ffi::c_int as isize))
                .name_length = (::core::mem::size_of::<[oid; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<oid>() as usize) as size_t;
        }
    } else {
        (*objid_query).offset = 0 as ::core::ffi::c_int;
        while (*objid_query).offset < (*objid_query).count {
            (*(*objid_query).vars.offset((*objid_query).offset as isize)).name_length = MAX_OID_LEN
                as size_t;
            if snmp_parse_oid(
                    (*(*objid_query).vars.offset((*objid_query).offset as isize)).oid,
                    &raw mut (*(*objid_query)
                        .vars
                        .offset((*objid_query).offset as isize))
                        .name as *mut oid,
                    &raw mut (*(*objid_query)
                        .vars
                        .offset((*objid_query).offset as isize))
                        .name_length,
                )
                .is_null()
            {
                php_snmp_error(
                    object,
                    PHP_SNMP_ERRNO_OID_PARSING_ERROR,
                    b"Invalid object identifier: %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*objid_query).vars.offset((*objid_query).offset as isize)).oid,
                );
                php_free_objid_query(objid_query, oid_ht, value_ht, st);
                return false_0 != 0;
            }
            (*objid_query).offset += 1;
        }
    }
    (*objid_query).offset = 0 as ::core::ffi::c_int;
    (*objid_query).step = (*objid_query).count;
    return (*objid_query).count > 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn snmp_session_init(
    mut session_p: *mut *mut php_snmp_session,
    mut version: ::core::ffi::c_int,
    mut hostname: *mut zend_string,
    mut community: *mut zend_string,
    mut timeout: zend_long,
    mut retries: zend_long,
    mut hostname_argument_offset: ::core::ffi::c_int,
    mut timeout_argument_offset: ::core::ffi::c_int,
) -> bool {
    let mut session: *mut php_snmp_session = ::core::ptr::null_mut::<php_snmp_session>();
    let mut pptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut host_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut force_ipv6: bool = false_0 != 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut psal: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    let mut res: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    *session_p = ::core::ptr::null_mut::<php_snmp_session>();
    if zend_str_has_nul_byte(hostname) {
        zend_argument_value_error(
            hostname_argument_offset as uint32_t,
            b"must not contain any null bytes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if (*hostname).len >= MAX_NAME_LEN as size_t {
        zend_argument_value_error(
            hostname_argument_offset as uint32_t,
            b"length must be lower than %d\0" as *const u8 as *const ::core::ffi::c_char,
            MAX_NAME_LEN,
        );
        return false_0 != 0;
    }
    if zend_str_has_nul_byte(community) {
        zend_argument_value_error(
            (hostname_argument_offset + 1 as ::core::ffi::c_int) as uint32_t,
            b"must not contain any null bytes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if php_zend_type_core::value_is_zero((*community).len) {
        zend_argument_must_not_be_empty_error(
            (hostname_argument_offset + 1 as ::core::ffi::c_int) as uint32_t,
        );
        return false_0 != 0;
    }
    if timeout_argument_offset != -(1 as ::core::ffi::c_int) {
        if timeout < -(1 as ::core::ffi::c_int) as zend_long
            || timeout > LONG_MAX as zend_long
        {
            zend_argument_value_error(
                timeout_argument_offset as uint32_t,
                b"must be between -1 and %ld\0" as *const u8
                    as *const ::core::ffi::c_char,
                LONG_MAX,
            );
            return false_0 != 0;
        }
        if retries < -(1 as ::core::ffi::c_int) as zend_long
            || retries > INT_MAX as zend_long
        {
            zend_argument_value_error(
                (timeout_argument_offset + 1 as ::core::ffi::c_int) as uint32_t,
                b"must be between -1 and %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                INT_MAX,
            );
            return false_0 != 0;
        }
    }
    let mut remote_port: ::core::ffi::c_ushort = SNMP_PORT as ::core::ffi::c_ushort;
    let mut tmp_port: ::core::ffi::c_int = 0;
    *session_p = (if 0 != 0 {
        if ::core::mem::size_of::<php_snmp_session>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_snmp_session>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_snmp_session>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_snmp_session>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_snmp_session>() as size_t)
    }) as *mut php_snmp_session;
    session = *session_p;
    memset(
        session as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_snmp_session>() as size_t,
    );
    snmp_sess_init(session as *mut netsnmp_session);
    (*session).version = version as ::core::ffi::c_long;
    (*session).peername = (if 0 != 0 {
        if 128 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 128 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 128 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 128 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 128 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 128 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 128 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 128 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 128 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 128 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 128 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 128 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 128 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 128 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 128 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 128 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 128 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 128 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 128 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 128 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 128 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 128 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 128 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 128 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 128 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 128 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 128 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 128 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 128 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 128 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if 128 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(128 as size_t)
        } else {
            _emalloc_huge(128 as size_t)
        }
    } else {
        _emalloc(128 as size_t)
    }) as *mut ::core::ffi::c_char;
    memcpy(
        (*session).peername as *mut ::core::ffi::c_void,
        &raw mut (*hostname).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*hostname).len.wrapping_add(1 as size_t),
    );
    host_ptr = (*session).peername;
    if *host_ptr as ::core::ffi::c_int == '[' as i32 {
        force_ipv6 = true_0 != 0;
        host_ptr = host_ptr.offset(1);
        pptr = strchr(host_ptr, ']' as i32);
        if php_zend_type_core::ptr_is_present(pptr.is_null()) {
            if *pptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == ':' as i32
            {
                let mut pport: *mut ::core::ffi::c_char = pptr
                    .offset(2 as ::core::ffi::c_int as isize);
                tmp_port = atoi(pport);
                if tmp_port < 0 as ::core::ffi::c_int || tmp_port > USHRT_MAX {
                    zend_argument_value_error(
                        hostname_argument_offset as uint32_t,
                        b"remote port must be between 0 and %u\0" as *const u8
                            as *const ::core::ffi::c_char,
                        USHRT_MAX,
                    );
                    return false_0 != 0;
                }
                remote_port = tmp_port as ::core::ffi::c_ushort;
            }
            *pptr = '\0' as i32 as ::core::ffi::c_char;
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Malformed IPv6 address, closing square bracket missing\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    } else {
        pptr = strchr(host_ptr, ':' as i32);
        if php_zend_type_core::ptr_is_present(pptr.is_null()) {
            let mut pport_0: *mut ::core::ffi::c_char = pptr
                .offset(1 as ::core::ffi::c_int as isize);
            tmp_port = atoi(pport_0);
            if tmp_port < 0 as ::core::ffi::c_int || tmp_port > USHRT_MAX {
                zend_argument_value_error(
                    hostname_argument_offset as uint32_t,
                    b"remote port must be between 0 and %u\0" as *const u8
                        as *const ::core::ffi::c_char,
                    USHRT_MAX,
                );
                return false_0 != 0;
            }
            remote_port = tmp_port as ::core::ffi::c_ushort;
            *pptr = '\0' as i32 as ::core::ffi::c_char;
        }
    }
    n = php_network_getaddresses(
        host_ptr,
        SOCK_DGRAM as ::core::ffi::c_int,
        &raw mut psal,
        ::core::ptr::null_mut::<*mut zend_string>(),
    );
    if n == 0 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    *(*session).peername = '\0' as i32 as ::core::ffi::c_char;
    res = psal;
    loop {
        let fresh0 = n;
        n = n - 1;
        if !(fresh0 > 0 as ::core::ffi::c_int) {
            break;
        }
        pptr = (*session).peername;
        if php_zend_type_core::value_is_nonzero(force_ipv6 as ::core::ffi::c_int)
            && (**res).sa_family as ::core::ffi::c_int != AF_INET6
        {
            res = res.offset(1);
        } else if (**res).sa_family as ::core::ffi::c_int == AF_INET6 {
            strcpy(
                (*session).peername,
                b"udp6:[\0" as *const u8 as *const ::core::ffi::c_char,
            );
            pptr = (*session).peername.offset(strlen((*session).peername) as isize);
            inet_ntop(
                (**res).sa_family as ::core::ffi::c_int,
                &raw mut (*(*res as *mut sockaddr_in6)).sin6_addr
                    as *const ::core::ffi::c_void,
                pptr,
                MAX_NAME_LEN as socklen_t,
            );
            strcat(pptr, b"]\0" as *const u8 as *const ::core::ffi::c_char);
            break;
        } else if (**res).sa_family as ::core::ffi::c_int == AF_INET {
            inet_ntop(
                (**res).sa_family as ::core::ffi::c_int,
                &raw mut (*(*res as *mut sockaddr_in)).sin_addr
                    as *const ::core::ffi::c_void,
                pptr,
                MAX_NAME_LEN as socklen_t,
            );
            break;
        } else {
            res = res.offset(1);
        }
    }
    if strlen((*session).peername) == 0 as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unknown failure while resolving '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*hostname).val as *mut ::core::ffi::c_char,
        );
        php_network_freeaddresses(psal);
        return false_0 != 0;
    }
    if remote_port as ::core::ffi::c_int != SNMP_PORT {
        let mut peername_length: size_t = strlen((*session).peername);
        pptr = (*session).peername.offset(peername_length as isize);
        ap_php_snprintf(
            pptr,
            (MAX_NAME_LEN as size_t).wrapping_sub(peername_length),
            b":%u\0" as *const u8 as *const ::core::ffi::c_char,
            remote_port as ::core::ffi::c_int,
        );
    }
    php_network_freeaddresses(psal);
    if version == SNMP_VERSION_3 {
        (*session).securityName = _estrdup(
            &raw mut (*community).val as *mut ::core::ffi::c_char,
        );
        (*session).securityNameLen = (*community).len;
    } else {
        (*session).authenticator = None;
        (*session).community = _estrdup(
            &raw mut (*community).val as *mut ::core::ffi::c_char,
        ) as *mut uint8_t as *mut u_char;
        (*session).community_len = (*community).len;
    }
    (*session).retries = retries as ::core::ffi::c_int;
    (*session).timeout = timeout as ::core::ffi::c_long;
    return true_0 != 0;
}
unsafe extern "C" fn snmp_session_set_sec_level(
    mut s: *mut snmp_session,
    mut level: *mut zend_string,
) -> bool {
    if (*level).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*level).val as *mut ::core::ffi::c_char,
            (*level).len,
            b"noAuthNoPriv\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || (*level).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*level).val as *mut ::core::ffi::c_char,
                (*level).len,
                b"nanp\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
        (*s).securityLevel = SNMP_SEC_LEVEL_NOAUTH;
    } else if (*level).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*level).val as *mut ::core::ffi::c_char,
            (*level).len,
            b"authNoPriv\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || (*level).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*level).val as *mut ::core::ffi::c_char,
                (*level).len,
                b"anp\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
        (*s).securityLevel = SNMP_SEC_LEVEL_AUTHNOPRIV;
    } else if (*level).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*level).val as *mut ::core::ffi::c_char,
            (*level).len,
            b"authPriv\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || (*level).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*level).val as *mut ::core::ffi::c_char,
                (*level).len,
                b"ap\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
        (*s).securityLevel = SNMP_SEC_LEVEL_AUTHPRIV;
    } else {
        zend_value_error(
            b"Security level must be one of \"noAuthNoPriv\", \"authNoPriv\", or \"authPriv\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn snmp_session_set_auth_protocol(
    mut s: *mut snmp_session,
    mut prot: *mut zend_string,
) -> bool {
    if (*prot).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*prot).val as *mut ::core::ffi::c_char,
            (*prot).len,
            b"MD5\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*s).securityAuthProto = &raw mut usmHMACMD5AuthProtocol as *mut oid;
        (*s).securityAuthProtoLen = USM_AUTH_PROTO_MD5_LEN as size_t;
        return true_0 != 0;
    }
    if (*prot).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*prot).val as *mut ::core::ffi::c_char,
            (*prot).len,
            b"SHA\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*s).securityAuthProto = &raw mut usmHMACSHA1AuthProtocol as *mut oid;
        (*s).securityAuthProtoLen = USM_AUTH_PROTO_SHA_LEN as size_t;
        return true_0 != 0;
    }
    if (*prot).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*prot).val as *mut ::core::ffi::c_char,
            (*prot).len,
            b"SHA256\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*s).securityAuthProto = &raw mut usmHMAC192SHA256AuthProtocol as *mut oid;
        (*s).securityAuthProtoLen = (::core::mem::size_of::<[oid; 10]>() as usize)
            .wrapping_div(::core::mem::size_of::<oid>() as usize) as size_t;
        return true_0 != 0;
    }
    if (*prot).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*prot).val as *mut ::core::ffi::c_char,
            (*prot).len,
            b"SHA512\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*s).securityAuthProto = &raw mut usmHMAC384SHA512AuthProtocol as *mut oid;
        (*s).securityAuthProtoLen = (::core::mem::size_of::<[oid; 10]>() as usize)
            .wrapping_div(::core::mem::size_of::<oid>() as usize) as size_t;
        return true_0 != 0;
    }
    zend_value_error(
        b"Authentication protocol must be \"SHA\" or \"SHA256\" or \"SHA512\" or \"MD5\"\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return false_0 != 0;
}
unsafe extern "C" fn snmp_session_set_sec_protocol(
    mut s: *mut snmp_session,
    mut prot: *mut zend_string,
) -> bool {
    if (*prot).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*prot).val as *mut ::core::ffi::c_char,
            (*prot).len,
            b"DES\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*s).securityPrivProto = &raw mut usmDESPrivProtocol as *mut oid;
        (*s).securityPrivProtoLen = USM_PRIV_PROTO_DES_LEN as size_t;
        return true_0 != 0;
    }
    if (*prot).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*prot).val as *mut ::core::ffi::c_char,
            (*prot).len,
            b"AES128\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || (*prot).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*prot).val as *mut ::core::ffi::c_char,
                (*prot).len,
                b"AES\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
        (*s).securityPrivProto = &raw mut usmAESPrivProtocol as *mut oid;
        (*s).securityPrivProtoLen = USM_PRIV_PROTO_AES_LEN as size_t;
        return true_0 != 0;
    }
    zend_value_error(
        b"Security protocol must be one of \"DES\", \"AES128\", or \"AES\"\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return false_0 != 0;
}
unsafe extern "C" fn snmp_session_gen_auth_key(
    mut s: *mut snmp_session,
    mut pass: *mut zend_string,
) -> bool {
    let mut snmp_errno: ::core::ffi::c_int = 0;
    (*s).securityAuthKeyLen = USM_AUTH_KU_LEN as size_t;
    snmp_errno = generate_Ku(
        (*s).securityAuthProto,
        (*s).securityAuthProtoLen as u_int,
        &raw mut (*pass).val as *mut ::core::ffi::c_char as *mut uint8_t,
        (*pass).len,
        &raw mut (*s).securityAuthKey as *mut u_char,
        &raw mut (*s).securityAuthKeyLen,
    );
    if php_zend_type_core::value_is_nonzero(snmp_errno) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error generating a key for authentication pass phrase '%s': %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*pass).val as *mut ::core::ffi::c_char,
            snmp_api_errstring(snmp_errno),
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn snmp_session_gen_sec_key(
    mut s: *mut snmp_session,
    mut pass: *mut zend_string,
) -> bool {
    let mut snmp_errno: ::core::ffi::c_int = 0;
    (*s).securityPrivKeyLen = USM_PRIV_KU_LEN as size_t;
    snmp_errno = generate_Ku(
        (*s).securityAuthProto,
        (*s).securityAuthProtoLen as u_int,
        &raw mut (*pass).val as *mut ::core::ffi::c_char as *mut uint8_t,
        (*pass).len,
        &raw mut (*s).securityPrivKey as *mut u_char,
        &raw mut (*s).securityPrivKeyLen,
    );
    if php_zend_type_core::value_is_nonzero(snmp_errno) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error generating a key for privacy pass phrase '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*pass).val as *mut ::core::ffi::c_char,
            snmp_api_errstring(snmp_errno),
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn snmp_session_set_contextEngineID(
    mut s: *mut snmp_session,
    mut contextEngineID: *mut zend_string,
) -> bool {
    let mut ebuf_len: size_t = 32 as size_t;
    let mut eout_len: size_t = 0 as size_t;
    let mut ebuf: *mut uint8_t = (if 0 != 0 {
        if ebuf_len <= 8 as size_t {
            _emalloc_8()
        } else if ebuf_len <= 16 as size_t {
            _emalloc_16()
        } else if ebuf_len <= 24 as size_t {
            _emalloc_24()
        } else if ebuf_len <= 32 as size_t {
            _emalloc_32()
        } else if ebuf_len <= 40 as size_t {
            _emalloc_40()
        } else if ebuf_len <= 48 as size_t {
            _emalloc_48()
        } else if ebuf_len <= 56 as size_t {
            _emalloc_56()
        } else if ebuf_len <= 64 as size_t {
            _emalloc_64()
        } else if ebuf_len <= 80 as size_t {
            _emalloc_80()
        } else if ebuf_len <= 96 as size_t {
            _emalloc_96()
        } else if ebuf_len <= 112 as size_t {
            _emalloc_112()
        } else if ebuf_len <= 128 as size_t {
            _emalloc_128()
        } else if ebuf_len <= 160 as size_t {
            _emalloc_160()
        } else if ebuf_len <= 192 as size_t {
            _emalloc_192()
        } else if ebuf_len <= 224 as size_t {
            _emalloc_224()
        } else if ebuf_len <= 256 as size_t {
            _emalloc_256()
        } else if ebuf_len <= 320 as size_t {
            _emalloc_320()
        } else if ebuf_len <= 384 as size_t {
            _emalloc_384()
        } else if ebuf_len <= 448 as size_t {
            _emalloc_448()
        } else if ebuf_len <= 512 as size_t {
            _emalloc_512()
        } else if ebuf_len <= 640 as size_t {
            _emalloc_640()
        } else if ebuf_len <= 768 as size_t {
            _emalloc_768()
        } else if ebuf_len <= 896 as size_t {
            _emalloc_896()
        } else if ebuf_len <= 1024 as size_t {
            _emalloc_1024()
        } else if ebuf_len <= 1280 as size_t {
            _emalloc_1280()
        } else if ebuf_len <= 1536 as size_t {
            _emalloc_1536()
        } else if ebuf_len <= 1792 as size_t {
            _emalloc_1792()
        } else if ebuf_len <= 2048 as size_t {
            _emalloc_2048()
        } else if ebuf_len <= 2560 as size_t {
            _emalloc_2560()
        } else if ebuf_len <= 3072 as size_t {
            _emalloc_3072()
        } else if ebuf_len <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(ebuf_len)
        } else {
            _emalloc_huge(ebuf_len)
        }
    } else {
        _emalloc(ebuf_len)
    }) as *mut uint8_t;
    if snmp_hex_to_binary(
        &raw mut ebuf,
        &raw mut ebuf_len,
        &raw mut eout_len,
        0 as ::core::ffi::c_int,
        &raw mut (*contextEngineID).val as *mut ::core::ffi::c_char,
    ) == 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Bad engine ID value '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*contextEngineID).val as *mut ::core::ffi::c_char,
        );
        _efree(ebuf as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present((*s).contextEngineID.is_null()) {
        _efree((*s).contextEngineID as *mut ::core::ffi::c_void);
    }
    (*s).contextEngineID = ebuf as *mut u_char;
    (*s).contextEngineIDLen = eout_len;
    return true_0 != 0;
}
unsafe extern "C" fn snmp_session_set_security(
    mut session: *mut snmp_session,
    mut sec_level: *mut zend_string,
    mut auth_protocol: *mut zend_string,
    mut auth_passphrase: *mut zend_string,
    mut priv_protocol: *mut zend_string,
    mut priv_passphrase: *mut zend_string,
    mut contextName: *mut zend_string,
    mut contextEngineID: *mut zend_string,
    mut auth_protocol_argnum: uint32_t,
) -> bool {
    if !snmp_session_set_sec_level(session, sec_level) {
        return false_0 != 0;
    }
    if (*session).securityLevel == SNMP_SEC_LEVEL_AUTHNOPRIV
        || (*session).securityLevel == SNMP_SEC_LEVEL_AUTHPRIV
    {
        if php_zend_type_core::ptr_is_absent(auth_protocol.is_null()) {
            zend_argument_value_error(
                auth_protocol_argnum,
                b"cannot be null when security level is \"authNoPriv\" or \"authPriv\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        if !snmp_session_set_auth_protocol(session, auth_protocol) {
            return false_0 != 0;
        }
        if php_zend_type_core::ptr_is_absent(auth_passphrase.is_null()) {
            zend_argument_value_error(
                auth_protocol_argnum.wrapping_add(1 as uint32_t),
                b"cannot be null when security level is \"authNoPriv\" or \"authPriv\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        if !snmp_session_gen_auth_key(session, auth_passphrase) {
            return false_0 != 0;
        }
        if (*session).securityLevel == SNMP_SEC_LEVEL_AUTHPRIV {
            if php_zend_type_core::ptr_is_absent(priv_protocol.is_null()) {
                zend_argument_value_error(
                    auth_protocol_argnum.wrapping_add(2 as uint32_t),
                    b"cannot be null when security level is \"authPriv\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if !snmp_session_set_sec_protocol(session, priv_protocol) {
                return false_0 != 0;
            }
            if php_zend_type_core::ptr_is_absent(priv_passphrase.is_null()) {
                zend_argument_value_error(
                    auth_protocol_argnum.wrapping_add(3 as uint32_t),
                    b"cannot be null when security level is \"authPriv\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if !snmp_session_gen_sec_key(session, priv_passphrase) {
                return false_0 != 0;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(contextName.is_null()) {
        if php_zend_type_core::ptr_is_present((*session).contextName.is_null()) {
            _efree((*session).contextName as *mut ::core::ffi::c_void);
        }
        (*session).contextName = _estrndup(
            &raw mut (*contextName).val as *mut ::core::ffi::c_char,
            (*contextName).len,
        );
        (*session).contextNameLen = (*contextName).len;
    }
    if php_zend_type_core::ptr_is_present(contextEngineID.is_null()) && php_zend_type_core::value_is_nonzero((*contextEngineID).len)
        && !snmp_session_set_contextEngineID(session, contextEngineID)
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn php_snmp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut st: ::core::ffi::c_int,
    mut version: ::core::ffi::c_int,
) {
    let mut oid_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut type_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut oid_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut type_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut value_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut a1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a3: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a4: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a5: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a6: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a7: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut use_orignames: bool = 0 as ::core::ffi::c_int != 0;
    let mut suffix_keys: bool = 0 as ::core::ffi::c_int != 0;
    let mut timeout: zend_long = SNMP_DEFAULT_TIMEOUT as zend_long;
    let mut retries: zend_long = SNMP_DEFAULT_RETRIES as zend_long;
    let mut objid_query: objid_query = objid_query {
        count: 0,
        offset: 0,
        step: 0,
        errstat: 0,
        errindex: 0,
        valueretrieval: 0,
        array_output: false,
        oid_increasing_check: false,
        vars: ::core::ptr::null_mut::<snmpobjarg>(),
    };
    let mut session: *mut php_snmp_session = ::core::ptr::null_mut::<php_snmp_session>();
    let mut session_less_mode: ::core::ffi::c_int = ((if zval_get_type(
        &raw mut (*execute_data).This,
    ) as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }) == NULL_1 as *mut zval) as ::core::ffi::c_int;
    let mut timeout_argument_offset: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut snmp_object: *mut php_snmp_object = ::core::ptr::null_mut::<
        php_snmp_object,
    >();
    let mut glob_snmp_object: php_snmp_object = _php_snmp_object {
        session: ::core::ptr::null_mut::<snmp_session>(),
        max_oids: 0,
        valueretrieval: 0,
        quick_print: 0,
        enum_print: 0,
        oid_output_format: 0,
        snmp_errno: 0,
        oid_increasing_check: 0,
        exceptions_enabled: 0,
        snmp_errstr: [0; 256],
        zo: _zend_object {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            handle: 0,
            extra_flags: 0,
            ce: ::core::ptr::null_mut::<zend_class_entry>(),
            handlers: ::core::ptr::null::<zend_object_handlers>(),
            properties: ::core::ptr::null_mut::<HashTable>(),
            properties_table: [_zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            }; 1],
        },
    };
    objid_query.errindex = -(1 as ::core::ffi::c_int) as zend_long;
    objid_query.errstat = 0 as zend_long;
    objid_query.valueretrieval = snmp_globals.valueretrieval;
    objid_query.oid_increasing_check = true_0 != 0;
    if php_zend_type_core::value_is_nonzero(session_less_mode) {
        if version == SNMP_VERSION_3 {
            if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
                let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut _min_num_args: uint32_t = 10 as uint32_t;
                let mut _max_num_args: uint32_t = 12 as ::core::ffi::c_int as uint32_t;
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
                let mut current_block_368: u64;
                if (_num_args < _min_num_args) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                    || (_num_args > _max_num_args) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                        zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
                    }
                    _error_code = ZPP_ERROR_FAILURE;
                } else {
                    _real_arg = (execute_data as *mut zval)
                        .offset(
                            (ZEND_CALL_FRAME_SLOT
                                + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                as isize,
                        );
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_368 = 9080448346277817863;
                        } else {
                            current_block_368 = 14359455889292382949;
                        }
                    } else {
                        current_block_368 = 14359455889292382949;
                    }
                    match current_block_368 {
                        9080448346277817863 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut a1,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_368 = 9080448346277817863;
                                    } else {
                                        current_block_368 = 5235537862154438448;
                                    }
                                } else {
                                    current_block_368 = 5235537862154438448;
                                }
                                match current_block_368 {
                                    9080448346277817863 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_str(
                                            _arg,
                                            &raw mut a2,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_368 = 9080448346277817863;
                                                } else {
                                                    current_block_368 = 14329534724295951598;
                                                }
                                            } else {
                                                current_block_368 = 14329534724295951598;
                                            }
                                            match current_block_368 {
                                                9080448346277817863 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_str(
                                                        _arg,
                                                        &raw mut a3,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                            if (_i > _num_args) as ::core::ffi::c_int
                                                                as ::core::ffi::c_long != 0
                                                            {
                                                                current_block_368 = 9080448346277817863;
                                                            } else {
                                                                current_block_368 = 16375338222180917333;
                                                            }
                                                        } else {
                                                            current_block_368 = 16375338222180917333;
                                                        }
                                                        match current_block_368 {
                                                            9080448346277817863 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_str(
                                                                    _arg,
                                                                    &raw mut a4,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i,
                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                                            as ::core::ffi::c_long != 0
                                                                        {
                                                                            current_block_368 = 9080448346277817863;
                                                                        } else {
                                                                            current_block_368 = 10570719081292997246;
                                                                        }
                                                                    } else {
                                                                        current_block_368 = 10570719081292997246;
                                                                    }
                                                                    match current_block_368 {
                                                                        9080448346277817863 => {}
                                                                        _ => {
                                                                            _real_arg = _real_arg.offset(1);
                                                                            _arg = _real_arg;
                                                                            if !zend_parse_arg_str(
                                                                                _arg,
                                                                                &raw mut a5,
                                                                                0 as ::core::ffi::c_int != 0,
                                                                                _i,
                                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                    if (_i > _num_args) as ::core::ffi::c_int
                                                                                        as ::core::ffi::c_long != 0
                                                                                    {
                                                                                        current_block_368 = 9080448346277817863;
                                                                                    } else {
                                                                                        current_block_368 = 18416742981416489973;
                                                                                    }
                                                                                } else {
                                                                                    current_block_368 = 18416742981416489973;
                                                                                }
                                                                                match current_block_368 {
                                                                                    9080448346277817863 => {}
                                                                                    _ => {
                                                                                        _real_arg = _real_arg.offset(1);
                                                                                        _arg = _real_arg;
                                                                                        if !zend_parse_arg_str(
                                                                                            _arg,
                                                                                            &raw mut a6,
                                                                                            0 as ::core::ffi::c_int != 0,
                                                                                            _i,
                                                                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                                if (_i > _num_args) as ::core::ffi::c_int
                                                                                                    as ::core::ffi::c_long != 0
                                                                                                {
                                                                                                    current_block_368 = 9080448346277817863;
                                                                                                } else {
                                                                                                    current_block_368 = 16185292562584120790;
                                                                                                }
                                                                                            } else {
                                                                                                current_block_368 = 16185292562584120790;
                                                                                            }
                                                                                            match current_block_368 {
                                                                                                9080448346277817863 => {}
                                                                                                _ => {
                                                                                                    _real_arg = _real_arg.offset(1);
                                                                                                    _arg = _real_arg;
                                                                                                    if !zend_parse_arg_str(
                                                                                                        _arg,
                                                                                                        &raw mut a7,
                                                                                                        0 as ::core::ffi::c_int != 0,
                                                                                                        _i,
                                                                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                                            if (_i > _num_args) as ::core::ffi::c_int
                                                                                                                as ::core::ffi::c_long != 0
                                                                                                            {
                                                                                                                current_block_368 = 9080448346277817863;
                                                                                                            } else {
                                                                                                                current_block_368 = 14666402909811248417;
                                                                                                            }
                                                                                                        } else {
                                                                                                            current_block_368 = 14666402909811248417;
                                                                                                        }
                                                                                                        match current_block_368 {
                                                                                                            9080448346277817863 => {}
                                                                                                            _ => {
                                                                                                                _real_arg = _real_arg.offset(1);
                                                                                                                _arg = _real_arg;
                                                                                                                if !zend_parse_arg_array_ht_or_str(
                                                                                                                    _arg,
                                                                                                                    &raw mut oid_ht,
                                                                                                                    &raw mut oid_str,
                                                                                                                    0 as ::core::ffi::c_int != 0,
                                                                                                                    _i,
                                                                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                                                                                            as ::core::ffi::c_long != 0
                                                                                                                        {
                                                                                                                            current_block_368 = 9080448346277817863;
                                                                                                                        } else {
                                                                                                                            current_block_368 = 15594379736837835535;
                                                                                                                        }
                                                                                                                    } else {
                                                                                                                        current_block_368 = 15594379736837835535;
                                                                                                                    }
                                                                                                                    match current_block_368 {
                                                                                                                        9080448346277817863 => {}
                                                                                                                        _ => {
                                                                                                                            _real_arg = _real_arg.offset(1);
                                                                                                                            _arg = _real_arg;
                                                                                                                            if !zend_parse_arg_array_ht_or_str(
                                                                                                                                _arg,
                                                                                                                                &raw mut type_ht,
                                                                                                                                &raw mut type_str,
                                                                                                                                0 as ::core::ffi::c_int != 0,
                                                                                                                                _i,
                                                                                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                                                                    if (_i > _num_args) as ::core::ffi::c_int
                                                                                                                                        as ::core::ffi::c_long != 0
                                                                                                                                    {
                                                                                                                                        current_block_368 = 9080448346277817863;
                                                                                                                                    } else {
                                                                                                                                        current_block_368 = 14123347050775008060;
                                                                                                                                    }
                                                                                                                                } else {
                                                                                                                                    current_block_368 = 14123347050775008060;
                                                                                                                                }
                                                                                                                                match current_block_368 {
                                                                                                                                    9080448346277817863 => {}
                                                                                                                                    _ => {
                                                                                                                                        _real_arg = _real_arg.offset(1);
                                                                                                                                        _arg = _real_arg;
                                                                                                                                        if !zend_parse_arg_array_ht_or_str(
                                                                                                                                            _arg,
                                                                                                                                            &raw mut value_ht,
                                                                                                                                            &raw mut value_str,
                                                                                                                                            0 as ::core::ffi::c_int != 0,
                                                                                                                                            _i,
                                                                                                                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                                                                                if (_i > _num_args) as ::core::ffi::c_int
                                                                                                                                                    as ::core::ffi::c_long != 0
                                                                                                                                                {
                                                                                                                                                    current_block_368 = 9080448346277817863;
                                                                                                                                                } else {
                                                                                                                                                    current_block_368 = 15995034636375143716;
                                                                                                                                                }
                                                                                                                                            } else {
                                                                                                                                                current_block_368 = 15995034636375143716;
                                                                                                                                            }
                                                                                                                                            match current_block_368 {
                                                                                                                                                9080448346277817863 => {}
                                                                                                                                                _ => {
                                                                                                                                                    _real_arg = _real_arg.offset(1);
                                                                                                                                                    _arg = _real_arg;
                                                                                                                                                    if !zend_parse_arg_long(
                                                                                                                                                        _arg,
                                                                                                                                                        &raw mut timeout,
                                                                                                                                                        &raw mut _dummy,
                                                                                                                                                        0 as ::core::ffi::c_int != 0,
                                                                                                                                                        _i,
                                                                                                                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                                                                                                    {
                                                                                                                                                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                                                                                                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                                                                                                        } else {
                                                                                                                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                                                                                                        }) as zend_expected_type;
                                                                                                                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                                                                                                                    } else {
                                                                                                                                                        _i = _i.wrapping_add(1);
                                                                                                                                                        if _optional {
                                                                                                                                                            if (_i > _num_args) as ::core::ffi::c_int
                                                                                                                                                                as ::core::ffi::c_long != 0
                                                                                                                                                            {
                                                                                                                                                                current_block_368 = 9080448346277817863;
                                                                                                                                                            } else {
                                                                                                                                                                current_block_368 = 16907255145772468175;
                                                                                                                                                            }
                                                                                                                                                        } else {
                                                                                                                                                            current_block_368 = 16907255145772468175;
                                                                                                                                                        }
                                                                                                                                                        match current_block_368 {
                                                                                                                                                            9080448346277817863 => {}
                                                                                                                                                            _ => {
                                                                                                                                                                _real_arg = _real_arg.offset(1);
                                                                                                                                                                _arg = _real_arg;
                                                                                                                                                                if !zend_parse_arg_long(
                                                                                                                                                                    _arg,
                                                                                                                                                                    &raw mut retries,
                                                                                                                                                                    &raw mut _dummy,
                                                                                                                                                                    0 as ::core::ffi::c_int != 0,
                                                                                                                                                                    _i,
                                                                                                                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                }
                if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                        zend_wrong_parameter_error(
                            _error_code,
                            _i,
                            _error,
                            _expected_type,
                            _arg,
                        );
                    }
                    return;
                }
                timeout_argument_offset = 11 as ::core::ffi::c_int;
            } else {
                let _flags_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut _min_num_args_0: uint32_t = 8 as uint32_t;
                let mut _max_num_args_0: uint32_t = 10 as ::core::ffi::c_int as uint32_t;
                let mut _num_args_0: uint32_t = (*execute_data).This.u2.num_args;
                let mut _i_0: uint32_t = 0 as uint32_t;
                let mut _real_arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut _arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut _expected_type_0: zend_expected_type = Z_EXPECTED_LONG;
                let mut _error_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut _dummy_0: bool = 0 as ::core::ffi::c_int != 0;
                let mut _optional_0: bool = 0 as ::core::ffi::c_int != 0;
                let mut _error_code_0: ::core::ffi::c_int = ZPP_ERROR_OK;
                let mut current_block_684: u64;
                if (_num_args_0 < _min_num_args_0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                    || (_num_args_0 > _max_num_args_0) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
                        zend_wrong_parameters_count_error(
                            _min_num_args_0,
                            _max_num_args_0,
                        );
                    }
                    _error_code_0 = ZPP_ERROR_FAILURE;
                } else {
                    _real_arg_0 = (execute_data as *mut zval)
                        .offset(
                            (ZEND_CALL_FRAME_SLOT
                                + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                as isize,
                        );
                    _i_0 = _i_0.wrapping_add(1);
                    if _optional_0 {
                        if (_i_0 > _num_args_0) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            current_block_684 = 14268522231277715375;
                        } else {
                            current_block_684 = 2028879646969744122;
                        }
                    } else {
                        current_block_684 = 2028879646969744122;
                    }
                    match current_block_684 {
                        14268522231277715375 => {}
                        _ => {
                            _real_arg_0 = _real_arg_0.offset(1);
                            _arg_0 = _real_arg_0;
                            if !zend_parse_arg_str(
                                _arg_0,
                                &raw mut a1,
                                0 as ::core::ffi::c_int != 0,
                                _i_0,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                    if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_684 = 14268522231277715375;
                                    } else {
                                        current_block_684 = 4003304266988866661;
                                    }
                                } else {
                                    current_block_684 = 4003304266988866661;
                                }
                                match current_block_684 {
                                    14268522231277715375 => {}
                                    _ => {
                                        _real_arg_0 = _real_arg_0.offset(1);
                                        _arg_0 = _real_arg_0;
                                        if !zend_parse_arg_str(
                                            _arg_0,
                                            &raw mut a2,
                                            0 as ::core::ffi::c_int != 0,
                                            _i_0,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_684 = 14268522231277715375;
                                                } else {
                                                    current_block_684 = 6031918995612662703;
                                                }
                                            } else {
                                                current_block_684 = 6031918995612662703;
                                            }
                                            match current_block_684 {
                                                14268522231277715375 => {}
                                                _ => {
                                                    _real_arg_0 = _real_arg_0.offset(1);
                                                    _arg_0 = _real_arg_0;
                                                    if !zend_parse_arg_str(
                                                        _arg_0,
                                                        &raw mut a3,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i_0,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                            if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                                as ::core::ffi::c_long != 0
                                                            {
                                                                current_block_684 = 14268522231277715375;
                                                            } else {
                                                                current_block_684 = 10060946412984486177;
                                                            }
                                                        } else {
                                                            current_block_684 = 10060946412984486177;
                                                        }
                                                        match current_block_684 {
                                                            14268522231277715375 => {}
                                                            _ => {
                                                                _real_arg_0 = _real_arg_0.offset(1);
                                                                _arg_0 = _real_arg_0;
                                                                if !zend_parse_arg_str(
                                                                    _arg_0,
                                                                    &raw mut a4,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i_0,
                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                        if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                                            as ::core::ffi::c_long != 0
                                                                        {
                                                                            current_block_684 = 14268522231277715375;
                                                                        } else {
                                                                            current_block_684 = 3509629950308138630;
                                                                        }
                                                                    } else {
                                                                        current_block_684 = 3509629950308138630;
                                                                    }
                                                                    match current_block_684 {
                                                                        14268522231277715375 => {}
                                                                        _ => {
                                                                            _real_arg_0 = _real_arg_0.offset(1);
                                                                            _arg_0 = _real_arg_0;
                                                                            if !zend_parse_arg_str(
                                                                                _arg_0,
                                                                                &raw mut a5,
                                                                                0 as ::core::ffi::c_int != 0,
                                                                                _i_0,
                                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                    if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                                                        as ::core::ffi::c_long != 0
                                                                                    {
                                                                                        current_block_684 = 14268522231277715375;
                                                                                    } else {
                                                                                        current_block_684 = 9489883060680092280;
                                                                                    }
                                                                                } else {
                                                                                    current_block_684 = 9489883060680092280;
                                                                                }
                                                                                match current_block_684 {
                                                                                    14268522231277715375 => {}
                                                                                    _ => {
                                                                                        _real_arg_0 = _real_arg_0.offset(1);
                                                                                        _arg_0 = _real_arg_0;
                                                                                        if !zend_parse_arg_str(
                                                                                            _arg_0,
                                                                                            &raw mut a6,
                                                                                            0 as ::core::ffi::c_int != 0,
                                                                                            _i_0,
                                                                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                                if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                                                                    as ::core::ffi::c_long != 0
                                                                                                {
                                                                                                    current_block_684 = 14268522231277715375;
                                                                                                } else {
                                                                                                    current_block_684 = 10524143774407637437;
                                                                                                }
                                                                                            } else {
                                                                                                current_block_684 = 10524143774407637437;
                                                                                            }
                                                                                            match current_block_684 {
                                                                                                14268522231277715375 => {}
                                                                                                _ => {
                                                                                                    _real_arg_0 = _real_arg_0.offset(1);
                                                                                                    _arg_0 = _real_arg_0;
                                                                                                    if !zend_parse_arg_str(
                                                                                                        _arg_0,
                                                                                                        &raw mut a7,
                                                                                                        0 as ::core::ffi::c_int != 0,
                                                                                                        _i_0,
                                                                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                                                                                                            if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                                                                                as ::core::ffi::c_long != 0
                                                                                                            {
                                                                                                                current_block_684 = 14268522231277715375;
                                                                                                            } else {
                                                                                                                current_block_684 = 17083204083870333287;
                                                                                                            }
                                                                                                        } else {
                                                                                                            current_block_684 = 17083204083870333287;
                                                                                                        }
                                                                                                        match current_block_684 {
                                                                                                            14268522231277715375 => {}
                                                                                                            _ => {
                                                                                                                _real_arg_0 = _real_arg_0.offset(1);
                                                                                                                _arg_0 = _real_arg_0;
                                                                                                                if !zend_parse_arg_array_ht_or_str(
                                                                                                                    _arg_0,
                                                                                                                    &raw mut oid_ht,
                                                                                                                    &raw mut oid_str,
                                                                                                                    0 as ::core::ffi::c_int != 0,
                                                                                                                    _i_0,
                                                                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                                                                {
                                                                                                                    _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                                                                                                                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                                                                                                    } else {
                                                                                                                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                                                                                                    }) as zend_expected_type;
                                                                                                                    _error_code_0 = ZPP_ERROR_WRONG_ARG;
                                                                                                                } else {
                                                                                                                    _optional_0 = 1 as ::core::ffi::c_int != 0;
                                                                                                                    _i_0 = _i_0.wrapping_add(1);
                                                                                                                    if _optional_0 {
                                                                                                                        if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                                                                                            as ::core::ffi::c_long != 0
                                                                                                                        {
                                                                                                                            current_block_684 = 14268522231277715375;
                                                                                                                        } else {
                                                                                                                            current_block_684 = 16925411068966132260;
                                                                                                                        }
                                                                                                                    } else {
                                                                                                                        current_block_684 = 16925411068966132260;
                                                                                                                    }
                                                                                                                    match current_block_684 {
                                                                                                                        14268522231277715375 => {}
                                                                                                                        _ => {
                                                                                                                            _real_arg_0 = _real_arg_0.offset(1);
                                                                                                                            _arg_0 = _real_arg_0;
                                                                                                                            if !zend_parse_arg_long(
                                                                                                                                _arg_0,
                                                                                                                                &raw mut timeout,
                                                                                                                                &raw mut _dummy_0,
                                                                                                                                0 as ::core::ffi::c_int != 0,
                                                                                                                                _i_0,
                                                                                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                                                                            {
                                                                                                                                _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                                                                                                                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                                                                                } else {
                                                                                                                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                                                                                }) as zend_expected_type;
                                                                                                                                _error_code_0 = ZPP_ERROR_WRONG_ARG;
                                                                                                                            } else {
                                                                                                                                _i_0 = _i_0.wrapping_add(1);
                                                                                                                                if _optional_0 {
                                                                                                                                    if (_i_0 > _num_args_0) as ::core::ffi::c_int
                                                                                                                                        as ::core::ffi::c_long != 0
                                                                                                                                    {
                                                                                                                                        current_block_684 = 14268522231277715375;
                                                                                                                                    } else {
                                                                                                                                        current_block_684 = 2483213355175154851;
                                                                                                                                    }
                                                                                                                                } else {
                                                                                                                                    current_block_684 = 2483213355175154851;
                                                                                                                                }
                                                                                                                                match current_block_684 {
                                                                                                                                    14268522231277715375 => {}
                                                                                                                                    _ => {
                                                                                                                                        _real_arg_0 = _real_arg_0.offset(1);
                                                                                                                                        _arg_0 = _real_arg_0;
                                                                                                                                        if !zend_parse_arg_long(
                                                                                                                                            _arg_0,
                                                                                                                                            &raw mut retries,
                                                                                                                                            &raw mut _dummy_0,
                                                                                                                                            0 as ::core::ffi::c_int != 0,
                                                                                                                                            _i_0,
                                                                                                                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                                                                                        {
                                                                                                                                            _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                                                                                                                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                                                                                            } else {
                                                                                                                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                                                                                            }) as zend_expected_type;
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
                                }
                            }
                        }
                    }
                }
                if (_error_code_0 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
                        zend_wrong_parameter_error(
                            _error_code_0,
                            _i_0,
                            _error_0,
                            _expected_type_0,
                            _arg_0,
                        );
                    }
                    return;
                }
                timeout_argument_offset = 9 as ::core::ffi::c_int;
            }
        } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
            let _flags_1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut _min_num_args_1: uint32_t = 5 as uint32_t;
            let mut _max_num_args_1: uint32_t = 7 as ::core::ffi::c_int as uint32_t;
            let mut _num_args_1: uint32_t = (*execute_data).This.u2.num_args;
            let mut _i_1: uint32_t = 0 as uint32_t;
            let mut _real_arg_1: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut _arg_1: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut _expected_type_1: zend_expected_type = Z_EXPECTED_LONG;
            let mut _error_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut _dummy_1: bool = 0 as ::core::ffi::c_int != 0;
            let mut _optional_1: bool = 0 as ::core::ffi::c_int != 0;
            let mut _error_code_1: ::core::ffi::c_int = ZPP_ERROR_OK;
            let mut current_block_917: u64;
            if (_num_args_1 < _min_num_args_1) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
                || (_num_args_1 > _max_num_args_1) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                if php_zend_type_core::flags_are_clear(_flags_1, ZEND_PARSE_PARAMS_QUIET) {
                    zend_wrong_parameters_count_error(_min_num_args_1, _max_num_args_1);
                }
                _error_code_1 = ZPP_ERROR_FAILURE;
            } else {
                _real_arg_1 = (execute_data as *mut zval)
                    .offset(
                        (ZEND_CALL_FRAME_SLOT
                            + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                            as isize,
                    );
                _i_1 = _i_1.wrapping_add(1);
                if _optional_1 {
                    if (_i_1 > _num_args_1) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        current_block_917 = 9341430347713494538;
                    } else {
                        current_block_917 = 8596527988610733805;
                    }
                } else {
                    current_block_917 = 8596527988610733805;
                }
                match current_block_917 {
                    9341430347713494538 => {}
                    _ => {
                        _real_arg_1 = _real_arg_1.offset(1);
                        _arg_1 = _real_arg_1;
                        if !zend_parse_arg_str(
                            _arg_1,
                            &raw mut a1,
                            0 as ::core::ffi::c_int != 0,
                            _i_1,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            _expected_type_1 = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code_1 = ZPP_ERROR_WRONG_ARG;
                        } else {
                            _i_1 = _i_1.wrapping_add(1);
                            if _optional_1 {
                                if (_i_1 > _num_args_1) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_917 = 9341430347713494538;
                                } else {
                                    current_block_917 = 190915818627866903;
                                }
                            } else {
                                current_block_917 = 190915818627866903;
                            }
                            match current_block_917 {
                                9341430347713494538 => {}
                                _ => {
                                    _real_arg_1 = _real_arg_1.offset(1);
                                    _arg_1 = _real_arg_1;
                                    if !zend_parse_arg_str(
                                        _arg_1,
                                        &raw mut a2,
                                        0 as ::core::ffi::c_int != 0,
                                        _i_1,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        _expected_type_1 = (if 0 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_STRING as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code_1 = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i_1 = _i_1.wrapping_add(1);
                                        if _optional_1 {
                                            if (_i_1 > _num_args_1) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_917 = 9341430347713494538;
                                            } else {
                                                current_block_917 = 12374693259337570491;
                                            }
                                        } else {
                                            current_block_917 = 12374693259337570491;
                                        }
                                        match current_block_917 {
                                            9341430347713494538 => {}
                                            _ => {
                                                _real_arg_1 = _real_arg_1.offset(1);
                                                _arg_1 = _real_arg_1;
                                                if !zend_parse_arg_array_ht_or_str(
                                                    _arg_1,
                                                    &raw mut oid_ht,
                                                    &raw mut oid_str,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i_1,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type_1 = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code_1 = ZPP_ERROR_WRONG_ARG;
                                                } else {
                                                    _i_1 = _i_1.wrapping_add(1);
                                                    if _optional_1 {
                                                        if (_i_1 > _num_args_1) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long != 0
                                                        {
                                                            current_block_917 = 9341430347713494538;
                                                        } else {
                                                            current_block_917 = 2811627887809256857;
                                                        }
                                                    } else {
                                                        current_block_917 = 2811627887809256857;
                                                    }
                                                    match current_block_917 {
                                                        9341430347713494538 => {}
                                                        _ => {
                                                            _real_arg_1 = _real_arg_1.offset(1);
                                                            _arg_1 = _real_arg_1;
                                                            if !zend_parse_arg_array_ht_or_str(
                                                                _arg_1,
                                                                &raw mut type_ht,
                                                                &raw mut type_str,
                                                                0 as ::core::ffi::c_int != 0,
                                                                _i_1,
                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                            {
                                                                _expected_type_1 = (if 0 as ::core::ffi::c_int != 0 {
                                                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                                                } else {
                                                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                                                }) as zend_expected_type;
                                                                _error_code_1 = ZPP_ERROR_WRONG_ARG;
                                                            } else {
                                                                _i_1 = _i_1.wrapping_add(1);
                                                                if _optional_1 {
                                                                    if (_i_1 > _num_args_1) as ::core::ffi::c_int
                                                                        as ::core::ffi::c_long != 0
                                                                    {
                                                                        current_block_917 = 9341430347713494538;
                                                                    } else {
                                                                        current_block_917 = 9442997721732913708;
                                                                    }
                                                                } else {
                                                                    current_block_917 = 9442997721732913708;
                                                                }
                                                                match current_block_917 {
                                                                    9341430347713494538 => {}
                                                                    _ => {
                                                                        _real_arg_1 = _real_arg_1.offset(1);
                                                                        _arg_1 = _real_arg_1;
                                                                        if !zend_parse_arg_array_ht_or_str(
                                                                            _arg_1,
                                                                            &raw mut value_ht,
                                                                            &raw mut value_str,
                                                                            0 as ::core::ffi::c_int != 0,
                                                                            _i_1,
                                                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                        {
                                                                            _expected_type_1 = (if 0 as ::core::ffi::c_int != 0 {
                                                                                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                                                            } else {
                                                                                Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                                                            }) as zend_expected_type;
                                                                            _error_code_1 = ZPP_ERROR_WRONG_ARG;
                                                                        } else {
                                                                            _optional_1 = 1 as ::core::ffi::c_int != 0;
                                                                            _i_1 = _i_1.wrapping_add(1);
                                                                            if _optional_1 {
                                                                                if (_i_1 > _num_args_1) as ::core::ffi::c_int
                                                                                    as ::core::ffi::c_long != 0
                                                                                {
                                                                                    current_block_917 = 9341430347713494538;
                                                                                } else {
                                                                                    current_block_917 = 2471934062144970583;
                                                                                }
                                                                            } else {
                                                                                current_block_917 = 2471934062144970583;
                                                                            }
                                                                            match current_block_917 {
                                                                                9341430347713494538 => {}
                                                                                _ => {
                                                                                    _real_arg_1 = _real_arg_1.offset(1);
                                                                                    _arg_1 = _real_arg_1;
                                                                                    if !zend_parse_arg_long(
                                                                                        _arg_1,
                                                                                        &raw mut timeout,
                                                                                        &raw mut _dummy_1,
                                                                                        0 as ::core::ffi::c_int != 0,
                                                                                        _i_1,
                                                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                                    {
                                                                                        _expected_type_1 = (if 0 as ::core::ffi::c_int != 0 {
                                                                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                                        } else {
                                                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                                        }) as zend_expected_type;
                                                                                        _error_code_1 = ZPP_ERROR_WRONG_ARG;
                                                                                    } else {
                                                                                        _i_1 = _i_1.wrapping_add(1);
                                                                                        if _optional_1 {
                                                                                            if (_i_1 > _num_args_1) as ::core::ffi::c_int
                                                                                                as ::core::ffi::c_long != 0
                                                                                            {
                                                                                                current_block_917 = 9341430347713494538;
                                                                                            } else {
                                                                                                current_block_917 = 1366739568267326795;
                                                                                            }
                                                                                        } else {
                                                                                            current_block_917 = 1366739568267326795;
                                                                                        }
                                                                                        match current_block_917 {
                                                                                            9341430347713494538 => {}
                                                                                            _ => {
                                                                                                _real_arg_1 = _real_arg_1.offset(1);
                                                                                                _arg_1 = _real_arg_1;
                                                                                                if !zend_parse_arg_long(
                                                                                                    _arg_1,
                                                                                                    &raw mut retries,
                                                                                                    &raw mut _dummy_1,
                                                                                                    0 as ::core::ffi::c_int != 0,
                                                                                                    _i_1,
                                                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                                                {
                                                                                                    _expected_type_1 = (if 0 as ::core::ffi::c_int != 0 {
                                                                                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                                                    } else {
                                                                                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                                                    }) as zend_expected_type;
                                                                                                    _error_code_1 = ZPP_ERROR_WRONG_ARG;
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
                                }
                            }
                        }
                    }
                }
            }
            if (_error_code_1 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                if php_zend_type_core::flags_are_clear(_flags_1, ZEND_PARSE_PARAMS_QUIET) {
                    zend_wrong_parameter_error(
                        _error_code_1,
                        _i_1,
                        _error_1,
                        _expected_type_1,
                        _arg_1,
                    );
                }
                return;
            }
            timeout_argument_offset = 6 as ::core::ffi::c_int;
        } else {
            let _flags_2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut _min_num_args_2: uint32_t = 3 as uint32_t;
            let mut _max_num_args_2: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
            let mut _num_args_2: uint32_t = (*execute_data).This.u2.num_args;
            let mut _i_2: uint32_t = 0 as uint32_t;
            let mut _real_arg_2: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut _arg_2: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut _expected_type_2: zend_expected_type = Z_EXPECTED_LONG;
            let mut _error_2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut _dummy_2: bool = 0 as ::core::ffi::c_int != 0;
            let mut _optional_2: bool = 0 as ::core::ffi::c_int != 0;
            let mut _error_code_2: ::core::ffi::c_int = ZPP_ERROR_OK;
            let mut current_block_1088: u64;
            if (_num_args_2 < _min_num_args_2) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
                || (_num_args_2 > _max_num_args_2) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                if php_zend_type_core::flags_are_clear(_flags_2, ZEND_PARSE_PARAMS_QUIET) {
                    zend_wrong_parameters_count_error(_min_num_args_2, _max_num_args_2);
                }
                _error_code_2 = ZPP_ERROR_FAILURE;
            } else {
                _real_arg_2 = (execute_data as *mut zval)
                    .offset(
                        (ZEND_CALL_FRAME_SLOT
                            + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                            as isize,
                    );
                _i_2 = _i_2.wrapping_add(1);
                if _optional_2 {
                    if (_i_2 > _num_args_2) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        current_block_1088 = 1898569000088257308;
                    } else {
                        current_block_1088 = 14525398729216871285;
                    }
                } else {
                    current_block_1088 = 14525398729216871285;
                }
                match current_block_1088 {
                    1898569000088257308 => {}
                    _ => {
                        _real_arg_2 = _real_arg_2.offset(1);
                        _arg_2 = _real_arg_2;
                        if !zend_parse_arg_str(
                            _arg_2,
                            &raw mut a1,
                            0 as ::core::ffi::c_int != 0,
                            _i_2,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            _expected_type_2 = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code_2 = ZPP_ERROR_WRONG_ARG;
                        } else {
                            _i_2 = _i_2.wrapping_add(1);
                            if _optional_2 {
                                if (_i_2 > _num_args_2) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_1088 = 1898569000088257308;
                                } else {
                                    current_block_1088 = 12270263176665891406;
                                }
                            } else {
                                current_block_1088 = 12270263176665891406;
                            }
                            match current_block_1088 {
                                1898569000088257308 => {}
                                _ => {
                                    _real_arg_2 = _real_arg_2.offset(1);
                                    _arg_2 = _real_arg_2;
                                    if !zend_parse_arg_str(
                                        _arg_2,
                                        &raw mut a2,
                                        0 as ::core::ffi::c_int != 0,
                                        _i_2,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        _expected_type_2 = (if 0 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_STRING as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code_2 = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i_2 = _i_2.wrapping_add(1);
                                        if _optional_2 {
                                            if (_i_2 > _num_args_2) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_1088 = 1898569000088257308;
                                            } else {
                                                current_block_1088 = 16090971439598032253;
                                            }
                                        } else {
                                            current_block_1088 = 16090971439598032253;
                                        }
                                        match current_block_1088 {
                                            1898569000088257308 => {}
                                            _ => {
                                                _real_arg_2 = _real_arg_2.offset(1);
                                                _arg_2 = _real_arg_2;
                                                if !zend_parse_arg_array_ht_or_str(
                                                    _arg_2,
                                                    &raw mut oid_ht,
                                                    &raw mut oid_str,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i_2,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type_2 = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code_2 = ZPP_ERROR_WRONG_ARG;
                                                } else {
                                                    _optional_2 = 1 as ::core::ffi::c_int != 0;
                                                    _i_2 = _i_2.wrapping_add(1);
                                                    if _optional_2 {
                                                        if (_i_2 > _num_args_2) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long != 0
                                                        {
                                                            current_block_1088 = 1898569000088257308;
                                                        } else {
                                                            current_block_1088 = 11975283866081141102;
                                                        }
                                                    } else {
                                                        current_block_1088 = 11975283866081141102;
                                                    }
                                                    match current_block_1088 {
                                                        1898569000088257308 => {}
                                                        _ => {
                                                            _real_arg_2 = _real_arg_2.offset(1);
                                                            _arg_2 = _real_arg_2;
                                                            if !zend_parse_arg_long(
                                                                _arg_2,
                                                                &raw mut timeout,
                                                                &raw mut _dummy_2,
                                                                0 as ::core::ffi::c_int != 0,
                                                                _i_2,
                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                            {
                                                                _expected_type_2 = (if 0 as ::core::ffi::c_int != 0 {
                                                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                } else {
                                                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                }) as zend_expected_type;
                                                                _error_code_2 = ZPP_ERROR_WRONG_ARG;
                                                            } else {
                                                                _i_2 = _i_2.wrapping_add(1);
                                                                if _optional_2 {
                                                                    if (_i_2 > _num_args_2) as ::core::ffi::c_int
                                                                        as ::core::ffi::c_long != 0
                                                                    {
                                                                        current_block_1088 = 1898569000088257308;
                                                                    } else {
                                                                        current_block_1088 = 16469839401064731279;
                                                                    }
                                                                } else {
                                                                    current_block_1088 = 16469839401064731279;
                                                                }
                                                                match current_block_1088 {
                                                                    1898569000088257308 => {}
                                                                    _ => {
                                                                        _real_arg_2 = _real_arg_2.offset(1);
                                                                        _arg_2 = _real_arg_2;
                                                                        if !zend_parse_arg_long(
                                                                            _arg_2,
                                                                            &raw mut retries,
                                                                            &raw mut _dummy_2,
                                                                            0 as ::core::ffi::c_int != 0,
                                                                            _i_2,
                                                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                        {
                                                                            _expected_type_2 = (if 0 as ::core::ffi::c_int != 0 {
                                                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                            } else {
                                                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                            }) as zend_expected_type;
                                                                            _error_code_2 = ZPP_ERROR_WRONG_ARG;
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
            if (_error_code_2 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                if php_zend_type_core::flags_are_clear(_flags_2, ZEND_PARSE_PARAMS_QUIET) {
                    zend_wrong_parameter_error(
                        _error_code_2,
                        _i_2,
                        _error_2,
                        _expected_type_2,
                        _arg_2,
                    );
                }
                return;
            }
            timeout_argument_offset = 4 as ::core::ffi::c_int;
        }
    } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_SET) {
        let _flags_3: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args_3: uint32_t = 3 as uint32_t;
        let mut _max_num_args_3: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
        let mut _num_args_3: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i_3: uint32_t = 0 as uint32_t;
        let mut _real_arg_3: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg_3: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type_3: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error_3: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut _dummy_3: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional_3: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code_3: ::core::ffi::c_int = ZPP_ERROR_OK;
        let mut current_block_1206: u64;
        if (_num_args_3 < _min_num_args_3) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            || (_num_args_3 > _max_num_args_3) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_3, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args_3, _max_num_args_3);
            }
            _error_code_3 = ZPP_ERROR_FAILURE;
        } else {
            _real_arg_3 = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i_3 = _i_3.wrapping_add(1);
            if _optional_3 {
                if (_i_3 > _num_args_3) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    current_block_1206 = 4494902025603336819;
                } else {
                    current_block_1206 = 14900008490034813649;
                }
            } else {
                current_block_1206 = 14900008490034813649;
            }
            match current_block_1206 {
                4494902025603336819 => {}
                _ => {
                    _real_arg_3 = _real_arg_3.offset(1);
                    _arg_3 = _real_arg_3;
                    if !zend_parse_arg_array_ht_or_str(
                        _arg_3,
                        &raw mut oid_ht,
                        &raw mut oid_str,
                        0 as ::core::ffi::c_int != 0,
                        _i_3,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        _expected_type_3 = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code_3 = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _i_3 = _i_3.wrapping_add(1);
                        if _optional_3 {
                            if (_i_3 > _num_args_3) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_1206 = 4494902025603336819;
                            } else {
                                current_block_1206 = 11917707995588479811;
                            }
                        } else {
                            current_block_1206 = 11917707995588479811;
                        }
                        match current_block_1206 {
                            4494902025603336819 => {}
                            _ => {
                                _real_arg_3 = _real_arg_3.offset(1);
                                _arg_3 = _real_arg_3;
                                if !zend_parse_arg_array_ht_or_str(
                                    _arg_3,
                                    &raw mut type_ht,
                                    &raw mut type_str,
                                    0 as ::core::ffi::c_int != 0,
                                    _i_3,
                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    _expected_type_3 = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                    }) as zend_expected_type;
                                    _error_code_3 = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _i_3 = _i_3.wrapping_add(1);
                                    if _optional_3 {
                                        if (_i_3 > _num_args_3) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            current_block_1206 = 4494902025603336819;
                                        } else {
                                            current_block_1206 = 10964041909535368330;
                                        }
                                    } else {
                                        current_block_1206 = 10964041909535368330;
                                    }
                                    match current_block_1206 {
                                        4494902025603336819 => {}
                                        _ => {
                                            _real_arg_3 = _real_arg_3.offset(1);
                                            _arg_3 = _real_arg_3;
                                            if !zend_parse_arg_array_ht_or_str(
                                                _arg_3,
                                                &raw mut value_ht,
                                                &raw mut value_str,
                                                0 as ::core::ffi::c_int != 0,
                                                _i_3,
                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                            {
                                                _expected_type_3 = (if 0 as ::core::ffi::c_int != 0 {
                                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                                } else {
                                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                                }) as zend_expected_type;
                                                _error_code_3 = ZPP_ERROR_WRONG_ARG;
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
        if (_error_code_3 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_3, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameter_error(
                    _error_code_3,
                    _i_3,
                    _error_3,
                    _expected_type_3,
                    _arg_3,
                );
            }
            return;
        }
    } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_WALK) {
        let _flags_4: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args_4: uint32_t = 1 as uint32_t;
        let mut _max_num_args_4: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
        let mut _num_args_4: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i_4: uint32_t = 0 as uint32_t;
        let mut _real_arg_4: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg_4: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type_4: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error_4: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut _dummy_4: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional_4: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code_4: ::core::ffi::c_int = ZPP_ERROR_OK;
        let mut current_block_1347: u64;
        if (_num_args_4 < _min_num_args_4) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            || (_num_args_4 > _max_num_args_4) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_4, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args_4, _max_num_args_4);
            }
            _error_code_4 = ZPP_ERROR_FAILURE;
        } else {
            _real_arg_4 = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i_4 = _i_4.wrapping_add(1);
            if _optional_4 {
                if (_i_4 > _num_args_4) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    current_block_1347 = 6326067530213935897;
                } else {
                    current_block_1347 = 1735884656619727456;
                }
            } else {
                current_block_1347 = 1735884656619727456;
            }
            match current_block_1347 {
                6326067530213935897 => {}
                _ => {
                    _real_arg_4 = _real_arg_4.offset(1);
                    _arg_4 = _real_arg_4;
                    if !zend_parse_arg_array_ht_or_str(
                        _arg_4,
                        &raw mut oid_ht,
                        &raw mut oid_str,
                        0 as ::core::ffi::c_int != 0,
                        _i_4,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        _expected_type_4 = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code_4 = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _optional_4 = 1 as ::core::ffi::c_int != 0;
                        _i_4 = _i_4.wrapping_add(1);
                        if _optional_4 {
                            if (_i_4 > _num_args_4) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_1347 = 6326067530213935897;
                            } else {
                                current_block_1347 = 18209245515164179514;
                            }
                        } else {
                            current_block_1347 = 18209245515164179514;
                        }
                        match current_block_1347 {
                            6326067530213935897 => {}
                            _ => {
                                _real_arg_4 = _real_arg_4.offset(1);
                                _arg_4 = _real_arg_4;
                                if !zend_parse_arg_bool(
                                    _arg_4,
                                    &raw mut suffix_keys,
                                    &raw mut _dummy_4,
                                    0 as ::core::ffi::c_int != 0,
                                    _i_4,
                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    _expected_type_4 = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_BOOL as ::core::ffi::c_int
                                    }) as zend_expected_type;
                                    _error_code_4 = ZPP_ERROR_WRONG_ARG;
                                } else {
                                    _i_4 = _i_4.wrapping_add(1);
                                    if _optional_4 {
                                        if (_i_4 > _num_args_4) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            current_block_1347 = 6326067530213935897;
                                        } else {
                                            current_block_1347 = 12740278145882929824;
                                        }
                                    } else {
                                        current_block_1347 = 12740278145882929824;
                                    }
                                    match current_block_1347 {
                                        6326067530213935897 => {}
                                        _ => {
                                            _real_arg_4 = _real_arg_4.offset(1);
                                            _arg_4 = _real_arg_4;
                                            if !zend_parse_arg_long(
                                                _arg_4,
                                                &raw mut objid_query.errindex,
                                                &raw mut _dummy_4,
                                                0 as ::core::ffi::c_int != 0,
                                                _i_4,
                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                            {
                                                _expected_type_4 = (if 0 as ::core::ffi::c_int != 0 {
                                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                } else {
                                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                                }) as zend_expected_type;
                                                _error_code_4 = ZPP_ERROR_WRONG_ARG;
                                            } else {
                                                _i_4 = _i_4.wrapping_add(1);
                                                if _optional_4 {
                                                    if (_i_4 > _num_args_4) as ::core::ffi::c_int
                                                        as ::core::ffi::c_long != 0
                                                    {
                                                        current_block_1347 = 6326067530213935897;
                                                    } else {
                                                        current_block_1347 = 12854179955303289308;
                                                    }
                                                } else {
                                                    current_block_1347 = 12854179955303289308;
                                                }
                                                match current_block_1347 {
                                                    6326067530213935897 => {}
                                                    _ => {
                                                        _real_arg_4 = _real_arg_4.offset(1);
                                                        _arg_4 = _real_arg_4;
                                                        if !zend_parse_arg_long(
                                                            _arg_4,
                                                            &raw mut objid_query.errstat,
                                                            &raw mut _dummy_4,
                                                            0 as ::core::ffi::c_int != 0,
                                                            _i_4,
                                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                        {
                                                            _expected_type_4 = (if 0 as ::core::ffi::c_int != 0 {
                                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                                            }) as zend_expected_type;
                                                            _error_code_4 = ZPP_ERROR_WRONG_ARG;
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
        if (_error_code_4 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_4, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameter_error(
                    _error_code_4,
                    _i_4,
                    _error_4,
                    _expected_type_4,
                    _arg_4,
                );
            }
            return;
        }
        if suffix_keys {
            st |= SNMP_USE_SUFFIX_AS_KEYS;
        }
    } else if php_zend_type_core::flags_any_set(st, SNMP_CMD_GET) {
        let _flags_5: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args_5: uint32_t = 1 as uint32_t;
        let mut _max_num_args_5: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
        let mut _num_args_5: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i_5: uint32_t = 0 as uint32_t;
        let mut _real_arg_5: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg_5: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type_5: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error_5: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut _dummy_5: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional_5: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code_5: ::core::ffi::c_int = ZPP_ERROR_OK;
        let mut current_block_1433: u64;
        if (_num_args_5 < _min_num_args_5) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            || (_num_args_5 > _max_num_args_5) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_5, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args_5, _max_num_args_5);
            }
            _error_code_5 = ZPP_ERROR_FAILURE;
        } else {
            _real_arg_5 = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i_5 = _i_5.wrapping_add(1);
            if _optional_5 {
                if (_i_5 > _num_args_5) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    current_block_1433 = 474108959508911432;
                } else {
                    current_block_1433 = 12795257156552540064;
                }
            } else {
                current_block_1433 = 12795257156552540064;
            }
            match current_block_1433 {
                474108959508911432 => {}
                _ => {
                    _real_arg_5 = _real_arg_5.offset(1);
                    _arg_5 = _real_arg_5;
                    if !zend_parse_arg_array_ht_or_str(
                        _arg_5,
                        &raw mut oid_ht,
                        &raw mut oid_str,
                        0 as ::core::ffi::c_int != 0,
                        _i_5,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        _expected_type_5 = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code_5 = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _optional_5 = 1 as ::core::ffi::c_int != 0;
                        _i_5 = _i_5.wrapping_add(1);
                        if _optional_5 {
                            if (_i_5 > _num_args_5) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_1433 = 474108959508911432;
                            } else {
                                current_block_1433 = 6707131086720752633;
                            }
                        } else {
                            current_block_1433 = 6707131086720752633;
                        }
                        match current_block_1433 {
                            474108959508911432 => {}
                            _ => {
                                _real_arg_5 = _real_arg_5.offset(1);
                                _arg_5 = _real_arg_5;
                                if !zend_parse_arg_bool(
                                    _arg_5,
                                    &raw mut use_orignames,
                                    &raw mut _dummy_5,
                                    0 as ::core::ffi::c_int != 0,
                                    _i_5,
                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    _expected_type_5 = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_BOOL as ::core::ffi::c_int
                                    }) as zend_expected_type;
                                    _error_code_5 = ZPP_ERROR_WRONG_ARG;
                                }
                            }
                        }
                    }
                }
            }
        }
        if (_error_code_5 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_5, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameter_error(
                    _error_code_5,
                    _i_5,
                    _error_5,
                    _expected_type_5,
                    _arg_5,
                );
            }
            return;
        }
        if use_orignames {
            st |= SNMP_ORIGINAL_NAMES_AS_KEYS;
        }
    } else {
        let _flags_6: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args_6: uint32_t = 1 as uint32_t;
        let mut _max_num_args_6: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
        let mut _num_args_6: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i_6: uint32_t = 0 as uint32_t;
        let mut _real_arg_6: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg_6: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type_6: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error_6: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut _dummy_6: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional_6: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code_6: ::core::ffi::c_int = ZPP_ERROR_OK;
        let mut current_block_1489: u64;
        if (_num_args_6 < _min_num_args_6) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            || (_num_args_6 > _max_num_args_6) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_6, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args_6, _max_num_args_6);
            }
            _error_code_6 = ZPP_ERROR_FAILURE;
        } else {
            _real_arg_6 = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i_6 = _i_6.wrapping_add(1);
            if _optional_6 {
                if (_i_6 > _num_args_6) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    current_block_1489 = 486177743596185349;
                } else {
                    current_block_1489 = 2425722639230353984;
                }
            } else {
                current_block_1489 = 2425722639230353984;
            }
            match current_block_1489 {
                486177743596185349 => {}
                _ => {
                    _real_arg_6 = _real_arg_6.offset(1);
                    _arg_6 = _real_arg_6;
                    if !zend_parse_arg_array_ht_or_str(
                        _arg_6,
                        &raw mut oid_ht,
                        &raw mut oid_str,
                        0 as ::core::ffi::c_int != 0,
                        _i_6,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        _expected_type_6 = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code_6 = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
        if (_error_code_6 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags_6, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameter_error(
                    _error_code_6,
                    _i_6,
                    _error_6,
                    _expected_type_6,
                    _arg_6,
                );
            }
            return;
        }
    }
    if !php_snmp_parse_oid(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
        st,
        &raw mut objid_query,
        oid_str,
        oid_ht,
        type_str,
        type_ht,
        value_str,
        value_ht,
    ) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero(session_less_mode) {
        if !snmp_session_init(
            &raw mut session,
            version,
            a1,
            a2,
            timeout,
            retries,
            1 as ::core::ffi::c_int,
            timeout_argument_offset,
        ) {
            php_free_objid_query(&raw mut objid_query, oid_ht, value_ht, st);
            snmp_session_free(&raw mut session);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if version == SNMP_VERSION_3
            && !snmp_session_set_security(
                session as *mut snmp_session,
                a3,
                a4,
                a5,
                a6,
                a7,
                ::core::ptr::null_mut::<zend_string>(),
                ::core::ptr::null_mut::<zend_string>(),
                4 as uint32_t,
            )
        {
            php_free_objid_query(&raw mut objid_query, oid_ht, value_ht, st);
            snmp_session_free(&raw mut session);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        let mut object: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
            as ::core::ffi::c_int == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        };
        snmp_object = php_snmp_fetch_object((*object).value.obj as *mut zend_object);
        session = (*snmp_object).session as *mut php_snmp_session;
        if php_zend_type_core::ptr_is_absent(session.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Invalid or uninitialized SNMP object\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            php_free_objid_query(&raw mut objid_query, oid_ht, value_ht, st);
            return;
        }
        if (*snmp_object).max_oids > 0 as ::core::ffi::c_int {
            objid_query.step = (*snmp_object).max_oids;
            if php_zend_type_core::value_is_negative(objid_query.errindex) {
                objid_query.errindex = (*snmp_object).max_oids as zend_long;
            }
        }
        objid_query.oid_increasing_check = php_zend_type_core::value_is_nonzero((*snmp_object).oid_increasing_check);
        objid_query.valueretrieval = (*snmp_object).valueretrieval;
        glob_snmp_object.enum_print = netsnmp_ds_get_boolean(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_PRINT_NUMERIC_ENUM,
        );
        netsnmp_ds_set_boolean(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_PRINT_NUMERIC_ENUM,
            (*snmp_object).enum_print,
        );
        glob_snmp_object.quick_print = netsnmp_ds_get_boolean(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_QUICK_PRINT,
        );
        netsnmp_ds_set_boolean(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_QUICK_PRINT,
            (*snmp_object).quick_print,
        );
        glob_snmp_object.oid_output_format = netsnmp_ds_get_int(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_OID_OUTPUT_FORMAT,
        );
        netsnmp_ds_set_int(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_OID_OUTPUT_FORMAT,
            (*snmp_object).oid_output_format,
        );
    }
    if php_zend_type_core::value_is_negative(objid_query.errindex) {
        objid_query.errindex = 20 as zend_long;
    }
    php_snmp_internal(
        execute_data,
        return_value,
        st,
        session as *mut snmp_session,
        &raw mut objid_query,
    );
    php_free_objid_query(&raw mut objid_query, oid_ht, value_ht, st);
    if php_zend_type_core::value_is_nonzero(session_less_mode) {
        snmp_session_free(&raw mut session);
    } else {
        netsnmp_ds_set_boolean(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_PRINT_NUMERIC_ENUM,
            glob_snmp_object.enum_print,
        );
        netsnmp_ds_set_boolean(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_QUICK_PRINT,
            glob_snmp_object.quick_print,
        );
        netsnmp_ds_set_int(
            NETSNMP_DS_LIBRARY_ID,
            NETSNMP_DS_LIB_OID_OUTPUT_FORMAT,
            glob_snmp_object.oid_output_format,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmpget(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GET, SNMP_VERSION_1);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmpgetnext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GETNEXT, SNMP_VERSION_1);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmpwalk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(
        execute_data,
        return_value,
        SNMP_CMD_WALK | SNMP_NUMERIC_KEYS,
        SNMP_VERSION_1,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmprealwalk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_WALK, SNMP_VERSION_1);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmpset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_SET, SNMP_VERSION_1);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp_get_quick_print(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = (if netsnmp_ds_get_boolean(
        0 as ::core::ffi::c_int,
        13 as ::core::ffi::c_int,
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp_set_quick_print(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut a1: bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut a1,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    netsnmp_ds_set_boolean(
        NETSNMP_DS_LIBRARY_ID,
        NETSNMP_DS_LIB_QUICK_PRINT,
        a1 as ::core::ffi::c_int,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp_set_enum_print(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut a1: bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut a1,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    netsnmp_ds_set_boolean(
        NETSNMP_DS_LIBRARY_ID,
        NETSNMP_DS_LIB_PRINT_NUMERIC_ENUM,
        a1 as ::core::ffi::c_int,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp_set_oid_output_format(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut a1: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut a1,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    match a1 {
        1 | 2 | 3 | 4 | 5 | 6 => {
            netsnmp_ds_set_int(
                NETSNMP_DS_LIBRARY_ID,
                NETSNMP_DS_LIB_OID_OUTPUT_FORMAT,
                a1 as ::core::ffi::c_int,
            );
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be an SNMP_OID_OUTPUT_* constant\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp2_get(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GET, SNMP_VERSION_2c);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp2_getnext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GETNEXT, SNMP_VERSION_2c);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp2_walk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(
        execute_data,
        return_value,
        SNMP_CMD_WALK | SNMP_NUMERIC_KEYS,
        SNMP_VERSION_2c,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp2_real_walk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_WALK, SNMP_VERSION_2c);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp2_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_SET, SNMP_VERSION_2c);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp3_get(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GET, SNMP_VERSION_3);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp3_getnext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GETNEXT, SNMP_VERSION_3);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp3_walk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(
        execute_data,
        return_value,
        SNMP_CMD_WALK | SNMP_NUMERIC_KEYS,
        SNMP_VERSION_3,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp3_real_walk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_WALK, SNMP_VERSION_3);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp3_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_SET, SNMP_VERSION_3);
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp_set_valueretrieval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_nonnegative(method)
        && method
            <= (SNMP_VALUE_LIBRARY | SNMP_VALUE_PLAIN | SNMP_VALUE_OBJECT) as zend_long
    {
        snmp_globals.valueretrieval = method as ::core::ffi::c_int;
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be a bitmask of SNMP_VALUE_LIBRARY, SNMP_VALUE_PLAIN, and SNMP_VALUE_OBJECT\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp_get_valueretrieval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = snmp_globals.valueretrieval as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_snmp_read_mib(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if read_mib(filename).is_null() {
        let mut error: *mut ::core::ffi::c_char = strerror(*__errno_location());
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error while reading MIB file '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
            error,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut snmp_object: *mut php_snmp_object = ::core::ptr::null_mut::<
        php_snmp_object,
    >();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut a1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut timeout: zend_long = SNMP_DEFAULT_TIMEOUT as zend_long;
    let mut retries: zend_long = SNMP_DEFAULT_RETRIES as zend_long;
    let mut version: zend_long = SNMP_DEFAULT_VERSION as zend_long;
    snmp_object = php_snmp_fetch_object((*object).value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lSS|ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut version,
        &raw mut a1,
        &raw mut a2,
        &raw mut timeout,
        &raw mut retries,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    match version {
        0 | 1 | 3 => {}
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be a valid SNMP protocol version\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if php_zend_type_core::ptr_is_present((*snmp_object).session.is_null()) {
        snmp_session_free(&raw mut (*snmp_object).session);
    }
    if !snmp_session_init(
        &raw mut (*snmp_object).session,
        version as ::core::ffi::c_int,
        a1,
        a2,
        timeout,
        retries,
        2 as ::core::ffi::c_int,
        4 as ::core::ffi::c_int,
    ) {
        return;
    }
    (*snmp_object).max_oids = 0 as ::core::ffi::c_int;
    (*snmp_object).valueretrieval = snmp_globals.valueretrieval;
    (*snmp_object).enum_print = netsnmp_ds_get_boolean(
        NETSNMP_DS_LIBRARY_ID,
        NETSNMP_DS_LIB_PRINT_NUMERIC_ENUM,
    );
    (*snmp_object).oid_output_format = netsnmp_ds_get_int(
        NETSNMP_DS_LIBRARY_ID,
        NETSNMP_DS_LIB_OID_OUTPUT_FORMAT,
    );
    (*snmp_object).quick_print = netsnmp_ds_get_boolean(
        NETSNMP_DS_LIBRARY_ID,
        NETSNMP_DS_LIB_QUICK_PRINT,
    );
    (*snmp_object).oid_increasing_check = true_0;
    (*snmp_object).exceptions_enabled = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut snmp_object: *mut php_snmp_object = ::core::ptr::null_mut::<
        php_snmp_object,
    >();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    snmp_object = php_snmp_fetch_object((*object).value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    snmp_session_free(&raw mut (*snmp_object).session);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_get(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GET, -(1 as ::core::ffi::c_int));
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_getnext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_GETNEXT, -(1 as ::core::ffi::c_int));
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_walk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_WALK, -(1 as ::core::ffi::c_int));
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_snmp(execute_data, return_value, SNMP_CMD_SET, -(1 as ::core::ffi::c_int));
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_setSecurity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut snmp_object: *mut php_snmp_object = ::core::ptr::null_mut::<
        php_snmp_object,
    >();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut a1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a3: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a4: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a5: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a6: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut a7: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    snmp_object = php_snmp_fetch_object((*object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*snmp_object).session.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Invalid or uninitialized SNMP object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|SSSSSS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut a1,
        &raw mut a2,
        &raw mut a3,
        &raw mut a4,
        &raw mut a5,
        &raw mut a6,
        &raw mut a7,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !snmp_session_set_security(
        (*snmp_object).session,
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        2 as uint32_t,
    ) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_getErrno(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut snmp_object: *mut php_snmp_object = ::core::ptr::null_mut::<
        php_snmp_object,
    >();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    snmp_object = php_snmp_fetch_object((*object).value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*snmp_object).snmp_errno as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SNMP_getError(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut snmp_object: *mut php_snmp_object = ::core::ptr::null_mut::<
        php_snmp_object,
    >();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    snmp_object = php_snmp_fetch_object((*object).value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut _s: *const ::core::ffi::c_char = &raw mut (*snmp_object).snmp_errstr
        as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_snmp_add_property(
    mut h: *mut HashTable,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut read_func: php_snmp_read_t,
    mut write_func: php_snmp_write_t,
) {
    let mut p: php_snmp_prop_handler = _ptp_snmp_prop_handler {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        name_length: 0,
        read_func: None,
        write_func: None,
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    p.name = name as *mut ::core::ffi::c_char;
    p.name_length = name_length;
    p.read_func = if read_func.is_some() { read_func } else { None };
    p.write_func = if write_func.is_some() { write_func } else { None };
    str = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(name, name_length, 1 as ::core::ffi::c_int != 0) as *mut zend_string;
    zend_hash_add_mem(
        h,
        str as *mut zend_string,
        &raw mut p as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<php_snmp_prop_handler>() as size_t,
    );
    zend_string_release_ex(str as *mut zend_string, 1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn php_snmp_read_property(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
    mut rv: *mut zval,
) -> *mut zval {
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut obj: *mut php_snmp_object = ::core::ptr::null_mut::<php_snmp_object>();
    let mut hnd: *mut php_snmp_prop_handler = ::core::ptr::null_mut::<
        php_snmp_prop_handler,
    >();
    let mut ret: ::core::ffi::c_int = 0;
    obj = php_snmp_fetch_object(object);
    hnd = zend_hash_find_ptr(&raw mut php_snmp_properties, name as *mut zend_string)
        as *mut php_snmp_prop_handler;
    if php_zend_type_core::ptr_is_present(hnd.is_null()) && (*hnd).read_func.is_some() {
        ret = (*hnd).read_func.expect("non-null function pointer")(obj, rv);
        if ret == SUCCESS as ::core::ffi::c_int {
            retval = rv;
        } else {
            retval = &raw mut executor_globals.uninitialized_zval;
        }
    } else {
        retval = zend_std_read_property(
            object,
            name,
            type_0,
            cache_slot,
            rv as *mut zval,
        ) as *mut zval;
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn php_snmp_write_property(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut obj: *mut php_snmp_object = php_snmp_fetch_object(object);
    let mut hnd: *mut php_snmp_prop_handler = zend_hash_find_ptr(
        &raw mut php_snmp_properties,
        name as *mut zend_string,
    ) as *mut php_snmp_prop_handler;
    if php_zend_type_core::ptr_is_present(hnd.is_null()) {
        if (*hnd).write_func.is_none() {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot write read-only property %s::$%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
            );
            return &raw mut executor_globals.error_zval;
        }
        let mut prop: *mut zend_property_info = zend_get_property_info(
            (*object).ce,
            name,
            true_0,
        ) as *mut zend_property_info;
        if php_zend_type_core::ptr_is_present(prop.is_null())
            && (*prop).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
        {
            let mut tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut _z1: *mut zval = &raw mut tmp;
            let mut _z2: *const zval = value;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            if !zend_verify_property_type(
                prop,
                &raw mut tmp,
                php_zend_type_core::flags_any_set((*(*executor_globals.current_execute_data).func).common.fn_flags, ZEND_ACC_STRICT_TYPES as uint32_t),
            ) {
                zval_ptr_dtor(&raw mut tmp);
                return &raw mut executor_globals.error_zval;
            }
            (*hnd).write_func.expect("non-null function pointer")(obj, &raw mut tmp);
            zval_ptr_dtor(&raw mut tmp);
        } else {
            (*hnd).write_func.expect("non-null function pointer")(obj, value);
        }
        return value;
    }
    return zend_std_write_property(object, name, value as *mut zval, cache_slot)
        as *mut zval;
}
unsafe extern "C" fn php_snmp_has_property(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut has_set_exists: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut hnd: *mut php_snmp_prop_handler = ::core::ptr::null_mut::<
        php_snmp_prop_handler,
    >();
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    hnd = zend_hash_find_ptr(&raw mut php_snmp_properties, name as *mut zend_string)
        as *mut php_snmp_prop_handler;
    if php_zend_type_core::ptr_is_present(hnd.is_null()) {
        match has_set_exists {
            ZEND_PROPERTY_EXISTS => {
                ret = 1 as ::core::ffi::c_int;
            }
            ZEND_PROPERTY_ISSET => {
                let mut value: *mut zval = php_snmp_read_property(
                    object,
                    name,
                    BP_VAR_IS,
                    cache_slot,
                    &raw mut rv,
                );
                if value != &raw mut executor_globals.uninitialized_zval {
                    ret = if zval_get_type(value) as ::core::ffi::c_int != IS_NULL {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    };
                    zval_ptr_dtor(value as *mut zval);
                }
            }
            _ => {
                let mut value_0: *mut zval = php_snmp_read_property(
                    object,
                    name,
                    BP_VAR_IS,
                    cache_slot,
                    &raw mut rv,
                );
                if value_0 != &raw mut executor_globals.uninitialized_zval {
                    convert_to_boolean(value_0 as *mut zval);
                    ret = if zval_get_type(value_0) as ::core::ffi::c_int == IS_TRUE {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    };
                }
            }
        }
    } else {
        ret = zend_std_has_property(object, name, has_set_exists, cache_slot);
    }
    return ret;
}
unsafe extern "C" fn php_snmp_get_gc(
    mut object: *mut zend_object,
    mut gc_data: *mut *mut zval,
    mut gc_data_count: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    *gc_data = ::core::ptr::null_mut::<zval>();
    *gc_data_count = 0 as ::core::ffi::c_int;
    return zend_std_get_properties(object);
}
unsafe extern "C" fn php_snmp_get_properties(
    mut object: *mut zend_object,
) -> *mut HashTable {
    let mut obj: *mut php_snmp_object = ::core::ptr::null_mut::<php_snmp_object>();
    let mut hnd: *mut php_snmp_prop_handler = ::core::ptr::null_mut::<
        php_snmp_prop_handler,
    >();
    let mut props: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    obj = php_snmp_fetch_object(object);
    props = zend_std_get_properties(object);
    let mut __ht: *const HashTable = &raw mut php_snmp_properties;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            key = (*_p).key as *mut zend_string;
            hnd = (*_z).value.ptr as *mut php_snmp_prop_handler;
            if (*hnd).read_func.is_none()
                || (*hnd).read_func.expect("non-null function pointer")(obj, &raw mut rv)
                    != SUCCESS as ::core::ffi::c_int
            {
                rv.u1.type_info = IS_NULL as uint32_t;
            }
            zend_hash_update(props, key as *mut zend_string, &raw mut rv);
        }
        _p = _p.offset(1);
    }
    return (*obj).zo.properties;
}
unsafe extern "C" fn php_snmp_get_property_ptr_ptr(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut hnd: *mut php_snmp_prop_handler = zend_hash_find_ptr(
        &raw mut php_snmp_properties,
        name as *mut zend_string,
    ) as *mut php_snmp_prop_handler;
    if php_zend_type_core::ptr_is_absent(hnd.is_null()) {
        return zend_std_get_property_ptr_ptr(object, name, type_0, cache_slot)
            as *mut zval;
    }
    if php_zend_type_core::ptr_is_present(cache_slot.is_null()) {
        let ref mut fresh6 = *cache_slot.offset(2 as ::core::ffi::c_int as isize);
        *fresh6 = NULL_1;
        let ref mut fresh7 = *cache_slot.offset(1 as ::core::ffi::c_int as isize);
        *fresh7 = *fresh6;
        let ref mut fresh8 = *cache_slot.offset(0 as ::core::ffi::c_int as isize);
        *fresh8 = *fresh7;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn php_snmp_read_info(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = retval;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if php_zend_type_core::ptr_is_absent((*snmp_object).session.is_null()) {
        return SUCCESS as ::core::ffi::c_int;
    }
    let mut __z_0: *mut zval = &raw mut val;
    let mut __s: *mut zend_string = zend_string_init(
        (*(*snmp_object).session).peername,
        strlen((*(*snmp_object).session).peername),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    add_assoc_zval(
        retval,
        b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut val,
    );
    let mut __z_1: *mut zval = &raw mut val;
    (*__z_1).value.lval = (*(*snmp_object).session).timeout as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    add_assoc_zval(
        retval,
        b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut val,
    );
    let mut __z_2: *mut zval = &raw mut val;
    (*__z_2).value.lval = (*(*snmp_object).session).retries as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    add_assoc_zval(
        retval,
        b"retries\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut val,
    );
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_read_max_oids(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    if (*snmp_object).max_oids > 0 as ::core::ffi::c_int {
        let mut __z: *mut zval = retval;
        (*__z).value.lval = (*snmp_object).max_oids as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_read_oid_increasing_check(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*snmp_object).oid_increasing_check) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_read_quick_print(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*snmp_object).quick_print) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_read_enum_print(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*snmp_object).enum_print) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_read_valueretrieval(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    let mut __z: *mut zval = retval;
    (*__z).value.lval = (*snmp_object).valueretrieval as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_read_oid_output_format(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    let mut __z: *mut zval = retval;
    (*__z).value.lval = (*snmp_object).oid_output_format as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_read_exceptions_enabled(
    mut snmp_object: *mut php_snmp_object,
    mut retval: *mut zval,
) -> ::core::ffi::c_int {
    let mut __z: *mut zval = retval;
    (*__z).value.lval = (*snmp_object).exceptions_enabled as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_write_max_oids(
    mut snmp_object: *mut php_snmp_object,
    mut newval: *mut zval,
) -> ::core::ffi::c_int {
    let mut lval: zend_long = 0;
    if zval_get_type(newval) as ::core::ffi::c_int == IS_NULL {
        (*snmp_object).max_oids = 0 as ::core::ffi::c_int;
        return SUCCESS as ::core::ffi::c_int;
    }
    lval = zval_get_long(newval);
    if php_zend_type_core::value_is_nonpositive(lval) {
        zend_value_error(
            b"SNMP::$max_oids must be greater than 0 or null\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    (*snmp_object).max_oids = lval as ::core::ffi::c_int;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_write_valueretrieval(
    mut snmp_object: *mut php_snmp_object,
    mut newval: *mut zval,
) -> ::core::ffi::c_int {
    let mut lval: zend_long = zval_get_long(newval);
    if php_zend_type_core::value_is_nonnegative(lval)
        && lval
            <= (SNMP_VALUE_LIBRARY | SNMP_VALUE_PLAIN | SNMP_VALUE_OBJECT) as zend_long
    {
        (*snmp_object).valueretrieval = lval as ::core::ffi::c_int;
    } else {
        zend_value_error(
            b"SNMP retrieval method must be a bitmask of SNMP_VALUE_LIBRARY, SNMP_VALUE_PLAIN, and SNMP_VALUE_OBJECT\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_write_quick_print(
    mut snmp_object: *mut php_snmp_object,
    mut newval: *mut zval,
) -> ::core::ffi::c_int {
    let mut ztmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut ztmp;
    let mut _z2: *const zval = newval;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    convert_to_boolean(&raw mut ztmp);
    newval = &raw mut ztmp;
    (*snmp_object).quick_print = if zval_get_type(newval) as ::core::ffi::c_int
        == IS_TRUE
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_write_enum_print(
    mut snmp_object: *mut php_snmp_object,
    mut newval: *mut zval,
) -> ::core::ffi::c_int {
    let mut ztmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut ztmp;
    let mut _z2: *const zval = newval;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    convert_to_boolean(&raw mut ztmp);
    newval = &raw mut ztmp;
    (*snmp_object).enum_print = if zval_get_type(newval) as ::core::ffi::c_int == IS_TRUE
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_write_oid_increasing_check(
    mut snmp_object: *mut php_snmp_object,
    mut newval: *mut zval,
) -> ::core::ffi::c_int {
    let mut ztmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut ztmp;
    let mut _z2: *const zval = newval;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    convert_to_boolean(&raw mut ztmp);
    newval = &raw mut ztmp;
    (*snmp_object).oid_increasing_check = if zval_get_type(newval) as ::core::ffi::c_int
        == IS_TRUE
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_snmp_write_oid_output_format(
    mut snmp_object: *mut php_snmp_object,
    mut newval: *mut zval,
) -> ::core::ffi::c_int {
    let mut lval: zend_long = zval_get_long(newval);
    match lval {
        1 | 2 | 3 | 4 | 5 | 6 => {
            (*snmp_object).oid_output_format = lval as ::core::ffi::c_int;
            return SUCCESS as ::core::ffi::c_int;
        }
        _ => {
            zend_value_error(
                b"SNMP output print format must be an SNMP_OID_OUTPUT_* constant\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn php_snmp_write_exceptions_enabled(
    mut snmp_object: *mut php_snmp_object,
    mut newval: *mut zval,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    (*snmp_object).exceptions_enabled = zval_get_long(newval) as ::core::ffi::c_int;
    return ret;
}
unsafe extern "C" fn free_php_snmp_properties(mut el: *mut zval) {
    if 1 as ::core::ffi::c_int != 0 {
        free((*el).value.ptr);
    } else {
        _efree((*el).value.ptr);
    };
}
#[no_mangle]
pub static mut php_snmp_property_entries: [php_snmp_prop_handler; 9] = [_ptp_snmp_prop_handler {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_length: 0,
    read_func: None,
    write_func: None,
}; 9];
#[no_mangle]
pub unsafe extern "C" fn zm_startup_snmp(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut logh: *mut netsnmp_log_handler = ::core::ptr::null_mut::<
        netsnmp_log_handler,
    >();
    init_snmp(b"snmpapp\0" as *const u8 as *const ::core::ffi::c_char);
    zend_reset_lc_ctype_locale();
    netsnmp_ds_set_boolean(
        NETSNMP_DS_LIBRARY_ID,
        NETSNMP_DS_LIB_DONT_PERSIST_STATE,
        1 as ::core::ffi::c_int,
    );
    shutdown_snmp_logging();
    logh = netsnmp_register_loghandler(NETSNMP_LOGHANDLER_NONE, LOG_ERR);
    if php_zend_type_core::ptr_is_present(logh.is_null()) {
        (*logh).pri_max = LOG_ERR;
    }
    memcpy(
        &raw mut php_snmp_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    php_snmp_object_handlers.read_property = Some(
        php_snmp_read_property
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
                *mut zval,
            ) -> *mut zval,
    ) as zend_object_read_property_t;
    php_snmp_object_handlers.write_property = Some(
        php_snmp_write_property
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut zval,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_write_property_t;
    php_snmp_object_handlers.get_property_ptr_ptr = Some(
        php_snmp_get_property_ptr_ptr
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_get_property_ptr_ptr_t;
    php_snmp_object_handlers.has_property = Some(
        php_snmp_has_property
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
    ) as zend_object_has_property_t;
    php_snmp_object_handlers.get_properties = Some(
        php_snmp_get_properties
            as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
    ) as zend_object_get_properties_t;
    php_snmp_object_handlers.get_gc = Some(
        php_snmp_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    php_snmp_ce = register_class_SNMP();
    (*php_snmp_ce).c2rust_unnamed_0.create_object = Some(
        php_snmp_object_new
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*php_snmp_ce).default_object_handlers = &raw mut php_snmp_object_handlers;
    php_snmp_object_handlers.offset = 296 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    php_snmp_object_handlers.clone_obj = None;
    php_snmp_object_handlers.free_obj = Some(
        php_snmp_object_free_storage as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    _zend_hash_init(
        &raw mut php_snmp_properties,
        0 as uint32_t,
        Some(free_php_snmp_properties as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while !php_snmp_property_entries[i as usize].name.is_null() {
        php_snmp_add_property(
            &raw mut php_snmp_properties,
            php_snmp_property_entries[i as usize].name,
            php_snmp_property_entries[i as usize].name_length,
            php_snmp_property_entries[i as usize].read_func,
            php_snmp_property_entries[i as usize].write_func,
        );
        i += 1;
    }
    php_snmp_exception_ce = register_class_SNMPException(spl_ce_RuntimeException);
    register_snmp_symbols(module_number);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_snmp(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    snmp_shutdown(b"snmpapp\0" as *const u8 as *const ::core::ffi::c_char);
    zend_hash_destroy(&raw mut php_snmp_properties);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_snmp(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"NET-SNMP Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"NET-SNMP Version\0" as *const u8 as *const ::core::ffi::c_char,
        netsnmp_get_version(),
    );
    php_info_print_table_end();
}
static mut snmp_module_deps: [zend_module_dep; 2] = [
    _zend_module_dep {
        name: b"spl\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_uchar,
    },
];
#[no_mangle]
pub static mut snmp_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const snmp_module_deps as *const _zend_module_dep,
        name: b"snmp\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_snmp
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_snmp
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_snmp as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_SNMP_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_snmp_globals>() as size_t,
        globals_ptr: &raw const snmp_globals as *mut zend_snmp_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_snmp_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_snmp
                    as unsafe extern "C" fn(*mut zend_snmp_globals) -> (),
            ),
        ),
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_1,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
pub const USM_AUTH_KU_LEN: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const USM_PRIV_KU_LEN: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const MAX_OID_LEN: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const MAX_NAME_LEN: ::core::ffi::c_int = MAX_OID_LEN;
pub const ASN_INTEGER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ASN_BIT_STR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ASN_OCTET_STR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ASN_NULL: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ASN_OBJECT_ID: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ASN_APPLICATION: ::core::ffi::c_uint = 0x40 as ::core::ffi::c_uint;
pub const ASN_CONTEXT: ::core::ffi::c_uint = 0x80 as ::core::ffi::c_uint;
pub const ASN_PRIMITIVE: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
pub const ASN_CONSTRUCTOR: ::core::ffi::c_uint = 0x20 as ::core::ffi::c_uint;
pub const ASN_OPAQUE_TAG2: ::core::ffi::c_uint = 0x30 as ::core::ffi::c_uint;
pub const ASN_APP_FLOAT: ::core::ffi::c_uint = ASN_APPLICATION
    | 8 as ::core::ffi::c_uint;
pub const ASN_APP_DOUBLE: ::core::ffi::c_uint = ASN_APPLICATION
    | 9 as ::core::ffi::c_uint;
pub const ASN_APP_I64: ::core::ffi::c_uint = ASN_APPLICATION | 10 as ::core::ffi::c_uint;
pub const ASN_APP_U64: ::core::ffi::c_uint = ASN_APPLICATION | 11 as ::core::ffi::c_uint;
pub const ASN_OPAQUE_FLOAT: ::core::ffi::c_int = 120 as ::core::ffi::c_int;
pub const ASN_OPAQUE_DOUBLE: ::core::ffi::c_int = 121 as ::core::ffi::c_int;
pub const ASN_OPAQUE_I64: ::core::ffi::c_int = 122 as ::core::ffi::c_int;
pub const ASN_OPAQUE_U64: ::core::ffi::c_int = 123 as ::core::ffi::c_int;
pub const NETSNMP_LOGHANDLER_NONE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SNMP_DEFAULT_RETRIES: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SNMP_DEFAULT_TIMEOUT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SNMP_DEFAULT_VERSION: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const NETSNMP_OID_OUTPUT_SUFFIX: zend_long = 1 as zend_long;
pub const NETSNMP_OID_OUTPUT_MODULE: zend_long = 2 as zend_long;
pub const NETSNMP_OID_OUTPUT_FULL: zend_long = 3 as zend_long;
pub const NETSNMP_OID_OUTPUT_NUMERIC: zend_long = 4 as zend_long;
pub const NETSNMP_OID_OUTPUT_UCD: zend_long = 5 as zend_long;
pub const NETSNMP_OID_OUTPUT_NONE: zend_long = 6 as zend_long;
pub const ASN_IPADDRESS: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const ASN_COUNTER: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const ASN_GAUGE: ::core::ffi::c_int = 66 as ::core::ffi::c_int;
pub const ASN_TIMETICKS: ::core::ffi::c_int = 67 as ::core::ffi::c_int;
pub const ASN_OPAQUE: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const ASN_COUNTER64: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ASN_UINTEGER: ::core::ffi::c_int = 71 as ::core::ffi::c_int;
pub const SNMP_PORT: ::core::ffi::c_int = 161 as ::core::ffi::c_int;
pub const SNMP_VERSION_1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SNMP_VERSION_2c: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SNMP_VERSION_3: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SNMP_MSG_GET: ::core::ffi::c_uint = ASN_CONTEXT | ASN_CONSTRUCTOR
    | 0 as ::core::ffi::c_uint;
pub const SNMP_MSG_GETNEXT: ::core::ffi::c_uint = ASN_CONTEXT | ASN_CONSTRUCTOR
    | 0x1 as ::core::ffi::c_uint;
pub const SNMP_MSG_SET: ::core::ffi::c_uint = ASN_CONTEXT | ASN_CONSTRUCTOR
    | 0x3 as ::core::ffi::c_uint;
pub const SNMP_MSG_GETBULK: ::core::ffi::c_uint = ASN_CONTEXT | ASN_CONSTRUCTOR
    | 0x5 as ::core::ffi::c_uint;
pub const SNMP_NOSUCHOBJECT: ::core::ffi::c_uint = ASN_CONTEXT | ASN_PRIMITIVE
    | 0 as ::core::ffi::c_uint;
pub const SNMP_NOSUCHINSTANCE: ::core::ffi::c_uint = ASN_CONTEXT | ASN_PRIMITIVE
    | 0x1 as ::core::ffi::c_uint;
pub const SNMP_ENDOFMIBVIEW: ::core::ffi::c_uint = ASN_CONTEXT | ASN_PRIMITIVE
    | 0x2 as ::core::ffi::c_uint;
pub const SNMP_ERR_NOERROR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SNMP_ERR_TOOBIG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SNMP_ERR_NOSUCHNAME: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SNMP_SEC_LEVEL_NOAUTH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SNMP_SEC_LEVEL_AUTHNOPRIV: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SNMP_SEC_LEVEL_AUTHPRIV: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const STAT_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STAT_TIMEOUT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const NETSNMP_DS_LIBRARY_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NETSNMP_DS_LIB_PRINT_NUMERIC_ENUM: ::core::ffi::c_int = 8
    as ::core::ffi::c_int;
pub const NETSNMP_DS_LIB_QUICK_PRINT: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const NETSNMP_DS_LIB_DONT_PERSIST_STATE: ::core::ffi::c_int = 32
    as ::core::ffi::c_int;
pub const NETSNMP_DS_LIB_OID_OUTPUT_FORMAT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const USM_AUTH_PROTO_MD5_LEN: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const USM_AUTH_PROTO_SHA_LEN: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const USM_PRIV_PROTO_DES_LEN: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const USM_PRIV_PROTO_AES_LEN: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PHP_SNMP_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
#[inline]
unsafe extern "C" fn php_snmp_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_snmp_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(296 as ::core::ffi::c_ulong as isize)) as *mut php_snmp_object;
}
pub const SNMP_VALUE_LIBRARY: ::core::ffi::c_int = (0 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const SNMP_VALUE_PLAIN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const SNMP_VALUE_OBJECT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const PHP_SNMP_ERRNO_NOERROR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_SNMP_ERRNO_GENERIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const PHP_SNMP_ERRNO_TIMEOUT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const PHP_SNMP_ERRNO_ERROR_IN_REPLY: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const PHP_SNMP_ERRNO_OID_NOT_INCREASING: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const PHP_SNMP_ERRNO_OID_PARSING_ERROR: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const PHP_SNMP_ERRNO_MULTIPLE_SET_QUERIES: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
static mut arginfo_snmpget: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_snmpwalk: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_snmpset: [zend_internal_arg_info; 8] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
static mut arginfo_snmp_get_quick_print: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_snmp_set_quick_print: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_snmp_set_oid_output_format: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_snmp3_get: [zend_internal_arg_info; 11] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 11];
static mut arginfo_snmp3_walk: [zend_internal_arg_info; 11] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 11];
static mut arginfo_snmp3_set: [zend_internal_arg_info; 13] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 13];
static mut arginfo_snmp_set_valueretrieval: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_snmp_get_valueretrieval: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_snmp_read_mib: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SNMP___construct: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_class_SNMP_close: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SNMP_setSecurity: [zend_internal_arg_info; 8] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
static mut arginfo_class_SNMP_get: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_SNMP_getnext: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SNMP_walk: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_SNMP_set: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_SNMP_getErrno: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SNMP_getError: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
pub static mut ext_functions: [zend_function_entry; 25] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 25];
static mut class_SNMP_methods: [zend_function_entry; 10] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 10];
unsafe extern "C" fn register_snmp_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"SNMP_OID_OUTPUT_SUFFIX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OID_OUTPUT_MODULE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OID_OUTPUT_FULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OID_OUTPUT_NUMERIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OID_OUTPUT_UCD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OID_OUTPUT_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_VALUE_LIBRARY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((0 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_VALUE_PLAIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_VALUE_OBJECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_BIT_STR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OCTET_STR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OPAQUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        (0x40 as ::core::ffi::c_uint | 4 as ::core::ffi::c_uint) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_NULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_OBJECT_ID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_IPADDRESS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        (0x40 as ::core::ffi::c_uint | 0 as ::core::ffi::c_uint) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_COUNTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        (0x40 as ::core::ffi::c_uint | 2 as ::core::ffi::c_uint) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_UNSIGNED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        (0x40 as ::core::ffi::c_uint | 2 as ::core::ffi::c_uint) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_TIMETICKS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        (0x40 as ::core::ffi::c_uint | 3 as ::core::ffi::c_uint) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_UINTEGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        (0x40 as ::core::ffi::c_uint | 7 as ::core::ffi::c_uint) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_INTEGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SNMP_COUNTER64\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        (0x40 as ::core::ffi::c_uint | 6 as ::core::ffi::c_uint) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
unsafe extern "C" fn register_class_SNMP() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SNMP\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SNMP\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SNMP_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    let mut const_VERSION_1_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_VERSION_1_value;
    (*__z).value.lval = 0 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_VERSION_1_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"VERSION_1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_VERSION_1_name,
        &raw mut const_VERSION_1_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_VERSION_1_name as *mut zend_string);
    let mut const_VERSION_2c_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_VERSION_2c_value;
    (*__z_0).value.lval = 1 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_VERSION_2c_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"VERSION_2c\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_VERSION_2c_name,
        &raw mut const_VERSION_2c_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_VERSION_2c_name as *mut zend_string);
    let mut const_VERSION_2C_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_VERSION_2C_value;
    (*__z_1).value.lval = 1 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_VERSION_2C_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"VERSION_2C\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_VERSION_2C_name,
        &raw mut const_VERSION_2C_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_VERSION_2C_name as *mut zend_string);
    let mut const_VERSION_3_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut const_VERSION_3_value;
    (*__z_2).value.lval = 3 as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut const_VERSION_3_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"VERSION_3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_VERSION_3_name,
        &raw mut const_VERSION_3_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_VERSION_3_name as *mut zend_string);
    let mut const_ERRNO_NOERROR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut const_ERRNO_NOERROR_value;
    (*__z_3).value.lval = 0 as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_NOERROR_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_NOERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_NOERROR_name,
        &raw mut const_ERRNO_NOERROR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_NOERROR_name as *mut zend_string);
    let mut const_ERRNO_ANY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_4: *mut zval = &raw mut const_ERRNO_ANY_value;
    (*__z_4).value.lval = ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int | 0 as ::core::ffi::c_int)
        as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_ANY_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_ANY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_ANY_name,
        &raw mut const_ERRNO_ANY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_ANY_name as *mut zend_string);
    let mut const_ERRNO_GENERIC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_5: *mut zval = &raw mut const_ERRNO_GENERIC_value;
    (*__z_5).value.lval = ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
        as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_GENERIC_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_GENERIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_GENERIC_name,
        &raw mut const_ERRNO_GENERIC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_GENERIC_name as *mut zend_string);
    let mut const_ERRNO_TIMEOUT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_6: *mut zval = &raw mut const_ERRNO_TIMEOUT_value;
    (*__z_6).value.lval = ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
        as zend_long;
    (*__z_6).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_TIMEOUT_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_TIMEOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_TIMEOUT_name,
        &raw mut const_ERRNO_TIMEOUT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_TIMEOUT_name as *mut zend_string);
    let mut const_ERRNO_ERROR_IN_REPLY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_7: *mut zval = &raw mut const_ERRNO_ERROR_IN_REPLY_value;
    (*__z_7).value.lval = ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
        as zend_long;
    (*__z_7).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_ERROR_IN_REPLY_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_ERROR_IN_REPLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_ERROR_IN_REPLY_name,
        &raw mut const_ERRNO_ERROR_IN_REPLY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_ERROR_IN_REPLY_name as *mut zend_string);
    let mut const_ERRNO_OID_NOT_INCREASING_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_8: *mut zval = &raw mut const_ERRNO_OID_NOT_INCREASING_value;
    (*__z_8).value.lval = ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as zend_long;
    (*__z_8).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_OID_NOT_INCREASING_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_OID_NOT_INCREASING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_OID_NOT_INCREASING_name,
        &raw mut const_ERRNO_OID_NOT_INCREASING_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_OID_NOT_INCREASING_name as *mut zend_string);
    let mut const_ERRNO_OID_PARSING_ERROR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_9: *mut zval = &raw mut const_ERRNO_OID_PARSING_ERROR_value;
    (*__z_9).value.lval = ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
        as zend_long;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_OID_PARSING_ERROR_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_OID_PARSING_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_OID_PARSING_ERROR_name,
        &raw mut const_ERRNO_OID_PARSING_ERROR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_OID_PARSING_ERROR_name as *mut zend_string);
    let mut const_ERRNO_MULTIPLE_SET_QUERIES_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_10: *mut zval = &raw mut const_ERRNO_MULTIPLE_SET_QUERIES_value;
    (*__z_10).value.lval = ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
        as zend_long;
    (*__z_10).u1.type_info = IS_LONG as uint32_t;
    let mut const_ERRNO_MULTIPLE_SET_QUERIES_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ERRNO_MULTIPLE_SET_QUERIES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ERRNO_MULTIPLE_SET_QUERIES_name,
        &raw mut const_ERRNO_MULTIPLE_SET_QUERIES_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ERRNO_MULTIPLE_SET_QUERIES_name as *mut zend_string);
    let mut property_info_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_info_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_info_name: *mut zend_string = zend_string_init(
        b"info\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_info_name,
        &raw mut property_info_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_info_name as *mut zend_string);
    let mut property_max_oids_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_max_oids_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_max_oids_name: *mut zend_string = zend_string_init(
        b"max_oids\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_max_oids_name,
        &raw mut property_max_oids_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_max_oids_name as *mut zend_string);
    let mut property_valueretrieval_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_valueretrieval_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_valueretrieval_name: *mut zend_string = zend_string_init(
        b"valueretrieval\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_valueretrieval_name,
        &raw mut property_valueretrieval_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_valueretrieval_name as *mut zend_string);
    let mut property_quick_print_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_quick_print_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_quick_print_name: *mut zend_string = zend_string_init(
        b"quick_print\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_quick_print_name,
        &raw mut property_quick_print_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_quick_print_name as *mut zend_string);
    let mut property_enum_print_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_enum_print_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_enum_print_name: *mut zend_string = zend_string_init(
        b"enum_print\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_enum_print_name,
        &raw mut property_enum_print_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_enum_print_name as *mut zend_string);
    let mut property_oid_output_format_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_oid_output_format_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_oid_output_format_name: *mut zend_string = zend_string_init(
        b"oid_output_format\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_oid_output_format_name,
        &raw mut property_oid_output_format_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_oid_output_format_name as *mut zend_string);
    let mut property_oid_increasing_check_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_oid_increasing_check_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_oid_increasing_check_name: *mut zend_string = zend_string_init(
        b"oid_increasing_check\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_oid_increasing_check_name,
        &raw mut property_oid_increasing_check_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_oid_increasing_check_name as *mut zend_string);
    let mut property_exceptions_enabled_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_exceptions_enabled_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_exceptions_enabled_name: *mut zend_string = zend_string_init(
        b"exceptions_enabled\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_exceptions_enabled_name,
        &raw mut property_exceptions_enabled_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_exceptions_enabled_name as *mut zend_string);
    return class_entry;
}
unsafe extern "C" fn register_class_SNMPException(
    mut class_entry_RuntimeException: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SNMPException\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SNMPException\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_RuntimeException,
        0 as uint32_t,
    );
    return class_entry;
}
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const USHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__ * 2 as ::core::ffi::c_int
    + 1 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const __LONG_MAX__: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    php_snmp_property_entries = [
        _ptp_snmp_prop_handler {
            name: b"info\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_info
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: None,
        },
        _ptp_snmp_prop_handler {
            name: b"max_oids\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_max_oids
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: Some(
                php_snmp_write_max_oids
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
        },
        _ptp_snmp_prop_handler {
            name: b"valueretrieval\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_valueretrieval
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: Some(
                php_snmp_write_valueretrieval
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
        },
        _ptp_snmp_prop_handler {
            name: b"quick_print\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_quick_print
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: Some(
                php_snmp_write_quick_print
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
        },
        _ptp_snmp_prop_handler {
            name: b"enum_print\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_enum_print
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: Some(
                php_snmp_write_enum_print
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
        },
        _ptp_snmp_prop_handler {
            name: b"oid_output_format\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_oid_output_format
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: Some(
                php_snmp_write_oid_output_format
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
        },
        _ptp_snmp_prop_handler {
            name: b"oid_increasing_check\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_oid_increasing_check
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: Some(
                php_snmp_write_oid_increasing_check
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
        },
        _ptp_snmp_prop_handler {
            name: b"exceptions_enabled\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                php_snmp_read_exceptions_enabled
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            write_func: Some(
                php_snmp_write_exceptions_enabled
                    as unsafe extern "C" fn(
                        *mut php_snmp_object,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
        },
        _ptp_snmp_prop_handler {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            read_func: None,
            write_func: None,
        },
    ];
    class_SNMP_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_close
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setSecurity\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_setSecurity
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_setSecurity
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_get
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_get
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getnext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_getnext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_getnext
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"walk\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_walk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_walk
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"set\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_set
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_set
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getErrno\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_getErrno
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_getErrno
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getError\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SNMP_getError
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SNMP_getError
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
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
    arginfo_class_SNMP_getError = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SNMP_getErrno = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SNMP_set = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"objectId\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
    ];
    arginfo_class_SNMP_walk = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"objectId\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"suffixAsKey\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"maxRepetitions\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"nonRepeaters\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SNMP_getnext = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"objectId\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
    ];
    arginfo_class_SNMP_get = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"objectId\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"preserveKeys\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
    arginfo_class_SNMP_setSecurity = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"securityLevel\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"authProtocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"authPassphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"privacyProtocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"privacyPassphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"contextName\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"contextEngineId\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SNMP_close = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SNMP___construct = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"version\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"community\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"retries\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"snmpget\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmpget
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpget as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmpgetnext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmpgetnext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpget as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmpwalk\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmpwalk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpwalk as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmprealwalk\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmprealwalk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpwalk as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmpwalkoid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmprealwalk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpwalk as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmpset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmpset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpset as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp_get_quick_print\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_get_quick_print
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_get_quick_print
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp_set_quick_print\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_set_quick_print
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_set_quick_print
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
            fname: b"snmp_set_enum_print\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_set_enum_print
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_set_quick_print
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
            fname: b"snmp_set_oid_output_format\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_set_oid_output_format
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_set_oid_output_format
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
            fname: b"snmp_set_oid_numeric_print\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_set_oid_output_format
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_set_oid_output_format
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
            fname: b"snmp2_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp2_get
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpget as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp2_getnext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp2_getnext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpget as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp2_walk\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp2_walk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpwalk as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp2_real_walk\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp2_real_walk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpwalk as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp2_set\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp2_set
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmpset as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp3_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp3_get
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp3_get as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 11]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp3_getnext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp3_getnext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp3_get as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 11]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp3_walk\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp3_walk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp3_walk as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 11]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp3_real_walk\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp3_real_walk
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp3_walk as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 11]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp3_set\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp3_set
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp3_set as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 13]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp_set_valueretrieval\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_set_valueretrieval
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_set_valueretrieval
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
            fname: b"snmp_get_valueretrieval\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_get_valueretrieval
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_get_valueretrieval
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"snmp_read_mib\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_snmp_read_mib
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_snmp_read_mib as *const _zend_internal_arg_info,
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
    arginfo_snmp_read_mib = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
    arginfo_snmp_get_valueretrieval = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
    arginfo_snmp_set_valueretrieval = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
    arginfo_snmp3_set = [
        _zend_internal_arg_info {
            name: 10 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"security_name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"security_level\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"auth_protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"auth_passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"privacy_protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"privacy_passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"object_id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"retries\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_snmp3_walk = [
        _zend_internal_arg_info {
            name: 8 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"security_name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"security_level\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"auth_protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"auth_passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"privacy_protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"privacy_passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"object_id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"retries\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_snmp3_get = [
        _zend_internal_arg_info {
            name: 8 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"security_name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"security_level\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"auth_protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"auth_passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"privacy_protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"privacy_passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"object_id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"retries\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_snmpset = [
        _zend_internal_arg_info {
            name: 5 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"community\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"object_id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"retries\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_snmpwalk = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            name: b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"community\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"object_id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"retries\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_snmpget = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"hostname\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"community\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
        _zend_internal_arg_info {
            name: b"object_id\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            name: b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"retries\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_snmp_set_oid_output_format = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"format\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
    arginfo_snmp_set_quick_print = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"enable\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_snmp_get_quick_print = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
