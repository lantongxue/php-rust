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
#[repr(C)]
pub struct UConverter {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlDict {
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn rename(
        __old: *const ::core::ffi::c_char,
        __new: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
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
    fn _safe_realloc(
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
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_move_forward_ex(
        ht: *const HashTable,
        pos: *mut HashPosition,
    ) -> zend_result;
    fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_str_tolower_dup(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_fetch_resource_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_get_current_user() -> *mut ::core::ffi::c_char;
    fn php_le_stream_context() -> ::core::ffi::c_int;
    fn php_stream_context_alloc() -> *mut php_stream_context;
    fn php_stream_context_get_option(
        context: *const php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn php_stream_context_set_option(
        context: *mut php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
        optionvalue: *mut zval,
    );
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn time(__timer: *mut time_t) -> time_t;
    fn make_digest(
        md5str: *mut ::core::ffi::c_char,
        digest: *const ::core::ffi::c_uchar,
    );
    fn PHP_MD5InitArgs(context: *mut PHP_MD5_CTX, args: *mut HashTable);
    fn PHP_MD5Update(
        ctx: *mut PHP_MD5_CTX,
        data: *const ::core::ffi::c_void,
        size: size_t,
    );
    fn PHP_MD5Final(result: *mut ::core::ffi::c_uchar, ctx: *mut PHP_MD5_CTX);
    static mut file_globals: php_file_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlSearchNs(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        nameSpace: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlGetLastError() -> xmlErrorPtr;
    static mut xmlFree: xmlFreeFunc;
    static mut soap_globals: zend_soap_globals;
    static mut soap_class_entry: *mut zend_class_entry;
    static mut php_soap_defEnc: HashTable;
    fn soap_xmlParseFile(filename: *const ::core::ffi::c_char) -> xmlDocPtr;
    fn node_is_equal_ex(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn get_attribute_ex(
        node: xmlAttrPtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> xmlAttrPtr;
    fn get_node_ex(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> xmlNodePtr;
    fn get_node_with_attribute_ex(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        name_ns: *const ::core::ffi::c_char,
        attribute: *const ::core::ffi::c_char,
        value: *const ::core::ffi::c_char,
        attr_ns: *const ::core::ffi::c_char,
    ) -> xmlNodePtr;
    fn parse_namespace(
        inval: *const xmlChar,
        value: *mut *const ::core::ffi::c_char,
        namespace: *mut *mut ::core::ffi::c_char,
    );
    fn sdl_guess_convert_xml(
        enc: encodeTypePtr,
        data: *mut zval,
        style: ::core::ffi::c_int,
        parent: xmlNodePtr,
    ) -> xmlNodePtr;
    fn sdl_guess_convert_zval(
        ret: *mut zval,
        enc: encodeTypePtr,
        data: xmlNodePtr,
    ) -> *mut zval;
    fn delete_encoder(zv: *mut zval);
    fn delete_encoder_persistent(zv: *mut zval);
    static mut defaultEncoding: [encode; 0];
    static mut numDefaultEncodings: ::core::ffi::c_int;
    fn load_schema(ctx: *mut sdlCtx, schema: xmlNodePtr) -> ::core::ffi::c_int;
    fn schema_pass2(ctx: *mut sdlCtx);
    fn schema_location_construct_uri(attribute: *const xmlAttr) -> *mut xmlChar;
    fn delete_model(zv: *mut zval);
    fn delete_model_persistent(zv: *mut zval);
    fn delete_type(zv: *mut zval);
    fn delete_type_persistent(zv: *mut zval);
    fn delete_extra_attribute(zv: *mut zval);
    fn delete_extra_attribute_persistent(zv: *mut zval);
    fn delete_attribute(zv: *mut zval);
    fn delete_attribute_persistent(zv: *mut zval);
    fn delete_restriction_var_char(zv: *mut zval);
    fn delete_restriction_var_char_persistent(zv: *mut zval);
    fn proxy_authentication(
        this_ptr: *mut zval,
        soap_headers: *mut smart_str,
    ) -> ::core::ffi::c_int;
    fn basic_authentication(
        this_ptr: *mut zval,
        soap_headers: *mut smart_str,
    ) -> ::core::ffi::c_int;
    fn http_context_headers(
        context: *mut php_stream_context,
        has_authorization: bool,
        has_proxy_authorization: bool,
        has_cookies: bool,
        soap_headers: *mut smart_str,
    );
    fn php_libxml_switch_context(context: *const zval, oldcontext: *mut zval);
    fn php_open_temporary_fd_ex(
        dir: *const ::core::ffi::c_char,
        pfx: *const ::core::ffi::c_char,
        opened_path_p: *mut *mut zend_string,
        flags: uint32_t,
    ) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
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
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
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
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_file_globals {
    pub pclose_ret: ::core::ffi::c_int,
    pub def_chunk_size: size_t,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: zend_long,
    pub user_agent: *mut ::core::ffi::c_char,
    pub from_address: *mut ::core::ffi::c_char,
    pub user_stream_current_filename: *const ::core::ffi::c_char,
    pub default_context: *mut php_stream_context,
    pub stream_wrappers: *mut HashTable,
    pub stream_filters: *mut HashTable,
    pub wrapper_errors: *mut HashTable,
    pub pclose_wait: ::core::ffi::c_int,
    pub tmp_host_info: hostent,
    pub tmp_host_buf: *mut ::core::ffi::c_char,
    pub tmp_host_buf_len: size_t,
}
pub type xmlChar = ::core::ffi::c_uchar;
pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
pub type xmlCharEncodingHandler = _xmlCharEncodingHandler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlCharEncodingHandler {
    pub name: *mut ::core::ffi::c_char,
    pub input: xmlCharEncodingInputFunc,
    pub output: xmlCharEncodingOutputFunc,
    pub iconv_in: iconv_t,
    pub iconv_out: iconv_t,
    pub uconv_in: *mut uconv_t,
    pub uconv_out: *mut uconv_t,
}
pub type uconv_t = _uconv_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _uconv_t {
    pub uconv: *mut UConverter,
    pub utf8: *mut UConverter,
    pub pivot_buf: [UChar; 1024],
    pub pivot_source: *mut UChar,
    pub pivot_target: *mut UChar,
}
pub type UChar = uint16_t;
pub type iconv_t = *mut ::core::ffi::c_void;
pub type xmlCharEncodingOutputFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
        *const ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlCharEncodingInputFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
        *const ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDoc {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *mut ::core::ffi::c_char,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub compression: ::core::ffi::c_int,
    pub standalone: ::core::ffi::c_int,
    pub intSubset: *mut _xmlDtd,
    pub extSubset: *mut _xmlDtd,
    pub oldNs: *mut _xmlNs,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub ids: *mut ::core::ffi::c_void,
    pub refs: *mut ::core::ffi::c_void,
    pub URL: *const xmlChar,
    pub charset: ::core::ffi::c_int,
    pub dict: *mut _xmlDict,
    pub psvi: *mut ::core::ffi::c_void,
    pub parseFlags: ::core::ffi::c_int,
    pub properties: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNs {
    pub next: *mut _xmlNs,
    pub type_0: xmlNsType,
    pub href: *const xmlChar,
    pub prefix: *const xmlChar,
    pub _private: *mut ::core::ffi::c_void,
    pub context: *mut _xmlDoc,
}
pub type xmlElementType = xmlNsType;
pub type xmlNsType = ::core::ffi::c_uint;
pub const XML_DOCB_DOCUMENT_NODE: xmlNsType = 21;
pub const XML_XINCLUDE_END: xmlNsType = 20;
pub const XML_XINCLUDE_START: xmlNsType = 19;
pub const XML_NAMESPACE_DECL: xmlNsType = 18;
pub const XML_ENTITY_DECL: xmlNsType = 17;
pub const XML_ATTRIBUTE_DECL: xmlNsType = 16;
pub const XML_ELEMENT_DECL: xmlNsType = 15;
pub const XML_DTD_NODE: xmlNsType = 14;
pub const XML_HTML_DOCUMENT_NODE: xmlNsType = 13;
pub const XML_NOTATION_NODE: xmlNsType = 12;
pub const XML_DOCUMENT_FRAG_NODE: xmlNsType = 11;
pub const XML_DOCUMENT_TYPE_NODE: xmlNsType = 10;
pub const XML_DOCUMENT_NODE: xmlNsType = 9;
pub const XML_COMMENT_NODE: xmlNsType = 8;
pub const XML_PI_NODE: xmlNsType = 7;
pub const XML_ENTITY_NODE: xmlNsType = 6;
pub const XML_ENTITY_REF_NODE: xmlNsType = 5;
pub const XML_CDATA_SECTION_NODE: xmlNsType = 4;
pub const XML_TEXT_NODE: xmlNsType = 3;
pub const XML_ATTRIBUTE_NODE: xmlNsType = 2;
pub const XML_ELEMENT_NODE: xmlNsType = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDtd {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDoc,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub notations: *mut ::core::ffi::c_void,
    pub elements: *mut ::core::ffi::c_void,
    pub attributes: *mut ::core::ffi::c_void,
    pub entities: *mut ::core::ffi::c_void,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub pentities: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNode {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub content: *mut xmlChar,
    pub properties: *mut _xmlAttr,
    pub nsDef: *mut xmlNs,
    pub psvi: *mut ::core::ffi::c_void,
    pub line: ::core::ffi::c_ushort,
    pub extra: ::core::ffi::c_ushort,
}
pub type xmlNs = _xmlNs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlAttr {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlAttr,
    pub prev: *mut _xmlAttr,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub atype: xmlAttributeType,
    pub psvi: *mut ::core::ffi::c_void,
}
pub type xmlAttributeType = ::core::ffi::c_uint;
pub const XML_ATTRIBUTE_NOTATION: xmlAttributeType = 10;
pub const XML_ATTRIBUTE_ENUMERATION: xmlAttributeType = 9;
pub const XML_ATTRIBUTE_NMTOKENS: xmlAttributeType = 8;
pub const XML_ATTRIBUTE_NMTOKEN: xmlAttributeType = 7;
pub const XML_ATTRIBUTE_ENTITIES: xmlAttributeType = 6;
pub const XML_ATTRIBUTE_ENTITY: xmlAttributeType = 5;
pub const XML_ATTRIBUTE_IDREFS: xmlAttributeType = 4;
pub const XML_ATTRIBUTE_IDREF: xmlAttributeType = 3;
pub const XML_ATTRIBUTE_ID: xmlAttributeType = 2;
pub const XML_ATTRIBUTE_CDATA: xmlAttributeType = 1;
pub type xmlError = _xmlError;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlError {
    pub domain: ::core::ffi::c_int,
    pub code: ::core::ffi::c_int,
    pub message: *mut ::core::ffi::c_char,
    pub level: xmlErrorLevel,
    pub file: *mut ::core::ffi::c_char,
    pub line: ::core::ffi::c_int,
    pub str1: *mut ::core::ffi::c_char,
    pub str2: *mut ::core::ffi::c_char,
    pub str3: *mut ::core::ffi::c_char,
    pub int1: ::core::ffi::c_int,
    pub int2: ::core::ffi::c_int,
    pub ctxt: *mut ::core::ffi::c_void,
    pub node: *mut ::core::ffi::c_void,
}
pub type xmlErrorLevel = ::core::ffi::c_uint;
pub const XML_ERR_FATAL: xmlErrorLevel = 3;
pub const XML_ERR_ERROR: xmlErrorLevel = 2;
pub const XML_ERR_WARNING: xmlErrorLevel = 1;
pub const XML_ERR_NONE: xmlErrorLevel = 0;
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlErrorPtr = *mut xmlError;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _encodeType {
    pub type_0: ::core::ffi::c_int,
    pub type_str: *mut ::core::ffi::c_char,
    pub ns: *mut ::core::ffi::c_char,
    pub clark_notation: *mut zend_string,
    pub sdl_type: sdlTypePtr,
    pub map: soapMappingPtr,
}
pub type soapMappingPtr = *mut _soapMapping;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _soapMapping {
    pub to_xml: zval,
    pub to_zval: zval,
}
pub type sdlTypePtr = *mut _sdlType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlType {
    pub kind: sdlTypeKind,
    pub nillable: ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
    pub namens: *mut ::core::ffi::c_char,
    pub elements: *mut HashTable,
    pub attributes: *mut HashTable,
    pub restrictions: sdlRestrictionsPtr,
    pub encode: encodePtr,
    pub model: sdlContentModelPtr,
    pub def: *mut ::core::ffi::c_char,
    pub fixed: *mut ::core::ffi::c_char,
    pub ref_0: *mut ::core::ffi::c_char,
    pub form: sdlForm,
}
pub type sdlForm = _sdlForm;
pub type _sdlForm = ::core::ffi::c_uint;
pub const XSD_FORM_UNQUALIFIED: _sdlForm = 2;
pub const XSD_FORM_QUALIFIED: _sdlForm = 1;
pub const XSD_FORM_DEFAULT: _sdlForm = 0;
pub type sdlContentModelPtr = *mut _sdlContentModel;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlContentModel {
    pub kind: sdlContentKind,
    pub min_occurs: ::core::ffi::c_int,
    pub max_occurs: ::core::ffi::c_int,
    pub u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub element: sdlTypePtr,
    pub group: sdlTypePtr,
    pub content: *mut HashTable,
    pub group_ref: *mut ::core::ffi::c_char,
}
pub type sdlContentKind = _sdlContentKind;
pub type _sdlContentKind = ::core::ffi::c_uint;
pub const XSD_CONTENT_ANY: _sdlContentKind = 6;
pub const XSD_CONTENT_GROUP: _sdlContentKind = 5;
pub const XSD_CONTENT_GROUP_REF: _sdlContentKind = 4;
pub const XSD_CONTENT_CHOICE: _sdlContentKind = 3;
pub const XSD_CONTENT_ALL: _sdlContentKind = 2;
pub const XSD_CONTENT_SEQUENCE: _sdlContentKind = 1;
pub const XSD_CONTENT_ELEMENT: _sdlContentKind = 0;
pub type encodePtr = *mut _encode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _encode {
    pub details: encodeType,
    pub to_zval: Option<
        unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval,
    >,
    pub to_xml: Option<
        unsafe extern "C" fn(
            encodeTypePtr,
            *mut zval,
            ::core::ffi::c_int,
            xmlNodePtr,
        ) -> xmlNodePtr,
    >,
}
pub type encodeTypePtr = *mut _encodeType;
pub type encodeType = _encodeType;
pub type sdlRestrictionsPtr = *mut _sdlRestrictions;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictions {
    pub enumeration: *mut HashTable,
    pub minExclusive: sdlRestrictionIntPtr,
    pub minInclusive: sdlRestrictionIntPtr,
    pub maxExclusive: sdlRestrictionIntPtr,
    pub maxInclusive: sdlRestrictionIntPtr,
    pub totalDigits: sdlRestrictionIntPtr,
    pub fractionDigits: sdlRestrictionIntPtr,
    pub length: sdlRestrictionIntPtr,
    pub minLength: sdlRestrictionIntPtr,
    pub maxLength: sdlRestrictionIntPtr,
    pub whiteSpace: sdlRestrictionCharPtr,
    pub pattern: sdlRestrictionCharPtr,
}
pub type sdlRestrictionCharPtr = *mut _sdlRestrictionChar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictionChar {
    pub value: *mut ::core::ffi::c_char,
    pub fixed: ::core::ffi::c_char,
}
pub type sdlRestrictionIntPtr = *mut _sdlRestrictionInt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictionInt {
    pub value: ::core::ffi::c_int,
    pub fixed: ::core::ffi::c_char,
}
pub type sdlTypeKind = _sdlTypeKind;
pub type _sdlTypeKind = ::core::ffi::c_uint;
pub const XSD_TYPEKIND_EXTENSION: _sdlTypeKind = 5;
pub const XSD_TYPEKIND_RESTRICTION: _sdlTypeKind = 4;
pub const XSD_TYPEKIND_COMPLEX: _sdlTypeKind = 3;
pub const XSD_TYPEKIND_UNION: _sdlTypeKind = 2;
pub const XSD_TYPEKIND_LIST: _sdlTypeKind = 1;
pub const XSD_TYPEKIND_SIMPLE: _sdlTypeKind = 0;
pub type encode = _encode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdl {
    pub functions: HashTable,
    pub types: *mut HashTable,
    pub elements: *mut HashTable,
    pub encoders: *mut HashTable,
    pub bindings: *mut HashTable,
    pub requests: *mut HashTable,
    pub groups: *mut HashTable,
    pub target_ns: *mut ::core::ffi::c_char,
    pub source: *mut ::core::ffi::c_char,
    pub is_persistent: bool,
}
pub type sdl = _sdl;
pub type sdlPtr = *mut _sdl;
pub type sdlRestrictionInt = _sdlRestrictionInt;
pub type sdlRestrictionChar = _sdlRestrictionChar;
pub type sdlRestrictions = _sdlRestrictions;
pub type sdlType = _sdlType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlParam {
    pub order: ::core::ffi::c_int,
    pub element: sdlTypePtr,
    pub encode: encodePtr,
    pub paramName: *mut ::core::ffi::c_char,
}
pub type sdlParam = _sdlParam;
pub type sdlParamPtr = *mut _sdlParam;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlFunction {
    pub functionName: *mut ::core::ffi::c_char,
    pub requestName: *mut ::core::ffi::c_char,
    pub responseName: *mut ::core::ffi::c_char,
    pub requestParameters: *mut HashTable,
    pub responseParameters: *mut HashTable,
    pub binding: *mut _sdlBinding,
    pub bindingAttributes: *mut ::core::ffi::c_void,
    pub faults: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlBinding {
    pub name: *mut ::core::ffi::c_char,
    pub location: *mut ::core::ffi::c_char,
    pub bindingType: sdlBindingType,
    pub bindingAttributes: *mut ::core::ffi::c_void,
}
pub type sdlBindingType = _sdlBindingType;
pub type _sdlBindingType = ::core::ffi::c_uint;
pub const BINDING_HTTP: _sdlBindingType = 2;
pub const BINDING_SOAP: _sdlBindingType = 1;
pub type sdlFunction = _sdlFunction;
pub type sdlFunctionPtr = *mut _sdlFunction;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlAttribute {
    pub name: *mut ::core::ffi::c_char,
    pub namens: *mut ::core::ffi::c_char,
    pub ref_0: *mut ::core::ffi::c_char,
    pub def: *mut ::core::ffi::c_char,
    pub fixed: *mut ::core::ffi::c_char,
    pub form: sdlForm,
    pub use_0: sdlUse,
    pub extraAttributes: *mut HashTable,
    pub encode: encodePtr,
}
pub type sdlUse = _sdlUse;
pub type _sdlUse = ::core::ffi::c_uint;
pub const XSD_USE_REQUIRED: _sdlUse = 3;
pub const XSD_USE_PROHIBITED: _sdlUse = 2;
pub const XSD_USE_OPTIONAL: _sdlUse = 1;
pub const XSD_USE_DEFAULT: _sdlUse = 0;
pub type sdlAttribute = _sdlAttribute;
pub type sdlAttributePtr = *mut _sdlAttribute;
pub type sdlBinding = _sdlBinding;
pub type sdlBindingPtr = *mut _sdlBinding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBinding {
    pub style: sdlEncodingStyle,
    pub transport: sdlTransport,
}
pub type sdlTransport = _sdlTransport;
pub type _sdlTransport = ::core::ffi::c_uint;
pub const SOAP_TRANSPORT_HTTP: _sdlTransport = 1;
pub type sdlEncodingStyle = _sdlEncodingStyle;
pub type _sdlEncodingStyle = ::core::ffi::c_uint;
pub const SOAP_DOCUMENT: _sdlEncodingStyle = 2;
pub const SOAP_RPC: _sdlEncodingStyle = 1;
pub type sdlSoapBinding = _sdlSoapBinding;
pub type sdlSoapBindingPtr = *mut _sdlSoapBinding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBindingFunction {
    pub soapAction: *mut ::core::ffi::c_char,
    pub style: sdlEncodingStyle,
    pub input: sdlSoapBindingFunctionBody,
    pub output: sdlSoapBindingFunctionBody,
}
pub type sdlSoapBindingFunctionBody = _sdlSoapBindingFunctionBody;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBindingFunctionBody {
    pub ns: *mut ::core::ffi::c_char,
    pub use_0: sdlEncodingUse,
    pub encodingStyle: sdlRpcEncodingStyle,
    pub headers: *mut HashTable,
}
pub type sdlRpcEncodingStyle = _sdlRpcEncodingStyle;
pub type _sdlRpcEncodingStyle = ::core::ffi::c_uint;
pub const SOAP_ENCODING_1_2: _sdlRpcEncodingStyle = 2;
pub const SOAP_ENCODING_1_1: _sdlRpcEncodingStyle = 1;
pub const SOAP_ENCODING_DEFAULT: _sdlRpcEncodingStyle = 0;
pub type sdlEncodingUse = _sdlEncodingUse;
pub type _sdlEncodingUse = ::core::ffi::c_uint;
pub const SOAP_LITERAL: _sdlEncodingUse = 2;
pub const SOAP_ENCODED: _sdlEncodingUse = 1;
pub type sdlSoapBindingFunction = _sdlSoapBindingFunction;
pub type sdlSoapBindingFunctionPtr = *mut _sdlSoapBindingFunction;
pub type sdlSoapBindingFunctionBodyPtr = *mut _sdlSoapBindingFunctionBody;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sdlCtx {
    pub sdl: sdlPtr,
    pub docs: HashTable,
    pub messages: HashTable,
    pub bindings: HashTable,
    pub portTypes: HashTable,
    pub services: HashTable,
    pub attributes: *mut HashTable,
    pub attributeGroups: *mut HashTable,
    pub fixupInProgress: HashTable,
    pub context: *mut php_stream_context,
    pub old_header: zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBindingFunctionHeader {
    pub name: *mut ::core::ffi::c_char,
    pub ns: *mut ::core::ffi::c_char,
    pub use_0: sdlEncodingUse,
    pub encodingStyle: sdlRpcEncodingStyle,
    pub element: sdlTypePtr,
    pub encode: encodePtr,
    pub headerfaults: *mut HashTable,
}
pub type sdlSoapBindingFunctionHeader = _sdlSoapBindingFunctionHeader;
pub type sdlSoapBindingFunctionHeaderPtr = *mut _sdlSoapBindingFunctionHeader;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBindingFunctionFault {
    pub ns: *mut ::core::ffi::c_char,
    pub use_0: sdlEncodingUse,
    pub encodingStyle: sdlRpcEncodingStyle,
}
pub type sdlSoapBindingFunctionFault = _sdlSoapBindingFunctionFault;
pub type sdlSoapBindingFunctionFaultPtr = *mut _sdlSoapBindingFunctionFault;
pub type sdlContentModel = _sdlContentModel;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlFault {
    pub name: *mut ::core::ffi::c_char,
    pub details: *mut HashTable,
    pub bindingAttributes: *mut ::core::ffi::c_void,
}
pub type sdlFault = _sdlFault;
pub type sdlFaultPtr = *mut _sdlFault;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlExtraAttribute {
    pub ns: *mut ::core::ffi::c_char,
    pub val: *mut ::core::ffi::c_char,
}
pub type sdlExtraAttribute = _sdlExtraAttribute;
pub type sdlExtraAttributePtr = *mut _sdlExtraAttribute;
pub type sdl_cache_bucket = _sdl_cache_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdl_cache_bucket {
    pub sdl: sdlPtr,
    pub time: time_t,
}
pub type zend_soap_globals = _zend_soap_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_soap_globals {
    pub typemap: *mut HashTable,
    pub cur_uniq_ns: ::core::ffi::c_int,
    pub soap_version: ::core::ffi::c_int,
    pub sdl: sdlPtr,
    pub error_code: *mut ::core::ffi::c_char,
    pub error_object: zval,
    pub use_soap_error_handler: bool,
    pub cache_mode: ::core::ffi::c_char,
    pub cache_enabled: ::core::ffi::c_char,
    pub cache_dir: *mut ::core::ffi::c_char,
    pub cache_ttl: zend_long,
    pub cache_limit: zend_long,
    pub mem_cache: *mut HashTable,
    pub encoding: xmlCharEncodingHandlerPtr,
    pub class_map: *mut HashTable,
    pub features: ::core::ffi::c_int,
    pub wsdl_cache: HashTable,
    pub cur_uniq_ref: ::core::ffi::c_int,
    pub ref_map: *mut HashTable,
    pub decode_depth: ::core::ffi::c_uint,
}
pub const SIZEOF_ZEND_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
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
unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return s
    } else {
        return zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        )
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_move_forward(mut ht: *mut HashTable) -> zend_result {
    return zend_hash_move_forward_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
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
unsafe extern "C" fn zend_hash_str_update_ptr(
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
    zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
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
    memcpy(p, pData, size);
    return zend_hash_str_update_ptr(ht, str, len, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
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
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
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
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 9439422952634714499;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 9439422952634714499;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        9439422952634714499 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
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
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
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
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc(
            (*str).s as *mut zend_string,
            (*(*str).s).len,
            persistent,
        ) as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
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
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(
    mut dest: *mut smart_str,
    mut num: zend_long,
) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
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
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const WSDL_CACHE_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const WSDL_CACHE_DISK: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const WSDL_CACHE_MEMORY: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const SOAP_1_1_ENC_NAMESPACE: [::core::ffi::c_char; 42] = unsafe {
    ::core::mem::transmute::<
        [u8; 42],
        [::core::ffi::c_char; 42],
    >(*b"http://schemas.xmlsoap.org/soap/encoding/\0")
};
pub const SOAP_1_2_ENC_NAMESPACE: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<
        [u8; 40],
        [::core::ffi::c_char; 40],
    >(*b"http://www.w3.org/2003/05/soap-encoding\0")
};
pub const XSD_NAMESPACE: [::core::ffi::c_char; 33] = unsafe {
    ::core::mem::transmute::<
        [u8; 33],
        [::core::ffi::c_char; 33],
    >(*b"http://www.w3.org/2001/XMLSchema\0")
};
pub const WSDL_NAMESPACE: [::core::ffi::c_char; 33] = unsafe {
    ::core::mem::transmute::<
        [u8; 33],
        [::core::ffi::c_char; 33],
    >(*b"http://schemas.xmlsoap.org/wsdl/\0")
};
pub const WSDL_SOAP11_NAMESPACE: [::core::ffi::c_char; 38] = unsafe {
    ::core::mem::transmute::<
        [u8; 38],
        [::core::ffi::c_char; 38],
    >(*b"http://schemas.xmlsoap.org/wsdl/soap/\0")
};
pub const WSDL_SOAP12_NAMESPACE: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<
        [u8; 40],
        [::core::ffi::c_char; 40],
    >(*b"http://schemas.xmlsoap.org/wsdl/soap12/\0")
};
pub const RPC_SOAP12_NAMESPACE: [::core::ffi::c_char; 35] = unsafe {
    ::core::mem::transmute::<
        [u8; 35],
        [::core::ffi::c_char; 35],
    >(*b"http://www.w3.org/2003/05/soap-rpc\0")
};
pub const WSDL_HTTP11_NAMESPACE: [::core::ffi::c_char; 38] = unsafe {
    ::core::mem::transmute::<
        [u8; 38],
        [::core::ffi::c_char; 38],
    >(*b"http://schemas.xmlsoap.org/wsdl/http/\0")
};
pub const WSDL_HTTP12_NAMESPACE: [::core::ffi::c_char; 46] = unsafe {
    ::core::mem::transmute::<
        [u8; 46],
        [::core::ffi::c_char; 46],
    >(*b"http://www.w3.org/2003/05/soap/bindings/HTTP/\0")
};
pub const WSDL_HTTP_TRANSPORT: [::core::ffi::c_char; 37] = unsafe {
    ::core::mem::transmute::<
        [u8; 37],
        [::core::ffi::c_char; 37],
    >(*b"http://schemas.xmlsoap.org/soap/http\0")
};
pub const END_KNOWN_TYPES: ::core::ffi::c_int = 999999 as ::core::ffi::c_int;
pub const O_BINARY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SOAP_BIG_ENDIAN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn get_encoder_from_prefix(
    mut sdl: sdlPtr,
    mut node: xmlNodePtr,
    mut type_0: *const xmlChar,
) -> encodePtr {
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut cptype: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    parse_namespace(type_0, &raw mut cptype, &raw mut ns);
    nsptr = xmlSearchNs((*node).doc as xmlDocPtr, node, ns as *mut xmlChar);
    if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
        enc = get_encoder(sdl, (*nsptr).href as *mut ::core::ffi::c_char, cptype);
        if php_zend_type_core::ptr_is_absent(enc.is_null()) {
            enc = get_encoder_ex(sdl, cptype, strlen(cptype));
        }
    } else {
        enc = get_encoder_ex(
            sdl,
            type_0 as *mut ::core::ffi::c_char,
            xmlStrlen(type_0) as size_t,
        );
    }
    if php_zend_type_core::ptr_is_present(ns.is_null()) {
        _efree(ns as *mut ::core::ffi::c_void);
    }
    return enc;
}
unsafe extern "C" fn get_element(
    mut sdl: sdlPtr,
    mut node: xmlNodePtr,
    mut type_0: *const xmlChar,
) -> sdlTypePtr {
    let mut ret: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    if php_zend_type_core::ptr_is_present((*sdl).elements.is_null()) {
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        let mut cptype: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut sdl_type: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        parse_namespace(type_0, &raw mut cptype, &raw mut ns);
        nsptr = xmlSearchNs((*node).doc as xmlDocPtr, node, ns as *mut xmlChar);
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            let mut ns_len: size_t = xmlStrlen((*nsptr).href) as size_t;
            let mut type_len: size_t = strlen(cptype);
            let mut len: size_t = ns_len
                .wrapping_add(type_len)
                .wrapping_add(1 as size_t);
            let mut nscat: *mut ::core::ffi::c_char = (if 0 != 0 {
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
            memcpy(
                nscat as *mut ::core::ffi::c_void,
                (*nsptr).href as *const ::core::ffi::c_void,
                ns_len,
            );
            *nscat.offset(ns_len as isize) = ':' as i32 as ::core::ffi::c_char;
            memcpy(
                nscat.offset(ns_len as isize).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                cptype as *const ::core::ffi::c_void,
                type_len,
            );
            *nscat.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
            sdl_type = zend_hash_str_find_ptr((*sdl).elements, nscat, len) as sdlTypePtr;
            if php_zend_type_core::ptr_is_present(sdl_type.is_null()) {
                ret = sdl_type;
            } else {
                sdl_type = zend_hash_str_find_ptr(
                    (*sdl).elements,
                    type_0 as *mut ::core::ffi::c_char,
                    type_len,
                ) as sdlTypePtr;
                if php_zend_type_core::ptr_is_present(sdl_type.is_null()) {
                    ret = sdl_type;
                }
            }
            _efree(nscat as *mut ::core::ffi::c_void);
        } else {
            sdl_type = zend_hash_str_find_ptr(
                (*sdl).elements,
                type_0 as *mut ::core::ffi::c_char,
                xmlStrlen(type_0) as size_t,
            ) as sdlTypePtr;
            if php_zend_type_core::ptr_is_present(sdl_type.is_null()) {
                ret = sdl_type;
            }
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn get_encoder(
    mut sdl: sdlPtr,
    mut ns: *const ::core::ffi::c_char,
    mut type_0: *const ::core::ffi::c_char,
) -> encodePtr {
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut nscat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ns_len: size_t = if php_zend_type_core::ptr_is_present(ns.is_null()) { strlen(ns) } else { 0 as size_t };
    let mut type_len: size_t = strlen(type_0);
    let mut len: size_t = ns_len.wrapping_add(type_len).wrapping_add(1 as size_t);
    nscat = (if 0 != 0 {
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
    if php_zend_type_core::ptr_is_present(ns.is_null()) {
        memcpy(
            nscat as *mut ::core::ffi::c_void,
            ns as *const ::core::ffi::c_void,
            ns_len,
        );
    }
    *nscat.offset(ns_len as isize) = ':' as i32 as ::core::ffi::c_char;
    memcpy(
        nscat.offset(ns_len as isize).offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_void,
        type_0 as *const ::core::ffi::c_void,
        type_len,
    );
    *nscat.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
    enc = get_encoder_ex(sdl, nscat, len);
    if php_zend_type_core::ptr_is_absent(enc.is_null())
        && (ns_len
            == (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as usize)
                .wrapping_sub(1 as usize)
            && memcmp(
                ns as *const ::core::ffi::c_void,
                SOAP_1_1_ENC_NAMESPACE.as_ptr() as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0 as ::core::ffi::c_int
            || ns_len
                == (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as usize)
                    .wrapping_sub(1 as usize)
                && memcmp(
                    ns as *const ::core::ffi::c_void,
                    SOAP_1_2_ENC_NAMESPACE.as_ptr() as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0 as ::core::ffi::c_int)
    {
        let mut enc_nscat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut enc_ns_len: size_t = 0;
        let mut enc_len: size_t = 0;
        enc_ns_len = (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
            .wrapping_sub(1 as usize) as size_t;
        enc_len = enc_ns_len.wrapping_add(type_len).wrapping_add(1 as size_t);
        enc_nscat = (if 0 != 0 {
            if enc_len.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if enc_len.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if enc_len.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if enc_len.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if enc_len.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if enc_len.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if enc_len.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if enc_len.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if enc_len.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if enc_len.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if enc_len.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if enc_len.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if enc_len.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if enc_len.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if enc_len.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if enc_len.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if enc_len.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if enc_len.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if enc_len.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if enc_len.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if enc_len.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if enc_len.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if enc_len.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if enc_len.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if enc_len.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if enc_len.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if enc_len.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if enc_len.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if enc_len.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if enc_len.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if enc_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(enc_len.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(enc_len.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(enc_len.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        memcpy(
            enc_nscat as *mut ::core::ffi::c_void,
            XSD_NAMESPACE.as_ptr() as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        *enc_nscat.offset(enc_ns_len as isize) = ':' as i32 as ::core::ffi::c_char;
        memcpy(
            enc_nscat
                .offset(enc_ns_len as isize)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            type_0 as *const ::core::ffi::c_void,
            type_len,
        );
        *enc_nscat.offset(enc_len as isize) = '\0' as i32 as ::core::ffi::c_char;
        enc = get_encoder_ex(::core::ptr::null_mut::<_sdl>(), enc_nscat, enc_len);
        _efree(enc_nscat as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(enc.is_null()) && php_zend_type_core::ptr_is_present(sdl.is_null()) {
            let mut new_enc: encodePtr = (if (*sdl).is_persistent as ::core::ffi::c_int
                != 0
            {
                __zend_malloc(::core::mem::size_of::<encode>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<encode>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<encode>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<encode>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<encode>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<encode>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<encode>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<encode>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<encode>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<encode>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<encode>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<encode>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<encode>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<encode>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<encode>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<encode>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<encode>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<encode>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<encode>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<encode>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<encode>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<encode>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<encode>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<encode>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<encode>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<encode>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<encode>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<encode>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<encode>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<encode>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<encode>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<encode>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<encode>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<encode>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<encode>() as size_t)
            }) as encodePtr;
            memcpy(
                new_enc as *mut ::core::ffi::c_void,
                enc as *const ::core::ffi::c_void,
                ::core::mem::size_of::<encode>() as size_t,
            );
            if (*sdl).is_persistent {
                (*new_enc).details.ns = zend_strndup(ns, ns_len);
                (*new_enc).details.type_str = strdup((*new_enc).details.type_str);
            } else {
                (*new_enc).details.ns = _estrndup(ns, ns_len);
                (*new_enc).details.type_str = _estrdup((*new_enc).details.type_str);
            }
            if php_zend_type_core::ptr_is_present((*new_enc).details.clark_notation.is_null()) {
                let mut was_persistent: bool = zval_gc_flags(
                    (*(*new_enc).details.clark_notation).gc.u.type_info,
                ) & IS_STR_PERSISTENT as uint32_t != 0;
                if php_zend_type_core::value_is_nonzero(was_persistent as ::core::ffi::c_int)
                    || php_zend_type_core::value_is_nonzero((*sdl).is_persistent as ::core::ffi::c_int)
                {
                    (*new_enc).details.clark_notation = zend_string_dup(
                        (*new_enc).details.clark_notation as *mut zend_string,
                        (*sdl).is_persistent,
                    ) as *mut zend_string;
                } else {
                    zend_string_addref(
                        (*new_enc).details.clark_notation as *mut zend_string,
                    );
                }
            }
            if php_zend_type_core::ptr_is_absent((*sdl).encoders.is_null()) {
                (*sdl).encoders = (if php_zend_type_core::value_is_nonzero((*sdl).is_persistent as ::core::ffi::c_int) {
                    __zend_malloc(::core::mem::size_of::<HashTable>() as size_t)
                } else if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                }) as *mut HashTable;
                _zend_hash_init(
                    (*sdl).encoders,
                    0 as uint32_t,
                    if php_zend_type_core::value_is_nonzero((*sdl).is_persistent as ::core::ffi::c_int) {
                        Some(
                            delete_encoder_persistent
                                as unsafe extern "C" fn(*mut zval) -> (),
                        )
                    } else {
                        Some(delete_encoder as unsafe extern "C" fn(*mut zval) -> ())
                    },
                    (*sdl).is_persistent,
                );
            }
            zend_hash_str_update_ptr(
                (*sdl).encoders,
                nscat,
                len,
                new_enc as *mut ::core::ffi::c_void,
            );
            enc = new_enc;
        }
    }
    _efree(nscat as *mut ::core::ffi::c_void);
    return enc;
}
#[no_mangle]
pub unsafe extern "C" fn get_encoder_ex(
    mut sdl: sdlPtr,
    mut nscat: *const ::core::ffi::c_char,
    mut len: size_t,
) -> encodePtr {
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    enc = zend_hash_str_find_ptr(&raw mut php_soap_defEnc, nscat, len) as encodePtr;
    if php_zend_type_core::ptr_is_present(enc.is_null()) {
        return enc
    } else if php_zend_type_core::ptr_is_present(sdl.is_null()) && php_zend_type_core::ptr_is_present((*sdl).encoders.is_null())
        && {
            enc = zend_hash_str_find_ptr((*sdl).encoders, nscat, len) as encodePtr;
            php_zend_type_core::ptr_is_present(enc.is_null())
        }
    {
        return enc
    }
    return ::core::ptr::null_mut::<_encode>();
}
unsafe extern "C" fn is_wsdl_element(mut node: xmlNodePtr) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*node).ns.is_null())
        && strcmp(
            (*(*node).ns).href as *mut ::core::ffi::c_char,
            WSDL_NAMESPACE.as_ptr(),
        ) != 0 as ::core::ffi::c_int
    {
        let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
        attr = get_attribute_ex(
            (*node).properties as xmlAttrPtr,
            b"required\0" as *const u8 as *const ::core::ffi::c_char,
            WSDL_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(attr.is_null()) && php_zend_type_core::ptr_is_present((*attr).children.is_null())
            && !(*(*attr).children).content.is_null()
            && (strcmp(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
                b"1\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
                || strcmp(
                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                    b"true\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int)
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Unknown required WSDL extension '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*node).ns).href,
            );
        }
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn sdl_set_uri_credentials(
    mut ctx: *mut sdlCtx,
    mut uri: *mut ::core::ffi::c_char,
) {
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut l1: size_t = 0;
    let mut l2: size_t = 0;
    let mut context: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut header: *mut zval = ::core::ptr::null_mut::<zval>();
    s = strstr(
        (*(*ctx).sdl).source,
        b"://\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(s.is_null()) {
        return;
    }
    s = strchr(s.offset(3 as ::core::ffi::c_int as isize), '/' as i32);
    l1 = if php_zend_type_core::ptr_is_present(s.is_null()) {
        s.offset_from((*(*ctx).sdl).source) as ::core::ffi::c_long as size_t
    } else {
        strlen((*(*ctx).sdl).source)
    };
    s = strstr(uri, b"://\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(s.is_null()) {
        return;
    }
    s = strchr(s.offset(3 as ::core::ffi::c_int as isize), '/' as i32);
    l2 = if php_zend_type_core::ptr_is_present(s.is_null()) {
        s.offset_from(uri) as ::core::ffi::c_long as size_t
    } else {
        strlen(uri)
    };
    if l1 != l2 {
        if l1 > 11 as size_t
            && *(*(*ctx).sdl).source.offset(4 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == ':' as i32
            && *(*(*ctx).sdl).source.offset(l1.wrapping_sub(3 as size_t) as isize)
                as ::core::ffi::c_int == ':' as i32
            && *(*(*ctx).sdl).source.offset(l1.wrapping_sub(2 as size_t) as isize)
                as ::core::ffi::c_int == '8' as i32
            && *(*(*ctx).sdl).source.offset(l1.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int == '0' as i32
        {
            l1 = l1.wrapping_sub(3 as size_t);
        }
        if l2 > 11 as size_t
            && *uri.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == ':' as i32
            && *uri.offset(l2.wrapping_sub(3 as size_t) as isize) as ::core::ffi::c_int
                == ':' as i32
            && *uri.offset(l2.wrapping_sub(2 as size_t) as isize) as ::core::ffi::c_int
                == '8' as i32
            && *uri.offset(l2.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '0' as i32
        {
            l2 = l2.wrapping_sub(3 as size_t);
        }
        if l1 > 13 as size_t
            && *(*(*ctx).sdl).source.offset(4 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == 's' as i32
            && *(*(*ctx).sdl).source.offset(l1.wrapping_sub(4 as size_t) as isize)
                as ::core::ffi::c_int == ':' as i32
            && *(*(*ctx).sdl).source.offset(l1.wrapping_sub(3 as size_t) as isize)
                as ::core::ffi::c_int == '4' as i32
            && *(*(*ctx).sdl).source.offset(l1.wrapping_sub(2 as size_t) as isize)
                as ::core::ffi::c_int == '4' as i32
            && *(*(*ctx).sdl).source.offset(l1.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int == '3' as i32
        {
            l1 = l1.wrapping_sub(4 as size_t);
        }
        if l2 > 13 as size_t
            && *uri.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 's' as i32
            && *uri.offset(l2.wrapping_sub(4 as size_t) as isize) as ::core::ffi::c_int
                == ':' as i32
            && *uri.offset(l2.wrapping_sub(3 as size_t) as isize) as ::core::ffi::c_int
                == '4' as i32
            && *uri.offset(l2.wrapping_sub(2 as size_t) as isize) as ::core::ffi::c_int
                == '4' as i32
            && *uri.offset(l2.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '3' as i32
        {
            l2 = l2.wrapping_sub(4 as size_t);
        }
    }
    if l1 != l2
        || memcmp(
            (*(*ctx).sdl).source as *const ::core::ffi::c_void,
            uri as *const ::core::ffi::c_void,
            l1,
        ) != 0 as ::core::ffi::c_int
    {
        php_libxml_switch_context(::core::ptr::null::<zval>(), &raw mut context);
        php_libxml_switch_context(&raw mut context, ::core::ptr::null_mut::<zval>());
        if zval_get_type(&raw mut context) as ::core::ffi::c_int != IS_UNDEF {
            let mut context_ptr: *mut zval = &raw mut context;
            (*ctx).context = (if php_zend_type_core::ptr_is_present(context_ptr.is_null()) {
                zend_fetch_resource_ex(
                    context_ptr,
                    b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
                    php_le_stream_context(),
                )
            } else {
                (if 1 as ::core::ffi::c_int != 0 {
                    ::core::ptr::null_mut::<php_stream_context>()
                } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
                    file_globals.default_context
                } else {
                    file_globals.default_context = php_stream_context_alloc();
                    file_globals.default_context
                }) as *mut ::core::ffi::c_void
            }) as *mut php_stream_context;
            if php_zend_type_core::ptr_is_present((*ctx).context.is_null())
                && {
                    header = php_stream_context_get_option(
                        (*ctx).context,
                        b"http\0" as *const u8 as *const ::core::ffi::c_char,
                        b"header\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    php_zend_type_core::ptr_is_present(header.is_null())
                } && zval_get_type(header) as ::core::ffi::c_int == IS_STRING
            {
                s = strstr(
                    &raw mut (*(*header).value.str_0).val as *mut ::core::ffi::c_char,
                    b"Authorization: Basic\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(s.is_null())
                    && (s
                        == &raw mut (*(*header).value.str_0).val
                            as *mut ::core::ffi::c_char
                        || *s.offset(-(1 as ::core::ffi::c_int as isize))
                            as ::core::ffi::c_int == '\n' as i32
                        || *s.offset(-(1 as ::core::ffi::c_int as isize))
                            as ::core::ffi::c_int == '\r' as i32)
                {
                    let mut rest: *mut ::core::ffi::c_char = strstr(
                        s,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if php_zend_type_core::ptr_is_present(rest.is_null()) {
                        let mut new_header: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        rest = rest.offset(2 as ::core::ffi::c_int as isize);
                        let mut __z: *mut zval = &raw mut new_header;
                        let mut __s: *mut zend_string = zend_string_alloc(
                            (*(*header).value.str_0)
                                .len
                                .wrapping_sub(
                                    rest.offset_from(s) as ::core::ffi::c_long as size_t,
                                ),
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                        memcpy(
                            &raw mut (*new_header.value.str_0).val
                                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                            &raw mut (*(*header).value.str_0).val
                                as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                            s
                                .offset_from(
                                    &raw mut (*(*header).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                ) as ::core::ffi::c_long as size_t,
                        );
                        memcpy(
                            (&raw mut (*new_header.value.str_0).val
                                as *mut ::core::ffi::c_char)
                                .offset(
                                    s
                                        .offset_from(
                                            &raw mut (*(*header).value.str_0).val
                                                as *mut ::core::ffi::c_char,
                                        ) as ::core::ffi::c_long as isize,
                                ) as *mut ::core::ffi::c_void,
                            rest as *const ::core::ffi::c_void,
                            (*(*header).value.str_0)
                                .len
                                .wrapping_sub(
                                    rest
                                        .offset_from(
                                            &raw mut (*(*header).value.str_0).val
                                                as *mut ::core::ffi::c_char,
                                        ) as ::core::ffi::c_long as size_t,
                                )
                                .wrapping_add(1 as size_t),
                        );
                        let mut _z1: *mut zval = &raw mut (*ctx).old_header;
                        let mut _z2: *const zval = header;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc).gc);
                        }
                        php_stream_context_set_option(
                            (*ctx).context,
                            b"http\0" as *const u8 as *const ::core::ffi::c_char,
                            b"header\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut new_header,
                        );
                        zval_ptr_dtor(&raw mut new_header);
                    }
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn sdl_restore_uri_credentials(mut ctx: *mut sdlCtx) {
    if zval_get_type(&raw mut (*ctx).old_header) as ::core::ffi::c_int != IS_UNDEF {
        php_stream_context_set_option(
            (*ctx).context,
            b"http\0" as *const u8 as *const ::core::ffi::c_char,
            b"header\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*ctx).old_header,
        );
        zval_ptr_dtor(&raw mut (*ctx).old_header);
        (*ctx).old_header.u1.type_info = IS_UNDEF as uint32_t;
    }
    (*ctx).context = ::core::ptr::null_mut::<php_stream_context>();
}
unsafe extern "C" fn load_wsdl_ex(
    mut this_ptr: *mut zval,
    mut struri: *mut ::core::ffi::c_char,
    mut ctx: *mut sdlCtx,
    mut include: bool,
) {
    let mut tmpsdl: sdlPtr = (*ctx).sdl;
    let mut wsdl: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut root: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut definitions: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if zend_hash_str_exists(&raw mut (*ctx).docs, struri, strlen(struri)) {
        return;
    }
    sdl_set_uri_credentials(ctx, struri);
    wsdl = soap_xmlParseFile(struri);
    sdl_restore_uri_credentials(ctx);
    if php_zend_type_core::ptr_is_absent(wsdl.is_null()) {
        let mut xmlErrorPtr: *const xmlError = xmlGetLastError() as *const xmlError;
        if php_zend_type_core::ptr_is_present(xmlErrorPtr.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Couldn't load from '%s' : %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                struri,
                (*xmlErrorPtr).message,
            );
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Couldn't load from '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                struri,
            );
        }
    }
    zend_hash_str_add_ptr(
        &raw mut (*ctx).docs,
        struri,
        strlen(struri),
        wsdl as *mut ::core::ffi::c_void,
    );
    root = (*wsdl).children as xmlNodePtr;
    definitions = get_node_ex(
        root,
        b"definitions\0" as *const u8 as *const ::core::ffi::c_char,
        WSDL_NAMESPACE.as_ptr(),
    );
    if php_zend_type_core::ptr_is_absent(definitions.is_null()) {
        if include {
            let mut schema: xmlNodePtr = get_node_ex(
                root,
                b"schema\0" as *const u8 as *const ::core::ffi::c_char,
                XSD_NAMESPACE.as_ptr(),
            );
            if php_zend_type_core::ptr_is_present(schema.is_null()) {
                load_schema(ctx, schema);
                return;
            }
        }
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing WSDL: Couldn't find <definitions> in '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            struri,
        );
    }
    if !include {
        let mut targetNamespace: xmlAttrPtr = get_attribute_ex(
            (*definitions).properties as xmlAttrPtr,
            b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_present(targetNamespace.is_null()) {
            (*tmpsdl).target_ns = _estrdup(
                (*(*targetNamespace).children).content as *mut ::core::ffi::c_char,
            );
        }
    }
    trav = (*definitions).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if is_wsdl_element(trav) == 0 {
            trav = (*trav).next as xmlNodePtr;
        } else {
            if node_is_equal_ex(
                trav,
                b"types\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0
            {
                let mut trav2: xmlNodePtr = (*trav).children as xmlNodePtr;
                while php_zend_type_core::ptr_is_present(trav2.is_null()) {
                    if node_is_equal_ex(
                        trav2,
                        b"schema\0" as *const u8 as *const ::core::ffi::c_char,
                        XSD_NAMESPACE.as_ptr(),
                    ) != 0
                    {
                        load_schema(ctx, trav2);
                    } else if is_wsdl_element(trav2) != 0
                        && node_is_equal_ex(
                            trav2,
                            b"documentation\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ) == 0
                    {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if php_zend_type_core::ptr_is_present((*trav2).name.is_null()) {
                                (*trav2).name as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                    trav2 = (*trav2).next as xmlNodePtr;
                }
            } else if node_is_equal_ex(
                trav,
                b"import\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0
            {
                let mut tmp: xmlAttrPtr = get_attribute_ex(
                    (*trav).properties as xmlAttrPtr,
                    b"location\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                    let mut uri: *mut xmlChar = schema_location_construct_uri(
                        tmp as *const xmlAttr,
                    );
                    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let __orig_bailout_ptr = &raw mut __orig_bailout;
                    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                        __jmpbuf: [0; 8],
                        __mask_was_saved: 0,
                        __saved_mask: __sigset_t { __val: [0; 16] },
                    }; 1];
                    executor_globals.bailout = &raw mut __bailout;
                    if __sigsetjmp(
                        &raw mut __bailout as *mut __jmp_buf_tag,
                        0 as ::core::ffi::c_int,
                    ) == 0 as ::core::ffi::c_int
                    {
                        load_wsdl_ex(
                            this_ptr,
                            uri as *mut ::core::ffi::c_char,
                            ctx,
                            true_0 != 0,
                        );
                    } else {
                        executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
                        xmlFree
                            .expect(
                                "non-null function pointer",
                            )(uri as *mut ::core::ffi::c_void);
                        _zend_bailout(
                            b"/home/hatch/workspace/php-src/ext/soap/php_sdl.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            376 as uint32_t,
                        );
                    }
                    executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )(uri as *mut ::core::ffi::c_void);
                }
            } else if node_is_equal_ex(
                trav,
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0
            {
                let mut name: xmlAttrPtr = get_attribute_ex(
                    (*trav).properties as xmlAttrPtr,
                    b"name\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(name.is_null()) && php_zend_type_core::ptr_is_present((*name).children.is_null())
                    && !(*(*name).children).content.is_null()
                {
                    if zend_hash_str_add_ptr(
                            &raw mut (*ctx).messages,
                            (*(*name).children).content as *mut ::core::ffi::c_char,
                            xmlStrlen((*(*name).children).content) as size_t,
                            trav as *mut ::core::ffi::c_void,
                        )
                        .is_null()
                    {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: <message> '%s' already defined\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(*name).children).content,
                        );
                    }
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing WSDL: <message> has no name attribute\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            } else if node_is_equal_ex(
                trav,
                b"portType\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0
            {
                let mut name_0: xmlAttrPtr = get_attribute_ex(
                    (*trav).properties as xmlAttrPtr,
                    b"name\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(name_0.is_null()) && php_zend_type_core::ptr_is_present((*name_0).children.is_null())
                    && !(*(*name_0).children).content.is_null()
                {
                    if zend_hash_str_add_ptr(
                            &raw mut (*ctx).portTypes,
                            (*(*name_0).children).content as *mut ::core::ffi::c_char,
                            xmlStrlen((*(*name_0).children).content) as size_t,
                            trav as *mut ::core::ffi::c_void,
                        )
                        .is_null()
                    {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: <portType> '%s' already defined\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(*name_0).children).content,
                        );
                    }
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing WSDL: <portType> has no name attribute\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            } else if node_is_equal_ex(
                trav,
                b"binding\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0
            {
                let mut name_1: xmlAttrPtr = get_attribute_ex(
                    (*trav).properties as xmlAttrPtr,
                    b"name\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(name_1.is_null()) && php_zend_type_core::ptr_is_present((*name_1).children.is_null())
                    && !(*(*name_1).children).content.is_null()
                {
                    if zend_hash_str_add_ptr(
                            &raw mut (*ctx).bindings,
                            (*(*name_1).children).content as *mut ::core::ffi::c_char,
                            xmlStrlen((*(*name_1).children).content) as size_t,
                            trav as *mut ::core::ffi::c_void,
                        )
                        .is_null()
                    {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: <binding> '%s' already defined\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(*name_1).children).content,
                        );
                    }
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing WSDL: <binding> has no name attribute\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            } else if node_is_equal_ex(
                trav,
                b"service\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0
            {
                let mut name_2: xmlAttrPtr = get_attribute_ex(
                    (*trav).properties as xmlAttrPtr,
                    b"name\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(name_2.is_null()) && php_zend_type_core::ptr_is_present((*name_2).children.is_null())
                    && !(*(*name_2).children).content.is_null()
                {
                    if zend_hash_str_add_ptr(
                            &raw mut (*ctx).services,
                            (*(*name_2).children).content as *mut ::core::ffi::c_char,
                            xmlStrlen((*(*name_2).children).content) as size_t,
                            trav as *mut ::core::ffi::c_void,
                        )
                        .is_null()
                    {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: <service> '%s' already defined\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(*name_2).children).content,
                        );
                    }
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing WSDL: <service> has no name attribute\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            } else if node_is_equal_ex(
                trav,
                b"documentation\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) == 0
            {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present((*trav).name.is_null()) {
                        (*trav).name as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            trav = (*trav).next as xmlNodePtr;
        }
    }
}
unsafe extern "C" fn wsdl_soap_binding_header(
    mut ctx: *mut sdlCtx,
    mut header: xmlNodePtr,
    mut wsdl_soap_namespace: *mut ::core::ffi::c_char,
    mut fault: ::core::ffi::c_int,
) -> sdlSoapBindingFunctionHeaderPtr {
    let mut tmp: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut message: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut part: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut ctype: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut h: sdlSoapBindingFunctionHeaderPtr = ::core::ptr::null_mut::<
        _sdlSoapBindingFunctionHeader,
    >();
    tmp = get_attribute_ex(
        (*header).properties as xmlAttrPtr,
        b"message\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing WSDL: Missing message attribute for <header>\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    ctype = strrchr((*(*tmp).children).content as *mut ::core::ffi::c_char, ':' as i32);
    if php_zend_type_core::ptr_is_absent(ctype.is_null()) {
        ctype = (*(*tmp).children).content as *mut ::core::ffi::c_char;
    } else {
        ctype = ctype.offset(1);
    }
    message = zend_hash_str_find_ptr(&raw mut (*ctx).messages, ctype, strlen(ctype))
        as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(message.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing WSDL: Missing <message> with name '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*tmp).children).content,
        );
    }
    tmp = get_attribute_ex(
        (*header).properties as xmlAttrPtr,
        b"part\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing WSDL: Missing part attribute for <header>\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    part = get_node_with_attribute_ex(
        (*message).children as xmlNodePtr,
        b"part\0" as *const u8 as *const ::core::ffi::c_char,
        WSDL_NAMESPACE.as_ptr(),
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*tmp).children).content as *mut ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(part.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing WSDL: Missing part '%s' in <message>\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*tmp).children).content,
        );
    }
    h = (if 0 != 0 {
        if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize <= 8 as usize
        {
            _emalloc_8()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
            )
        } else {
            _emalloc_huge(
                ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
            )
        }
    } else {
        _emalloc(::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t)
    }) as sdlSoapBindingFunctionHeaderPtr;
    memset(
        h as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
    );
    (*h).name = _estrdup((*(*tmp).children).content as *mut ::core::ffi::c_char);
    tmp = get_attribute_ex(
        (*header).properties as xmlAttrPtr,
        b"use\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(tmp.is_null())
        && strncmp(
            (*(*tmp).children).content as *mut ::core::ffi::c_char,
            b"encoded\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
        ) == 0
    {
        (*h).use_0 = SOAP_ENCODED;
    } else {
        (*h).use_0 = SOAP_LITERAL;
    }
    tmp = get_attribute_ex(
        (*header).properties as xmlAttrPtr,
        b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        (*h).ns = _estrdup((*(*tmp).children).content as *mut ::core::ffi::c_char);
    }
    if (*h).use_0 as ::core::ffi::c_uint
        == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmp = get_attribute_ex(
            (*header).properties as xmlAttrPtr,
            b"encodingStyle\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_present(tmp.is_null()) {
            if strncmp(
                (*(*tmp).children).content as *mut ::core::ffi::c_char,
                SOAP_1_1_ENC_NAMESPACE.as_ptr(),
                ::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                (*h).encodingStyle = SOAP_ENCODING_1_1;
            } else if strncmp(
                (*(*tmp).children).content as *mut ::core::ffi::c_char,
                SOAP_1_2_ENC_NAMESPACE.as_ptr(),
                ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                (*h).encodingStyle = SOAP_ENCODING_1_2;
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing WSDL: Unknown encodingStyle '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*tmp).children).content,
                );
            }
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Unspecified encodingStyle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    tmp = get_attribute_ex(
        (*part).properties as xmlAttrPtr,
        b"type\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        (*h).encode = get_encoder_from_prefix(
            (*ctx).sdl,
            part,
            (*(*tmp).children).content,
        );
    } else {
        tmp = get_attribute_ex(
            (*part).properties as xmlAttrPtr,
            b"element\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_present(tmp.is_null()) {
            (*h).element = get_element((*ctx).sdl, part, (*(*tmp).children).content);
            if php_zend_type_core::ptr_is_present((*h).element.is_null()) {
                (*h).encode = (*(*h).element).encode;
                if php_zend_type_core::ptr_is_absent((*h).ns.is_null()) && !(*(*h).element).namens.is_null() {
                    (*h).ns = _estrdup((*(*h).element).namens);
                }
                if !(*(*h).element).name.is_null() {
                    _efree((*h).name as *mut ::core::ffi::c_void);
                    (*h).name = _estrdup((*(*h).element).name);
                }
            }
        }
    }
    if php_zend_type_core::value_is_zero(fault) {
        let mut trav: xmlNodePtr = (*header).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(trav.is_null()) {
            if node_is_equal_ex(
                trav,
                b"headerfault\0" as *const u8 as *const ::core::ffi::c_char,
                wsdl_soap_namespace,
            ) != 0
            {
                let mut hf: sdlSoapBindingFunctionHeaderPtr = wsdl_soap_binding_header(
                    ctx,
                    trav,
                    wsdl_soap_namespace,
                    1 as ::core::ffi::c_int,
                );
                let mut key: smart_str = smart_str {
                    s: ::core::ptr::null_mut::<zend_string>(),
                    a: 0,
                };
                if php_zend_type_core::ptr_is_absent((*h).headerfaults.is_null()) {
                    (*h).headerfaults = (if 0 != 0 {
                        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                        } else {
                            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                    }) as *mut HashTable;
                    _zend_hash_init(
                        (*h).headerfaults,
                        0 as uint32_t,
                        Some(delete_header as unsafe extern "C" fn(*mut zval) -> ()),
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                if php_zend_type_core::ptr_is_present((*hf).ns.is_null()) {
                    smart_str_appends(&raw mut key, (*hf).ns);
                    smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
                }
                smart_str_appends(&raw mut key, (*hf).name);
                smart_str_0(&raw mut key);
                if zend_hash_add_ptr(
                        (*h).headerfaults,
                        key.s as *mut zend_string,
                        hf as *mut ::core::ffi::c_void,
                    )
                    .is_null()
                {
                    delete_header_int(hf);
                }
                smart_str_free(&raw mut key);
            } else if is_wsdl_element(trav) != 0
                && node_is_equal_ex(
                    trav,
                    b"documentation\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ) == 0
            {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present((*trav).name.is_null()) {
                        (*trav).name as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            trav = (*trav).next as xmlNodePtr;
        }
    }
    return h;
}
unsafe extern "C" fn wsdl_soap_binding_body(
    mut ctx: *mut sdlCtx,
    mut node: xmlNodePtr,
    mut wsdl_soap_namespace: *mut ::core::ffi::c_char,
    mut binding: *mut sdlSoapBindingFunctionBody,
    mut params: *mut HashTable,
) {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    trav = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_ex(
            trav,
            b"body\0" as *const u8 as *const ::core::ffi::c_char,
            wsdl_soap_namespace,
        ) != 0
        {
            let mut body: xmlNodePtr = trav;
            let mut useAttribute: xmlAttrPtr = get_attribute_ex(
                (*body).properties as xmlAttrPtr,
                b"use\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(useAttribute.is_null())
                && strncmp(
                    (*(*useAttribute).children).content as *mut ::core::ffi::c_char,
                    b"literal\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
                ) == 0
            {
                (*binding).use_0 = SOAP_LITERAL;
            } else {
                (*binding).use_0 = SOAP_ENCODED;
            }
            let mut namespaceAttribute: xmlAttrPtr = get_attribute_ex(
                (*body).properties as xmlAttrPtr,
                b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(namespaceAttribute.is_null()) {
                (*binding).ns = _estrdup(
                    (*(*namespaceAttribute).children).content as *mut ::core::ffi::c_char,
                );
            }
            let mut partsAttribute: xmlAttrPtr = get_attribute_ex(
                (*body).properties as xmlAttrPtr,
                b"parts\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(partsAttribute.is_null()) {
                let mut ht: HashTable = _zend_array {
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
                let mut parts: *mut ::core::ffi::c_char = (*(*partsAttribute).children)
                    .content as *mut ::core::ffi::c_char;
                _zend_hash_init(
                    &raw mut ht,
                    0 as uint32_t,
                    Some(delete_parameter as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
                while *parts != 0 {
                    let mut param: sdlParamPtr = ::core::ptr::null_mut::<_sdlParam>();
                    let mut found: bool = false_0 != 0;
                    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    while *parts as ::core::ffi::c_int == ' ' as i32 {
                        parts = parts.offset(1);
                    }
                    if *parts as ::core::ffi::c_int == '\0' as i32 {
                        break;
                    }
                    end = strchr(parts, ' ' as i32);
                    if php_zend_type_core::ptr_is_present(end.is_null()) {
                        *end = '\0' as i32 as ::core::ffi::c_char;
                    }
                    let mut __ht: *const HashTable = params;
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
                        if !((zval_get_type(_z) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            param = (*_z).value.ptr as sdlParamPtr;
                            if php_zend_type_core::ptr_is_present((*param).paramName.is_null())
                                && strcmp(parts, (*param).paramName)
                                    == 0 as ::core::ffi::c_int
                            {
                                let mut x_param: sdlParamPtr = ::core::ptr::null_mut::<
                                    _sdlParam,
                                >();
                                x_param = (if 0 != 0 {
                                    if ::core::mem::size_of::<sdlParam>() as usize <= 8 as usize
                                    {
                                        _emalloc_8()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 16 as usize
                                    {
                                        _emalloc_16()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 24 as usize
                                    {
                                        _emalloc_24()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 32 as usize
                                    {
                                        _emalloc_32()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 40 as usize
                                    {
                                        _emalloc_40()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 48 as usize
                                    {
                                        _emalloc_48()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 56 as usize
                                    {
                                        _emalloc_56()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 64 as usize
                                    {
                                        _emalloc_64()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 80 as usize
                                    {
                                        _emalloc_80()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 96 as usize
                                    {
                                        _emalloc_96()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 112 as usize
                                    {
                                        _emalloc_112()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 128 as usize
                                    {
                                        _emalloc_128()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 160 as usize
                                    {
                                        _emalloc_160()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 192 as usize
                                    {
                                        _emalloc_192()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 224 as usize
                                    {
                                        _emalloc_224()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 256 as usize
                                    {
                                        _emalloc_256()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 320 as usize
                                    {
                                        _emalloc_320()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 384 as usize
                                    {
                                        _emalloc_384()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 448 as usize
                                    {
                                        _emalloc_448()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 512 as usize
                                    {
                                        _emalloc_512()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 640 as usize
                                    {
                                        _emalloc_640()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 768 as usize
                                    {
                                        _emalloc_768()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 896 as usize
                                    {
                                        _emalloc_896()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 1024 as usize
                                    {
                                        _emalloc_1024()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 1280 as usize
                                    {
                                        _emalloc_1280()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 1536 as usize
                                    {
                                        _emalloc_1536()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 1792 as usize
                                    {
                                        _emalloc_1792()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 2048 as usize
                                    {
                                        _emalloc_2048()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 2560 as usize
                                    {
                                        _emalloc_2560()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= 3072 as usize
                                    {
                                        _emalloc_3072()
                                    } else if ::core::mem::size_of::<sdlParam>() as usize
                                        <= ZEND_MM_MAX_LARGE_SIZE
                                    {
                                        _emalloc_large(::core::mem::size_of::<sdlParam>() as size_t)
                                    } else {
                                        _emalloc_huge(::core::mem::size_of::<sdlParam>() as size_t)
                                    }
                                } else {
                                    _emalloc(::core::mem::size_of::<sdlParam>() as size_t)
                                }) as sdlParamPtr;
                                *x_param = *param;
                                (*param).paramName = ::core::ptr::null_mut::<
                                    ::core::ffi::c_char,
                                >();
                                zend_hash_next_index_insert_ptr(
                                    &raw mut ht,
                                    x_param as *mut ::core::ffi::c_void,
                                );
                                found = true_0 != 0;
                                break;
                            }
                        }
                        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                            as *mut zval;
                        _count = _count.wrapping_sub(1);
                    }
                    if !found {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: Missing part '%s' in <message>\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            parts,
                        );
                    }
                    parts = parts.offset(strlen(parts) as isize);
                    if php_zend_type_core::ptr_is_present(end.is_null()) {
                        *end = ' ' as i32 as ::core::ffi::c_char;
                    }
                }
                zend_hash_destroy(params);
                *params = ht;
            }
            if (*binding).use_0 as ::core::ffi::c_uint
                == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut encodingStyleAttribute: xmlAttrPtr = get_attribute_ex(
                    (*body).properties as xmlAttrPtr,
                    b"encodingStyle\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(encodingStyleAttribute.is_null()) {
                    if strncmp(
                        (*(*encodingStyleAttribute).children).content
                            as *mut ::core::ffi::c_char,
                        SOAP_1_1_ENC_NAMESPACE.as_ptr(),
                        ::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t,
                    ) == 0 as ::core::ffi::c_int
                    {
                        (*binding).encodingStyle = SOAP_ENCODING_1_1;
                    } else if strncmp(
                        (*(*encodingStyleAttribute).children).content
                            as *mut ::core::ffi::c_char,
                        SOAP_1_2_ENC_NAMESPACE.as_ptr(),
                        ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                    ) == 0 as ::core::ffi::c_int
                    {
                        (*binding).encodingStyle = SOAP_ENCODING_1_2;
                    } else {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: Unknown encodingStyle '%s'\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(*encodingStyleAttribute).children).content,
                        );
                    }
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing WSDL: Unspecified encodingStyle\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
        } else if node_is_equal_ex(
            trav,
            b"header\0" as *const u8 as *const ::core::ffi::c_char,
            wsdl_soap_namespace,
        ) != 0
        {
            let mut h: sdlSoapBindingFunctionHeaderPtr = wsdl_soap_binding_header(
                ctx,
                trav,
                wsdl_soap_namespace,
                0 as ::core::ffi::c_int,
            );
            let mut key: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            if php_zend_type_core::ptr_is_absent((*binding).headers.is_null()) {
                (*binding).headers = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                }) as *mut HashTable;
                _zend_hash_init(
                    (*binding).headers,
                    0 as uint32_t,
                    Some(delete_header as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            if php_zend_type_core::ptr_is_present((*h).ns.is_null()) {
                smart_str_appends(&raw mut key, (*h).ns);
                smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
            }
            smart_str_appends(&raw mut key, (*h).name);
            smart_str_0(&raw mut key);
            if zend_hash_add_ptr(
                    (*binding).headers,
                    key.s as *mut zend_string,
                    h as *mut ::core::ffi::c_void,
                )
                .is_null()
            {
                delete_header_int(h);
            }
            smart_str_free(&raw mut key);
        } else if is_wsdl_element(trav) != 0
            && node_is_equal_ex(
                trav,
                b"documentation\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) == 0
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present((*trav).name.is_null()) {
                    (*trav).name as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
}
unsafe extern "C" fn wsdl_message(
    mut ctx: *const sdlCtx,
    mut message_name: *const xmlChar,
) -> *mut HashTable {
    let mut parameters: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ctype: *const ::core::ffi::c_char = strrchr(
        message_name as *const ::core::ffi::c_char,
        ':' as i32,
    );
    if php_zend_type_core::ptr_is_absent(ctype.is_null()) {
        ctype = message_name as *const ::core::ffi::c_char;
    } else {
        ctype = ctype.offset(1);
    }
    let mut message: xmlNodePtr = zend_hash_str_find_ptr(
        &raw const (*ctx).messages,
        ctype,
        strlen(ctype),
    ) as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(message.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing WSDL: Missing <message> with name '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            message_name as *const ::core::ffi::c_char,
        );
    }
    parameters = (if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        parameters,
        0 as uint32_t,
        Some(delete_parameter as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    let mut trav: xmlNodePtr = (*message).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        let mut type_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
        let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
        let mut param: sdlParamPtr = ::core::ptr::null_mut::<_sdlParam>();
        if php_zend_type_core::ptr_is_present((*trav).ns.is_null())
            && strcmp(
                (*(*trav).ns).href as *mut ::core::ffi::c_char,
                WSDL_NAMESPACE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Unexpected extensibility element <%s>\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present((*trav).name.is_null()) {
                    (*trav).name as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        if node_is_equal_ex(
            trav,
            b"documentation\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        ) != 0
        {
            trav = (*trav).next as xmlNodePtr;
        } else {
            if node_is_equal_ex(
                trav,
                b"part\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) == 0
            {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present((*trav).name.is_null()) {
                        (*trav).name as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            let mut part: xmlNodePtr = trav;
            param = (if 0 != 0 {
                if ::core::mem::size_of::<sdlParam>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlParam>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlParam>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlParam>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlParam>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlParam>() as size_t)
            }) as sdlParamPtr;
            memset(
                param as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlParam>() as size_t,
            );
            (*param).order = 0 as ::core::ffi::c_int;
            name = get_attribute_ex(
                (*part).properties as xmlAttrPtr,
                b"name\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_absent(name.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing WSDL: No name associated with <part> '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present((*message).name.is_null()) {
                        (*message).name as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            (*param).paramName = _estrdup(
                (*(*name).children).content as *mut ::core::ffi::c_char,
            );
            type_0 = get_attribute_ex(
                (*part).properties as xmlAttrPtr,
                b"type\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                (*param).encode = get_encoder_from_prefix(
                    (*ctx).sdl,
                    part,
                    (*(*type_0).children).content,
                );
            } else {
                let mut element: xmlAttrPtr = get_attribute_ex(
                    (*part).properties as xmlAttrPtr,
                    b"element\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(element.is_null()) {
                    (*param).element = get_element(
                        (*ctx).sdl,
                        part,
                        (*(*element).children).content,
                    );
                    if php_zend_type_core::ptr_is_present((*param).element.is_null()) {
                        (*param).encode = (*(*param).element).encode;
                    }
                }
            }
            zend_hash_next_index_insert_ptr(
                parameters,
                param as *mut ::core::ffi::c_void,
            );
            trav = (*trav).next as xmlNodePtr;
        }
    }
    return parameters;
}
unsafe extern "C" fn load_wsdl(
    mut this_ptr: *mut zval,
    mut struri: *mut ::core::ffi::c_char,
) -> sdlPtr {
    let mut ctx: sdlCtx = sdlCtx {
        sdl: ::core::ptr::null_mut::<_sdl>(),
        docs: _zend_array {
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
        messages: _zend_array {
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
        bindings: _zend_array {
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
        portTypes: _zend_array {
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
        services: _zend_array {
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
        attributes: ::core::ptr::null_mut::<HashTable>(),
        attributeGroups: ::core::ptr::null_mut::<HashTable>(),
        fixupInProgress: _zend_array {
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
        context: ::core::ptr::null_mut::<php_stream_context>(),
        old_header: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    };
    ctx.sdl = (if 0 != 0 {
        if ::core::mem::size_of::<sdl>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<sdl>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<sdl>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<sdl>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<sdl>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<sdl>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<sdl>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<sdl>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<sdl>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<sdl>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<sdl>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<sdl>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<sdl>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<sdl>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<sdl>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<sdl>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<sdl>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<sdl>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<sdl>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<sdl>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<sdl>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<sdl>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<sdl>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<sdl>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<sdl>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<sdl>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<sdl>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<sdl>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<sdl>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<sdl>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<sdl>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<sdl>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<sdl>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<sdl>() as size_t)
    }) as sdlPtr;
    memset(
        ctx.sdl as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdl>() as size_t,
    );
    (*ctx.sdl).source = _estrdup(struri);
    _zend_hash_init(
        &raw mut (*ctx.sdl).functions,
        0 as uint32_t,
        Some(delete_function as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut ctx.docs,
        0 as uint32_t,
        Some(delete_document as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut ctx.messages,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut ctx.bindings,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut ctx.portTypes,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut ctx.services,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let __orig_bailout_ptr = &raw mut __orig_bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        load_wsdl_ex(this_ptr, struri, &raw mut ctx, false_0 != 0);
        schema_pass2(&raw mut ctx);
        let mut n: uint32_t = zend_hash_num_elements(&raw mut ctx.services);
        if php_zend_type_core::value_is_zero(n) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Couldn't bind to service\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        zend_hash_internal_pointer_reset(&raw mut ctx.services);
        let mut i: uint32_t = 0 as uint32_t;
        while i < n {
            let mut service: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut tmp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut port: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut has_soap_port: bool = false_0 != 0;
            tmp = zend_hash_get_current_data_ptr_ex(
                &raw mut ctx.services,
                &raw mut ctx.services.nInternalPointer,
            ) as xmlNodePtr;
            service = tmp;
            trav = (*service).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(trav.is_null()) {
                let mut type_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                let mut bindingAttr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                let mut location: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                let mut portType: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                let mut operation: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                let mut address: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                let mut binding: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                let mut trav2: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                let mut ctype: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut tmpbinding: sdlBindingPtr = ::core::ptr::null_mut::<
                    _sdlBinding,
                >();
                let mut wsdl_soap_namespace: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                if is_wsdl_element(trav) == 0
                    || node_is_equal_ex(
                        trav,
                        b"documentation\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ) != 0
                {
                    trav = (*trav).next as xmlNodePtr;
                } else {
                    if node_is_equal_ex(
                        trav,
                        b"port\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ) == 0
                    {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if php_zend_type_core::ptr_is_present((*trav).name.is_null()) {
                                (*trav).name as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                    port = trav;
                    tmpbinding = (if 0 != 0 {
                        if ::core::mem::size_of::<sdlBinding>() as usize <= 8 as usize {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<sdlBinding>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<sdlBinding>() as size_t,
                            )
                        } else {
                            _emalloc_huge(::core::mem::size_of::<sdlBinding>() as size_t)
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<sdlBinding>() as size_t)
                    }) as sdlBindingPtr;
                    memset(
                        tmpbinding as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<sdlBinding>() as size_t,
                    );
                    bindingAttr = get_attribute_ex(
                        (*port).properties as xmlAttrPtr,
                        b"binding\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    if php_zend_type_core::ptr_is_absent(bindingAttr.is_null()) {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: No binding associated with <port>\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    address = ::core::ptr::null_mut::<xmlNode>();
                    trav2 = (*port).children as xmlNodePtr;
                    while php_zend_type_core::ptr_is_present(trav2.is_null()) {
                        if node_is_equal_ex(
                            trav2,
                            b"address\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ) != 0 && php_zend_type_core::ptr_is_present((*trav2).ns.is_null())
                        {
                            if strncmp(
                                (*(*trav2).ns).href as *mut ::core::ffi::c_char,
                                WSDL_SOAP11_NAMESPACE.as_ptr(),
                                ::core::mem::size_of::<[::core::ffi::c_char; 38]>()
                                    as size_t,
                            ) == 0
                            {
                                address = trav2;
                                wsdl_soap_namespace = WSDL_SOAP11_NAMESPACE.as_ptr()
                                    as *mut ::core::ffi::c_char;
                                (*tmpbinding).bindingType = BINDING_SOAP;
                            } else if strncmp(
                                (*(*trav2).ns).href as *mut ::core::ffi::c_char,
                                WSDL_SOAP12_NAMESPACE.as_ptr(),
                                ::core::mem::size_of::<[::core::ffi::c_char; 40]>()
                                    as size_t,
                            ) == 0
                            {
                                address = trav2;
                                wsdl_soap_namespace = WSDL_SOAP12_NAMESPACE.as_ptr()
                                    as *mut ::core::ffi::c_char;
                                (*tmpbinding).bindingType = BINDING_SOAP;
                            } else if strncmp(
                                (*(*trav2).ns).href as *mut ::core::ffi::c_char,
                                RPC_SOAP12_NAMESPACE.as_ptr(),
                                ::core::mem::size_of::<[::core::ffi::c_char; 35]>()
                                    as size_t,
                            ) == 0
                            {
                                address = trav2;
                                wsdl_soap_namespace = RPC_SOAP12_NAMESPACE.as_ptr()
                                    as *mut ::core::ffi::c_char;
                                (*tmpbinding).bindingType = BINDING_SOAP;
                            } else if strncmp(
                                (*(*trav2).ns).href as *mut ::core::ffi::c_char,
                                WSDL_HTTP11_NAMESPACE.as_ptr(),
                                ::core::mem::size_of::<[::core::ffi::c_char; 38]>()
                                    as size_t,
                            ) == 0
                            {
                                address = trav2;
                                (*tmpbinding).bindingType = BINDING_HTTP;
                            } else if strncmp(
                                (*(*trav2).ns).href as *mut ::core::ffi::c_char,
                                WSDL_HTTP12_NAMESPACE.as_ptr(),
                                ::core::mem::size_of::<[::core::ffi::c_char; 46]>()
                                    as size_t,
                            ) == 0
                            {
                                address = trav2;
                                (*tmpbinding).bindingType = BINDING_HTTP;
                            }
                        }
                        if trav2 != address && is_wsdl_element(trav2) != 0
                            && node_is_equal_ex(
                                trav2,
                                b"documentation\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            ) == 0
                        {
                            zend_error(
                                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                if php_zend_type_core::ptr_is_present((*trav2).name.is_null()) {
                                    (*trav2).name as *const ::core::ffi::c_char
                                } else {
                                    b"\0" as *const u8 as *const ::core::ffi::c_char
                                },
                            );
                        }
                        trav2 = (*trav2).next as xmlNodePtr;
                    }
                    if php_zend_type_core::ptr_is_absent(address.is_null())
                        || (*tmpbinding).bindingType as ::core::ffi::c_uint
                            == BINDING_HTTP as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        if php_zend_type_core::value_is_nonzero(has_soap_port as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present((*trav).next.is_null())
                            || i < n.wrapping_sub(1 as uint32_t)
                        {
                            _efree(tmpbinding as *mut ::core::ffi::c_void);
                            trav = (*trav).next as xmlNodePtr;
                            continue;
                        } else if php_zend_type_core::ptr_is_absent(address.is_null()) {
                            zend_error(
                                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                b"SOAP-ERROR: Parsing WSDL: No address associated with <port>\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    has_soap_port = true_0 != 0;
                    location = get_attribute_ex(
                        (*address).properties as xmlAttrPtr,
                        b"location\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    if php_zend_type_core::ptr_is_absent(location.is_null()) {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: No location associated with <port>\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    (*tmpbinding).location = _estrdup(
                        (*(*location).children).content as *mut ::core::ffi::c_char,
                    );
                    ctype = strrchr(
                        (*(*bindingAttr).children).content as *mut ::core::ffi::c_char,
                        ':' as i32,
                    );
                    if php_zend_type_core::ptr_is_absent(ctype.is_null()) {
                        ctype = (*(*bindingAttr).children).content
                            as *mut ::core::ffi::c_char;
                    } else {
                        ctype = ctype.offset(1);
                    }
                    tmp = zend_hash_str_find_ptr(
                        &raw mut ctx.bindings,
                        ctype,
                        strlen(ctype),
                    ) as xmlNodePtr;
                    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: No <binding> element with name '%s'\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            ctype,
                        );
                    }
                    binding = tmp;
                    if (*tmpbinding).bindingType as ::core::ffi::c_uint
                        == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        let mut soapBinding: sdlSoapBindingPtr = ::core::ptr::null_mut::<
                            _sdlSoapBinding,
                        >();
                        let mut soapBindingNode: xmlNodePtr = ::core::ptr::null_mut::<
                            xmlNode,
                        >();
                        soapBinding = (if 0 != 0 {
                            if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ::core::mem::size_of::<sdlSoapBinding>() as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ::core::mem::size_of::<sdlSoapBinding>() as size_t,
                                )
                            }
                        } else {
                            _emalloc(::core::mem::size_of::<sdlSoapBinding>() as size_t)
                        }) as sdlSoapBindingPtr;
                        memset(
                            soapBinding as *mut ::core::ffi::c_void,
                            0 as ::core::ffi::c_int,
                            ::core::mem::size_of::<sdlSoapBinding>() as size_t,
                        );
                        (*soapBinding).style = SOAP_DOCUMENT;
                        soapBindingNode = get_node_ex(
                            (*binding).children as xmlNodePtr,
                            b"binding\0" as *const u8 as *const ::core::ffi::c_char,
                            wsdl_soap_namespace,
                        );
                        if php_zend_type_core::ptr_is_present(soapBindingNode.is_null()) {
                            let mut styleAttribute: xmlAttrPtr = get_attribute_ex(
                                (*soapBindingNode).properties as xmlAttrPtr,
                                b"style\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            if php_zend_type_core::ptr_is_present(styleAttribute.is_null())
                                && strncmp(
                                    (*(*styleAttribute).children).content
                                        as *mut ::core::ffi::c_char,
                                    b"rpc\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
                                ) == 0
                            {
                                (*soapBinding).style = SOAP_RPC;
                            }
                            let mut transportAttribute: xmlAttrPtr = get_attribute_ex(
                                (*soapBindingNode).properties as xmlAttrPtr,
                                b"transport\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            if php_zend_type_core::ptr_is_present(transportAttribute.is_null()) {
                                if strncmp(
                                    (*(*transportAttribute).children).content
                                        as *mut ::core::ffi::c_char,
                                    WSDL_HTTP_TRANSPORT.as_ptr(),
                                    ::core::mem::size_of::<[::core::ffi::c_char; 37]>()
                                        as size_t,
                                ) == 0 as ::core::ffi::c_int
                                {
                                    (*soapBinding).transport = SOAP_TRANSPORT_HTTP;
                                } else {
                                    _efree(soapBinding as *mut ::core::ffi::c_void);
                                    _efree((*tmpbinding).location as *mut ::core::ffi::c_void);
                                    _efree(tmpbinding as *mut ::core::ffi::c_void);
                                    trav = (*trav).next as xmlNodePtr;
                                    continue;
                                }
                            }
                        }
                        (*tmpbinding).bindingAttributes = soapBinding
                            as *mut ::core::ffi::c_void;
                    }
                    name = get_attribute_ex(
                        (*binding).properties as xmlAttrPtr,
                        b"name\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    if php_zend_type_core::ptr_is_absent(name.is_null()) {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: Missing 'name' attribute for <binding>\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    (*tmpbinding).name = _estrdup(
                        (*(*name).children).content as *mut ::core::ffi::c_char,
                    );
                    type_0 = get_attribute_ex(
                        (*binding).properties as xmlAttrPtr,
                        b"type\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    if php_zend_type_core::ptr_is_absent(type_0.is_null()) {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: Missing 'type' attribute for <binding>\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    ctype = strchr(
                        (*(*type_0).children).content as *mut ::core::ffi::c_char,
                        ':' as i32,
                    );
                    if php_zend_type_core::ptr_is_absent(ctype.is_null()) {
                        ctype = (*(*type_0).children).content
                            as *mut ::core::ffi::c_char;
                    } else {
                        ctype = ctype.offset(1);
                    }
                    tmp = zend_hash_str_find_ptr(
                        &raw mut ctx.portTypes,
                        ctype,
                        strlen(ctype),
                    ) as xmlNodePtr;
                    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Parsing WSDL: Missing <portType> with name '%s'\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(*name).children).content,
                        );
                    }
                    portType = tmp;
                    trav2 = (*binding).children as xmlNodePtr;
                    while php_zend_type_core::ptr_is_present(trav2.is_null()) {
                        let mut function: sdlFunctionPtr = ::core::ptr::null_mut::<
                            _sdlFunction,
                        >();
                        let mut input: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                        let mut output: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                        let mut fault: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                        let mut portTypeOperation: xmlNodePtr = ::core::ptr::null_mut::<
                            xmlNode,
                        >();
                        let mut trav3: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                        let mut op_name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                        let mut paramOrder: xmlAttrPtr = ::core::ptr::null_mut::<
                            xmlAttr,
                        >();
                        if (*tmpbinding).bindingType as ::core::ffi::c_uint
                            == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                            && node_is_equal_ex(
                                trav2,
                                b"binding\0" as *const u8 as *const ::core::ffi::c_char,
                                wsdl_soap_namespace,
                            ) != 0 || is_wsdl_element(trav2) == 0
                            || node_is_equal_ex(
                                trav2,
                                b"documentation\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            ) != 0
                        {
                            trav2 = (*trav2).next as xmlNodePtr;
                        } else {
                            if node_is_equal_ex(
                                trav2,
                                b"operation\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            ) == 0
                            {
                                zend_error(
                                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                    b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    if php_zend_type_core::ptr_is_present((*trav2).name.is_null()) {
                                        (*trav2).name as *const ::core::ffi::c_char
                                    } else {
                                        b"\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                            }
                            operation = trav2;
                            op_name = get_attribute_ex(
                                (*operation).properties as xmlAttrPtr,
                                b"name\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            if php_zend_type_core::ptr_is_absent(op_name.is_null()) {
                                zend_error(
                                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                    b"SOAP-ERROR: Parsing WSDL: Missing 'name' attribute for <operation>\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                            trav3 = (*operation).children as xmlNodePtr;
                            while php_zend_type_core::ptr_is_present(trav3.is_null()) {
                                if !((*tmpbinding).bindingType as ::core::ffi::c_uint
                                    == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                                    && node_is_equal_ex(
                                        trav3,
                                        b"operation\0" as *const u8 as *const ::core::ffi::c_char,
                                        wsdl_soap_namespace,
                                    ) != 0)
                                {
                                    if is_wsdl_element(trav3) != 0
                                        && node_is_equal_ex(
                                            trav3,
                                            b"input\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ) == 0
                                        && node_is_equal_ex(
                                            trav3,
                                            b"output\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ) == 0
                                        && node_is_equal_ex(
                                            trav3,
                                            b"fault\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ) == 0
                                        && node_is_equal_ex(
                                            trav3,
                                            b"documentation\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        ) == 0
                                    {
                                        zend_error(
                                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                            b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            if php_zend_type_core::ptr_is_present((*trav3).name.is_null()) {
                                                (*trav3).name as *const ::core::ffi::c_char
                                            } else {
                                                b"\0" as *const u8 as *const ::core::ffi::c_char
                                            },
                                        );
                                    }
                                }
                                trav3 = (*trav3).next as xmlNodePtr;
                            }
                            portTypeOperation = get_node_with_attribute_ex(
                                (*portType).children as xmlNodePtr,
                                b"operation\0" as *const u8 as *const ::core::ffi::c_char,
                                WSDL_NAMESPACE.as_ptr(),
                                b"name\0" as *const u8 as *const ::core::ffi::c_char,
                                (*(*op_name).children).content as *mut ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            if php_zend_type_core::ptr_is_absent(portTypeOperation.is_null()) {
                                zend_error(
                                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                    b"SOAP-ERROR: Parsing WSDL: Missing <portType>/<operation> with name '%s'\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*(*op_name).children).content,
                                );
                            }
                            function = (if 0 != 0 {
                                if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<sdlFunction>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<sdlFunction>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        ::core::mem::size_of::<sdlFunction>() as size_t,
                                    )
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<sdlFunction>() as size_t)
                            }) as sdlFunctionPtr;
                            memset(
                                function as *mut ::core::ffi::c_void,
                                0 as ::core::ffi::c_int,
                                ::core::mem::size_of::<sdlFunction>() as size_t,
                            );
                            (*function).functionName = _estrdup(
                                (*(*op_name).children).content as *mut ::core::ffi::c_char,
                            );
                            if (*tmpbinding).bindingType as ::core::ffi::c_uint
                                == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                let mut soapFunctionBinding: sdlSoapBindingFunctionPtr = ::core::ptr::null_mut::<
                                    _sdlSoapBindingFunction,
                                >();
                                let mut soapBinding_0: sdlSoapBindingPtr = ::core::ptr::null_mut::<
                                    _sdlSoapBinding,
                                >();
                                let mut soapOperation: xmlNodePtr = ::core::ptr::null_mut::<
                                    xmlNode,
                                >();
                                soapFunctionBinding = (if 0 != 0 {
                                    if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                                        <= 8 as usize
                                    {
                                        _emalloc_8()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 16 as usize
                                    {
                                        _emalloc_16()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 24 as usize
                                    {
                                        _emalloc_24()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 32 as usize
                                    {
                                        _emalloc_32()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 40 as usize
                                    {
                                        _emalloc_40()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 48 as usize
                                    {
                                        _emalloc_48()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 56 as usize
                                    {
                                        _emalloc_56()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 64 as usize
                                    {
                                        _emalloc_64()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 80 as usize
                                    {
                                        _emalloc_80()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 96 as usize
                                    {
                                        _emalloc_96()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 112 as usize
                                    {
                                        _emalloc_112()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 128 as usize
                                    {
                                        _emalloc_128()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 160 as usize
                                    {
                                        _emalloc_160()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 192 as usize
                                    {
                                        _emalloc_192()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 224 as usize
                                    {
                                        _emalloc_224()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 256 as usize
                                    {
                                        _emalloc_256()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 320 as usize
                                    {
                                        _emalloc_320()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 384 as usize
                                    {
                                        _emalloc_384()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 448 as usize
                                    {
                                        _emalloc_448()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 512 as usize
                                    {
                                        _emalloc_512()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 640 as usize
                                    {
                                        _emalloc_640()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 768 as usize
                                    {
                                        _emalloc_768()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 896 as usize
                                    {
                                        _emalloc_896()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 1024 as usize
                                    {
                                        _emalloc_1024()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 1280 as usize
                                    {
                                        _emalloc_1280()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 1536 as usize
                                    {
                                        _emalloc_1536()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 1792 as usize
                                    {
                                        _emalloc_1792()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 2048 as usize
                                    {
                                        _emalloc_2048()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 2560 as usize
                                    {
                                        _emalloc_2560()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= 3072 as usize
                                    {
                                        _emalloc_3072()
                                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>()
                                        as usize <= ZEND_MM_MAX_LARGE_SIZE
                                    {
                                        _emalloc_large(
                                            ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
                                        )
                                    } else {
                                        _emalloc_huge(
                                            ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
                                        )
                                    }
                                } else {
                                    _emalloc(
                                        ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
                                    )
                                }) as sdlSoapBindingFunctionPtr;
                                memset(
                                    soapFunctionBinding as *mut ::core::ffi::c_void,
                                    0 as ::core::ffi::c_int,
                                    ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
                                );
                                soapBinding_0 = (*tmpbinding).bindingAttributes
                                    as sdlSoapBindingPtr;
                                (*soapFunctionBinding).style = (*soapBinding_0).style;
                                soapOperation = get_node_ex(
                                    (*operation).children as xmlNodePtr,
                                    b"operation\0" as *const u8 as *const ::core::ffi::c_char,
                                    wsdl_soap_namespace,
                                );
                                if php_zend_type_core::ptr_is_present(soapOperation.is_null()) {
                                    let mut soapActionAttribute: xmlAttrPtr = get_attribute_ex(
                                        (*soapOperation).properties as xmlAttrPtr,
                                        b"soapAction\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    if php_zend_type_core::ptr_is_present(soapActionAttribute.is_null()) {
                                        (*soapFunctionBinding).soapAction = _estrdup(
                                            (*(*soapActionAttribute).children).content
                                                as *mut ::core::ffi::c_char,
                                        );
                                    }
                                    let mut styleAttribute_0: xmlAttrPtr = get_attribute_ex(
                                        (*soapOperation).properties as xmlAttrPtr,
                                        b"style\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    if php_zend_type_core::ptr_is_present(styleAttribute_0.is_null()) {
                                        if strncmp(
                                            (*(*styleAttribute_0).children).content
                                                as *mut ::core::ffi::c_char,
                                            b"rpc\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
                                        ) == 0
                                        {
                                            (*soapFunctionBinding).style = SOAP_RPC;
                                        } else {
                                            (*soapFunctionBinding).style = SOAP_DOCUMENT;
                                        }
                                    } else {
                                        (*soapFunctionBinding).style = (*soapBinding_0).style;
                                    }
                                }
                                (*function).bindingAttributes = soapFunctionBinding
                                    as *mut ::core::ffi::c_void;
                            }
                            input = get_node_ex(
                                (*portTypeOperation).children as xmlNodePtr,
                                b"input\0" as *const u8 as *const ::core::ffi::c_char,
                                WSDL_NAMESPACE.as_ptr(),
                            );
                            if php_zend_type_core::ptr_is_present(input.is_null()) {
                                let mut message: xmlAttrPtr = ::core::ptr::null_mut::<
                                    xmlAttr,
                                >();
                                message = get_attribute_ex(
                                    (*input).properties as xmlAttrPtr,
                                    b"message\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(message.is_null()) {
                                    zend_error(
                                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                        b"SOAP-ERROR: Parsing WSDL: Missing name for <input> of '%s'\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*(*op_name).children).content,
                                    );
                                }
                                (*function).requestParameters = wsdl_message(
                                    &raw mut ctx,
                                    (*(*message).children).content,
                                );
                                (*function).requestName = _estrdup(
                                    (*function).functionName,
                                );
                                if (*tmpbinding).bindingType as ::core::ffi::c_uint
                                    == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    input = get_node_ex(
                                        (*operation).children as xmlNodePtr,
                                        b"input\0" as *const u8 as *const ::core::ffi::c_char,
                                        WSDL_NAMESPACE.as_ptr(),
                                    );
                                    if php_zend_type_core::ptr_is_present(input.is_null()) {
                                        let mut soapFunctionBinding_0: sdlSoapBindingFunctionPtr = (*function)
                                            .bindingAttributes as sdlSoapBindingFunctionPtr;
                                        wsdl_soap_binding_body(
                                            &raw mut ctx,
                                            input,
                                            wsdl_soap_namespace,
                                            &raw mut (*soapFunctionBinding_0).input,
                                            (*function).requestParameters,
                                        );
                                    }
                                }
                            }
                            output = get_node_ex(
                                (*portTypeOperation).children as xmlNodePtr,
                                b"output\0" as *const u8 as *const ::core::ffi::c_char,
                                WSDL_NAMESPACE.as_ptr(),
                            );
                            if php_zend_type_core::ptr_is_present(output.is_null()) {
                                let mut message_0: xmlAttrPtr = ::core::ptr::null_mut::<
                                    xmlAttr,
                                >();
                                message_0 = get_attribute_ex(
                                    (*output).properties as xmlAttrPtr,
                                    b"message\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(message_0.is_null()) {
                                    zend_error(
                                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                        b"SOAP-ERROR: Parsing WSDL: Missing name for <output> of '%s'\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*(*op_name).children).content,
                                    );
                                }
                                (*function).responseParameters = wsdl_message(
                                    &raw mut ctx,
                                    (*(*message_0).children).content,
                                );
                                let mut len: size_t = strlen((*function).functionName);
                                (*function).responseName = (if 0 != 0 {
                                    if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 8 as size_t
                                    {
                                        _emalloc_8()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 16 as size_t
                                    {
                                        _emalloc_16()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 24 as size_t
                                    {
                                        _emalloc_24()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 32 as size_t
                                    {
                                        _emalloc_32()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 40 as size_t
                                    {
                                        _emalloc_40()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 48 as size_t
                                    {
                                        _emalloc_48()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 56 as size_t
                                    {
                                        _emalloc_56()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 64 as size_t
                                    {
                                        _emalloc_64()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 80 as size_t
                                    {
                                        _emalloc_80()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 96 as size_t
                                    {
                                        _emalloc_96()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 112 as size_t
                                    {
                                        _emalloc_112()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 128 as size_t
                                    {
                                        _emalloc_128()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 160 as size_t
                                    {
                                        _emalloc_160()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 192 as size_t
                                    {
                                        _emalloc_192()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 224 as size_t
                                    {
                                        _emalloc_224()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 256 as size_t
                                    {
                                        _emalloc_256()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 320 as size_t
                                    {
                                        _emalloc_320()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 384 as size_t
                                    {
                                        _emalloc_384()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 448 as size_t
                                    {
                                        _emalloc_448()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 512 as size_t
                                    {
                                        _emalloc_512()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 640 as size_t
                                    {
                                        _emalloc_640()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 768 as size_t
                                    {
                                        _emalloc_768()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 896 as size_t
                                    {
                                        _emalloc_896()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 1024 as size_t
                                    {
                                        _emalloc_1024()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 1280 as size_t
                                    {
                                        _emalloc_1280()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 1536 as size_t
                                    {
                                        _emalloc_1536()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 1792 as size_t
                                    {
                                        _emalloc_1792()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 2048 as size_t
                                    {
                                        _emalloc_2048()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 2560 as size_t
                                    {
                                        _emalloc_2560()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= 3072 as size_t
                                    {
                                        _emalloc_3072()
                                    } else if len
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                        ) <= ZEND_MM_MAX_LARGE_SIZE
                                    {
                                        _emalloc_large(
                                            len
                                                .wrapping_add(
                                                    ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                                ),
                                        )
                                    } else {
                                        _emalloc_huge(
                                            len
                                                .wrapping_add(
                                                    ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                                ),
                                        )
                                    }
                                } else {
                                    _emalloc(
                                        len
                                            .wrapping_add(
                                                ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                            ),
                                    )
                                }) as *mut ::core::ffi::c_char;
                                memcpy(
                                    (*function).responseName as *mut ::core::ffi::c_void,
                                    (*function).functionName as *const ::core::ffi::c_void,
                                    len,
                                );
                                memcpy(
                                    (*function).responseName.offset(len as isize)
                                        as *mut ::core::ffi::c_void,
                                    b"Response\0" as *const u8 as *const ::core::ffi::c_char
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                                );
                                if (*tmpbinding).bindingType as ::core::ffi::c_uint
                                    == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    output = get_node_ex(
                                        (*operation).children as xmlNodePtr,
                                        b"output\0" as *const u8 as *const ::core::ffi::c_char,
                                        WSDL_NAMESPACE.as_ptr(),
                                    );
                                    if php_zend_type_core::ptr_is_present(output.is_null()) {
                                        let mut soapFunctionBinding_1: sdlSoapBindingFunctionPtr = (*function)
                                            .bindingAttributes as sdlSoapBindingFunctionPtr;
                                        wsdl_soap_binding_body(
                                            &raw mut ctx,
                                            output,
                                            wsdl_soap_namespace,
                                            &raw mut (*soapFunctionBinding_1).output,
                                            (*function).responseParameters,
                                        );
                                    }
                                }
                            }
                            paramOrder = get_attribute_ex(
                                (*portTypeOperation).properties as xmlAttrPtr,
                                b"parameterOrder\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            php_zend_type_core::ptr_is_present(paramOrder.is_null());
                            fault = (*portTypeOperation).children as xmlNodePtr;
                            while php_zend_type_core::ptr_is_present(fault.is_null()) {
                                if node_is_equal_ex(
                                    fault,
                                    b"fault\0" as *const u8 as *const ::core::ffi::c_char,
                                    WSDL_NAMESPACE.as_ptr(),
                                ) != 0
                                {
                                    let mut message_1: xmlAttrPtr = ::core::ptr::null_mut::<
                                        xmlAttr,
                                    >();
                                    let mut f: sdlFaultPtr = ::core::ptr::null_mut::<
                                        _sdlFault,
                                    >();
                                    let mut faultNameAttribute: xmlAttrPtr = get_attribute_ex(
                                        (*fault).properties as xmlAttrPtr,
                                        b"name\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    if php_zend_type_core::ptr_is_absent(faultNameAttribute.is_null()) {
                                        zend_error(
                                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                            b"SOAP-ERROR: Parsing WSDL: Missing name for <fault> of '%s'\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*(*op_name).children).content,
                                        );
                                    }
                                    message_1 = get_attribute_ex(
                                        (*fault).properties as xmlAttrPtr,
                                        b"message\0" as *const u8 as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    if php_zend_type_core::ptr_is_absent(message_1.is_null()) {
                                        zend_error(
                                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                            b"SOAP-ERROR: Parsing WSDL: Missing name for <output> of '%s'\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*(*op_name).children).content,
                                        );
                                    }
                                    f = (if 0 != 0 {
                                        if ::core::mem::size_of::<sdlFault>() as usize <= 8 as usize
                                        {
                                            _emalloc_8()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 16 as usize
                                        {
                                            _emalloc_16()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 24 as usize
                                        {
                                            _emalloc_24()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 32 as usize
                                        {
                                            _emalloc_32()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 40 as usize
                                        {
                                            _emalloc_40()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 48 as usize
                                        {
                                            _emalloc_48()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 56 as usize
                                        {
                                            _emalloc_56()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 64 as usize
                                        {
                                            _emalloc_64()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 80 as usize
                                        {
                                            _emalloc_80()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 96 as usize
                                        {
                                            _emalloc_96()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 112 as usize
                                        {
                                            _emalloc_112()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 128 as usize
                                        {
                                            _emalloc_128()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 160 as usize
                                        {
                                            _emalloc_160()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 192 as usize
                                        {
                                            _emalloc_192()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 224 as usize
                                        {
                                            _emalloc_224()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 256 as usize
                                        {
                                            _emalloc_256()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 320 as usize
                                        {
                                            _emalloc_320()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 384 as usize
                                        {
                                            _emalloc_384()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 448 as usize
                                        {
                                            _emalloc_448()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 512 as usize
                                        {
                                            _emalloc_512()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 640 as usize
                                        {
                                            _emalloc_640()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 768 as usize
                                        {
                                            _emalloc_768()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 896 as usize
                                        {
                                            _emalloc_896()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 1024 as usize
                                        {
                                            _emalloc_1024()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 1280 as usize
                                        {
                                            _emalloc_1280()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 1536 as usize
                                        {
                                            _emalloc_1536()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 1792 as usize
                                        {
                                            _emalloc_1792()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 2048 as usize
                                        {
                                            _emalloc_2048()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 2560 as usize
                                        {
                                            _emalloc_2560()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= 3072 as usize
                                        {
                                            _emalloc_3072()
                                        } else if ::core::mem::size_of::<sdlFault>() as usize
                                            <= ZEND_MM_MAX_LARGE_SIZE
                                        {
                                            _emalloc_large(::core::mem::size_of::<sdlFault>() as size_t)
                                        } else {
                                            _emalloc_huge(::core::mem::size_of::<sdlFault>() as size_t)
                                        }
                                    } else {
                                        _emalloc(::core::mem::size_of::<sdlFault>() as size_t)
                                    }) as sdlFaultPtr;
                                    memset(
                                        f as *mut ::core::ffi::c_void,
                                        0 as ::core::ffi::c_int,
                                        ::core::mem::size_of::<sdlFault>() as size_t,
                                    );
                                    (*f).name = _estrdup(
                                        (*(*faultNameAttribute).children).content
                                            as *mut ::core::ffi::c_char,
                                    );
                                    (*f).details = wsdl_message(
                                        &raw mut ctx,
                                        (*(*message_1).children).content,
                                    );
                                    if php_zend_type_core::ptr_is_absent((*f).details.is_null())
                                        || zend_hash_num_elements((*f).details) > 1 as uint32_t
                                    {
                                        zend_error(
                                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                            b"SOAP-ERROR: Parsing WSDL: The fault message '%s' must have a single part\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*(*message_1).children).content,
                                        );
                                    }
                                    if (*tmpbinding).bindingType as ::core::ffi::c_uint
                                        == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                                    {
                                        let mut soapFault: xmlNodePtr = get_node_with_attribute_ex(
                                            (*operation).children as xmlNodePtr,
                                            b"fault\0" as *const u8 as *const ::core::ffi::c_char,
                                            WSDL_NAMESPACE.as_ptr(),
                                            b"name\0" as *const u8 as *const ::core::ffi::c_char,
                                            (*f).name,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        if php_zend_type_core::ptr_is_present(soapFault.is_null()) {
                                            let mut faultNodes: xmlNodePtr = (*soapFault).children
                                                as xmlNodePtr;
                                            while php_zend_type_core::ptr_is_present(faultNodes.is_null()) {
                                                if node_is_equal_ex(
                                                    faultNodes,
                                                    b"fault\0" as *const u8 as *const ::core::ffi::c_char,
                                                    wsdl_soap_namespace,
                                                ) != 0
                                                {
                                                    let mut faultBinding: sdlSoapBindingFunctionFaultPtr = ::core::ptr::null_mut::<
                                                        _sdlSoapBindingFunctionFault,
                                                    >();
                                                    (*f).bindingAttributes = if 0 != 0 {
                                                        if ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                                            as usize <= 8 as usize
                                                        {
                                                            _emalloc_8()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 16 as usize
                                                        {
                                                            _emalloc_16()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 24 as usize
                                                        {
                                                            _emalloc_24()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 32 as usize
                                                        {
                                                            _emalloc_32()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 40 as usize
                                                        {
                                                            _emalloc_40()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 48 as usize
                                                        {
                                                            _emalloc_48()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 56 as usize
                                                        {
                                                            _emalloc_56()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 64 as usize
                                                        {
                                                            _emalloc_64()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 80 as usize
                                                        {
                                                            _emalloc_80()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 96 as usize
                                                        {
                                                            _emalloc_96()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 112 as usize
                                                        {
                                                            _emalloc_112()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 128 as usize
                                                        {
                                                            _emalloc_128()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 160 as usize
                                                        {
                                                            _emalloc_160()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 192 as usize
                                                        {
                                                            _emalloc_192()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 224 as usize
                                                        {
                                                            _emalloc_224()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 256 as usize
                                                        {
                                                            _emalloc_256()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 320 as usize
                                                        {
                                                            _emalloc_320()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 384 as usize
                                                        {
                                                            _emalloc_384()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 448 as usize
                                                        {
                                                            _emalloc_448()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 512 as usize
                                                        {
                                                            _emalloc_512()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 640 as usize
                                                        {
                                                            _emalloc_640()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 768 as usize
                                                        {
                                                            _emalloc_768()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 896 as usize
                                                        {
                                                            _emalloc_896()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 1024 as usize
                                                        {
                                                            _emalloc_1024()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 1280 as usize
                                                        {
                                                            _emalloc_1280()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 1536 as usize
                                                        {
                                                            _emalloc_1536()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 1792 as usize
                                                        {
                                                            _emalloc_1792()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 2048 as usize
                                                        {
                                                            _emalloc_2048()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 2560 as usize
                                                        {
                                                            _emalloc_2560()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= 3072 as usize
                                                        {
                                                            _emalloc_3072()
                                                        } else if ::core::mem::size_of::<
                                                            sdlSoapBindingFunctionFault,
                                                        >() as usize <= ZEND_MM_MAX_LARGE_SIZE
                                                        {
                                                            _emalloc_large(
                                                                ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                                                    as size_t,
                                                            )
                                                        } else {
                                                            _emalloc_huge(
                                                                ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                                                    as size_t,
                                                            )
                                                        }
                                                    } else {
                                                        _emalloc(
                                                            ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                                                as size_t,
                                                        )
                                                    };
                                                    faultBinding = (*f).bindingAttributes
                                                        as sdlSoapBindingFunctionFaultPtr;
                                                    memset(
                                                        (*f).bindingAttributes,
                                                        0 as ::core::ffi::c_int,
                                                        ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                                            as size_t,
                                                    );
                                                    let mut faultUseAttribute: xmlAttrPtr = get_attribute_ex(
                                                        (*faultNodes).properties as xmlAttrPtr,
                                                        b"use\0" as *const u8 as *const ::core::ffi::c_char,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    if php_zend_type_core::ptr_is_present(faultUseAttribute.is_null())
                                                        && strncmp(
                                                            (*(*faultUseAttribute).children).content
                                                                as *mut ::core::ffi::c_char,
                                                            b"encoded\0" as *const u8 as *const ::core::ffi::c_char,
                                                            ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
                                                        ) == 0
                                                    {
                                                        (*faultBinding).use_0 = SOAP_ENCODED;
                                                    } else {
                                                        (*faultBinding).use_0 = SOAP_LITERAL;
                                                    }
                                                    let mut faultNamespaceAttribute: xmlAttrPtr = get_attribute_ex(
                                                        (*faultNodes).properties as xmlAttrPtr,
                                                        b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    if php_zend_type_core::ptr_is_present(faultNamespaceAttribute.is_null()) {
                                                        (*faultBinding).ns = _estrdup(
                                                            (*(*faultNamespaceAttribute).children).content
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                    if (*faultBinding).use_0 as ::core::ffi::c_uint
                                                        == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
                                                    {
                                                        let mut faultEncodingStyleAttribute: xmlAttrPtr = get_attribute_ex(
                                                            (*faultNodes).properties as xmlAttrPtr,
                                                            b"encodingStyle\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        if php_zend_type_core::ptr_is_present(faultEncodingStyleAttribute.is_null()) {
                                                            if strncmp(
                                                                (*(*faultEncodingStyleAttribute).children).content
                                                                    as *mut ::core::ffi::c_char,
                                                                SOAP_1_1_ENC_NAMESPACE.as_ptr(),
                                                                ::core::mem::size_of::<[::core::ffi::c_char; 42]>()
                                                                    as size_t,
                                                            ) == 0 as ::core::ffi::c_int
                                                            {
                                                                (*faultBinding).encodingStyle = SOAP_ENCODING_1_1;
                                                            } else if strncmp(
                                                                (*(*faultEncodingStyleAttribute).children).content
                                                                    as *mut ::core::ffi::c_char,
                                                                SOAP_1_2_ENC_NAMESPACE.as_ptr(),
                                                                ::core::mem::size_of::<[::core::ffi::c_char; 40]>()
                                                                    as size_t,
                                                            ) == 0 as ::core::ffi::c_int
                                                            {
                                                                (*faultBinding).encodingStyle = SOAP_ENCODING_1_2;
                                                            } else {
                                                                zend_error(
                                                                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                                                    b"SOAP-ERROR: Parsing WSDL: Unknown encodingStyle '%s'\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    (*(*faultEncodingStyleAttribute).children).content,
                                                                );
                                                            }
                                                        } else {
                                                            zend_error(
                                                                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                                                b"SOAP-ERROR: Parsing WSDL: Unspecified encodingStyle\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    }
                                                } else if is_wsdl_element(faultNodes) != 0
                                                    && node_is_equal_ex(
                                                        faultNodes,
                                                        b"documentation\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    ) == 0
                                                {
                                                    zend_error(
                                                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                                        b"SOAP-ERROR: Parsing WSDL: Unexpected WSDL element <%s>\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        if php_zend_type_core::ptr_is_present((*faultNodes).name.is_null()) {
                                                            (*faultNodes).name as *const ::core::ffi::c_char
                                                        } else {
                                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                                        },
                                                    );
                                                }
                                                faultNodes = (*faultNodes).next as xmlNodePtr;
                                            }
                                        }
                                    }
                                    if php_zend_type_core::ptr_is_absent((*function).faults.is_null()) {
                                        (*function).faults = (if 0 != 0 {
                                            if ::core::mem::size_of::<HashTable>() as usize
                                                <= 8 as usize
                                            {
                                                _emalloc_8()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 16 as usize
                                            {
                                                _emalloc_16()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 24 as usize
                                            {
                                                _emalloc_24()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 32 as usize
                                            {
                                                _emalloc_32()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 40 as usize
                                            {
                                                _emalloc_40()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 48 as usize
                                            {
                                                _emalloc_48()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 56 as usize
                                            {
                                                _emalloc_56()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 64 as usize
                                            {
                                                _emalloc_64()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 80 as usize
                                            {
                                                _emalloc_80()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 96 as usize
                                            {
                                                _emalloc_96()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 112 as usize
                                            {
                                                _emalloc_112()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 128 as usize
                                            {
                                                _emalloc_128()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 160 as usize
                                            {
                                                _emalloc_160()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 192 as usize
                                            {
                                                _emalloc_192()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 224 as usize
                                            {
                                                _emalloc_224()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 256 as usize
                                            {
                                                _emalloc_256()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 320 as usize
                                            {
                                                _emalloc_320()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 384 as usize
                                            {
                                                _emalloc_384()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 448 as usize
                                            {
                                                _emalloc_448()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 512 as usize
                                            {
                                                _emalloc_512()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 640 as usize
                                            {
                                                _emalloc_640()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 768 as usize
                                            {
                                                _emalloc_768()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 896 as usize
                                            {
                                                _emalloc_896()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 1024 as usize
                                            {
                                                _emalloc_1024()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 1280 as usize
                                            {
                                                _emalloc_1280()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 1536 as usize
                                            {
                                                _emalloc_1536()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 1792 as usize
                                            {
                                                _emalloc_1792()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 2048 as usize
                                            {
                                                _emalloc_2048()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 2560 as usize
                                            {
                                                _emalloc_2560()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= 3072 as usize
                                            {
                                                _emalloc_3072()
                                            } else if ::core::mem::size_of::<HashTable>() as usize
                                                <= ZEND_MM_MAX_LARGE_SIZE
                                            {
                                                _emalloc_large(
                                                    ::core::mem::size_of::<HashTable>() as size_t,
                                                )
                                            } else {
                                                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                                            }
                                        } else {
                                            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                                        }) as *mut HashTable;
                                        _zend_hash_init(
                                            (*function).faults,
                                            0 as uint32_t,
                                            Some(delete_fault as unsafe extern "C" fn(*mut zval) -> ()),
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                    }
                                    if zend_hash_str_add_ptr(
                                            (*function).faults,
                                            (*f).name,
                                            strlen((*f).name),
                                            f as *mut ::core::ffi::c_void,
                                        )
                                        .is_null()
                                    {
                                        zend_error(
                                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                            b"SOAP-ERROR: Parsing WSDL: <fault> with name '%s' already defined in '%s'\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*f).name,
                                            (*(*op_name).children).content,
                                        );
                                    }
                                }
                                fault = (*fault).next as xmlNodePtr;
                            }
                            (*function).binding = tmpbinding as *mut _sdlBinding;
                            let mut function_name_len: size_t = strlen(
                                (*function).functionName,
                            );
                            let mut lc_function_name: *mut ::core::ffi::c_char = zend_str_tolower_dup(
                                (*function).functionName,
                                function_name_len,
                            );
                            if zend_hash_str_add_ptr(
                                    &raw mut (*ctx.sdl).functions,
                                    lc_function_name,
                                    function_name_len,
                                    function as *mut ::core::ffi::c_void,
                                )
                                .is_null()
                            {
                                zend_hash_next_index_insert_ptr(
                                    &raw mut (*ctx.sdl).functions,
                                    function as *mut ::core::ffi::c_void,
                                );
                            }
                            _efree(lc_function_name as *mut ::core::ffi::c_void);
                            if php_zend_type_core::ptr_is_present((*function).requestName.is_null())
                                && strcmp((*function).requestName, (*function).functionName)
                                    != 0 as ::core::ffi::c_int
                            {
                                if php_zend_type_core::ptr_is_absent((*ctx.sdl).requests.is_null()) {
                                    (*ctx.sdl).requests = (if 0 != 0 {
                                        if ::core::mem::size_of::<HashTable>() as usize
                                            <= 8 as usize
                                        {
                                            _emalloc_8()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 16 as usize
                                        {
                                            _emalloc_16()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 24 as usize
                                        {
                                            _emalloc_24()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 32 as usize
                                        {
                                            _emalloc_32()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 40 as usize
                                        {
                                            _emalloc_40()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 48 as usize
                                        {
                                            _emalloc_48()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 56 as usize
                                        {
                                            _emalloc_56()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 64 as usize
                                        {
                                            _emalloc_64()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 80 as usize
                                        {
                                            _emalloc_80()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 96 as usize
                                        {
                                            _emalloc_96()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 112 as usize
                                        {
                                            _emalloc_112()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 128 as usize
                                        {
                                            _emalloc_128()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 160 as usize
                                        {
                                            _emalloc_160()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 192 as usize
                                        {
                                            _emalloc_192()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 224 as usize
                                        {
                                            _emalloc_224()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 256 as usize
                                        {
                                            _emalloc_256()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 320 as usize
                                        {
                                            _emalloc_320()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 384 as usize
                                        {
                                            _emalloc_384()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 448 as usize
                                        {
                                            _emalloc_448()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 512 as usize
                                        {
                                            _emalloc_512()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 640 as usize
                                        {
                                            _emalloc_640()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 768 as usize
                                        {
                                            _emalloc_768()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 896 as usize
                                        {
                                            _emalloc_896()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1024 as usize
                                        {
                                            _emalloc_1024()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1280 as usize
                                        {
                                            _emalloc_1280()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1536 as usize
                                        {
                                            _emalloc_1536()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1792 as usize
                                        {
                                            _emalloc_1792()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 2048 as usize
                                        {
                                            _emalloc_2048()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 2560 as usize
                                        {
                                            _emalloc_2560()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 3072 as usize
                                        {
                                            _emalloc_3072()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= ZEND_MM_MAX_LARGE_SIZE
                                        {
                                            _emalloc_large(
                                                ::core::mem::size_of::<HashTable>() as size_t,
                                            )
                                        } else {
                                            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                                        }
                                    } else {
                                        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                                    }) as *mut HashTable;
                                    _zend_hash_init(
                                        (*ctx.sdl).requests,
                                        0 as uint32_t,
                                        None,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                }
                                let mut request_name_len: size_t = strlen(
                                    (*function).requestName,
                                );
                                let mut lc_request_name: *mut ::core::ffi::c_char = zend_str_tolower_dup(
                                    (*function).requestName,
                                    request_name_len,
                                );
                                zend_hash_str_add_ptr(
                                    (*ctx.sdl).requests,
                                    lc_request_name,
                                    request_name_len,
                                    function as *mut ::core::ffi::c_void,
                                );
                                _efree(lc_request_name as *mut ::core::ffi::c_void);
                            }
                            trav2 = (*trav2).next as xmlNodePtr;
                        }
                    }
                    if php_zend_type_core::ptr_is_absent((*ctx.sdl).bindings.is_null()) {
                        (*ctx.sdl).bindings = (if 0 != 0 {
                            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize
                            {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<HashTable>() as usize
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ::core::mem::size_of::<HashTable>() as size_t,
                                )
                            } else {
                                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                            }
                        } else {
                            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                        }) as *mut HashTable;
                        _zend_hash_init(
                            (*ctx.sdl).bindings,
                            0 as uint32_t,
                            Some(
                                delete_binding as unsafe extern "C" fn(*mut zval) -> (),
                            ),
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                    if zend_hash_str_add_ptr(
                            (*ctx.sdl).bindings,
                            (*tmpbinding).name,
                            strlen((*tmpbinding).name),
                            tmpbinding as *mut ::core::ffi::c_void,
                        )
                        .is_null()
                    {
                        zend_hash_next_index_insert_ptr(
                            (*ctx.sdl).bindings,
                            tmpbinding as *mut ::core::ffi::c_void,
                        );
                    }
                    trav = (*trav).next as xmlNodePtr;
                }
            }
            zend_hash_move_forward(&raw mut ctx.services);
            i = i.wrapping_add(1);
        }
        if php_zend_type_core::ptr_is_absent((*ctx.sdl).bindings.is_null())
            || (*(*ctx.sdl).bindings).nNumOfElements == 0 as uint32_t
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing WSDL: Could not find any usable binding services in WSDL.\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
        zend_hash_destroy(&raw mut ctx.docs);
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/soap/php_sdl.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1148 as uint32_t,
        );
    }
    executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
    zend_hash_destroy(&raw mut ctx.messages);
    zend_hash_destroy(&raw mut ctx.bindings);
    zend_hash_destroy(&raw mut ctx.portTypes);
    zend_hash_destroy(&raw mut ctx.services);
    zend_hash_destroy(&raw mut ctx.docs);
    return ctx.sdl;
}
pub const WSDL_CACHE_VERSION: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const WSDL_NO_STRING_MARKER: ::core::ffi::c_int = 0x7fffffff as ::core::ffi::c_int;
unsafe extern "C" fn sdl_deserialize_string(
    mut in_0: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: size_t = 0;
    len = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    if len == WSDL_NO_STRING_MARKER as size_t {
        return ::core::ptr::null_mut::<::core::ffi::c_char>()
    } else {
        s = (if 0 != 0 {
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
        memcpy(s as *mut ::core::ffi::c_void, *in_0 as *const ::core::ffi::c_void, len);
        *in_0 = (*in_0).offset(len as isize);
        *s.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
        return s;
    };
}
unsafe extern "C" fn sdl_deserialize_key(
    mut ht: *mut HashTable,
    mut data: *mut ::core::ffi::c_void,
    mut in_0: *mut *mut ::core::ffi::c_char,
) {
    let mut len: size_t = 0;
    len = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    if len == WSDL_NO_STRING_MARKER as size_t {
        zend_hash_next_index_insert_ptr(ht, data);
    } else {
        zend_hash_str_add_ptr(ht, *in_0, len, data);
        *in_0 = (*in_0).offset(len as isize);
    };
}
unsafe extern "C" fn sdl_deserialize_attribute(
    mut attr: sdlAttributePtr,
    mut encoders: *mut encodePtr,
    mut in_0: *mut *mut ::core::ffi::c_char,
) {
    let mut i: size_t = 0;
    (*attr).name = sdl_deserialize_string(in_0);
    (*attr).namens = sdl_deserialize_string(in_0);
    (*attr).ref_0 = sdl_deserialize_string(in_0);
    (*attr).def = sdl_deserialize_string(in_0);
    (*attr).fixed = sdl_deserialize_string(in_0);
    (*attr).form = **in_0 as sdlForm;
    *in_0 = (*in_0).offset(1);
    (*attr).use_0 = **in_0 as sdlUse;
    *in_0 = (*in_0).offset(1);
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    (*attr).encode = *encoders.offset(i as isize);
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    if php_zend_type_core::value_is_positive(i) {
        (*attr).extraAttributes = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*attr).extraAttributes,
            i as uint32_t,
            Some(delete_extra_attribute as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while php_zend_type_core::value_is_positive(i) {
            let mut x: sdlExtraAttributePtr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlExtraAttribute>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlExtraAttribute>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlExtraAttribute>() as size_t)
            }) as sdlExtraAttributePtr;
            sdl_deserialize_key(
                (*attr).extraAttributes,
                x as *mut ::core::ffi::c_void,
                in_0,
            );
            (*x).ns = sdl_deserialize_string(in_0);
            (*x).val = sdl_deserialize_string(in_0);
            i = i.wrapping_sub(1);
        }
    }
}
unsafe extern "C" fn sdl_deserialize_resriction_int(
    mut in_0: *mut *mut ::core::ffi::c_char,
) -> sdlRestrictionIntPtr {
    if **in_0 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        let mut x: sdlRestrictionIntPtr = (if 0 != 0 {
            if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlRestrictionInt>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlRestrictionInt>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlRestrictionInt>() as size_t)
        }) as sdlRestrictionIntPtr;
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
        (*x).value = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
        *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
        (*x).fixed = **in_0;
        *in_0 = (*in_0).offset(1);
        return x;
    } else {
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
        return ::core::ptr::null_mut::<_sdlRestrictionInt>();
    };
}
unsafe extern "C" fn sdl_deserialize_resriction_char(
    mut in_0: *mut *mut ::core::ffi::c_char,
) -> sdlRestrictionCharPtr {
    if **in_0 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        let mut x: sdlRestrictionCharPtr = (if 0 != 0 {
            if ::core::mem::size_of::<sdlRestrictionChar>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlRestrictionChar>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlRestrictionChar>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlRestrictionChar>() as size_t)
        }) as sdlRestrictionCharPtr;
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
        (*x).value = sdl_deserialize_string(in_0);
        (*x).fixed = **in_0;
        *in_0 = (*in_0).offset(1);
        return x;
    } else {
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
        return ::core::ptr::null_mut::<_sdlRestrictionChar>();
    };
}
unsafe extern "C" fn sdl_deserialize_model(
    mut types: *mut sdlTypePtr,
    mut elements: *mut sdlTypePtr,
    mut in_0: *mut *mut ::core::ffi::c_char,
) -> sdlContentModelPtr {
    let mut i: size_t = 0;
    let mut model: sdlContentModelPtr = (if 0 != 0 {
        if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
    }) as sdlContentModelPtr;
    (*model).kind = **in_0 as sdlContentKind;
    *in_0 = (*in_0).offset(1);
    (*model).min_occurs = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    (*model).max_occurs = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    match (*model).kind as ::core::ffi::c_uint {
        0 => {
            i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int
                | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int) as size_t;
            *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
            (*model).u.element = *elements.offset(i as isize);
        }
        1 | 2 | 3 => {
            i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int
                | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int) as size_t;
            *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
            (*model).u.content = (if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<HashTable>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
            }) as *mut HashTable;
            _zend_hash_init(
                (*model).u.content,
                i as uint32_t,
                Some(delete_model as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
            while php_zend_type_core::value_is_positive(i) {
                let mut x: sdlContentModelPtr = sdl_deserialize_model(
                    types,
                    elements,
                    in_0,
                );
                zend_hash_next_index_insert_ptr(
                    (*model).u.content,
                    x as *mut ::core::ffi::c_void,
                );
                i = i.wrapping_sub(1);
            }
        }
        4 => {
            (*model).u.group_ref = sdl_deserialize_string(in_0);
        }
        5 => {
            i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int
                | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int) as size_t;
            *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
            (*model).u.group = *types.offset(i as isize);
        }
        _ => {}
    }
    return model;
}
unsafe extern "C" fn sdl_deserialize_type(
    mut type_0: sdlTypePtr,
    mut types: *mut sdlTypePtr,
    mut encoders: *mut encodePtr,
    mut in_0: *mut *mut ::core::ffi::c_char,
) {
    let mut i: size_t = 0;
    let mut elements: *mut sdlTypePtr = ::core::ptr::null_mut::<sdlTypePtr>();
    (*type_0).kind = **in_0 as sdlTypeKind;
    *in_0 = (*in_0).offset(1);
    (*type_0).name = sdl_deserialize_string(in_0);
    (*type_0).namens = sdl_deserialize_string(in_0);
    (*type_0).def = sdl_deserialize_string(in_0);
    (*type_0).fixed = sdl_deserialize_string(in_0);
    (*type_0).ref_0 = sdl_deserialize_string(in_0);
    (*type_0).nillable = **in_0;
    *in_0 = (*in_0).offset(1);
    (*type_0).form = **in_0 as sdlForm;
    *in_0 = (*in_0).offset(1);
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    (*type_0).encode = *encoders.offset(i as isize);
    if **in_0 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
        (*type_0).restrictions = (if 0 != 0 {
            if ::core::mem::size_of::<sdlRestrictions>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlRestrictions>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlRestrictions>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlRestrictions>() as size_t)
        }) as sdlRestrictionsPtr;
        (*(*type_0).restrictions).minExclusive = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).minInclusive = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).maxExclusive = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).maxInclusive = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).totalDigits = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).fractionDigits = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).length = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).minLength = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).maxLength = sdl_deserialize_resriction_int(in_0);
        (*(*type_0).restrictions).whiteSpace = sdl_deserialize_resriction_char(in_0);
        (*(*type_0).restrictions).pattern = sdl_deserialize_resriction_char(in_0);
        i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int
            | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 24 as ::core::ffi::c_int) as size_t;
        *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
        if php_zend_type_core::value_is_positive(i) {
            (*(*type_0).restrictions).enumeration = (if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<HashTable>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
            }) as *mut HashTable;
            _zend_hash_init(
                (*(*type_0).restrictions).enumeration,
                i as uint32_t,
                Some(
                    delete_restriction_var_char as unsafe extern "C" fn(*mut zval) -> (),
                ),
                0 as ::core::ffi::c_int != 0,
            );
            while php_zend_type_core::value_is_positive(i) {
                let mut x: sdlRestrictionCharPtr = sdl_deserialize_resriction_char(in_0);
                sdl_deserialize_key(
                    (*(*type_0).restrictions).enumeration,
                    x as *mut ::core::ffi::c_void,
                    in_0,
                );
                i = i.wrapping_sub(1);
            }
        } else {
            (*(*type_0).restrictions).enumeration = ::core::ptr::null_mut::<HashTable>();
        }
    } else {
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
    }
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    if php_zend_type_core::value_is_positive(i) {
        elements = _safe_emalloc(
            i.wrapping_add(1 as size_t),
            ::core::mem::size_of::<sdlTypePtr>() as size_t,
            0 as size_t,
        ) as *mut sdlTypePtr;
        let ref mut fresh13 = *elements.offset(0 as ::core::ffi::c_int as isize);
        *fresh13 = ::core::ptr::null_mut::<_sdlType>();
        (*type_0).elements = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*type_0).elements,
            i as uint32_t,
            Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while php_zend_type_core::value_is_positive(i) {
            let mut t: sdlTypePtr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlType>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlType>() as size_t)
            }) as sdlTypePtr;
            memset(
                t as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlType>() as size_t,
            );
            sdl_deserialize_key((*type_0).elements, t as *mut ::core::ffi::c_void, in_0);
            sdl_deserialize_type(t, types, encoders, in_0);
            let ref mut fresh14 = *elements.offset(i as isize);
            *fresh14 = t;
            i = i.wrapping_sub(1);
        }
    }
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    if php_zend_type_core::value_is_positive(i) {
        (*type_0).attributes = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*type_0).attributes,
            i as uint32_t,
            Some(delete_attribute as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while php_zend_type_core::value_is_positive(i) {
            let mut attr: sdlAttributePtr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlAttribute>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlAttribute>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlAttribute>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlAttribute>() as size_t)
            }) as sdlAttributePtr;
            memset(
                attr as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlAttribute>() as size_t,
            );
            sdl_deserialize_key(
                (*type_0).attributes,
                attr as *mut ::core::ffi::c_void,
                in_0,
            );
            sdl_deserialize_attribute(attr, encoders, in_0);
            i = i.wrapping_sub(1);
        }
    }
    if **in_0 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
        (*type_0).model = sdl_deserialize_model(types, elements, in_0);
    } else {
        *in_0 = (*in_0).offset(1 as ::core::ffi::c_int as isize);
    }
    if php_zend_type_core::ptr_is_present(elements.is_null()) {
        _efree(elements as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn sdl_deserialize_encoder(
    mut enc: encodePtr,
    mut types: *mut sdlTypePtr,
    mut in_0: *mut *mut ::core::ffi::c_char,
) {
    let mut i: size_t = 0;
    (*enc).details.type_0 = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    (*enc).details.type_str = sdl_deserialize_string(in_0);
    (*enc).details.ns = sdl_deserialize_string(in_0);
    if php_zend_type_core::ptr_is_present((*enc).details.ns.is_null()) {
        (*enc).details.clark_notation = zend_strpprintf(
            0 as size_t,
            b"{%s}%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*enc).details.ns,
            (*enc).details.type_str,
        );
    }
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    (*enc).details.sdl_type = *types.offset(i as isize);
    (*enc).to_xml = Some(
        sdl_guess_convert_xml
            as unsafe extern "C" fn(
                encodeTypePtr,
                *mut zval,
                ::core::ffi::c_int,
                xmlNodePtr,
            ) -> xmlNodePtr,
    )
        as Option<
            unsafe extern "C" fn(
                encodeTypePtr,
                *mut zval,
                ::core::ffi::c_int,
                xmlNodePtr,
            ) -> xmlNodePtr,
        >;
    (*enc).to_zval = Some(
        sdl_guess_convert_zval
            as unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval,
    ) as Option<unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval>;
    if php_zend_type_core::ptr_is_absent((*enc).details.sdl_type.is_null()) {
        let mut ns_len: size_t = strlen((*enc).details.ns);
        let mut type_len: size_t = strlen((*enc).details.type_str);
        if ns_len
            == (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as usize)
                .wrapping_sub(1 as usize)
            && memcmp(
                (*enc).details.ns as *const ::core::ffi::c_void,
                SOAP_1_1_ENC_NAMESPACE.as_ptr() as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0 as ::core::ffi::c_int
            || ns_len
                == (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as usize)
                    .wrapping_sub(1 as usize)
                && memcmp(
                    (*enc).details.ns as *const ::core::ffi::c_void,
                    SOAP_1_2_ENC_NAMESPACE.as_ptr() as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0 as ::core::ffi::c_int
        {
            let mut enc_nscat: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut enc_ns_len: size_t = 0;
            let mut enc_len: size_t = 0;
            let mut real_enc: encodePtr = ::core::ptr::null_mut::<_encode>();
            enc_ns_len = (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
            enc_len = enc_ns_len.wrapping_add(type_len).wrapping_add(1 as size_t);
            enc_nscat = (if 0 != 0 {
                if enc_len.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if enc_len.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if enc_len.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if enc_len.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if enc_len.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if enc_len.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if enc_len.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if enc_len.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if enc_len.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if enc_len.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if enc_len.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if enc_len.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if enc_len.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if enc_len.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if enc_len.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if enc_len.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if enc_len.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if enc_len.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if enc_len.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if enc_len.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if enc_len.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if enc_len.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if enc_len.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if enc_len.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if enc_len.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if enc_len.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if enc_len.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if enc_len.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if enc_len.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if enc_len.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if enc_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(enc_len.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(enc_len.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(enc_len.wrapping_add(1 as size_t))
            }) as *mut ::core::ffi::c_char;
            memcpy(
                enc_nscat as *mut ::core::ffi::c_void,
                XSD_NAMESPACE.as_ptr() as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            *enc_nscat.offset(enc_ns_len as isize) = ':' as i32 as ::core::ffi::c_char;
            memcpy(
                enc_nscat
                    .offset(enc_ns_len as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                (*enc).details.type_str as *const ::core::ffi::c_void,
                type_len,
            );
            *enc_nscat.offset(enc_len as isize) = '\0' as i32 as ::core::ffi::c_char;
            real_enc = get_encoder_ex(
                ::core::ptr::null_mut::<_sdl>(),
                enc_nscat,
                enc_len,
            );
            _efree(enc_nscat as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(real_enc.is_null()) {
                (*enc).to_zval = (*real_enc).to_zval;
                (*enc).to_xml = (*real_enc).to_xml;
            }
        }
    }
}
unsafe extern "C" fn sdl_deserialize_soap_body(
    mut body: sdlSoapBindingFunctionBodyPtr,
    mut encoders: *mut encodePtr,
    mut types: *mut sdlTypePtr,
    mut in_0: *mut *mut ::core::ffi::c_char,
) {
    let mut i: size_t = 0;
    let mut n: size_t = 0;
    (*body).use_0 = **in_0 as sdlEncodingUse;
    *in_0 = (*in_0).offset(1);
    if (*body).use_0 as ::core::ffi::c_uint
        == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*body).encodingStyle = **in_0 as sdlRpcEncodingStyle;
        *in_0 = (*in_0).offset(1);
    } else {
        (*body).encodingStyle = SOAP_ENCODING_DEFAULT;
    }
    (*body).ns = sdl_deserialize_string(in_0);
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    if php_zend_type_core::value_is_positive(i) {
        (*body).headers = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*body).headers,
            i as uint32_t,
            Some(delete_header as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while php_zend_type_core::value_is_positive(i) {
            let mut tmp: sdlSoapBindingFunctionHeaderPtr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
                    )
                }
            } else {
                _emalloc(
                    ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
                )
            }) as sdlSoapBindingFunctionHeaderPtr;
            memset(
                tmp as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
            );
            sdl_deserialize_key((*body).headers, tmp as *mut ::core::ffi::c_void, in_0);
            (*tmp).use_0 = **in_0 as sdlEncodingUse;
            *in_0 = (*in_0).offset(1);
            if (*tmp).use_0 as ::core::ffi::c_uint
                == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*tmp).encodingStyle = **in_0 as sdlRpcEncodingStyle;
                *in_0 = (*in_0).offset(1);
            } else {
                (*tmp).encodingStyle = SOAP_ENCODING_DEFAULT;
            }
            (*tmp).name = sdl_deserialize_string(in_0);
            (*tmp).ns = sdl_deserialize_string(in_0);
            n = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int
                | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int) as size_t;
            *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
            (*tmp).encode = *encoders.offset(n as isize);
            n = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int
                | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int) as size_t;
            *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
            (*tmp).element = *types.offset(n as isize);
            i = i.wrapping_sub(1);
            let mut j: size_t = 0;
            j = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int
                | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int) as size_t;
            *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
            if php_zend_type_core::value_is_positive(j) {
                (*tmp).headerfaults = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                }) as *mut HashTable;
                _zend_hash_init(
                    (*tmp).headerfaults,
                    j as uint32_t,
                    Some(delete_header as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
                while php_zend_type_core::value_is_positive(j) {
                    let mut tmp2: sdlSoapBindingFunctionHeaderPtr = (if 0 != 0 {
                        if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                            as usize <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                                    as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                                    as size_t,
                            )
                        }
                    } else {
                        _emalloc(
                            ::core::mem::size_of::<sdlSoapBindingFunctionHeader>()
                                as size_t,
                        )
                    }) as sdlSoapBindingFunctionHeaderPtr;
                    memset(
                        tmp2 as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
                    );
                    sdl_deserialize_key(
                        (*tmp).headerfaults,
                        tmp2 as *mut ::core::ffi::c_void,
                        in_0,
                    );
                    (*tmp2).use_0 = **in_0 as sdlEncodingUse;
                    *in_0 = (*in_0).offset(1);
                    if (*tmp2).use_0 as ::core::ffi::c_uint
                        == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (*tmp2).encodingStyle = **in_0 as sdlRpcEncodingStyle;
                        *in_0 = (*in_0).offset(1);
                    } else {
                        (*tmp2).encodingStyle = SOAP_ENCODING_DEFAULT;
                    }
                    (*tmp2).name = sdl_deserialize_string(in_0);
                    (*tmp2).ns = sdl_deserialize_string(in_0);
                    n = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_uchar as ::core::ffi::c_int
                        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uchar as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uchar as ::core::ffi::c_int)
                            << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int)
                        as size_t;
                    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
                    (*tmp2).encode = *encoders.offset(n as isize);
                    n = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_uchar as ::core::ffi::c_int
                        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uchar as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uchar as ::core::ffi::c_int)
                            << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
                        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int)
                        as size_t;
                    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
                    (*tmp2).element = *types.offset(n as isize);
                    j = j.wrapping_sub(1);
                }
            }
        }
    }
}
unsafe extern "C" fn sdl_deserialize_parameters(
    mut encoders: *mut encodePtr,
    mut types: *mut sdlTypePtr,
    mut in_0: *mut *mut ::core::ffi::c_char,
) -> *mut HashTable {
    let mut i: size_t = 0;
    let mut n: size_t = 0;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    i = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as size_t;
    *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
    if php_zend_type_core::value_is_zero(i) {
        return ::core::ptr::null_mut::<HashTable>();
    }
    ht = (if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        ht,
        i as uint32_t,
        Some(delete_parameter as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    while php_zend_type_core::value_is_positive(i) {
        let mut param: sdlParamPtr = (if 0 != 0 {
            if ::core::mem::size_of::<sdlParam>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlParam>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlParam>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlParam>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlParam>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlParam>() as size_t)
        }) as sdlParamPtr;
        sdl_deserialize_key(ht, param as *mut ::core::ffi::c_void, in_0);
        (*param).paramName = sdl_deserialize_string(in_0);
        (*param).order = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
        *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
        n = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int
            | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 24 as ::core::ffi::c_int) as size_t;
        *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
        (*param).encode = *encoders.offset(n as isize);
        n = ((*(*in_0).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int
            | (*(*in_0).offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | (*(*in_0).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            | (*(*in_0).offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 24 as ::core::ffi::c_int) as size_t;
        *in_0 = (*in_0).offset(4 as ::core::ffi::c_int as isize);
        (*param).element = *types.offset(n as isize);
        i = i.wrapping_sub(1);
    }
    return ht;
}
unsafe extern "C" fn get_sdl_from_cache(
    mut fn_0: *const ::core::ffi::c_char,
    mut uri: *const ::core::ffi::c_char,
    mut uri_len: size_t,
    mut t: time_t,
    mut cached: *mut time_t,
) -> sdlPtr {
    let mut sdl: sdlPtr = ::core::ptr::null_mut::<_sdl>();
    let mut old_t: time_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut num_groups: ::core::ffi::c_int = 0;
    let mut num_types: ::core::ffi::c_int = 0;
    let mut num_elements: ::core::ffi::c_int = 0;
    let mut num_encoders: ::core::ffi::c_int = 0;
    let mut num_bindings: ::core::ffi::c_int = 0;
    let mut num_func: ::core::ffi::c_int = 0;
    let mut functions: *mut sdlFunctionPtr = ::core::ptr::null_mut::<sdlFunctionPtr>();
    let mut bindings: *mut sdlBindingPtr = ::core::ptr::null_mut::<sdlBindingPtr>();
    let mut types: *mut sdlTypePtr = ::core::ptr::null_mut::<sdlTypePtr>();
    let mut encoders: *mut encodePtr = ::core::ptr::null_mut::<encodePtr>();
    let mut enc: *const encode = ::core::ptr::null::<encode>();
    let mut f: ::core::ffi::c_int = 0;
    let mut st: stat = stat {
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
    };
    let mut in_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    f = open(fn_0, O_RDONLY | O_BINARY);
    if f < 0 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<_sdl>();
    }
    if fstat(f, &raw mut st) != 0 as ::core::ffi::c_int {
        close(f);
        return ::core::ptr::null_mut::<_sdl>();
    }
    in_0 = (if 0 != 0 {
        if st.st_size <= 8 as __off_t {
            _emalloc_8()
        } else if st.st_size <= 16 as __off_t {
            _emalloc_16()
        } else if st.st_size <= 24 as __off_t {
            _emalloc_24()
        } else if st.st_size <= 32 as __off_t {
            _emalloc_32()
        } else if st.st_size <= 40 as __off_t {
            _emalloc_40()
        } else if st.st_size <= 48 as __off_t {
            _emalloc_48()
        } else if st.st_size <= 56 as __off_t {
            _emalloc_56()
        } else if st.st_size <= 64 as __off_t {
            _emalloc_64()
        } else if st.st_size <= 80 as __off_t {
            _emalloc_80()
        } else if st.st_size <= 96 as __off_t {
            _emalloc_96()
        } else if st.st_size <= 112 as __off_t {
            _emalloc_112()
        } else if st.st_size <= 128 as __off_t {
            _emalloc_128()
        } else if st.st_size <= 160 as __off_t {
            _emalloc_160()
        } else if st.st_size <= 192 as __off_t {
            _emalloc_192()
        } else if st.st_size <= 224 as __off_t {
            _emalloc_224()
        } else if st.st_size <= 256 as __off_t {
            _emalloc_256()
        } else if st.st_size <= 320 as __off_t {
            _emalloc_320()
        } else if st.st_size <= 384 as __off_t {
            _emalloc_384()
        } else if st.st_size <= 448 as __off_t {
            _emalloc_448()
        } else if st.st_size <= 512 as __off_t {
            _emalloc_512()
        } else if st.st_size <= 640 as __off_t {
            _emalloc_640()
        } else if st.st_size <= 768 as __off_t {
            _emalloc_768()
        } else if st.st_size <= 896 as __off_t {
            _emalloc_896()
        } else if st.st_size <= 1024 as __off_t {
            _emalloc_1024()
        } else if st.st_size <= 1280 as __off_t {
            _emalloc_1280()
        } else if st.st_size <= 1536 as __off_t {
            _emalloc_1536()
        } else if st.st_size <= 1792 as __off_t {
            _emalloc_1792()
        } else if st.st_size <= 2048 as __off_t {
            _emalloc_2048()
        } else if st.st_size <= 2560 as __off_t {
            _emalloc_2560()
        } else if st.st_size <= 3072 as __off_t {
            _emalloc_3072()
        } else if st.st_size as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(st.st_size as size_t)
        } else {
            _emalloc_huge(st.st_size as size_t)
        }
    } else {
        _emalloc(st.st_size as size_t)
    }) as *mut ::core::ffi::c_char;
    buf = in_0;
    if read(f, in_0 as *mut ::core::ffi::c_void, st.st_size as size_t)
        != st.st_size as ssize_t
    {
        close(f);
        _efree(in_0 as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<_sdl>();
    }
    close(f);
    if strncmp(in_0, b"wsdl\0" as *const u8 as *const ::core::ffi::c_char, 4 as size_t)
        != 0 as ::core::ffi::c_int
        || *in_0.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != WSDL_CACHE_VERSION
        || *in_0.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
    {
        unlink(fn_0);
        _efree(buf as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<_sdl>();
    }
    in_0 = in_0.offset(6 as ::core::ffi::c_int as isize);
    memcpy(
        &raw mut old_t as *mut ::core::ffi::c_void,
        in_0 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<time_t>() as size_t,
    );
    in_0 = in_0.offset(::core::mem::size_of::<time_t>() as usize as isize);
    if old_t < t {
        unlink(fn_0);
        _efree(buf as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<_sdl>();
    }
    *cached = old_t;
    i = ((*in_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    if i as size_t != uri_len
        || strncmp(in_0, uri, i as size_t) != 0 as ::core::ffi::c_int
    {
        unlink(fn_0);
        _efree(buf as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<_sdl>();
    }
    in_0 = in_0.offset(i as isize);
    sdl = (if 0 != 0 {
        if ::core::mem::size_of::<_sdl>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<_sdl>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<_sdl>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<_sdl>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<_sdl>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<_sdl>() as size_t)
    }) as sdlPtr;
    memset(
        sdl as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<_sdl>() as size_t,
    );
    (*sdl).source = sdl_deserialize_string(&raw mut in_0);
    (*sdl).target_ns = sdl_deserialize_string(&raw mut in_0);
    num_groups = ((*in_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    num_types = ((*in_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    num_elements = ((*in_0.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    num_encoders = ((*in_0.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    i = num_groups + num_types + num_elements;
    types = _safe_emalloc(
        (i + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<sdlTypePtr>() as size_t,
        0 as size_t,
    ) as *mut sdlTypePtr;
    let ref mut fresh5 = *types.offset(0 as ::core::ffi::c_int as isize);
    *fresh5 = ::core::ptr::null_mut::<_sdlType>();
    while i > 0 as ::core::ffi::c_int {
        let ref mut fresh6 = *types.offset(i as isize);
        *fresh6 = (if 0 != 0 {
            if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlType>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlType>() as size_t)
        }) as sdlTypePtr;
        memset(
            *types.offset(i as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlType>() as size_t,
        );
        i -= 1;
    }
    i = num_encoders;
    enc = &raw mut defaultEncoding as *mut encode;
    while (*enc).details.type_0 != END_KNOWN_TYPES {
        i += 1;
        enc = enc.offset(1);
    }
    encoders = _safe_emalloc(
        (i + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<encodePtr>() as size_t,
        0 as size_t,
    ) as *mut encodePtr;
    i = num_encoders;
    let ref mut fresh7 = *encoders.offset(0 as ::core::ffi::c_int as isize);
    *fresh7 = ::core::ptr::null_mut::<_encode>();
    while i > 0 as ::core::ffi::c_int {
        let ref mut fresh8 = *encoders.offset(i as isize);
        *fresh8 = (if 0 != 0 {
            if ::core::mem::size_of::<encode>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<encode>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<encode>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<encode>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<encode>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<encode>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<encode>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<encode>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<encode>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<encode>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<encode>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<encode>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<encode>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<encode>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<encode>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<encode>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<encode>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<encode>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<encode>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<encode>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<encode>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<encode>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<encode>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<encode>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<encode>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<encode>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<encode>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<encode>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<encode>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<encode>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<encode>() as usize <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<encode>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<encode>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<encode>() as size_t)
        }) as encodePtr;
        memset(
            *encoders.offset(i as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<encode>() as size_t,
        );
        i -= 1;
    }
    i = num_encoders;
    enc = &raw mut defaultEncoding as *mut encode;
    while (*enc).details.type_0 != END_KNOWN_TYPES {
        let fresh9 = enc;
        enc = enc.offset(1);
        i += 1;
        let ref mut fresh10 = *encoders.offset(i as isize);
        *fresh10 = fresh9 as encodePtr;
    }
    i = 1 as ::core::ffi::c_int;
    if num_groups > 0 as ::core::ffi::c_int {
        (*sdl).groups = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*sdl).groups,
            num_groups as uint32_t,
            Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while i < num_groups + 1 as ::core::ffi::c_int {
            sdl_deserialize_key(
                (*sdl).groups,
                *types.offset(i as isize) as *mut ::core::ffi::c_void,
                &raw mut in_0,
            );
            sdl_deserialize_type(
                *types.offset(i as isize),
                types,
                encoders,
                &raw mut in_0,
            );
            i += 1;
        }
    }
    if num_types > 0 as ::core::ffi::c_int {
        (*sdl).types = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*sdl).types,
            num_types as uint32_t,
            Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while i < num_groups + num_types + 1 as ::core::ffi::c_int {
            sdl_deserialize_key(
                (*sdl).types,
                *types.offset(i as isize) as *mut ::core::ffi::c_void,
                &raw mut in_0,
            );
            sdl_deserialize_type(
                *types.offset(i as isize),
                types,
                encoders,
                &raw mut in_0,
            );
            i += 1;
        }
    }
    if num_elements > 0 as ::core::ffi::c_int {
        (*sdl).elements = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*sdl).elements,
            num_elements as uint32_t,
            Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while i < num_groups + num_types + num_elements + 1 as ::core::ffi::c_int {
            sdl_deserialize_key(
                (*sdl).elements,
                *types.offset(i as isize) as *mut ::core::ffi::c_void,
                &raw mut in_0,
            );
            sdl_deserialize_type(
                *types.offset(i as isize),
                types,
                encoders,
                &raw mut in_0,
            );
            i += 1;
        }
    }
    i = 1 as ::core::ffi::c_int;
    if num_encoders > 0 as ::core::ffi::c_int {
        (*sdl).encoders = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*sdl).encoders,
            num_encoders as uint32_t,
            Some(delete_encoder as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        while i < num_encoders + 1 as ::core::ffi::c_int {
            sdl_deserialize_key(
                (*sdl).encoders,
                *encoders.offset(i as isize) as *mut ::core::ffi::c_void,
                &raw mut in_0,
            );
            sdl_deserialize_encoder(*encoders.offset(i as isize), types, &raw mut in_0);
            i += 1;
        }
    }
    num_bindings = ((*in_0.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    bindings = _safe_emalloc(
        num_bindings as size_t,
        ::core::mem::size_of::<sdlBindingPtr>() as size_t,
        0 as size_t,
    ) as *mut sdlBindingPtr;
    if num_bindings > 0 as ::core::ffi::c_int {
        (*sdl).bindings = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*sdl).bindings,
            num_bindings as uint32_t,
            Some(delete_binding as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        i = 0 as ::core::ffi::c_int;
        while i < num_bindings {
            let mut binding: sdlBindingPtr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlBinding>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlBinding>() as usize <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlBinding>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlBinding>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlBinding>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlBinding>() as size_t)
            }) as sdlBindingPtr;
            memset(
                binding as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlBinding>() as size_t,
            );
            sdl_deserialize_key(
                (*sdl).bindings,
                binding as *mut ::core::ffi::c_void,
                &raw mut in_0,
            );
            (*binding).name = sdl_deserialize_string(&raw mut in_0);
            (*binding).location = sdl_deserialize_string(&raw mut in_0);
            (*binding).bindingType = *in_0 as sdlBindingType;
            in_0 = in_0.offset(1);
            if (*binding).bindingType as ::core::ffi::c_uint
                == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                && php_zend_type_core::value_is_nonzero(*in_0 as ::core::ffi::c_int)
            {
                (*binding).bindingAttributes = if 0 != 0 {
                    if ::core::mem::size_of::<sdlSoapBinding>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<sdlSoapBinding>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<sdlSoapBinding>() as size_t,
                        )
                    } else {
                        _emalloc_huge(::core::mem::size_of::<sdlSoapBinding>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<sdlSoapBinding>() as size_t)
                };
                let mut soap_binding: sdlSoapBindingPtr = (*binding).bindingAttributes
                    as sdlSoapBindingPtr;
                (*soap_binding).style = *in_0 as sdlEncodingStyle;
                in_0 = in_0.offset(1);
                (*soap_binding).transport = *in_0 as sdlTransport;
                in_0 = in_0.offset(1);
            } else {
                in_0 = in_0.offset(1 as ::core::ffi::c_int as isize);
            }
            let ref mut fresh11 = *bindings.offset(i as isize);
            *fresh11 = binding;
            i += 1;
        }
    }
    num_func = ((*in_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    _zend_hash_init(
        &raw mut (*sdl).functions,
        num_func as uint32_t,
        Some(delete_function as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    if num_func > 0 as ::core::ffi::c_int {
        functions = _safe_emalloc(
            num_func as size_t,
            ::core::mem::size_of::<sdlFunctionPtr>() as size_t,
            0 as size_t,
        ) as *mut sdlFunctionPtr;
        i = 0 as ::core::ffi::c_int;
        while i < num_func {
            let mut binding_num: ::core::ffi::c_int = 0;
            let mut num_faults: ::core::ffi::c_int = 0;
            let mut func: sdlFunctionPtr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlFunction>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlFunction>() as usize <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlFunction>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlFunction>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlFunction>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlFunction>() as size_t)
            }) as sdlFunctionPtr;
            sdl_deserialize_key(
                &raw mut (*sdl).functions,
                func as *mut ::core::ffi::c_void,
                &raw mut in_0,
            );
            (*func).functionName = sdl_deserialize_string(&raw mut in_0);
            (*func).requestName = sdl_deserialize_string(&raw mut in_0);
            (*func).responseName = sdl_deserialize_string(&raw mut in_0);
            binding_num = ((*in_0.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
                | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                    << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
            in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
            if binding_num == 0 as ::core::ffi::c_int {
                (*func).binding = ::core::ptr::null_mut::<_sdlBinding>();
            } else {
                (*func).binding = *bindings
                    .offset((binding_num - 1 as ::core::ffi::c_int) as isize)
                    as *mut _sdlBinding;
            }
            if php_zend_type_core::ptr_is_present((*func).binding.is_null())
                && (*(*func).binding).bindingType as ::core::ffi::c_uint
                    == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                && php_zend_type_core::value_is_nonzero(*in_0 as ::core::ffi::c_int)
            {
                (*func).bindingAttributes = if 0 != 0 {
                    if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 8 as usize
                    {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<sdlSoapBindingFunction>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
                        )
                    }
                } else {
                    _emalloc(::core::mem::size_of::<sdlSoapBindingFunction>() as size_t)
                };
                let mut binding_0: sdlSoapBindingFunctionPtr = (*func).bindingAttributes
                    as sdlSoapBindingFunctionPtr;
                memset(
                    binding_0 as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
                );
                (*binding_0).style = *in_0 as sdlEncodingStyle;
                in_0 = in_0.offset(1);
                (*binding_0).soapAction = sdl_deserialize_string(&raw mut in_0);
                sdl_deserialize_soap_body(
                    &raw mut (*binding_0).input,
                    encoders,
                    types,
                    &raw mut in_0,
                );
                sdl_deserialize_soap_body(
                    &raw mut (*binding_0).output,
                    encoders,
                    types,
                    &raw mut in_0,
                );
            } else {
                in_0 = in_0.offset(1 as ::core::ffi::c_int as isize);
                (*func).bindingAttributes = NULL_0;
            }
            (*func).requestParameters = sdl_deserialize_parameters(
                encoders,
                types,
                &raw mut in_0,
            );
            (*func).responseParameters = sdl_deserialize_parameters(
                encoders,
                types,
                &raw mut in_0,
            );
            num_faults = ((*in_0.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
                | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                    << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
            in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
            if num_faults > 0 as ::core::ffi::c_int {
                let mut j: ::core::ffi::c_int = 0;
                (*func).faults = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                }) as *mut HashTable;
                _zend_hash_init(
                    (*func).faults,
                    num_faults as uint32_t,
                    Some(delete_fault as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
                j = 0 as ::core::ffi::c_int;
                while j < num_faults {
                    let mut fault: sdlFaultPtr = (if 0 != 0 {
                        if ::core::mem::size_of::<sdlFault>() as usize <= 8 as usize {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<sdlFault>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(::core::mem::size_of::<sdlFault>() as size_t)
                        } else {
                            _emalloc_huge(::core::mem::size_of::<sdlFault>() as size_t)
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<sdlFault>() as size_t)
                    }) as sdlFaultPtr;
                    sdl_deserialize_key(
                        (*func).faults,
                        fault as *mut ::core::ffi::c_void,
                        &raw mut in_0,
                    );
                    (*fault).name = sdl_deserialize_string(&raw mut in_0);
                    (*fault).details = sdl_deserialize_parameters(
                        encoders,
                        types,
                        &raw mut in_0,
                    );
                    if php_zend_type_core::value_is_nonzero(*in_0 as ::core::ffi::c_int) {
                        (*fault).bindingAttributes = if 0 != 0 {
                            if ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                as usize <= 8 as usize
                            {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<
                                sdlSoapBindingFunctionFault,
                            >() as usize <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                        as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                        as size_t,
                                )
                            }
                        } else {
                            _emalloc(
                                ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                    as size_t,
                            )
                        };
                        let mut binding_1: sdlSoapBindingFunctionFaultPtr = (*fault)
                            .bindingAttributes as sdlSoapBindingFunctionFaultPtr;
                        memset(
                            binding_1 as *mut ::core::ffi::c_void,
                            0 as ::core::ffi::c_int,
                            ::core::mem::size_of::<sdlSoapBindingFunctionFault>()
                                as size_t,
                        );
                        (*binding_1).use_0 = *in_0 as sdlEncodingUse;
                        in_0 = in_0.offset(1);
                        if (*binding_1).use_0 as ::core::ffi::c_uint
                            == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            (*binding_1).encodingStyle = *in_0 as sdlRpcEncodingStyle;
                            in_0 = in_0.offset(1);
                        } else {
                            (*binding_1).encodingStyle = SOAP_ENCODING_DEFAULT;
                        }
                        (*binding_1).ns = sdl_deserialize_string(&raw mut in_0);
                    } else {
                        in_0 = in_0.offset(1 as ::core::ffi::c_int as isize);
                        (*fault).bindingAttributes = NULL_0;
                    }
                    j += 1;
                }
            } else {
                (*func).faults = ::core::ptr::null_mut::<HashTable>();
            }
            let ref mut fresh12 = *functions.offset(i as isize);
            *fresh12 = func;
            i += 1;
        }
    }
    i = ((*in_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
    in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
    if i > 0 as ::core::ffi::c_int {
        (*sdl).requests = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*sdl).requests,
            i as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        while i > 0 as ::core::ffi::c_int {
            let mut function_num: ::core::ffi::c_int = 0;
            function_num = ((*in_0.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int
                | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
                | (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                    << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
            in_0 = in_0.offset(4 as ::core::ffi::c_int as isize);
            sdl_deserialize_key(
                (*sdl).requests,
                *functions.offset((function_num - 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_void,
                &raw mut in_0,
            );
            i -= 1;
        }
    }
    if php_zend_type_core::ptr_is_present(functions.is_null()) {
        _efree(functions as *mut ::core::ffi::c_void);
    }
    _efree(bindings as *mut ::core::ffi::c_void);
    _efree(encoders as *mut ::core::ffi::c_void);
    _efree(types as *mut ::core::ffi::c_void);
    _efree(buf as *mut ::core::ffi::c_void);
    return sdl;
}
unsafe extern "C" fn sdl_serialize_string(
    mut str: *const ::core::ffi::c_char,
    mut out: *mut smart_str,
) {
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut i: size_t = strlen(str);
        smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
        smart_str_appendc(
            out,
            (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
        );
        if php_zend_type_core::value_is_positive(i) {
            smart_str_appendl(out, str, i);
        }
    } else {
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int >> 16 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int >> 24 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn sdl_serialize_key(
    mut key: *const zend_string,
    mut out: *mut smart_str,
) {
    if php_zend_type_core::ptr_is_present(key.is_null()) {
        smart_str_appendc(out, ((*key).len & 0xff as size_t) as ::core::ffi::c_char);
        smart_str_appendc(
            out,
            ((*key).len >> 8 as ::core::ffi::c_int & 0xff as size_t)
                as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            ((*key).len >> 16 as ::core::ffi::c_int & 0xff as size_t)
                as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            ((*key).len >> 24 as ::core::ffi::c_int & 0xff as size_t)
                as ::core::ffi::c_char,
        );
        smart_str_appendl(
            out,
            &raw const (*key).val as *const ::core::ffi::c_char,
            (*key).len,
        );
    } else {
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int >> 16 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0x7fffffff as ::core::ffi::c_int >> 24 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn sdl_serialize_encoder_ref(
    enc: encodePtr,
    mut tmp_encoders: *const HashTable,
    mut out: *mut smart_str,
) {
    if php_zend_type_core::ptr_is_present(enc.is_null()) {
        let mut encoder_num: *mut zval = ::core::ptr::null_mut::<zval>();
        encoder_num = zend_hash_str_find(
            tmp_encoders,
            &raw const enc as *const ::core::ffi::c_char,
            ::core::mem::size_of::<encodePtr>() as size_t,
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(encoder_num.is_null()) {
            smart_str_appendc(
                out,
                ((*encoder_num).value.lval & 0xff as zend_long) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                ((*encoder_num).value.lval >> 8 as ::core::ffi::c_int
                    & 0xff as zend_long) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                ((*encoder_num).value.lval >> 16 as ::core::ffi::c_int
                    & 0xff as zend_long) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                ((*encoder_num).value.lval >> 24 as ::core::ffi::c_int
                    & 0xff as zend_long) as ::core::ffi::c_char,
            );
        } else {
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int >> 16 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int >> 24 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
        }
    } else {
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int >> 16 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int >> 24 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn sdl_serialize_type_ref(
    type_0: sdlTypePtr,
    mut tmp_types: *const HashTable,
    mut out: *mut smart_str,
) {
    if php_zend_type_core::ptr_is_present(type_0.is_null()) {
        let mut type_num: *mut zval = ::core::ptr::null_mut::<zval>();
        type_num = zend_hash_str_find(
            tmp_types,
            &raw const type_0 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<sdlTypePtr>() as size_t,
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(type_num.is_null()) {
            smart_str_appendc(
                out,
                ((*type_num).value.lval & 0xff as zend_long) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                ((*type_num).value.lval >> 8 as ::core::ffi::c_int & 0xff as zend_long)
                    as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                ((*type_num).value.lval >> 16 as ::core::ffi::c_int & 0xff as zend_long)
                    as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                ((*type_num).value.lval >> 24 as ::core::ffi::c_int & 0xff as zend_long)
                    as ::core::ffi::c_char,
            );
        } else {
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int >> 16 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (0 as ::core::ffi::c_int >> 24 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
        }
    } else {
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int >> 16 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (0 as ::core::ffi::c_int >> 24 as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn sdl_serialize_attribute(
    attr: sdlAttributePtr,
    mut tmp_encoders: *const HashTable,
    mut out: *mut smart_str,
) {
    let mut i: size_t = 0;
    sdl_serialize_string((*attr).name, out);
    sdl_serialize_string((*attr).namens, out);
    sdl_serialize_string((*attr).ref_0, out);
    sdl_serialize_string((*attr).def, out);
    sdl_serialize_string((*attr).fixed, out);
    smart_str_appendc(out, (*attr).form as ::core::ffi::c_char);
    smart_str_appendc(out, (*attr).use_0 as ::core::ffi::c_char);
    sdl_serialize_encoder_ref((*attr).encode, tmp_encoders, out);
    if php_zend_type_core::ptr_is_present((*attr).extraAttributes.is_null()) {
        i = zend_hash_num_elements((*attr).extraAttributes) as size_t;
    } else {
        i = 0 as size_t;
    }
    smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    if php_zend_type_core::value_is_positive(i) {
        let mut tmp: sdlExtraAttributePtr = ::core::ptr::null_mut::<
            _sdlExtraAttribute,
        >();
        let mut key: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht: *const HashTable = (*attr).extraAttributes;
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
                key = (*_p).key;
                tmp = (*_z).value.ptr as sdlExtraAttributePtr;
                sdl_serialize_key(key, out);
                sdl_serialize_string((*tmp).ns, out);
                sdl_serialize_string((*tmp).val, out);
            }
            _p = _p.offset(1);
        }
    }
}
unsafe extern "C" fn sdl_serialize_model(
    model: sdlContentModelPtr,
    mut tmp_types: *const HashTable,
    mut tmp_elements: *const HashTable,
    mut out: *mut smart_str,
) {
    smart_str_appendc(out, (*model).kind as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        ((*model).min_occurs & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*model).min_occurs >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*model).min_occurs >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*model).min_occurs >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*model).max_occurs & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*model).max_occurs >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*model).max_occurs >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*model).max_occurs >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    match (*model).kind as ::core::ffi::c_uint {
        0 => {
            sdl_serialize_type_ref((*model).u.element, tmp_elements, out);
        }
        1 | 2 | 3 => {
            let mut tmp: sdlContentModelPtr = ::core::ptr::null_mut::<
                _sdlContentModel,
            >();
            let mut i: size_t = zend_hash_num_elements((*model).u.content) as size_t;
            smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
            smart_str_appendc(
                out,
                (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
            );
            smart_str_appendc(
                out,
                (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
            );
            let mut __ht: *const HashTable = (*model).u.content;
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
                    tmp = (*_z).value.ptr as sdlContentModelPtr;
                    sdl_serialize_model(tmp, tmp_types, tmp_elements, out);
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        }
        4 => {
            sdl_serialize_string((*model).u.group_ref, out);
        }
        5 => {
            sdl_serialize_type_ref((*model).u.group, tmp_types, out);
        }
        _ => {}
    };
}
unsafe extern "C" fn sdl_serialize_resriction_int(
    x: sdlRestrictionIntPtr,
    mut out: *mut smart_str,
) {
    if php_zend_type_core::ptr_is_present(x.is_null()) {
        smart_str_appendc(out, 1 as ::core::ffi::c_char);
        smart_str_appendc(
            out,
            ((*x).value & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            ((*x).value >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            ((*x).value >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            ((*x).value >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                as ::core::ffi::c_char,
        );
        smart_str_appendc(out, (*x).fixed);
    } else {
        smart_str_appendc(out, 0 as ::core::ffi::c_char);
    };
}
unsafe extern "C" fn sdl_serialize_resriction_char(
    x: sdlRestrictionCharPtr,
    mut out: *mut smart_str,
) {
    if php_zend_type_core::ptr_is_present(x.is_null()) {
        smart_str_appendc(out, 1 as ::core::ffi::c_char);
        sdl_serialize_string((*x).value, out);
        smart_str_appendc(out, (*x).fixed);
    } else {
        smart_str_appendc(out, 0 as ::core::ffi::c_char);
    };
}
unsafe extern "C" fn sdl_serialize_type(
    type_0: sdlTypePtr,
    mut tmp_encoders: *const HashTable,
    mut tmp_types: *const HashTable,
    mut out: *mut smart_str,
) {
    let mut i: size_t = 0;
    let mut tmp_elements: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    smart_str_appendc(out, (*type_0).kind as ::core::ffi::c_char);
    sdl_serialize_string((*type_0).name, out);
    sdl_serialize_string((*type_0).namens, out);
    sdl_serialize_string((*type_0).def, out);
    sdl_serialize_string((*type_0).fixed, out);
    sdl_serialize_string((*type_0).ref_0, out);
    smart_str_appendc(out, (*type_0).nillable);
    smart_str_appendc(out, (*type_0).form as ::core::ffi::c_char);
    sdl_serialize_encoder_ref((*type_0).encode, tmp_encoders, out);
    if php_zend_type_core::ptr_is_present((*type_0).restrictions.is_null()) {
        smart_str_appendc(out, 1 as ::core::ffi::c_char);
        sdl_serialize_resriction_int((*(*type_0).restrictions).minExclusive, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).minInclusive, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).maxExclusive, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).maxInclusive, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).totalDigits, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).fractionDigits, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).length, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).minLength, out);
        sdl_serialize_resriction_int((*(*type_0).restrictions).maxLength, out);
        sdl_serialize_resriction_char((*(*type_0).restrictions).whiteSpace, out);
        sdl_serialize_resriction_char((*(*type_0).restrictions).pattern, out);
        if !(*(*type_0).restrictions).enumeration.is_null() {
            i = zend_hash_num_elements((*(*type_0).restrictions).enumeration) as size_t;
        } else {
            i = 0 as size_t;
        }
        smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
        smart_str_appendc(
            out,
            (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
        );
        smart_str_appendc(
            out,
            (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
        );
        if php_zend_type_core::value_is_positive(i) {
            let mut tmp: sdlRestrictionCharPtr = ::core::ptr::null_mut::<
                _sdlRestrictionChar,
            >();
            let mut key: *const zend_string = ::core::ptr::null::<zend_string>();
            let mut __ht: *const HashTable = (*(*type_0).restrictions).enumeration;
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
                    key = (*_p).key;
                    tmp = (*_z).value.ptr as sdlRestrictionCharPtr;
                    sdl_serialize_resriction_char(tmp, out);
                    sdl_serialize_key(key, out);
                }
                _p = _p.offset(1);
            }
        }
    } else {
        smart_str_appendc(out, 0 as ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_present((*type_0).elements.is_null()) {
        i = zend_hash_num_elements((*type_0).elements) as size_t;
    } else {
        i = 0 as size_t;
    }
    smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    if php_zend_type_core::value_is_positive(i) {
        let mut tmp_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut key_0: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        tmp_elements = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(tmp_elements, i as uint32_t, None, 0 as ::core::ffi::c_int != 0);
        let mut __ht_0: *const HashTable = (*type_0).elements;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z_0: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p_0: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p_0).h;
                __key = (*_p_0).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_0 = __key;
                tmp_0 = (*_z_0).value.ptr as sdlTypePtr;
                sdl_serialize_key(key_0, out);
                sdl_serialize_type(tmp_0, tmp_encoders, tmp_types, out);
                let mut __z_0: *mut zval = &raw mut zv;
                (*__z_0).value.lval = i as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                zend_hash_str_add(
                    tmp_elements,
                    &raw mut tmp_0 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    &raw mut zv,
                );
                i = i.wrapping_sub(1);
            }
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*type_0).attributes.is_null()) {
        i = zend_hash_num_elements((*type_0).attributes) as size_t;
    } else {
        i = 0 as size_t;
    }
    smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    if php_zend_type_core::value_is_positive(i) {
        let mut tmp_1: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
        let mut key_1: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_1: *const HashTable = (*type_0).attributes;
        let mut __h_0: zend_ulong = 0;
        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx_0: uint32_t = 0 as uint32_t;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_1: *mut zval = ((*__ht_1).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
        let mut _count_0: uint32_t = (*__ht_1).nNumUsed.wrapping_sub(_idx_0);
        while php_zend_type_core::value_is_positive(_count_0) {
            let mut _z_1: *mut zval = __z_1;
            if php_zend_type_core::flags_any_set((*__ht_1).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_1 = __z_1.offset(1);
                __h_0 = _idx_0 as zend_ulong;
                _idx_0 = _idx_0.wrapping_add(1);
            } else {
                let mut _p_1: *mut Bucket = __z_1 as *mut Bucket;
                __z_1 = &raw mut (*_p_1.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h_0 = (*_p_1).h;
                __key_0 = (*_p_1).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_1 = (*_z_1).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_1 = __key_0;
                tmp_1 = (*_z_1).value.ptr as sdlAttributePtr;
                sdl_serialize_key(key_1, out);
                sdl_serialize_attribute(tmp_1, tmp_encoders, out);
            }
            _count_0 = _count_0.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*type_0).model.is_null()) {
        smart_str_appendc(out, 1 as ::core::ffi::c_char);
        sdl_serialize_model((*type_0).model, tmp_types, tmp_elements, out);
    } else {
        smart_str_appendc(out, 0 as ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_present(tmp_elements.is_null()) {
        zend_hash_destroy(tmp_elements);
        _efree(tmp_elements as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn sdl_serialize_encoder(
    enc: encodePtr,
    mut tmp_types: *const HashTable,
    mut out: *mut smart_str,
) {
    smart_str_appendc(
        out,
        ((*enc).details.type_0 & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*enc).details.type_0 >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*enc).details.type_0 >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        ((*enc).details.type_0 >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    sdl_serialize_string((*enc).details.type_str, out);
    sdl_serialize_string((*enc).details.ns, out);
    sdl_serialize_type_ref((*enc).details.sdl_type, tmp_types, out);
}
unsafe extern "C" fn sdl_serialize_parameters(
    mut ht: *const HashTable,
    mut tmp_encoders: *const HashTable,
    mut tmp_types: *const HashTable,
    mut out: *mut smart_str,
) {
    let mut i: size_t = 0;
    if php_zend_type_core::ptr_is_present(ht.is_null()) {
        i = zend_hash_num_elements(ht) as size_t;
    } else {
        i = 0 as size_t;
    }
    smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    if php_zend_type_core::value_is_positive(i) {
        let mut tmp: sdlParamPtr = ::core::ptr::null_mut::<_sdlParam>();
        let mut key: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht: *const HashTable = ht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __key;
                tmp = (*_z).value.ptr as sdlParamPtr;
                sdl_serialize_key(key, out);
                sdl_serialize_string((*tmp).paramName, out);
                smart_str_appendc(
                    out,
                    ((*tmp).order & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    ((*tmp).order >> 8 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    ((*tmp).order >> 16 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    ((*tmp).order >> 24 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                );
                sdl_serialize_encoder_ref((*tmp).encode, tmp_encoders, out);
                sdl_serialize_type_ref((*tmp).element, tmp_types, out);
            }
            _count = _count.wrapping_sub(1);
        }
    }
}
unsafe extern "C" fn sdl_serialize_soap_body(
    body: sdlSoapBindingFunctionBodyPtr,
    mut tmp_encoders: *const HashTable,
    mut tmp_types: *const HashTable,
    mut out: *mut smart_str,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    smart_str_appendc(out, (*body).use_0 as ::core::ffi::c_char);
    if (*body).use_0 as ::core::ffi::c_uint
        == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        smart_str_appendc(out, (*body).encodingStyle as ::core::ffi::c_char);
    }
    sdl_serialize_string((*body).ns, out);
    if php_zend_type_core::ptr_is_present((*body).headers.is_null()) {
        i = zend_hash_num_elements((*body).headers) as size_t;
    } else {
        i = 0 as size_t;
    }
    smart_str_appendc(out, (i & 0xff as size_t) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as size_t) as ::core::ffi::c_char,
    );
    if php_zend_type_core::value_is_positive(i) {
        let mut tmp: sdlSoapBindingFunctionHeaderPtr = ::core::ptr::null_mut::<
            _sdlSoapBindingFunctionHeader,
        >();
        let mut key: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht: *const HashTable = (*body).headers;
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
                key = (*_p).key;
                tmp = (*_z).value.ptr as sdlSoapBindingFunctionHeaderPtr;
                sdl_serialize_key(key, out);
                smart_str_appendc(out, (*tmp).use_0 as ::core::ffi::c_char);
                if (*tmp).use_0 as ::core::ffi::c_uint
                    == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    smart_str_appendc(out, (*tmp).encodingStyle as ::core::ffi::c_char);
                }
                sdl_serialize_string((*tmp).name, out);
                sdl_serialize_string((*tmp).ns, out);
                sdl_serialize_encoder_ref((*tmp).encode, tmp_encoders, out);
                sdl_serialize_type_ref((*tmp).element, tmp_types, out);
                if php_zend_type_core::ptr_is_present((*tmp).headerfaults.is_null()) {
                    j = zend_hash_num_elements((*tmp).headerfaults) as size_t;
                } else {
                    j = 0 as size_t;
                }
                smart_str_appendc(out, (j & 0xff as size_t) as ::core::ffi::c_char);
                smart_str_appendc(
                    out,
                    (j >> 8 as ::core::ffi::c_int & 0xff as size_t)
                        as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    (j >> 16 as ::core::ffi::c_int & 0xff as size_t)
                        as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    (j >> 24 as ::core::ffi::c_int & 0xff as size_t)
                        as ::core::ffi::c_char,
                );
                if php_zend_type_core::value_is_positive(j) {
                    let mut tmp2: sdlSoapBindingFunctionHeaderPtr = ::core::ptr::null_mut::<
                        _sdlSoapBindingFunctionHeader,
                    >();
                    let mut key_inner: *const zend_string = ::core::ptr::null::<
                        zend_string,
                    >();
                    let mut __ht_0: *const HashTable = (*tmp).headerfaults;
                    let mut _p_0: *mut Bucket = (*__ht_0)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_0: *const Bucket = (*__ht_0)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_0).nNumUsed as isize);
                    while _p_0 != _end_0 as *mut Bucket {
                        let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_0 = (*_z_0).value.zv as *mut zval;
                        }
                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            key_inner = (*_p_0).key;
                            tmp2 = (*_z_0).value.ptr as sdlSoapBindingFunctionHeaderPtr;
                            sdl_serialize_key(key_inner, out);
                            smart_str_appendc(out, (*tmp2).use_0 as ::core::ffi::c_char);
                            if (*tmp2).use_0 as ::core::ffi::c_uint
                                == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                smart_str_appendc(
                                    out,
                                    (*tmp2).encodingStyle as ::core::ffi::c_char,
                                );
                            }
                            sdl_serialize_string((*tmp2).name, out);
                            sdl_serialize_string((*tmp2).ns, out);
                            sdl_serialize_encoder_ref((*tmp2).encode, tmp_encoders, out);
                            sdl_serialize_type_ref((*tmp2).element, tmp_types, out);
                        }
                        _p_0 = _p_0.offset(1);
                    }
                }
            }
            _p = _p.offset(1);
        }
    }
}
unsafe extern "C" fn add_sdl_to_cache(
    mut fn_0: *const ::core::ffi::c_char,
    mut uri: *const ::core::ffi::c_char,
    mut t: time_t,
    mut sdl: sdlPtr,
) {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut out: *mut smart_str = &raw mut buf;
    let mut i: ::core::ffi::c_int = 0;
    let mut type_num: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut encoder_num: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut f: ::core::ffi::c_int = 0;
    let mut enc: *const encode = ::core::ptr::null::<encode>();
    let mut tmp_types: HashTable = _zend_array {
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
    let mut tmp_encoders: HashTable = _zend_array {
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
    let mut tmp_bindings: HashTable = _zend_array {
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
    let mut tmp_functions: HashTable = _zend_array {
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
    let mut temp_file_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    f = php_open_temporary_fd_ex(
        soap_globals.cache_dir,
        b"tmp.wsdl.\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut temp_file_path,
        PHP_TMP_FILE_SILENT as uint32_t,
    );
    if f < 0 as ::core::ffi::c_int {
        return;
    }
    _zend_hash_init(
        &raw mut tmp_types,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut tmp_encoders,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut tmp_bindings,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut tmp_functions,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    smart_str_appendl(
        out,
        b"wsdl\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
    );
    smart_str_appendc(out, 0x11 as ::core::ffi::c_char);
    smart_str_appendc(out, 0 as ::core::ffi::c_char);
    smart_str_appendl(
        out,
        &raw mut t as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<time_t>() as size_t,
    );
    sdl_serialize_string(uri, out);
    sdl_serialize_string((*sdl).source, out);
    sdl_serialize_string((*sdl).target_ns, out);
    if php_zend_type_core::ptr_is_present((*sdl).groups.is_null()) {
        i = zend_hash_num_elements((*sdl).groups) as ::core::ffi::c_int;
    } else {
        i = 0 as ::core::ffi::c_int;
    }
    smart_str_appendc(out, (i & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    if i > 0 as ::core::ffi::c_int {
        let mut tmp: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __ht: *const HashTable = (*sdl).groups;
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
                tmp = (*_z).value.ptr as sdlTypePtr;
                let mut __z: *mut zval = &raw mut zv;
                (*__z).value.lval = type_num as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
                zend_hash_str_add(
                    &raw mut tmp_types,
                    &raw mut tmp as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    &raw mut zv,
                );
                type_num += 1;
            }
            _p = _p.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).types.is_null()) {
        i = zend_hash_num_elements((*sdl).types) as ::core::ffi::c_int;
    } else {
        i = 0 as ::core::ffi::c_int;
    }
    smart_str_appendc(out, (i & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    if i > 0 as ::core::ffi::c_int {
        let mut tmp_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut zv_0: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __ht_0: *const HashTable = (*sdl).types;
        let mut _count: uint32_t = (*__ht_0).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp_0 = (*_z_0).value.ptr as sdlTypePtr;
                let mut __z_0: *mut zval = &raw mut zv_0;
                (*__z_0).value.lval = type_num as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                zend_hash_str_add(
                    &raw mut tmp_types,
                    &raw mut tmp_0 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    &raw mut zv_0,
                );
                type_num += 1;
            }
            _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size as isize)
                as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).elements.is_null()) {
        i = zend_hash_num_elements((*sdl).elements) as ::core::ffi::c_int;
    } else {
        i = 0 as ::core::ffi::c_int;
    }
    smart_str_appendc(out, (i & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    if i > 0 as ::core::ffi::c_int {
        let mut tmp_1: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut zv_1: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __ht_1: *const HashTable = (*sdl).elements;
        let mut _p_0: *mut Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset((*__ht_1).nNumUsed as isize);
        while _p_0 != _end_0 as *mut Bucket {
            let mut _z_1: *mut zval = &raw mut (*_p_0).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp_1 = (*_z_1).value.ptr as sdlTypePtr;
                let mut __z_1: *mut zval = &raw mut zv_1;
                (*__z_1).value.lval = type_num as zend_long;
                (*__z_1).u1.type_info = IS_LONG as uint32_t;
                zend_hash_str_add(
                    &raw mut tmp_types,
                    &raw mut tmp_1 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    &raw mut zv_1,
                );
                type_num += 1;
            }
            _p_0 = _p_0.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).encoders.is_null()) {
        i = zend_hash_num_elements((*sdl).encoders) as ::core::ffi::c_int;
    } else {
        i = 0 as ::core::ffi::c_int;
    }
    smart_str_appendc(out, (i & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    if i > 0 as ::core::ffi::c_int {
        let mut tmp_2: encodePtr = ::core::ptr::null_mut::<_encode>();
        let mut zv_2: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __ht_2: *const HashTable = (*sdl).encoders;
        let mut _count_0: uint32_t = (*__ht_2).nNumUsed;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_2).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z_2: *mut zval = (*__ht_2).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count_0) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp_2 = (*_z_2).value.ptr as encodePtr;
                let mut __z_2: *mut zval = &raw mut zv_2;
                (*__z_2).value.lval = encoder_num as zend_long;
                (*__z_2).u1.type_info = IS_LONG as uint32_t;
                zend_hash_str_add(
                    &raw mut tmp_encoders,
                    &raw mut tmp_2 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<encodePtr>() as size_t,
                    &raw mut zv_2,
                );
                encoder_num += 1;
            }
            _z_2 = (_z_2 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                as *mut zval;
            _count_0 = _count_0.wrapping_sub(1);
        }
    }
    enc = &raw mut defaultEncoding as *mut encode;
    while (*enc).details.type_0 != END_KNOWN_TYPES {
        let mut zv_3: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z_3: *mut zval = &raw mut zv_3;
        (*__z_3).value.lval = encoder_num as zend_long;
        (*__z_3).u1.type_info = IS_LONG as uint32_t;
        zend_hash_str_add(
            &raw mut tmp_encoders,
            &raw mut enc as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<encodePtr>() as size_t,
            &raw mut zv_3,
        );
        enc = enc.offset(1);
        encoder_num += 1;
    }
    if php_zend_type_core::ptr_is_present((*sdl).groups.is_null()) {
        let mut tmp_3: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut key: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_3: *const HashTable = (*sdl).groups;
        let mut _p_1: *mut Bucket = (*__ht_3)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_1: *const Bucket = (*__ht_3)
            .c2rust_unnamed
            .arData
            .offset((*__ht_3).nNumUsed as isize);
        while _p_1 != _end_1 as *mut Bucket {
            let mut _z_3: *mut zval = &raw mut (*_p_1).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_3 = (*_z_3).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = (*_p_1).key;
                tmp_3 = (*_z_3).value.ptr as sdlTypePtr;
                sdl_serialize_key(key, out);
                sdl_serialize_type(
                    tmp_3,
                    &raw mut tmp_encoders,
                    &raw mut tmp_types,
                    out,
                );
            }
            _p_1 = _p_1.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).types.is_null()) {
        let mut tmp_4: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut key_0: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_4: *const HashTable = (*sdl).types;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_4).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_4: *mut zval = ((*__ht_4).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size_1) as isize) as *mut zval;
        let mut _count_1: uint32_t = (*__ht_4).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count_1) {
            let mut _z_4: *mut zval = __z_4;
            if php_zend_type_core::flags_any_set((*__ht_4).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_4 = __z_4.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p_2: *mut Bucket = __z_4 as *mut Bucket;
                __z_4 = &raw mut (*_p_2.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p_2).h;
                __key = (*_p_2).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_4 = (*_z_4).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_4) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_0 = __key;
                tmp_4 = (*_z_4).value.ptr as sdlTypePtr;
                sdl_serialize_key(key_0, out);
                sdl_serialize_type(
                    tmp_4,
                    &raw mut tmp_encoders,
                    &raw mut tmp_types,
                    out,
                );
            }
            _count_1 = _count_1.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).elements.is_null()) {
        let mut tmp_5: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut key_1: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_5: *const HashTable = (*sdl).elements;
        let mut _p_3: *mut Bucket = (*__ht_5)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_2: *const Bucket = (*__ht_5)
            .c2rust_unnamed
            .arData
            .offset((*__ht_5).nNumUsed as isize);
        while _p_3 != _end_2 as *mut Bucket {
            let mut _z_5: *mut zval = &raw mut (*_p_3).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_5) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_5 = (*_z_5).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_5) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_1 = (*_p_3).key;
                tmp_5 = (*_z_5).value.ptr as sdlTypePtr;
                sdl_serialize_key(key_1, out);
                sdl_serialize_type(
                    tmp_5,
                    &raw mut tmp_encoders,
                    &raw mut tmp_types,
                    out,
                );
            }
            _p_3 = _p_3.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).encoders.is_null()) {
        let mut tmp_6: encodePtr = ::core::ptr::null_mut::<_encode>();
        let mut key_2: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_6: *const HashTable = (*sdl).encoders;
        let mut __h_0: zend_ulong = 0;
        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx_0: uint32_t = 0 as uint32_t;
        let mut _size_2: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_6).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_5: *mut zval = ((*__ht_6).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx_0 as size_t).wrapping_mul(_size_2) as isize) as *mut zval;
        let mut _count_2: uint32_t = (*__ht_6).nNumUsed.wrapping_sub(_idx_0);
        while php_zend_type_core::value_is_positive(_count_2) {
            let mut _z_6: *mut zval = __z_5;
            if php_zend_type_core::flags_any_set((*__ht_6).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_5 = __z_5.offset(1);
                __h_0 = _idx_0 as zend_ulong;
                _idx_0 = _idx_0.wrapping_add(1);
            } else {
                let mut _p_4: *mut Bucket = __z_5 as *mut Bucket;
                __z_5 = &raw mut (*_p_4.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h_0 = (*_p_4).h;
                __key_0 = (*_p_4).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_6) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_6 = (*_z_6).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_6) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_2 = __key_0;
                tmp_6 = (*_z_6).value.ptr as encodePtr;
                sdl_serialize_key(key_2, out);
                sdl_serialize_encoder(tmp_6, &raw mut tmp_types, out);
            }
            _count_2 = _count_2.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).bindings.is_null()) {
        i = zend_hash_num_elements((*sdl).bindings) as ::core::ffi::c_int;
    } else {
        i = 0 as ::core::ffi::c_int;
    }
    smart_str_appendc(out, (i & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    if i > 0 as ::core::ffi::c_int {
        let mut tmp_7: sdlBindingPtr = ::core::ptr::null_mut::<_sdlBinding>();
        let mut binding_num: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut zv_4: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut key_3: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_7: *const HashTable = (*sdl).bindings;
        let mut _p_5: *mut Bucket = (*__ht_7)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_3: *const Bucket = (*__ht_7)
            .c2rust_unnamed
            .arData
            .offset((*__ht_7).nNumUsed as isize);
        while _p_5 != _end_3 as *mut Bucket {
            let mut _z_7: *mut zval = &raw mut (*_p_5).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_7) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_7 = (*_z_7).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_7) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_3 = (*_p_5).key;
                tmp_7 = (*_z_7).value.ptr as sdlBindingPtr;
                sdl_serialize_key(key_3, out);
                sdl_serialize_string((*tmp_7).name, out);
                sdl_serialize_string((*tmp_7).location, out);
                smart_str_appendc(out, (*tmp_7).bindingType as ::core::ffi::c_char);
                if (*tmp_7).bindingType as ::core::ffi::c_uint
                    == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                    && php_zend_type_core::ptr_is_present((*tmp_7).bindingAttributes.is_null())
                {
                    let mut binding: sdlSoapBindingPtr = (*tmp_7).bindingAttributes
                        as sdlSoapBindingPtr;
                    smart_str_appendc(out, (*binding).style as ::core::ffi::c_char);
                    smart_str_appendc(out, (*binding).transport as ::core::ffi::c_char);
                } else {
                    smart_str_appendc(out, 0 as ::core::ffi::c_char);
                }
                let mut __z_6: *mut zval = &raw mut zv_4;
                (*__z_6).value.lval = binding_num as zend_long;
                (*__z_6).u1.type_info = IS_LONG as uint32_t;
                zend_hash_str_add(
                    &raw mut tmp_bindings,
                    &raw mut tmp_7 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlBindingPtr>() as size_t,
                    &raw mut zv_4,
                );
                binding_num += 1;
            }
            _p_5 = _p_5.offset(1);
        }
    }
    i = zend_hash_num_elements(&raw mut (*sdl).functions) as ::core::ffi::c_int;
    smart_str_appendc(out, (i & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    if i > 0 as ::core::ffi::c_int {
        let mut tmp_8: sdlFunctionPtr = ::core::ptr::null_mut::<_sdlFunction>();
        let mut binding_num_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut zv_5: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut function_num: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut key_4: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_8: *const HashTable = &raw mut (*sdl).functions;
        let mut _p_6: *mut Bucket = (*__ht_8)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_4: *const Bucket = (*__ht_8)
            .c2rust_unnamed
            .arData
            .offset((*__ht_8).nNumUsed as isize);
        while _p_6 != _end_4 as *mut Bucket {
            let mut _z_8: *mut zval = &raw mut (*_p_6).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_8) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_8 = (*_z_8).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_8) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_4 = (*_p_6).key;
                tmp_8 = (*_z_8).value.ptr as sdlFunctionPtr;
                sdl_serialize_key(key_4, out);
                sdl_serialize_string((*tmp_8).functionName, out);
                sdl_serialize_string((*tmp_8).requestName, out);
                sdl_serialize_string((*tmp_8).responseName, out);
                if php_zend_type_core::ptr_is_present((*tmp_8).binding.is_null()) {
                    binding_num_0 = zend_hash_str_find(
                        &raw mut tmp_bindings,
                        &raw mut (*tmp_8).binding as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<*mut _sdlBinding>() as size_t,
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(binding_num_0.is_null()) {
                        smart_str_appendc(
                            out,
                            ((*binding_num_0).value.lval & 0xff as zend_long)
                                as ::core::ffi::c_char,
                        );
                        smart_str_appendc(
                            out,
                            ((*binding_num_0).value.lval >> 8 as ::core::ffi::c_int
                                & 0xff as zend_long) as ::core::ffi::c_char,
                        );
                        smart_str_appendc(
                            out,
                            ((*binding_num_0).value.lval >> 16 as ::core::ffi::c_int
                                & 0xff as zend_long) as ::core::ffi::c_char,
                        );
                        smart_str_appendc(
                            out,
                            ((*binding_num_0).value.lval >> 24 as ::core::ffi::c_int
                                & 0xff as zend_long) as ::core::ffi::c_char,
                        );
                        if php_zend_type_core::value_is_nonnegative((*binding_num_0).value.lval) {
                            if (*(*tmp_8).binding).bindingType as ::core::ffi::c_uint
                                == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                                && php_zend_type_core::ptr_is_present((*tmp_8).bindingAttributes.is_null())
                            {
                                let mut binding_0: sdlSoapBindingFunctionPtr = (*tmp_8)
                                    .bindingAttributes as sdlSoapBindingFunctionPtr;
                                smart_str_appendc(
                                    out,
                                    (*binding_0).style as ::core::ffi::c_char,
                                );
                                sdl_serialize_string((*binding_0).soapAction, out);
                                sdl_serialize_soap_body(
                                    &raw mut (*binding_0).input,
                                    &raw mut tmp_encoders,
                                    &raw mut tmp_types,
                                    out,
                                );
                                sdl_serialize_soap_body(
                                    &raw mut (*binding_0).output,
                                    &raw mut tmp_encoders,
                                    &raw mut tmp_types,
                                    out,
                                );
                            } else {
                                smart_str_appendc(out, 0 as ::core::ffi::c_char);
                            }
                        }
                    }
                }
                sdl_serialize_parameters(
                    (*tmp_8).requestParameters,
                    &raw mut tmp_encoders,
                    &raw mut tmp_types,
                    out,
                );
                sdl_serialize_parameters(
                    (*tmp_8).responseParameters,
                    &raw mut tmp_encoders,
                    &raw mut tmp_types,
                    out,
                );
                if php_zend_type_core::ptr_is_present((*tmp_8).faults.is_null()) {
                    let mut fault: sdlFaultPtr = ::core::ptr::null_mut::<_sdlFault>();
                    let mut key_inner: *const zend_string = ::core::ptr::null::<
                        zend_string,
                    >();
                    smart_str_appendc(
                        out,
                        (zend_hash_num_elements((*tmp_8).faults) & 0xff as uint32_t)
                            as ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        out,
                        (zend_hash_num_elements((*tmp_8).faults)
                            >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
                            as ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        out,
                        (zend_hash_num_elements((*tmp_8).faults)
                            >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
                            as ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        out,
                        (zend_hash_num_elements((*tmp_8).faults)
                            >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
                            as ::core::ffi::c_char,
                    );
                    let mut __ht_9: *const HashTable = (*tmp_8).faults;
                    let mut _p_7: *mut Bucket = (*__ht_9)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_5: *const Bucket = (*__ht_9)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_9).nNumUsed as isize);
                    while _p_7 != _end_5 as *mut Bucket {
                        let mut _z_9: *mut zval = &raw mut (*_p_7).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_9) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_9 = (*_z_9).value.zv as *mut zval;
                        }
                        if !((zval_get_type(_z_9) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            key_inner = (*_p_7).key;
                            fault = (*_z_9).value.ptr as sdlFaultPtr;
                            sdl_serialize_key(key_inner, out);
                            sdl_serialize_string((*fault).name, out);
                            sdl_serialize_parameters(
                                (*fault).details,
                                &raw mut tmp_encoders,
                                &raw mut tmp_types,
                                out,
                            );
                            if (*(*tmp_8).binding).bindingType as ::core::ffi::c_uint
                                == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                                && php_zend_type_core::ptr_is_present((*fault).bindingAttributes.is_null())
                            {
                                let mut binding_1: sdlSoapBindingFunctionFaultPtr = (*fault)
                                    .bindingAttributes as sdlSoapBindingFunctionFaultPtr;
                                smart_str_appendc(
                                    out,
                                    (*binding_1).use_0 as ::core::ffi::c_char,
                                );
                                if (*binding_1).use_0 as ::core::ffi::c_uint
                                    == SOAP_ENCODED as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    smart_str_appendc(
                                        out,
                                        (*binding_1).encodingStyle as ::core::ffi::c_char,
                                    );
                                }
                                sdl_serialize_string((*binding_1).ns, out);
                            } else {
                                smart_str_appendc(out, 0 as ::core::ffi::c_char);
                            }
                        }
                        _p_7 = _p_7.offset(1);
                    }
                } else {
                    smart_str_appendc(
                        out,
                        (0 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                            as ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        out,
                        (0 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        out,
                        (0 as ::core::ffi::c_int >> 16 as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        out,
                        (0 as ::core::ffi::c_int >> 24 as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                }
                let mut __z_7: *mut zval = &raw mut zv_5;
                (*__z_7).value.lval = function_num as zend_long;
                (*__z_7).u1.type_info = IS_LONG as uint32_t;
                zend_hash_str_add(
                    &raw mut tmp_functions,
                    &raw mut tmp_8 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlFunctionPtr>() as size_t,
                    &raw mut zv_5,
                );
                function_num += 1;
            }
            _p_6 = _p_6.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).requests.is_null()) {
        i = zend_hash_num_elements((*sdl).requests) as ::core::ffi::c_int;
    } else {
        i = 0 as ::core::ffi::c_int;
    }
    smart_str_appendc(out, (i & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char);
    smart_str_appendc(
        out,
        (i >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    smart_str_appendc(
        out,
        (i >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_char,
    );
    if i > 0 as ::core::ffi::c_int {
        let mut tmp_9: sdlFunctionPtr = ::core::ptr::null_mut::<_sdlFunction>();
        let mut function_num_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key_5: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht_10: *const HashTable = (*sdl).requests;
        let mut _p_8: *mut Bucket = (*__ht_10)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_6: *const Bucket = (*__ht_10)
            .c2rust_unnamed
            .arData
            .offset((*__ht_10).nNumUsed as isize);
        while _p_8 != _end_6 as *mut Bucket {
            let mut _z_10: *mut zval = &raw mut (*_p_8).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_10) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_10 = (*_z_10).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_10) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_5 = (*_p_8).key;
                tmp_9 = (*_z_10).value.ptr as sdlFunctionPtr;
                function_num_0 = zend_hash_str_find(
                    &raw mut tmp_functions,
                    &raw mut tmp_9 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlFunctionPtr>() as size_t,
                ) as *mut zval;
                smart_str_appendc(
                    out,
                    ((*function_num_0).value.lval & 0xff as zend_long)
                        as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    ((*function_num_0).value.lval >> 8 as ::core::ffi::c_int
                        & 0xff as zend_long) as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    ((*function_num_0).value.lval >> 16 as ::core::ffi::c_int
                        & 0xff as zend_long) as ::core::ffi::c_char,
                );
                smart_str_appendc(
                    out,
                    ((*function_num_0).value.lval >> 24 as ::core::ffi::c_int
                        & 0xff as zend_long) as ::core::ffi::c_char,
                );
                sdl_serialize_key(key_5, out);
            }
            _p_8 = _p_8.offset(1);
        }
    }
    let mut valid_file: bool = write(
        f,
        &raw mut (*buf.s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*buf.s).len,
    ) as size_t == (*buf.s).len;
    close(f);
    if valid_file {
        if rename(&raw mut (*temp_file_path).val as *mut ::core::ffi::c_char, fn_0)
            < 0 as ::core::ffi::c_int
        {
            unlink(&raw mut (*temp_file_path).val as *mut ::core::ffi::c_char);
        }
    }
    smart_str_free(&raw mut buf);
    zend_hash_destroy(&raw mut tmp_functions);
    zend_hash_destroy(&raw mut tmp_bindings);
    zend_hash_destroy(&raw mut tmp_encoders);
    zend_hash_destroy(&raw mut tmp_types);
    zend_string_release_ex(temp_file_path as *mut zend_string, false_0 != 0);
}
unsafe extern "C" fn make_persistent_restriction_int(
    mut data: *mut ::core::ffi::c_void,
) {
    let mut rest: *mut sdlRestrictionIntPtr = data as *mut sdlRestrictionIntPtr;
    let mut prest: sdlRestrictionIntPtr = ::core::ptr::null_mut::<_sdlRestrictionInt>();
    prest = malloc(::core::mem::size_of::<sdlRestrictionInt>() as size_t)
        as sdlRestrictionIntPtr;
    *prest = **rest;
    *rest = prest;
}
unsafe extern "C" fn make_persistent_restriction_char_int(
    mut rest: *mut sdlRestrictionCharPtr,
) {
    let mut prest: sdlRestrictionCharPtr = ::core::ptr::null_mut::<
        _sdlRestrictionChar,
    >();
    prest = malloc(::core::mem::size_of::<sdlRestrictionChar>() as size_t)
        as sdlRestrictionCharPtr;
    memset(
        prest as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlRestrictionChar>() as size_t,
    );
    (*prest).value = strdup((**rest).value);
    (*prest).fixed = (**rest).fixed;
    *rest = prest;
}
unsafe extern "C" fn make_persistent_sdl_type_ref(
    mut type_0: *mut sdlTypePtr,
    mut ptr_map: *mut HashTable,
    mut bp_types: *mut HashTable,
) {
    let mut tmp: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    tmp = zend_hash_str_find_ptr(
        ptr_map,
        type_0 as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<sdlTypePtr>() as size_t,
    ) as sdlTypePtr;
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        *type_0 = tmp;
    } else {
        zend_hash_next_index_insert_ptr(bp_types, *type_0 as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn make_persistent_sdl_encoder_ref(
    mut enc: *mut encodePtr,
    mut ptr_map: *mut HashTable,
    mut bp_encoders: *mut HashTable,
) {
    let mut tmp: encodePtr = ::core::ptr::null_mut::<_encode>();
    if *enc >= &raw mut defaultEncoding as *mut encode
        && *enc
            < (&raw mut defaultEncoding as *mut encode)
                .offset(numDefaultEncodings as isize)
    {
        return;
    }
    tmp = zend_hash_str_find_ptr(
        ptr_map,
        enc as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<encodePtr>() as size_t,
    ) as encodePtr;
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        *enc = tmp;
    } else {
        zend_hash_next_index_insert_ptr(bp_encoders, enc as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn make_persistent_sdl_function_headers(
    mut headers: *mut HashTable,
    mut ptr_map: *mut HashTable,
) -> *mut HashTable {
    let mut pheaders: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmp: sdlSoapBindingFunctionHeaderPtr = ::core::ptr::null_mut::<
        _sdlSoapBindingFunctionHeader,
    >();
    let mut pheader: sdlSoapBindingFunctionHeaderPtr = ::core::ptr::null_mut::<
        _sdlSoapBindingFunctionHeader,
    >();
    let mut penc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut ptype: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    pheaders = malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    _zend_hash_init(
        pheaders,
        zend_hash_num_elements(headers),
        Some(delete_header_persistent as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *const HashTable = headers;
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
            tmp = (*_z).value.ptr as sdlSoapBindingFunctionHeaderPtr;
            pheader = malloc(
                ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
            ) as sdlSoapBindingFunctionHeaderPtr;
            memset(
                pheader as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlSoapBindingFunctionHeader>() as size_t,
            );
            *pheader = *tmp;
            if php_zend_type_core::ptr_is_present((*pheader).name.is_null()) {
                (*pheader).name = strdup((*pheader).name);
            }
            if php_zend_type_core::ptr_is_present((*pheader).ns.is_null()) {
                (*pheader).ns = strdup((*pheader).ns);
            }
            if php_zend_type_core::ptr_is_present((*pheader).encode.is_null())
                && !(*(*pheader).encode).details.sdl_type.is_null()
            {
                penc = zend_hash_str_find_ptr(
                    ptr_map,
                    &raw mut (*pheader).encode as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<encodePtr>() as size_t,
                ) as encodePtr;
                php_zend_type_core::ptr_is_absent(penc.is_null());
                (*pheader).encode = penc;
            }
            if php_zend_type_core::ptr_is_present((*pheader).element.is_null()) {
                ptype = zend_hash_str_find_ptr(
                    ptr_map,
                    &raw mut (*pheader).element as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                ) as sdlTypePtr;
                php_zend_type_core::ptr_is_absent(ptype.is_null());
                (*pheader).element = ptype;
            }
            if php_zend_type_core::ptr_is_present((*pheader).headerfaults.is_null()) {
                (*pheader).headerfaults = make_persistent_sdl_function_headers(
                    (*pheader).headerfaults,
                    ptr_map,
                );
            }
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                zend_hash_str_add_ptr(
                    pheaders,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    pheader as *mut ::core::ffi::c_void,
                );
            } else {
                zend_hash_next_index_insert_ptr(
                    pheaders,
                    pheader as *mut ::core::ffi::c_void,
                );
            }
        }
        _p = _p.offset(1);
    }
    return pheaders;
}
unsafe extern "C" fn make_persistent_sdl_soap_body(
    mut body: sdlSoapBindingFunctionBodyPtr,
    mut ptr_map: *mut HashTable,
) {
    if php_zend_type_core::ptr_is_present((*body).ns.is_null()) {
        (*body).ns = strdup((*body).ns);
    }
    if php_zend_type_core::ptr_is_present((*body).headers.is_null()) {
        (*body).headers = make_persistent_sdl_function_headers((*body).headers, ptr_map);
    }
}
unsafe extern "C" fn make_persistent_sdl_parameters(
    mut params: *mut HashTable,
    mut ptr_map: *mut HashTable,
) -> *mut HashTable {
    let mut pparams: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmp: sdlParamPtr = ::core::ptr::null_mut::<_sdlParam>();
    let mut pparam: sdlParamPtr = ::core::ptr::null_mut::<_sdlParam>();
    let mut ptype: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    let mut penc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    pparams = malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    _zend_hash_init(
        pparams,
        zend_hash_num_elements(params),
        Some(delete_parameter_persistent as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *const HashTable = params;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            key = __key;
            tmp = (*_z).value.ptr as sdlParamPtr;
            pparam = malloc(::core::mem::size_of::<sdlParam>() as size_t) as sdlParamPtr;
            memset(
                pparam as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlParam>() as size_t,
            );
            *pparam = *tmp;
            if php_zend_type_core::ptr_is_present((*pparam).paramName.is_null()) {
                (*pparam).paramName = strdup((*pparam).paramName);
            }
            if php_zend_type_core::ptr_is_present((*pparam).encode.is_null())
                && !(*(*pparam).encode).details.sdl_type.is_null()
            {
                penc = zend_hash_str_find_ptr(
                    ptr_map,
                    &raw mut (*pparam).encode as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<encodePtr>() as size_t,
                ) as encodePtr;
                php_zend_type_core::ptr_is_absent(penc.is_null());
                (*pparam).encode = penc;
            }
            if php_zend_type_core::ptr_is_present((*pparam).element.is_null()) {
                ptype = zend_hash_str_find_ptr(
                    ptr_map,
                    &raw mut (*pparam).element as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                ) as sdlTypePtr;
                php_zend_type_core::ptr_is_absent(ptype.is_null());
                (*pparam).element = ptype;
            }
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                zend_hash_str_add_ptr(
                    pparams,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    pparam as *mut ::core::ffi::c_void,
                );
            } else {
                zend_hash_next_index_insert_ptr(
                    pparams,
                    pparam as *mut ::core::ffi::c_void,
                );
            }
        }
        _count = _count.wrapping_sub(1);
    }
    return pparams;
}
unsafe extern "C" fn make_persistent_sdl_function_faults(
    mut func: sdlFunctionPtr,
    mut faults: *mut HashTable,
    mut ptr_map: *mut HashTable,
) -> *mut HashTable {
    let mut pfaults: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmp: sdlFaultPtr = ::core::ptr::null_mut::<_sdlFault>();
    let mut pfault: sdlFaultPtr = ::core::ptr::null_mut::<_sdlFault>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    pfaults = malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    _zend_hash_init(
        pfaults,
        zend_hash_num_elements(faults),
        Some(delete_fault_persistent as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *const HashTable = faults;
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
            tmp = (*_z).value.ptr as sdlFaultPtr;
            pfault = malloc(::core::mem::size_of::<sdlFault>() as size_t) as sdlFaultPtr;
            memset(
                pfault as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlFault>() as size_t,
            );
            *pfault = *tmp;
            if php_zend_type_core::ptr_is_present((*pfault).name.is_null()) {
                (*pfault).name = strdup((*pfault).name);
            }
            if php_zend_type_core::ptr_is_present((*pfault).details.is_null()) {
                (*pfault).details = make_persistent_sdl_parameters(
                    (*pfault).details,
                    ptr_map,
                );
            }
            if (*(*func).binding).bindingType as ::core::ffi::c_uint
                == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
                && php_zend_type_core::ptr_is_present((*pfault).bindingAttributes.is_null())
            {
                let mut soap_binding: sdlSoapBindingFunctionFaultPtr = ::core::ptr::null_mut::<
                    _sdlSoapBindingFunctionFault,
                >();
                soap_binding = malloc(
                    ::core::mem::size_of::<sdlSoapBindingFunctionFault>() as size_t,
                ) as sdlSoapBindingFunctionFaultPtr;
                memset(
                    soap_binding as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<sdlSoapBindingFunctionFault>() as size_t,
                );
                *soap_binding = *((*pfault).bindingAttributes
                    as sdlSoapBindingFunctionFaultPtr);
                if php_zend_type_core::ptr_is_present((*soap_binding).ns.is_null()) {
                    (*soap_binding).ns = strdup((*soap_binding).ns);
                }
                (*pfault).bindingAttributes = soap_binding as *mut ::core::ffi::c_void;
            }
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                zend_hash_str_add_ptr(
                    pfaults,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    (*key).len,
                    pfault as *mut ::core::ffi::c_void,
                );
            } else {
                zend_hash_next_index_insert_ptr(
                    pfaults,
                    pfault as *mut ::core::ffi::c_void,
                );
            }
        }
        _p = _p.offset(1);
    }
    return pfaults;
}
unsafe extern "C" fn make_persistent_sdl_attribute(
    mut attr: sdlAttributePtr,
    mut ptr_map: *mut HashTable,
    mut bp_types: *mut HashTable,
    mut bp_encoders: *mut HashTable,
) -> sdlAttributePtr {
    let mut pattr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    pattr = malloc(::core::mem::size_of::<sdlAttribute>() as size_t) as sdlAttributePtr;
    memset(
        pattr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlAttribute>() as size_t,
    );
    *pattr = *attr;
    if php_zend_type_core::ptr_is_present((*pattr).name.is_null()) {
        (*pattr).name = strdup((*pattr).name);
    }
    if php_zend_type_core::ptr_is_present((*pattr).namens.is_null()) {
        (*pattr).namens = strdup((*pattr).namens);
    }
    if php_zend_type_core::ptr_is_present((*pattr).ref_0.is_null()) {
        (*pattr).ref_0 = strdup((*pattr).ref_0);
    }
    if php_zend_type_core::ptr_is_present((*pattr).def.is_null()) {
        (*pattr).def = strdup((*pattr).def);
    }
    if php_zend_type_core::ptr_is_present((*pattr).fixed.is_null()) {
        (*pattr).fixed = strdup((*pattr).fixed);
    }
    if php_zend_type_core::ptr_is_present((*pattr).encode.is_null()) {
        make_persistent_sdl_encoder_ref(&raw mut (*pattr).encode, ptr_map, bp_encoders);
    }
    if php_zend_type_core::ptr_is_present((*pattr).extraAttributes.is_null()) {
        let mut tmp: sdlExtraAttributePtr = ::core::ptr::null_mut::<
            _sdlExtraAttribute,
        >();
        let mut pextra: sdlExtraAttributePtr = ::core::ptr::null_mut::<
            _sdlExtraAttribute,
        >();
        (*pattr).extraAttributes = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*pattr).extraAttributes,
            zend_hash_num_elements((*attr).extraAttributes),
            Some(
                delete_extra_attribute_persistent
                    as unsafe extern "C" fn(*mut zval) -> (),
            ),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht: *const HashTable = (*attr).extraAttributes;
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
                tmp = (*_z).value.ptr as sdlExtraAttributePtr;
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    pextra = malloc(
                        ::core::mem::size_of::<sdlExtraAttribute>() as size_t,
                    ) as sdlExtraAttributePtr;
                    memset(
                        pextra as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<sdlExtraAttribute>() as size_t,
                    );
                    if php_zend_type_core::ptr_is_present((*tmp).ns.is_null()) {
                        (*pextra).ns = strdup((*tmp).ns);
                    }
                    if php_zend_type_core::ptr_is_present((*tmp).val.is_null()) {
                        (*pextra).val = strdup((*tmp).val);
                    }
                    zend_hash_str_add_ptr(
                        (*pattr).extraAttributes,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        pextra as *mut ::core::ffi::c_void,
                    );
                }
            }
            _p = _p.offset(1);
        }
    }
    return pattr;
}
unsafe extern "C" fn make_persistent_sdl_model(
    mut model: sdlContentModelPtr,
    mut ptr_map: *mut HashTable,
    mut bp_types: *mut HashTable,
    mut bp_encoders: *mut HashTable,
) -> sdlContentModelPtr {
    let mut pmodel: sdlContentModelPtr = ::core::ptr::null_mut::<_sdlContentModel>();
    let mut tmp: sdlContentModelPtr = ::core::ptr::null_mut::<_sdlContentModel>();
    let mut pcontent: sdlContentModelPtr = ::core::ptr::null_mut::<_sdlContentModel>();
    pmodel = malloc(::core::mem::size_of::<sdlContentModel>() as size_t)
        as sdlContentModelPtr;
    memset(
        pmodel as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlContentModel>() as size_t,
    );
    *pmodel = *model;
    match (*pmodel).kind as ::core::ffi::c_uint {
        0 => {
            if php_zend_type_core::ptr_is_present((*pmodel).u.element.is_null()) {
                make_persistent_sdl_type_ref(
                    &raw mut (*pmodel).u.element,
                    ptr_map,
                    bp_types,
                );
            }
        }
        1 | 2 | 3 => {
            (*pmodel).u.content = malloc(::core::mem::size_of::<HashTable>() as size_t)
                as *mut HashTable;
            _zend_hash_init(
                (*pmodel).u.content,
                zend_hash_num_elements((*model).u.content),
                Some(delete_model_persistent as unsafe extern "C" fn(*mut zval) -> ()),
                1 as ::core::ffi::c_int != 0,
            );
            let mut __ht: *const HashTable = (*model).u.content;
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
                    tmp = (*_z).value.ptr as sdlContentModelPtr;
                    pcontent = make_persistent_sdl_model(
                        tmp,
                        ptr_map,
                        bp_types,
                        bp_encoders,
                    );
                    zend_hash_next_index_insert_ptr(
                        (*pmodel).u.content,
                        pcontent as *mut ::core::ffi::c_void,
                    );
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        }
        4 => {
            if php_zend_type_core::ptr_is_present((*pmodel).u.group_ref.is_null()) {
                (*pmodel).u.group_ref = strdup((*pmodel).u.group_ref);
            }
        }
        5 => {
            if php_zend_type_core::ptr_is_present((*pmodel).u.group.is_null()) {
                make_persistent_sdl_type_ref(
                    &raw mut (*pmodel).u.group,
                    ptr_map,
                    bp_types,
                );
            }
        }
        _ => {}
    }
    return pmodel;
}
unsafe extern "C" fn make_persistent_sdl_type(
    mut type_0: sdlTypePtr,
    mut ptr_map: *mut HashTable,
    mut bp_types: *mut HashTable,
    mut bp_encoders: *mut HashTable,
) -> sdlTypePtr {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ptype: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    ptype = malloc(::core::mem::size_of::<sdlType>() as size_t) as sdlTypePtr;
    memset(
        ptype as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlType>() as size_t,
    );
    *ptype = *type_0;
    if php_zend_type_core::ptr_is_present((*ptype).name.is_null()) {
        (*ptype).name = strdup((*ptype).name);
    }
    if php_zend_type_core::ptr_is_present((*ptype).namens.is_null()) {
        (*ptype).namens = strdup((*ptype).namens);
    }
    if php_zend_type_core::ptr_is_present((*ptype).def.is_null()) {
        (*ptype).def = strdup((*ptype).def);
    }
    if php_zend_type_core::ptr_is_present((*ptype).fixed.is_null()) {
        (*ptype).fixed = strdup((*ptype).fixed);
    }
    if php_zend_type_core::ptr_is_present((*ptype).ref_0.is_null()) {
        (*ptype).ref_0 = strdup((*ptype).ref_0);
    }
    if php_zend_type_core::ptr_is_present((*ptype).encode.is_null()) {
        make_persistent_sdl_encoder_ref(&raw mut (*ptype).encode, ptr_map, bp_encoders);
    }
    if php_zend_type_core::ptr_is_present((*ptype).restrictions.is_null()) {
        (*ptype).restrictions = malloc(
            ::core::mem::size_of::<sdlRestrictions>() as size_t,
        ) as sdlRestrictionsPtr;
        memset(
            (*ptype).restrictions as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlRestrictions>() as size_t,
        );
        *(*ptype).restrictions = *(*type_0).restrictions;
        if !(*(*ptype).restrictions).minExclusive.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).minExclusive
                    as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).maxExclusive.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).maxExclusive
                    as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).minInclusive.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).minInclusive
                    as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).maxInclusive.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).maxInclusive
                    as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).totalDigits.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).totalDigits as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).fractionDigits.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).fractionDigits
                    as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).length.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).length as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).minLength.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).minLength as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).maxLength.is_null() {
            make_persistent_restriction_int(
                &raw mut (*(*ptype).restrictions).maxLength as *mut ::core::ffi::c_void,
            );
        }
        if !(*(*ptype).restrictions).whiteSpace.is_null() {
            make_persistent_restriction_char_int(
                &raw mut (*(*ptype).restrictions).whiteSpace,
            );
        }
        if !(*(*ptype).restrictions).pattern.is_null() {
            make_persistent_restriction_char_int(
                &raw mut (*(*ptype).restrictions).pattern,
            );
        }
        if !(*(*type_0).restrictions).enumeration.is_null() {
            let mut tmp: sdlRestrictionCharPtr = ::core::ptr::null_mut::<
                _sdlRestrictionChar,
            >();
            let mut penum: sdlRestrictionCharPtr = ::core::ptr::null_mut::<
                _sdlRestrictionChar,
            >();
            (*(*ptype).restrictions).enumeration = malloc(
                ::core::mem::size_of::<HashTable>() as size_t,
            ) as *mut HashTable;
            _zend_hash_init(
                (*(*ptype).restrictions).enumeration,
                zend_hash_num_elements((*(*type_0).restrictions).enumeration),
                Some(
                    delete_restriction_var_char_persistent
                        as unsafe extern "C" fn(*mut zval) -> (),
                ),
                1 as ::core::ffi::c_int != 0,
            );
            let mut __ht: *const HashTable = (*(*type_0).restrictions).enumeration;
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
                    tmp = (*_z).value.ptr as sdlRestrictionCharPtr;
                    penum = tmp;
                    make_persistent_restriction_char_int(&raw mut penum);
                    zend_hash_str_add_ptr(
                        (*(*ptype).restrictions).enumeration,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        penum as *mut ::core::ffi::c_void,
                    );
                }
                _p = _p.offset(1);
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*ptype).elements.is_null()) {
        let mut tmp_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut pelem: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        (*ptype).elements = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*ptype).elements,
            zend_hash_num_elements((*type_0).elements),
            Some(delete_type_persistent as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht_0: *const HashTable = (*type_0).elements;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z_0: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p_0: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p_0).h;
                __key = (*_p_0).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __key;
                tmp_0 = (*_z_0).value.ptr as sdlTypePtr;
                pelem = make_persistent_sdl_type(tmp_0, ptr_map, bp_types, bp_encoders);
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*ptype).elements,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        pelem as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        (*ptype).elements,
                        pelem as *mut ::core::ffi::c_void,
                    );
                }
                zend_hash_str_add_ptr(
                    ptr_map,
                    &raw mut tmp_0 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    pelem as *mut ::core::ffi::c_void,
                );
            }
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*ptype).attributes.is_null()) {
        let mut tmp_1: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
        let mut pattr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
        (*ptype).attributes = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*ptype).attributes,
            zend_hash_num_elements((*type_0).attributes),
            Some(delete_attribute_persistent as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht_1: *const HashTable = (*type_0).attributes;
        let mut __h_0: zend_ulong = 0;
        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx_0: uint32_t = 0 as uint32_t;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_0: *mut zval = ((*__ht_1).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
        let mut _count_0: uint32_t = (*__ht_1).nNumUsed.wrapping_sub(_idx_0);
        while php_zend_type_core::value_is_positive(_count_0) {
            let mut _z_1: *mut zval = __z_0;
            if php_zend_type_core::flags_any_set((*__ht_1).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_0 = __z_0.offset(1);
                __h_0 = _idx_0 as zend_ulong;
                _idx_0 = _idx_0.wrapping_add(1);
            } else {
                let mut _p_1: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p_1.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h_0 = (*_p_1).h;
                __key_0 = (*_p_1).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_1 = (*_z_1).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __key_0;
                tmp_1 = (*_z_1).value.ptr as sdlAttributePtr;
                pattr = make_persistent_sdl_attribute(
                    tmp_1,
                    ptr_map,
                    bp_types,
                    bp_encoders,
                );
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*ptype).attributes,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        pattr as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        (*ptype).attributes,
                        pattr as *mut ::core::ffi::c_void,
                    );
                }
            }
            _count_0 = _count_0.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*type_0).model.is_null()) {
        (*ptype).model = make_persistent_sdl_model(
            (*ptype).model,
            ptr_map,
            bp_types,
            bp_encoders,
        );
    }
    return ptype;
}
unsafe extern "C" fn make_persistent_sdl_encoder(
    mut enc: encodePtr,
    mut ptr_map: *mut HashTable,
    mut bp_types: *mut HashTable,
    mut bp_encoders: *mut HashTable,
) -> encodePtr {
    let mut penc: encodePtr = ::core::ptr::null_mut::<_encode>();
    penc = malloc(::core::mem::size_of::<encode>() as size_t) as encodePtr;
    memset(
        penc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<encode>() as size_t,
    );
    *penc = *enc;
    if php_zend_type_core::ptr_is_present((*penc).details.type_str.is_null()) {
        (*penc).details.type_str = strdup((*penc).details.type_str);
    }
    if php_zend_type_core::ptr_is_present((*penc).details.ns.is_null()) {
        (*penc).details.ns = strdup((*penc).details.ns);
        (*penc).details.clark_notation = zend_string_dup(
            (*penc).details.clark_notation as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_present((*penc).details.sdl_type.is_null()) {
        make_persistent_sdl_type_ref(
            &raw mut (*penc).details.sdl_type,
            ptr_map,
            bp_types,
        );
    }
    return penc;
}
unsafe extern "C" fn make_persistent_sdl_binding(
    mut bind: sdlBindingPtr,
    mut ptr_map: *mut HashTable,
) -> sdlBindingPtr {
    let mut pbind: sdlBindingPtr = ::core::ptr::null_mut::<_sdlBinding>();
    pbind = malloc(::core::mem::size_of::<sdlBinding>() as size_t) as sdlBindingPtr;
    memset(
        pbind as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlBinding>() as size_t,
    );
    *pbind = *bind;
    if php_zend_type_core::ptr_is_present((*pbind).name.is_null()) {
        (*pbind).name = strdup((*pbind).name);
    }
    if php_zend_type_core::ptr_is_present((*pbind).location.is_null()) {
        (*pbind).location = strdup((*pbind).location);
    }
    if (*pbind).bindingType as ::core::ffi::c_uint
        == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*pbind).bindingAttributes.is_null())
    {
        let mut soap_binding: sdlSoapBindingPtr = ::core::ptr::null_mut::<
            _sdlSoapBinding,
        >();
        soap_binding = malloc(::core::mem::size_of::<sdlSoapBinding>() as size_t)
            as sdlSoapBindingPtr;
        memset(
            soap_binding as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlSoapBinding>() as size_t,
        );
        *soap_binding = *((*pbind).bindingAttributes as sdlSoapBindingPtr);
        (*pbind).bindingAttributes = soap_binding as *mut ::core::ffi::c_void;
    }
    return pbind;
}
unsafe extern "C" fn make_persistent_sdl_function(
    mut func: sdlFunctionPtr,
    mut ptr_map: *mut HashTable,
) -> sdlFunctionPtr {
    let mut pfunc: sdlFunctionPtr = ::core::ptr::null_mut::<_sdlFunction>();
    pfunc = malloc(::core::mem::size_of::<sdlFunction>() as size_t) as sdlFunctionPtr;
    memset(
        pfunc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlFunction>() as size_t,
    );
    *pfunc = *func;
    if php_zend_type_core::ptr_is_present((*pfunc).functionName.is_null()) {
        (*pfunc).functionName = strdup((*pfunc).functionName);
    }
    if php_zend_type_core::ptr_is_present((*pfunc).requestName.is_null()) {
        (*pfunc).requestName = strdup((*pfunc).requestName);
    }
    if php_zend_type_core::ptr_is_present((*pfunc).responseName.is_null()) {
        (*pfunc).responseName = strdup((*pfunc).responseName);
    }
    if php_zend_type_core::ptr_is_present((*pfunc).binding.is_null()) {
        let mut tmp: sdlBindingPtr = ::core::ptr::null_mut::<_sdlBinding>();
        tmp = zend_hash_str_find_ptr(
            ptr_map,
            &raw mut (*pfunc).binding as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<*mut _sdlBinding>() as size_t,
        ) as sdlBindingPtr;
        php_zend_type_core::ptr_is_absent(tmp.is_null());
        (*pfunc).binding = tmp as *mut _sdlBinding;
        if (*(*pfunc).binding).bindingType as ::core::ffi::c_uint
            == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*pfunc).bindingAttributes.is_null())
        {
            let mut soap_binding: sdlSoapBindingFunctionPtr = ::core::ptr::null_mut::<
                _sdlSoapBindingFunction,
            >();
            soap_binding = malloc(
                ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
            ) as sdlSoapBindingFunctionPtr;
            memset(
                soap_binding as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlSoapBindingFunction>() as size_t,
            );
            *soap_binding = *((*pfunc).bindingAttributes as sdlSoapBindingFunctionPtr);
            if php_zend_type_core::ptr_is_present((*soap_binding).soapAction.is_null()) {
                (*soap_binding).soapAction = strdup((*soap_binding).soapAction);
            }
            make_persistent_sdl_soap_body(&raw mut (*soap_binding).input, ptr_map);
            make_persistent_sdl_soap_body(&raw mut (*soap_binding).output, ptr_map);
            (*pfunc).bindingAttributes = soap_binding as *mut ::core::ffi::c_void;
        }
        if php_zend_type_core::ptr_is_present((*pfunc).requestParameters.is_null()) {
            (*pfunc).requestParameters = make_persistent_sdl_parameters(
                (*pfunc).requestParameters,
                ptr_map,
            );
        }
        if php_zend_type_core::ptr_is_present((*pfunc).responseParameters.is_null()) {
            (*pfunc).responseParameters = make_persistent_sdl_parameters(
                (*pfunc).responseParameters,
                ptr_map,
            );
        }
        if php_zend_type_core::ptr_is_present((*pfunc).faults.is_null()) {
            (*pfunc).faults = make_persistent_sdl_function_faults(
                pfunc,
                (*pfunc).faults,
                ptr_map,
            );
        }
    }
    return pfunc;
}
unsafe extern "C" fn make_persistent_sdl(mut sdl: sdlPtr) -> sdlPtr {
    let mut psdl: sdlPtr = ::core::ptr::null_mut::<_sdl>();
    let mut ptr_map: HashTable = _zend_array {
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
    let mut bp_types: HashTable = _zend_array {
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
    let mut bp_encoders: HashTable = _zend_array {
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
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    _zend_hash_init(
        &raw mut bp_types,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut bp_encoders,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(&raw mut ptr_map, 0 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    psdl = malloc(::core::mem::size_of::<_sdl>() as size_t) as sdlPtr;
    memset(
        psdl as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<_sdl>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*sdl).source.is_null()) {
        (*psdl).source = strdup((*sdl).source);
    }
    if php_zend_type_core::ptr_is_present((*sdl).target_ns.is_null()) {
        (*psdl).target_ns = strdup((*sdl).target_ns);
    }
    if php_zend_type_core::ptr_is_present((*sdl).groups.is_null()) {
        let mut tmp: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut ptype: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        (*psdl).groups = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*psdl).groups,
            zend_hash_num_elements((*sdl).groups),
            Some(delete_type_persistent as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht: *const HashTable = (*sdl).groups;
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
                tmp = (*_z).value.ptr as sdlTypePtr;
                ptype = make_persistent_sdl_type(
                    tmp,
                    &raw mut ptr_map,
                    &raw mut bp_types,
                    &raw mut bp_encoders,
                );
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*psdl).groups,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        ptype as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        (*psdl).groups,
                        ptype as *mut ::core::ffi::c_void,
                    );
                }
                zend_hash_str_add_ptr(
                    &raw mut ptr_map,
                    &raw mut tmp as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    ptype as *mut ::core::ffi::c_void,
                );
            }
            _p = _p.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).types.is_null()) {
        let mut tmp_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut ptype_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        (*psdl).types = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*psdl).types,
            zend_hash_num_elements((*sdl).types),
            Some(delete_type_persistent as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht_0: *const HashTable = (*sdl).types;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z_0: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p_0: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p_0).h;
                __key = (*_p_0).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __key;
                tmp_0 = (*_z_0).value.ptr as sdlTypePtr;
                ptype_0 = make_persistent_sdl_type(
                    tmp_0,
                    &raw mut ptr_map,
                    &raw mut bp_types,
                    &raw mut bp_encoders,
                );
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*psdl).types,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        ptype_0 as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        (*psdl).types,
                        ptype_0 as *mut ::core::ffi::c_void,
                    );
                }
                zend_hash_str_add_ptr(
                    &raw mut ptr_map,
                    &raw mut tmp_0 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    ptype_0 as *mut ::core::ffi::c_void,
                );
            }
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).elements.is_null()) {
        let mut tmp_1: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut ptype_1: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        (*psdl).elements = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*psdl).elements,
            zend_hash_num_elements((*sdl).elements),
            Some(delete_type_persistent as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht_1: *const HashTable = (*sdl).elements;
        let mut _p_1: *mut Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset((*__ht_1).nNumUsed as isize);
        while _p_1 != _end_0 as *mut Bucket {
            let mut _z_1: *mut zval = &raw mut (*_p_1).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = (*_p_1).key as *mut zend_string;
                tmp_1 = (*_z_1).value.ptr as sdlTypePtr;
                ptype_1 = make_persistent_sdl_type(
                    tmp_1,
                    &raw mut ptr_map,
                    &raw mut bp_types,
                    &raw mut bp_encoders,
                );
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*psdl).elements,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        ptype_1 as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        (*psdl).elements,
                        ptype_1 as *mut ::core::ffi::c_void,
                    );
                }
                zend_hash_str_add_ptr(
                    &raw mut ptr_map,
                    &raw mut tmp_1 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                    ptype_1 as *mut ::core::ffi::c_void,
                );
            }
            _p_1 = _p_1.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).encoders.is_null()) {
        let mut tmp_2: encodePtr = ::core::ptr::null_mut::<_encode>();
        let mut penc: encodePtr = ::core::ptr::null_mut::<_encode>();
        (*psdl).encoders = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*psdl).encoders,
            zend_hash_num_elements((*sdl).encoders),
            Some(delete_encoder_persistent as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht_2: *const HashTable = (*sdl).encoders;
        let mut __h_0: zend_ulong = 0;
        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx_0: uint32_t = 0 as uint32_t;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_2).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_0: *mut zval = ((*__ht_2).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
        let mut _count_0: uint32_t = (*__ht_2).nNumUsed.wrapping_sub(_idx_0);
        while php_zend_type_core::value_is_positive(_count_0) {
            let mut _z_2: *mut zval = __z_0;
            if php_zend_type_core::flags_any_set((*__ht_2).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_0 = __z_0.offset(1);
                __h_0 = _idx_0 as zend_ulong;
                _idx_0 = _idx_0.wrapping_add(1);
            } else {
                let mut _p_2: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p_2.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h_0 = (*_p_2).h;
                __key_0 = (*_p_2).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_2 = (*_z_2).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __key_0;
                tmp_2 = (*_z_2).value.ptr as encodePtr;
                penc = make_persistent_sdl_encoder(
                    tmp_2,
                    &raw mut ptr_map,
                    &raw mut bp_types,
                    &raw mut bp_encoders,
                );
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*psdl).encoders,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        penc as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        (*psdl).encoders,
                        penc as *mut ::core::ffi::c_void,
                    );
                }
                zend_hash_str_add_ptr(
                    &raw mut ptr_map,
                    &raw mut tmp_2 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<encodePtr>() as size_t,
                    penc as *mut ::core::ffi::c_void,
                );
            }
            _count_0 = _count_0.wrapping_sub(1);
        }
    }
    if zend_hash_num_elements(&raw mut bp_types) != 0 {
        let mut tmp_3: *mut sdlTypePtr = ::core::ptr::null_mut::<sdlTypePtr>();
        let mut ptype_2: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut __ht_3: *const HashTable = &raw mut bp_types;
        let mut _count_1: uint32_t = (*__ht_3).nNumUsed;
        let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_3).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z_3: *mut zval = (*__ht_3).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count_1) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp_3 = (*_z_3).value.ptr as *mut sdlTypePtr;
                ptype_2 = zend_hash_str_find_ptr(
                    &raw mut ptr_map,
                    tmp_3 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlTypePtr>() as size_t,
                ) as sdlTypePtr;
                php_zend_type_core::ptr_is_absent(ptype_2.is_null());
                *tmp_3 = ptype_2;
            }
            _z_3 = (_z_3 as *mut ::core::ffi::c_char).offset(_size_1 as isize)
                as *mut zval;
            _count_1 = _count_1.wrapping_sub(1);
        }
    }
    if zend_hash_num_elements(&raw mut bp_encoders) != 0 {
        let mut tmp_4: *mut encodePtr = ::core::ptr::null_mut::<encodePtr>();
        let mut penc_0: encodePtr = ::core::ptr::null_mut::<_encode>();
        let mut __ht_4: *const HashTable = &raw mut bp_encoders;
        let mut _count_2: uint32_t = (*__ht_4).nNumUsed;
        let mut _size_2: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_4).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z_4: *mut zval = (*__ht_4).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count_2) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_4) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp_4 = (*_z_4).value.ptr as *mut encodePtr;
                penc_0 = zend_hash_str_find_ptr(
                    &raw mut ptr_map,
                    tmp_4 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<encodePtr>() as size_t,
                ) as encodePtr;
                php_zend_type_core::ptr_is_absent(penc_0.is_null());
                *tmp_4 = penc_0;
            }
            _z_4 = (_z_4 as *mut ::core::ffi::c_char).offset(_size_2 as isize)
                as *mut zval;
            _count_2 = _count_2.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).bindings.is_null()) {
        let mut tmp_5: sdlBindingPtr = ::core::ptr::null_mut::<_sdlBinding>();
        let mut pbind: sdlBindingPtr = ::core::ptr::null_mut::<_sdlBinding>();
        (*psdl).bindings = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*psdl).bindings,
            zend_hash_num_elements((*sdl).bindings),
            Some(delete_binding_persistent as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht_5: *const HashTable = (*sdl).bindings;
        let mut _p_3: *mut Bucket = (*__ht_5)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_1: *const Bucket = (*__ht_5)
            .c2rust_unnamed
            .arData
            .offset((*__ht_5).nNumUsed as isize);
        while _p_3 != _end_1 as *mut Bucket {
            let mut _z_5: *mut zval = &raw mut (*_p_3).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_5) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_5 = (*_z_5).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_5) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = (*_p_3).key as *mut zend_string;
                tmp_5 = (*_z_5).value.ptr as sdlBindingPtr;
                pbind = make_persistent_sdl_binding(tmp_5, &raw mut ptr_map);
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*psdl).bindings,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        pbind as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        (*psdl).bindings,
                        pbind as *mut ::core::ffi::c_void,
                    );
                }
                zend_hash_str_add_ptr(
                    &raw mut ptr_map,
                    &raw mut tmp_5 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlBindingPtr>() as size_t,
                    pbind as *mut ::core::ffi::c_void,
                );
            }
            _p_3 = _p_3.offset(1);
        }
    }
    _zend_hash_init(
        &raw mut (*psdl).functions,
        zend_hash_num_elements(&raw mut (*sdl).functions),
        Some(delete_function_persistent as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    if zend_hash_num_elements(&raw mut (*sdl).functions) != 0 {
        let mut tmp_6: sdlFunctionPtr = ::core::ptr::null_mut::<_sdlFunction>();
        let mut pfunc: sdlFunctionPtr = ::core::ptr::null_mut::<_sdlFunction>();
        let mut __ht_6: *const HashTable = &raw mut (*sdl).functions;
        let mut _p_4: *mut Bucket = (*__ht_6)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_2: *const Bucket = (*__ht_6)
            .c2rust_unnamed
            .arData
            .offset((*__ht_6).nNumUsed as isize);
        while _p_4 != _end_2 as *mut Bucket {
            let mut _z_6: *mut zval = &raw mut (*_p_4).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_6) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_6 = (*_z_6).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_6) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = (*_p_4).key as *mut zend_string;
                tmp_6 = (*_z_6).value.ptr as sdlFunctionPtr;
                pfunc = make_persistent_sdl_function(tmp_6, &raw mut ptr_map);
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        &raw mut (*psdl).functions,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        pfunc as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(
                        &raw mut (*psdl).functions,
                        pfunc as *mut ::core::ffi::c_void,
                    );
                }
                zend_hash_str_add_ptr(
                    &raw mut ptr_map,
                    &raw mut tmp_6 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlFunctionPtr>() as size_t,
                    pfunc as *mut ::core::ffi::c_void,
                );
            }
            _p_4 = _p_4.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).requests.is_null()) {
        let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut tmp_7: sdlFunctionPtr = ::core::ptr::null_mut::<_sdlFunction>();
        let mut preq: sdlFunctionPtr = ::core::ptr::null_mut::<_sdlFunction>();
        (*psdl).requests = malloc(::core::mem::size_of::<HashTable>() as size_t)
            as *mut HashTable;
        _zend_hash_init(
            (*psdl).requests,
            zend_hash_num_elements((*sdl).requests),
            None,
            1 as ::core::ffi::c_int != 0,
        );
        let mut __ht_7: *const HashTable = (*sdl).requests;
        let mut _p_5: *mut Bucket = (*__ht_7)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_3: *const Bucket = (*__ht_7)
            .c2rust_unnamed
            .arData
            .offset((*__ht_7).nNumUsed as isize);
        while _p_5 != _end_3 as *mut Bucket {
            let mut _z_7: *mut zval = &raw mut (*_p_5).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_7) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_7 = (*_z_7).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_7) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = (*_p_5).key as *mut zend_string;
                zv = _z_7;
                tmp_7 = (*zv).value.ptr as sdlFunctionPtr;
                preq = zend_hash_str_find_ptr(
                    &raw mut ptr_map,
                    &raw mut tmp_7 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<sdlFunctionPtr>() as size_t,
                ) as sdlFunctionPtr;
                php_zend_type_core::ptr_is_absent(preq.is_null());
                (*zv).value.ptr = preq as *mut ::core::ffi::c_void;
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_str_add_ptr(
                        (*psdl).requests,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        (*key).len,
                        preq as *mut ::core::ffi::c_void,
                    );
                }
            }
            _p_5 = _p_5.offset(1);
        }
    }
    zend_hash_destroy(&raw mut ptr_map);
    zend_hash_destroy(&raw mut bp_encoders);
    zend_hash_destroy(&raw mut bp_types);
    return psdl;
}
unsafe extern "C" fn delete_psdl_int(mut p: *mut sdl_cache_bucket) {
    let mut tmp: sdlPtr = (*p).sdl;
    zend_hash_destroy(&raw mut (*tmp).functions);
    if php_zend_type_core::ptr_is_present((*tmp).source.is_null()) {
        free((*tmp).source as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).target_ns.is_null()) {
        free((*tmp).target_ns as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).elements.is_null()) {
        zend_hash_destroy((*tmp).elements);
        free((*tmp).elements as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).encoders.is_null()) {
        zend_hash_destroy((*tmp).encoders);
        free((*tmp).encoders as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).types.is_null()) {
        zend_hash_destroy((*tmp).types);
        free((*tmp).types as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).groups.is_null()) {
        zend_hash_destroy((*tmp).groups);
        free((*tmp).groups as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).bindings.is_null()) {
        zend_hash_destroy((*tmp).bindings);
        free((*tmp).bindings as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).requests.is_null()) {
        zend_hash_destroy((*tmp).requests);
        free((*tmp).requests as *mut ::core::ffi::c_void);
    }
    free(tmp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn delete_psdl(mut zv: *mut zval) {
    delete_psdl_int((*zv).value.ptr as *mut sdl_cache_bucket);
    free((*zv).value.ptr);
}
#[no_mangle]
pub unsafe extern "C" fn get_sdl(
    mut this_ptr: *mut zval,
    mut uri: *mut ::core::ffi::c_char,
    mut cache_wsdl: zend_long,
) -> sdlPtr {
    let mut current_block: u64;
    let mut fn_0: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut sdl: sdlPtr = ::core::ptr::null_mut::<_sdl>();
    let mut old_error_code: *mut ::core::ffi::c_char = soap_globals.error_code;
    let mut uri_len: size_t = 0 as size_t;
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<
        php_stream_context,
    >();
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut orig_context: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut new_context: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut headers: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut t: time_t = time(::core::ptr::null_mut::<time_t>());
    let mut has_proxy_authorization: bool = 0 as ::core::ffi::c_int != 0;
    let mut has_authorization: bool = 0 as ::core::ffi::c_int != 0;
    orig_context.u1.type_info = IS_UNDEF as uint32_t;
    new_context.u1.type_info = IS_UNDEF as uint32_t;
    if !strchr(uri, ':' as i32).is_null()
        || *uri.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        uri_len = strlen(uri);
    } else if tsrm_realpath(uri, &raw mut fn_0 as *mut ::core::ffi::c_char).is_null() {
        cache_wsdl = WSDL_CACHE_NONE as zend_long;
    } else {
        uri = &raw mut fn_0 as *mut ::core::ffi::c_char;
        uri_len = strlen(uri);
    }
    if php_zend_type_core::flags_any_set(cache_wsdl, WSDL_CACHE_MEMORY as zend_long)
        && php_zend_type_core::ptr_is_present(soap_globals.mem_cache.is_null())
    {
        let mut p: *mut sdl_cache_bucket = ::core::ptr::null_mut::<sdl_cache_bucket>();
        p = zend_hash_str_find_ptr(soap_globals.mem_cache, uri, uri_len)
            as *mut sdl_cache_bucket;
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            if ((*p).time as zend_long) < t as zend_long - soap_globals.cache_ttl {
                zend_hash_str_del(
                    &raw mut executor_globals.persistent_list,
                    uri,
                    uri_len,
                );
            } else {
                return (*p).sdl
            }
        }
    }
    if php_zend_type_core::flags_any_set(cache_wsdl, WSDL_CACHE_DISK as zend_long) && uri_len < MAXPATHLEN as size_t {
        let mut t_0: time_t = time(::core::ptr::null_mut::<time_t>());
        let mut md5str: [::core::ffi::c_char; 33] = [0; 33];
        let mut md5_context: PHP_MD5_CTX = PHP_MD5_CTX {
            lo: 0,
            hi: 0,
            a: 0,
            b: 0,
            c: 0,
            d: 0,
            buffer: [0; 64],
            block: [0; 16],
        };
        let mut digest: [::core::ffi::c_uchar; 16] = [0; 16];
        let mut len: size_t = strlen(soap_globals.cache_dir);
        let mut cached: time_t = 0;
        let mut user: *mut ::core::ffi::c_char = php_get_current_user();
        let mut user_len: size_t = if php_zend_type_core::ptr_is_present(user.is_null()) {
            strlen(user).wrapping_add(1 as size_t)
        } else {
            0 as size_t
        };
        static mut ids: [::core::ffi::c_char; 2] = [
            SIZEOF_ZEND_LONG as ::core::ffi::c_char,
            SOAP_BIG_ENDIAN as ::core::ffi::c_char,
        ];
        md5str[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        PHP_MD5InitArgs(&raw mut md5_context, ::core::ptr::null_mut::<HashTable>());
        PHP_MD5Update(
            &raw mut md5_context,
            uri as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            uri_len,
        );
        PHP_MD5Update(
            &raw mut md5_context,
            &raw const ids as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t,
        );
        PHP_MD5Final(&raw mut digest as *mut ::core::ffi::c_uchar, &raw mut md5_context);
        make_digest(
            &raw mut md5str as *mut ::core::ffi::c_char,
            &raw mut digest as *mut ::core::ffi::c_uchar,
        );
        key = (if 0 != 0 {
            if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 8 as size_t
            {
                _emalloc_8()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 16 as size_t
            {
                _emalloc_16()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 24 as size_t
            {
                _emalloc_24()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 32 as size_t
            {
                _emalloc_32()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 40 as size_t
            {
                _emalloc_40()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 48 as size_t
            {
                _emalloc_48()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 56 as size_t
            {
                _emalloc_56()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 64 as size_t
            {
                _emalloc_64()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 80 as size_t
            {
                _emalloc_80()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 96 as size_t
            {
                _emalloc_96()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 112 as size_t
            {
                _emalloc_112()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 128 as size_t
            {
                _emalloc_128()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 160 as size_t
            {
                _emalloc_160()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 192 as size_t
            {
                _emalloc_192()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 224 as size_t
            {
                _emalloc_224()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 256 as size_t
            {
                _emalloc_256()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 320 as size_t
            {
                _emalloc_320()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 384 as size_t
            {
                _emalloc_384()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 448 as size_t
            {
                _emalloc_448()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 512 as size_t
            {
                _emalloc_512()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 640 as size_t
            {
                _emalloc_640()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 768 as size_t
            {
                _emalloc_768()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 896 as size_t
            {
                _emalloc_896()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 1024 as size_t
            {
                _emalloc_1024()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 1280 as size_t
            {
                _emalloc_1280()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 1536 as size_t
            {
                _emalloc_1536()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 1792 as size_t
            {
                _emalloc_1792()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 2048 as size_t
            {
                _emalloc_2048()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 2560 as size_t
            {
                _emalloc_2560()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= 3072 as size_t
            {
                _emalloc_3072()
            } else if len
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                )
                .wrapping_sub(1 as size_t)
                .wrapping_add(user_len)
                .wrapping_add(2 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                ) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    len
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                        )
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(user_len)
                        .wrapping_add(2 as size_t)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                        ),
                )
            } else {
                _emalloc_huge(
                    len
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                        )
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(user_len)
                        .wrapping_add(2 as size_t)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                        ),
                )
            }
        } else {
            _emalloc(
                len
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                    )
                    .wrapping_sub(1 as size_t)
                    .wrapping_add(user_len)
                    .wrapping_add(2 as size_t)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
                    ),
            )
        }) as *mut ::core::ffi::c_char;
        memcpy(
            key as *mut ::core::ffi::c_void,
            soap_globals.cache_dir as *const ::core::ffi::c_void,
            len,
        );
        memcpy(
            key.offset(len as isize) as *mut ::core::ffi::c_void,
            b"/wsdl-\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        len = (len as ::core::ffi::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        if php_zend_type_core::value_is_nonzero(user_len) {
            memcpy(
                key.offset(len as isize) as *mut ::core::ffi::c_void,
                user as *const ::core::ffi::c_void,
                user_len.wrapping_sub(1 as size_t),
            );
            len = len.wrapping_add(user_len.wrapping_sub(1 as size_t));
            let fresh0 = len;
            len = len.wrapping_add(1);
            *key.offset(fresh0 as isize) = '-' as i32 as ::core::ffi::c_char;
        }
        if WSDL_CACHE_VERSION <= 0x9f as ::core::ffi::c_int {
            let fresh1 = len;
            len = len.wrapping_add(1);
            *key.offset(fresh1 as isize) = ((WSDL_CACHE_VERSION
                >> 8 as ::core::ffi::c_int) + '0' as i32) as ::core::ffi::c_char;
        } else {
            let fresh2 = len;
            len = len.wrapping_add(1);
            *key.offset(fresh2 as isize) = ((WSDL_CACHE_VERSION
                >> 8 as ::core::ffi::c_int) - 10 as ::core::ffi::c_int + 'a' as i32)
                as ::core::ffi::c_char;
        }
        if WSDL_CACHE_VERSION & 0xf as ::core::ffi::c_int <= 0x9 as ::core::ffi::c_int {
            let fresh3 = len;
            len = len.wrapping_add(1);
            *key.offset(fresh3 as isize) = ((WSDL_CACHE_VERSION
                & 0xf as ::core::ffi::c_int) + '0' as i32) as ::core::ffi::c_char;
        } else {
            let fresh4 = len;
            len = len.wrapping_add(1);
            *key.offset(fresh4 as isize) = ((WSDL_CACHE_VERSION
                & 0xf as ::core::ffi::c_int) - 10 as ::core::ffi::c_int + 'a' as i32)
                as ::core::ffi::c_char;
        }
        memcpy(
            key.offset(len as isize) as *mut ::core::ffi::c_void,
            &raw mut md5str as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t,
        );
        sdl = get_sdl_from_cache(
            key,
            uri,
            uri_len,
            t_0 - soap_globals.cache_ttl as time_t,
            &raw mut cached,
        );
        if php_zend_type_core::ptr_is_present(sdl.is_null()) {
            t_0 = cached;
            _efree(key as *mut ::core::ffi::c_void);
            current_block = 2599078303352603799;
        } else {
            current_block = 13678349939556791712;
        }
    } else {
        current_block = 13678349939556791712;
    }
    match current_block {
        13678349939556791712 => {
            if instanceof_function((*(*this_ptr).value.obj).ce, soap_class_entry) {
                tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(23 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
                if zval_get_type(tmp) as ::core::ffi::c_int == IS_RESOURCE {
                    context = (if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                        zend_fetch_resource_ex(
                            tmp,
                            b"Stream-Context\0" as *const u8
                                as *const ::core::ffi::c_char,
                            php_le_stream_context(),
                        )
                    } else {
                        (if 0 as ::core::ffi::c_int != 0 {
                            ::core::ptr::null_mut::<php_stream_context>()
                        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
                            file_globals.default_context
                        } else {
                            file_globals.default_context = php_stream_context_alloc();
                            file_globals.default_context
                        }) as *mut ::core::ffi::c_void
                    }) as *mut php_stream_context;
                    zend_gc_addref(&raw mut (*(*context).res).gc);
                }
                tmp = (&raw mut (*(*this_ptr).value.obj).properties_table as *mut zval)
                    .offset(24 as ::core::ffi::c_int as isize) as *mut zval as *mut zval;
                if zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                    && (*(*tmp).value.str_0).len > 0 as size_t
                {
                    smart_str_appends(
                        &raw mut headers,
                        b"User-Agent: \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    smart_str_appends(
                        &raw mut headers,
                        &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                    );
                    smart_str_appends(
                        &raw mut headers,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                let mut proxy_host: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                    .properties_table as *mut zval)
                    .offset(14 as ::core::ffi::c_int as isize) as *mut zval;
                let mut proxy_port: *mut zval = (&raw mut (*(*this_ptr).value.obj)
                    .properties_table as *mut zval)
                    .offset(15 as ::core::ffi::c_int as isize) as *mut zval;
                if zval_get_type(proxy_host) as ::core::ffi::c_int == IS_STRING
                    && zval_get_type(proxy_port) as ::core::ffi::c_int == IS_LONG
                {
                    let mut str_proxy: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut proxy: smart_str = smart_str {
                        s: ::core::ptr::null_mut::<zend_string>(),
                        a: 0,
                    };
                    smart_str_appends(
                        &raw mut proxy,
                        b"tcp://\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    smart_str_appends(
                        &raw mut proxy,
                        &raw mut (*(*proxy_host).value.str_0).val
                            as *mut ::core::ffi::c_char,
                    );
                    smart_str_appends(
                        &raw mut proxy,
                        b":\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    smart_str_append_long(&raw mut proxy, (*proxy_port).value.lval);
                    let mut __z: *mut zval = &raw mut str_proxy;
                    let mut __s: *mut zend_string = smart_str_extract(&raw mut proxy);
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                    {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                    if php_zend_type_core::ptr_is_absent(context.is_null()) {
                        context = php_stream_context_alloc();
                    }
                    php_stream_context_set_option(
                        context,
                        b"http\0" as *const u8 as *const ::core::ffi::c_char,
                        b"proxy\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut str_proxy,
                    );
                    zval_ptr_dtor(&raw mut str_proxy);
                    if uri_len
                        < (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize)
                        || strncasecmp(
                            uri,
                            b"https://\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) != 0 as ::core::ffi::c_int
                    {
                        str_proxy.u1.type_info = IS_TRUE as uint32_t;
                        php_stream_context_set_option(
                            context,
                            b"http\0" as *const u8 as *const ::core::ffi::c_char,
                            b"request_fulluri\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut str_proxy,
                        );
                    }
                    has_proxy_authorization = proxy_authentication(
                        this_ptr,
                        &raw mut headers,
                    ) != 0;
                }
                has_authorization = basic_authentication(this_ptr, &raw mut headers)
                    != 0;
            }
            if php_zend_type_core::ptr_is_absent(context.is_null()) {
                context = php_stream_context_alloc();
            }
            tmp = php_stream_context_get_option(
                context,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                b"protocol_version\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                let mut http_version: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut __z_0: *mut zval = &raw mut http_version;
                (*__z_0).value.dval = 1.1f64;
                (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                php_stream_context_set_option(
                    context,
                    b"http\0" as *const u8 as *const ::core::ffi::c_char,
                    b"protocol_version\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut http_version,
                );
                smart_str_appendl(
                    &raw mut headers,
                    b"Connection: close\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            }
            if php_zend_type_core::ptr_is_present(headers.s.is_null()) && php_zend_type_core::value_is_positive((*headers.s).len) {
                let mut str_headers: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if php_zend_type_core::ptr_is_absent(context.is_null()) {
                    context = php_stream_context_alloc();
                } else {
                    http_context_headers(
                        context,
                        has_authorization,
                        has_proxy_authorization,
                        0 as ::core::ffi::c_int != 0,
                        &raw mut headers,
                    );
                }
                let mut __z_1: *mut zval = &raw mut str_headers;
                let mut __s_0: *mut zend_string = smart_str_extract(&raw mut headers);
                (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                php_stream_context_set_option(
                    context,
                    b"http\0" as *const u8 as *const ::core::ffi::c_char,
                    b"header\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut str_headers,
                );
                zval_ptr_dtor(&raw mut str_headers);
            }
            if php_zend_type_core::ptr_is_present(context.is_null()) {
                let mut __z_2: *mut zval = &raw mut new_context;
                (*__z_2).value.res = (*context).res;
                (*__z_2).u1.type_info = IS_RESOURCE_EX as uint32_t;
                php_libxml_switch_context(&raw mut new_context, &raw mut orig_context);
            }
            soap_globals.error_code = b"WSDL\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            sdl = load_wsdl(this_ptr, uri);
            if php_zend_type_core::ptr_is_present(sdl.is_null()) {
                (*sdl).is_persistent = 0 as ::core::ffi::c_int != 0;
            }
            soap_globals.error_code = old_error_code;
            if php_zend_type_core::ptr_is_present(context.is_null()) {
                php_libxml_switch_context(
                    &raw mut orig_context,
                    ::core::ptr::null_mut::<zval>(),
                );
                zval_ptr_dtor(&raw mut new_context);
            }
            if php_zend_type_core::flags_any_set(cache_wsdl, WSDL_CACHE_DISK as zend_long) && php_zend_type_core::ptr_is_present(key.is_null()) {
                if php_zend_type_core::ptr_is_present(sdl.is_null()) {
                    add_sdl_to_cache(key, uri, t, sdl);
                }
                _efree(key as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    }
    if php_zend_type_core::flags_any_set(cache_wsdl, WSDL_CACHE_MEMORY as zend_long) {
        if php_zend_type_core::ptr_is_present(sdl.is_null()) {
            let mut psdl: sdlPtr = ::core::ptr::null_mut::<_sdl>();
            let mut p_0: sdl_cache_bucket = _sdl_cache_bucket {
                sdl: ::core::ptr::null_mut::<_sdl>(),
                time: 0,
            };
            if php_zend_type_core::ptr_is_absent(soap_globals.mem_cache.is_null()) {
                soap_globals.mem_cache = malloc(
                    ::core::mem::size_of::<HashTable>() as size_t,
                ) as *mut HashTable;
                _zend_hash_init(
                    soap_globals.mem_cache,
                    0 as uint32_t,
                    Some(delete_psdl as unsafe extern "C" fn(*mut zval) -> ()),
                    1 as ::core::ffi::c_int != 0,
                );
            } else if php_zend_type_core::value_is_positive(soap_globals.cache_limit)
                && soap_globals.cache_limit
                    <= zend_hash_num_elements(soap_globals.mem_cache) as zend_long
            {
                let mut q: *mut sdl_cache_bucket = ::core::ptr::null_mut::<
                    sdl_cache_bucket,
                >();
                let mut latest: time_t = t;
                let mut latest_key: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                let mut key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut __ht: *const HashTable = soap_globals.mem_cache;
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
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        key_0 = (*_p).key as *mut zend_string;
                        q = (*_z).value.ptr as *mut sdl_cache_bucket;
                        if (*q).time < latest {
                            latest = (*q).time;
                            latest_key = key_0;
                        }
                    }
                    _p = _p.offset(1);
                }
                if php_zend_type_core::ptr_is_present(latest_key.is_null()) {
                    zend_hash_del(
                        soap_globals.mem_cache,
                        latest_key as *mut zend_string,
                    );
                } else {
                    return sdl
                }
            }
            psdl = make_persistent_sdl(sdl);
            (*psdl).is_persistent = 1 as ::core::ffi::c_int != 0;
            p_0.time = t;
            p_0.sdl = psdl;
            zend_hash_str_update_mem(
                soap_globals.mem_cache,
                uri,
                uri_len,
                &raw mut p_0 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<sdl_cache_bucket>() as size_t,
            );
            delete_sdl_impl(sdl as *mut ::core::ffi::c_void);
            sdl = psdl;
        }
    }
    return sdl;
}
#[no_mangle]
pub unsafe extern "C" fn delete_sdl_impl(mut handle: *mut ::core::ffi::c_void) {
    let mut tmp: sdlPtr = handle as sdlPtr;
    zend_hash_destroy(&raw mut (*tmp).functions);
    if php_zend_type_core::ptr_is_present((*tmp).source.is_null()) {
        _efree((*tmp).source as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).target_ns.is_null()) {
        _efree((*tmp).target_ns as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).elements.is_null()) {
        zend_hash_destroy((*tmp).elements);
        _efree((*tmp).elements as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).encoders.is_null()) {
        zend_hash_destroy((*tmp).encoders);
        _efree((*tmp).encoders as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).types.is_null()) {
        zend_hash_destroy((*tmp).types);
        _efree((*tmp).types as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).groups.is_null()) {
        zend_hash_destroy((*tmp).groups);
        _efree((*tmp).groups as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).bindings.is_null()) {
        zend_hash_destroy((*tmp).bindings);
        _efree((*tmp).bindings as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*tmp).requests.is_null()) {
        zend_hash_destroy((*tmp).requests);
        _efree((*tmp).requests as *mut ::core::ffi::c_void);
    }
    _efree(tmp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_sdl(mut handle: *mut sdl) {
    if !(*handle).is_persistent {
        delete_sdl_impl(handle as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn delete_binding_ex(mut zv: *mut zval, mut persistent: bool) {
    let mut binding: sdlBindingPtr = (*zv).value.ptr as sdlBindingPtr;
    if php_zend_type_core::ptr_is_present((*binding).location.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*binding).location as *mut ::core::ffi::c_void);
        } else {
            _efree((*binding).location as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*binding).name.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*binding).name as *mut ::core::ffi::c_void);
        } else {
            _efree((*binding).name as *mut ::core::ffi::c_void);
        };
    }
    if (*binding).bindingType as ::core::ffi::c_uint
        == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut soapBind: sdlSoapBindingPtr = (*binding).bindingAttributes
            as sdlSoapBindingPtr;
        if php_zend_type_core::ptr_is_present(soapBind.is_null()) {
            if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                free(soapBind as *mut ::core::ffi::c_void);
            } else {
                _efree(soapBind as *mut ::core::ffi::c_void);
            };
        }
    }
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(binding as *mut ::core::ffi::c_void);
    } else {
        _efree(binding as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn delete_binding(mut zv: *mut zval) {
    delete_binding_ex(zv, false_0 != 0);
}
unsafe extern "C" fn delete_binding_persistent(mut zv: *mut zval) {
    delete_binding_ex(zv, true_0 != 0);
}
unsafe extern "C" fn delete_sdl_soap_binding_function_body(
    mut body: sdlSoapBindingFunctionBody,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present(body.ns.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(body.ns as *mut ::core::ffi::c_void);
        } else {
            _efree(body.ns as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present(body.headers.is_null()) {
        zend_hash_destroy(body.headers);
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(body.headers as *mut ::core::ffi::c_void);
        } else {
            _efree(body.headers as *mut ::core::ffi::c_void);
        };
    }
}
unsafe extern "C" fn delete_function_ex(mut zv: *mut zval, mut persistent: bool) {
    let mut function: sdlFunctionPtr = (*zv).value.ptr as sdlFunctionPtr;
    if php_zend_type_core::ptr_is_present((*function).functionName.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*function).functionName as *mut ::core::ffi::c_void);
        } else {
            _efree((*function).functionName as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*function).requestName.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*function).requestName as *mut ::core::ffi::c_void);
        } else {
            _efree((*function).requestName as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*function).responseName.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*function).responseName as *mut ::core::ffi::c_void);
        } else {
            _efree((*function).responseName as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*function).requestParameters.is_null()) {
        zend_hash_destroy((*function).requestParameters);
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*function).requestParameters as *mut ::core::ffi::c_void);
        } else {
            _efree((*function).requestParameters as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*function).responseParameters.is_null()) {
        zend_hash_destroy((*function).responseParameters);
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*function).responseParameters as *mut ::core::ffi::c_void);
        } else {
            _efree((*function).responseParameters as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*function).faults.is_null()) {
        zend_hash_destroy((*function).faults);
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*function).faults as *mut ::core::ffi::c_void);
        } else {
            _efree((*function).faults as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*function).bindingAttributes.is_null()) && php_zend_type_core::ptr_is_present((*function).binding.is_null())
        && (*(*function).binding).bindingType as ::core::ffi::c_uint
            == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut soapFunction: sdlSoapBindingFunctionPtr = (*function).bindingAttributes
            as sdlSoapBindingFunctionPtr;
        if php_zend_type_core::ptr_is_present((*soapFunction).soapAction.is_null()) {
            if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                free((*soapFunction).soapAction as *mut ::core::ffi::c_void);
            } else {
                _efree((*soapFunction).soapAction as *mut ::core::ffi::c_void);
            };
        }
        delete_sdl_soap_binding_function_body((*soapFunction).input, persistent);
        delete_sdl_soap_binding_function_body((*soapFunction).output, persistent);
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(soapFunction as *mut ::core::ffi::c_void);
        } else {
            _efree(soapFunction as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(function as *mut ::core::ffi::c_void);
    } else {
        _efree(function as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn delete_function(mut zv: *mut zval) {
    delete_function_ex(zv, false_0 != 0);
}
unsafe extern "C" fn delete_function_persistent(mut zv: *mut zval) {
    delete_function_ex(zv, true_0 != 0);
}
unsafe extern "C" fn delete_parameter_ex(mut zv: *mut zval, mut persistent: bool) {
    let mut param: sdlParamPtr = (*zv).value.ptr as sdlParamPtr;
    if php_zend_type_core::ptr_is_present((*param).paramName.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*param).paramName as *mut ::core::ffi::c_void);
        } else {
            _efree((*param).paramName as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(param as *mut ::core::ffi::c_void);
    } else {
        _efree(param as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn delete_parameter(mut zv: *mut zval) {
    delete_parameter_ex(zv, false_0 != 0);
}
unsafe extern "C" fn delete_parameter_persistent(mut zv: *mut zval) {
    delete_parameter_ex(zv, true_0 != 0);
}
unsafe extern "C" fn delete_header_int_ex(
    mut hdr: sdlSoapBindingFunctionHeaderPtr,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*hdr).name.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*hdr).name as *mut ::core::ffi::c_void);
        } else {
            _efree((*hdr).name as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*hdr).ns.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*hdr).ns as *mut ::core::ffi::c_void);
        } else {
            _efree((*hdr).ns as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*hdr).headerfaults.is_null()) {
        zend_hash_destroy((*hdr).headerfaults);
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*hdr).headerfaults as *mut ::core::ffi::c_void);
        } else {
            _efree((*hdr).headerfaults as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(hdr as *mut ::core::ffi::c_void);
    } else {
        _efree(hdr as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn delete_header_int(mut hdr: sdlSoapBindingFunctionHeaderPtr) {
    delete_header_int_ex(hdr, false_0 != 0);
}
unsafe extern "C" fn delete_header(mut zv: *mut zval) {
    let mut hdr: sdlSoapBindingFunctionHeaderPtr = (*zv).value.ptr
        as sdlSoapBindingFunctionHeaderPtr;
    delete_header_int_ex(hdr, false_0 != 0);
}
unsafe extern "C" fn delete_header_persistent(mut zv: *mut zval) {
    let mut hdr: sdlSoapBindingFunctionHeaderPtr = (*zv).value.ptr
        as sdlSoapBindingFunctionHeaderPtr;
    delete_header_int_ex(hdr, true_0 != 0);
}
unsafe extern "C" fn delete_fault_ex(mut zv: *mut zval, mut persistent: bool) {
    let mut fault: sdlFaultPtr = (*zv).value.ptr as sdlFaultPtr;
    if php_zend_type_core::ptr_is_present((*fault).name.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*fault).name as *mut ::core::ffi::c_void);
        } else {
            _efree((*fault).name as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*fault).details.is_null()) {
        zend_hash_destroy((*fault).details);
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*fault).details as *mut ::core::ffi::c_void);
        } else {
            _efree((*fault).details as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*fault).bindingAttributes.is_null()) {
        let mut binding: sdlSoapBindingFunctionFaultPtr = (*fault).bindingAttributes
            as sdlSoapBindingFunctionFaultPtr;
        if php_zend_type_core::ptr_is_present((*binding).ns.is_null()) {
            if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                free((*binding).ns as *mut ::core::ffi::c_void);
            } else {
                _efree((*binding).ns as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*fault).bindingAttributes);
        } else {
            _efree((*fault).bindingAttributes);
        };
    }
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(fault as *mut ::core::ffi::c_void);
    } else {
        _efree(fault as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn delete_fault(mut zv: *mut zval) {
    delete_fault_ex(zv, false_0 != 0);
}
unsafe extern "C" fn delete_fault_persistent(mut zv: *mut zval) {
    delete_fault_ex(zv, true_0 != 0);
}
unsafe extern "C" fn delete_document(mut zv: *mut zval) {
    let mut doc: xmlDocPtr = (*zv).value.ptr as xmlDocPtr;
    xmlFreeDoc(doc);
}
pub const PHP_TMP_FILE_SILENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
