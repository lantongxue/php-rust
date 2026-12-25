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
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlDict {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_element {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_document_css {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_document_type {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_form_element {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_body_element {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_head_element {
    _private: [u8; 0],
}
extern "C" {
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
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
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
    static mut zend_empty_string: *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    static mut php_plain_files_wrapper: php_stream_wrapper;
    fn php_dom_create_implementation(retval: *mut zval, modern: bool);
    fn php_dom_adopt_node(
        nodep: xmlNodePtr,
        dom_object_new_document: *mut dom_object,
        new_document: xmlDocPtr,
    ) -> bool;
    fn php_dom_instantiate_object_helper(
        return_value: *mut zval,
        ce: *mut zend_class_entry,
        obj: xmlNodePtr,
        parent: *mut dom_object,
    ) -> *mut dom_object;
    fn php_dom_create_html_doc() -> xmlDocPtr;
    fn dom_set_xml_class(document: *mut php_libxml_ref_obj);
    fn php_dom_create_nullable_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_get_prop_checked_offset(
        obj: *mut dom_object,
        offset: uint32_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn dom_remove_all_children(nodep: xmlNodePtr);
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
    fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocText(doc: *const xmlDoc, content: *const xmlChar) -> xmlNodePtr;
    fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
    fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlReplaceNode(old: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlFreeNode(cur: xmlNodePtr);
    static mut xmlFree: xmlFreeFunc;
    fn xmlPathToURI(path: *const xmlChar) -> *mut xmlChar;
    fn php_libxml_node_free_resource(node: xmlNodePtr);
    fn php_libxml_pretend_ctx_error_ex(
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        column: ::core::ffi::c_int,
        msg: *const ::core::ffi::c_char,
        ...
    );
    fn php_libxml_ctx_error(
        ctx: *mut ::core::ffi::c_void,
        msg: *const ::core::ffi::c_char,
        ...
    );
    fn php_libxml_get_stream_context() -> *mut php_stream_context;
    fn php_libxml_uses_internal_errors() -> bool;
    fn php_libxml_sniff_charset_from_stream(s: *const php_stream) -> *mut zend_string;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    fn php_dom_libxml_private_data_header(
        private_data: *mut php_dom_private_data,
    ) -> *mut php_libxml_private_data_header;
    fn php_dom_private_data_create() -> *mut php_dom_private_data;
    fn php_dom_private_data_destroy(data: *mut php_dom_private_data);
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut dom_modern_node_class_entry: *mut zend_class_entry;
    static mut dom_html_document_class_entry: *mut zend_class_entry;
    fn php_dom_throw_error(error_code: dom_exception_code, strict_error: bool);
    fn php_dom_throw_error_with_message(
        error_code: dom_exception_code,
        error_message: *const ::core::ffi::c_char,
        strict_error: bool,
    );
    fn dom_strip_and_collapse_ascii_whitespace(
        input: *mut zend_string,
    ) -> *mut zend_string;
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_svg_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_libxml_ns_mapper_ensure_html_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_get_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
        prefix: *mut zend_string,
        uri: *mut zend_string,
    ) -> xmlNsPtr;
    fn php_dom_get_ns_mapper(object: *mut dom_object) -> *mut php_dom_libxml_ns_mapper;
    fn php_dom_ns_is_fast(
        nodep: *const xmlNode,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
    fn lxb_html_encoding_init(em: *mut lxb_html_encoding_t) -> lxb_status_t;
    fn lxb_html_encoding_destroy(
        em: *mut lxb_html_encoding_t,
        self_destroy: bool,
    ) -> *mut lxb_html_encoding_t;
    fn lxb_html_encoding_determine(
        em: *mut lxb_html_encoding_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn dom_html5_serialize_outer(
        ctx: *mut dom_html5_serialize_context,
        node: *const xmlNode,
    ) -> zend_result;
    fn lexbor_libxml2_bridge_parse_context_init(
        ctx: *mut lexbor_libxml2_bridge_parse_context,
    );
    fn lexbor_libxml2_bridge_parse_set_error_callbacks(
        ctx: *mut lexbor_libxml2_bridge_parse_context,
        tokenizer_error_reporter: lexbor_libxml2_bridge_tokenizer_error_reporter,
        tree_error_reporter: lexbor_libxml2_bridge_tree_error_reporter,
    );
    fn lexbor_libxml2_bridge_convert_document(
        document: *mut lxb_html_document_t,
        doc_out: *mut xmlDocPtr,
        compact_text_nodes: bool,
        create_default_ns: bool,
        private_data: *mut php_dom_private_data,
    ) -> lexbor_libxml2_bridge_status;
    fn lexbor_libxml2_bridge_report_errors(
        ctx: *const lexbor_libxml2_bridge_parse_context,
        parser: *mut lxb_html_parser_t,
        input_html: *const lxb_char_t,
        chunk_offset: size_t,
        error_index_offset_tokenizer: *mut size_t,
        error_index_offset_tree: *mut size_t,
    );
    fn lexbor_libxml2_bridge_copy_observations(
        tree: *mut lxb_html_tree_t,
        observations: *mut lexbor_libxml2_bridge_extracted_observations,
    );
    fn lxb_encoding_encode_iso_2022_jp_eof(
        ctx: *mut lxb_encoding_encode_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_utf_8_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_decode_utf_8(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_utf_8_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_data_by_pre_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_encoding_data_t;
    fn lxb_encoding_data_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_encoding_data_t;
    fn lxb_encoding_data(encoding: lxb_encoding_t) -> *const lxb_encoding_data_t;
    fn lxb_html_document_create() -> *mut lxb_html_document_t;
    fn lxb_html_document_destroy(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_document_t;
    fn lxb_html_document_parse_chunk_begin(
        document: *mut lxb_html_document_t,
    ) -> lxb_status_t;
    fn lxb_html_document_parse_chunk(
        document: *mut lxb_html_document_t,
        html: *const lxb_char_t,
        size: size_t,
    ) -> lxb_status_t;
    fn lxb_html_document_parse_chunk_end(
        document: *mut lxb_html_document_t,
    ) -> lxb_status_t;
}
pub type size_t = usize;
pub type __int8_t = i8;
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
pub type ssize_t = isize;
pub type int8_t = __int8_t;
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
// Hand-written bitfield accessors (round 499): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type xmlChar = ::core::ffi::c_uchar;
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
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const XML_PARSE_BIG_LINES: C2RustUnnamed_15 = 4194304;
pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_15 = 2097152;
pub const XML_PARSE_OLDSAX: C2RustUnnamed_15 = 1048576;
pub const XML_PARSE_HUGE: C2RustUnnamed_15 = 524288;
pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_15 = 262144;
pub const XML_PARSE_OLD10: C2RustUnnamed_15 = 131072;
pub const XML_PARSE_COMPACT: C2RustUnnamed_15 = 65536;
pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_15 = 32768;
pub const XML_PARSE_NOCDATA: C2RustUnnamed_15 = 16384;
pub const XML_PARSE_NSCLEAN: C2RustUnnamed_15 = 8192;
pub const XML_PARSE_NODICT: C2RustUnnamed_15 = 4096;
pub const XML_PARSE_NONET: C2RustUnnamed_15 = 2048;
pub const XML_PARSE_XINCLUDE: C2RustUnnamed_15 = 1024;
pub const XML_PARSE_SAX1: C2RustUnnamed_15 = 512;
pub const XML_PARSE_NOBLANKS: C2RustUnnamed_15 = 256;
pub const XML_PARSE_PEDANTIC: C2RustUnnamed_15 = 128;
pub const XML_PARSE_NOWARNING: C2RustUnnamed_15 = 64;
pub const XML_PARSE_NOERROR: C2RustUnnamed_15 = 32;
pub const XML_PARSE_DTDVALID: C2RustUnnamed_15 = 16;
pub const XML_PARSE_DTDATTR: C2RustUnnamed_15 = 8;
pub const XML_PARSE_DTDLOAD: C2RustUnnamed_15 = 4;
pub const XML_PARSE_NOENT: C2RustUnnamed_15 = 2;
pub const XML_PARSE_RECOVER: C2RustUnnamed_15 = 1;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const HTML_PARSE_IGNORE_ENC: C2RustUnnamed_16 = 2097152;
pub const HTML_PARSE_COMPACT: C2RustUnnamed_16 = 65536;
pub const HTML_PARSE_NOIMPLIED: C2RustUnnamed_16 = 8192;
pub const HTML_PARSE_NONET: C2RustUnnamed_16 = 2048;
pub const HTML_PARSE_NOBLANKS: C2RustUnnamed_16 = 256;
pub const HTML_PARSE_PEDANTIC: C2RustUnnamed_16 = 128;
pub const HTML_PARSE_NOWARNING: C2RustUnnamed_16 = 64;
pub const HTML_PARSE_NOERROR: C2RustUnnamed_16 = 32;
pub const HTML_PARSE_NODEFDTD: C2RustUnnamed_16 = 4;
pub const HTML_PARSE_RECOVER: C2RustUnnamed_16 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _libxml_doc_props {
    pub classmap: *mut HashTable,
    pub formatoutput: bool,
    pub validateonparse: bool,
    pub resolveexternals: bool,
    pub preservewhitespace: bool,
    pub substituteentities: bool,
    pub stricterror: bool,
    pub recover: bool,
}
pub type libxml_doc_props = _libxml_doc_props;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_cache_tag {
    pub modification_nr: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_private_data_header {
    pub dtor: Option<unsafe extern "C" fn(*mut php_libxml_private_data_header) -> ()>,
    pub ns_hook: Option<
        unsafe extern "C" fn(*mut php_libxml_private_data_header, xmlNodePtr) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_document_handlers {
    pub dump_node_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_doc_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_node_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
    pub dump_doc_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
}
pub type _php_libxml_class_type = ::core::ffi::c_uint;
pub const PHP_LIBXML_CLASS_MODERN: _php_libxml_class_type = 2;
pub const PHP_LIBXML_CLASS_LEGACY: _php_libxml_class_type = 1;
pub const PHP_LIBXML_CLASS_UNSET: _php_libxml_class_type = 0;
pub type php_libxml_class_type = _php_libxml_class_type;
pub type php_libxml_quirks_mode = ::core::ffi::c_uint;
pub const PHP_LIBXML_LIMITED_QUIRKS: php_libxml_quirks_mode = 2;
pub const PHP_LIBXML_QUIRKS: php_libxml_quirks_mode = 1;
pub const PHP_LIBXML_NO_QUIRKS: php_libxml_quirks_mode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_ref_obj {
    pub ptr: *mut ::core::ffi::c_void,
    pub doc_props: *mut libxml_doc_props,
    pub cache_tag: php_libxml_cache_tag,
    pub private_data: *mut php_libxml_private_data_header,
    pub handlers: *const php_libxml_document_handlers,
    pub refcount: ::core::ffi::c_uint,
    pub class_type_quirks_mode: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
// Hand-written bitfield accessors (round 499): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_libxml_ref_obj {
    pub fn class_type(&self) -> php_libxml_class_type {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 0) & 255) as php_libxml_class_type
    }
    pub fn set_class_type(&mut self, value: php_libxml_class_type) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 0)) | ((value & 255) << 0);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
    pub fn quirks_mode(&self) -> php_libxml_quirks_mode {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 8) & 255) as php_libxml_quirks_mode
    }
    pub fn set_quirks_mode(&mut self, value: php_libxml_quirks_mode) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 8)) | ((value & 255) << 8);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
}
pub type php_libxml_ref_obj = _php_libxml_ref_obj;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_ptr {
    pub node: xmlNodePtr,
    pub refcount: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
}
pub type php_libxml_node_ptr = _php_libxml_node_ptr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _dom_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub document: *mut php_libxml_ref_obj,
    pub prop_handler: *mut HashTable,
    pub std: zend_object,
}
pub type dom_object = _dom_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_private_data {
    pub header: php_libxml_private_data_header,
    pub ns_mapper: php_dom_libxml_ns_mapper,
    pub template_fragments: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_libxml_ns_mapper {
    pub html_ns: xmlNsPtr,
    pub prefixless_xmlns_ns: xmlNsPtr,
    pub uri_to_prefix_map: HashTable,
}
pub type dom_exception_code = ::core::ffi::c_uint;
pub const VALIDATION_ERR: dom_exception_code = 16;
pub const INVALID_ACCESS_ERR: dom_exception_code = 15;
pub const NAMESPACE_ERR: dom_exception_code = 14;
pub const INVALID_MODIFICATION_ERR: dom_exception_code = 13;
pub const SYNTAX_ERR: dom_exception_code = 12;
pub const INVALID_STATE_ERR: dom_exception_code = 11;
pub const INUSE_ATTRIBUTE_ERR: dom_exception_code = 10;
pub const NOT_SUPPORTED_ERR: dom_exception_code = 9;
pub const NOT_FOUND_ERR: dom_exception_code = 8;
pub const NO_MODIFICATION_ALLOWED_ERR: dom_exception_code = 7;
pub const NO_DATA_ALLOWED_ERR: dom_exception_code = 6;
pub const INVALID_CHARACTER_ERR: dom_exception_code = 5;
pub const WRONG_DOCUMENT_ERR: dom_exception_code = 4;
pub const HIERARCHY_REQUEST_ERR: dom_exception_code = 3;
pub const DOMSTRING_SIZE_ERR: dom_exception_code = 2;
pub const INDEX_SIZE_ERR: dom_exception_code = 1;
pub const PHP_ERR: dom_exception_code = 0;
pub type lxb_codepoint_t = uint32_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type lexbor_status_t = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: lexbor_status_t = 20;
pub const LXB_STATUS_STOP: lexbor_status_t = 19;
pub const LXB_STATUS_NEXT: lexbor_status_t = 18;
pub const LXB_STATUS_STOPPED: lexbor_status_t = 17;
pub const LXB_STATUS_ABORTED: lexbor_status_t = 16;
pub const LXB_STATUS_SMALL_BUFFER: lexbor_status_t = 15;
pub const LXB_STATUS_CONTINUE: lexbor_status_t = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: lexbor_status_t = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: lexbor_status_t = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: lexbor_status_t = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: lexbor_status_t = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: lexbor_status_t = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: lexbor_status_t = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: lexbor_status_t = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: lexbor_status_t = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: lexbor_status_t = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: lexbor_status_t = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: lexbor_status_t = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: lexbor_status_t = 2;
pub const LXB_STATUS_ERROR: lexbor_status_t = 1;
pub const LXB_STATUS_OK: lexbor_status_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tokenizer {
    pub state: lxb_html_tokenizer_state_f,
    pub state_return: lxb_html_tokenizer_state_f,
    pub callback_token_done: lxb_html_tokenizer_token_f,
    pub callback_token_ctx: *mut ::core::ffi::c_void,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub attrs_mraw: *mut lexbor_mraw_t,
    pub mraw: *mut lexbor_mraw_t,
    pub token: *mut lxb_html_token_t,
    pub dobj_token: *mut lexbor_dobject_t,
    pub dobj_token_attr: *mut lexbor_dobject_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub tree: *mut lxb_html_tree_t,
    pub markup: *const lxb_char_t,
    pub temp: *const lxb_char_t,
    pub tmp_tag_id: lxb_tag_id_t,
    pub start: *mut lxb_char_t,
    pub pos: *mut lxb_char_t,
    pub end: *const lxb_char_t,
    pub begin: *const lxb_char_t,
    pub last: *const lxb_char_t,
    pub current_line: size_t,
    pub current_column: size_t,
    pub entity: *const lexbor_sbst_entry_static_t,
    pub entity_match: *const lexbor_sbst_entry_static_t,
    pub entity_start: uintptr_t,
    pub entity_end: uintptr_t,
    pub entity_length: uint32_t,
    pub entity_number: uint32_t,
    pub is_attribute: bool,
    pub opt: lxb_html_tokenizer_opt_t,
    pub status: lxb_status_t,
    pub is_eof: bool,
    pub utf8_buf: [lxb_char_t; 4],
    pub utf8_buf_len: ::core::ffi::c_uint,
    pub base: *mut lxb_html_tokenizer_t,
    pub ref_count: size_t,
}
pub type lxb_html_tokenizer_t = lxb_html_tokenizer;
pub type lxb_html_tokenizer_opt_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_sbst_entry_static_t {
    pub key: lxb_char_t,
    pub value: [lxb_char_t; 6],
    pub value_len: ::core::ffi::c_uchar,
    pub left: ::core::ffi::c_ushort,
    pub right: ::core::ffi::c_ushort,
    pub next: ::core::ffi::c_ushort,
}
pub type lxb_tag_id_t = uintptr_t;
pub type lxb_html_tree_t = lxb_html_tree;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree {
    pub tkz_ref: *mut lxb_html_tokenizer_t,
    pub document: *mut lxb_html_document_t,
    pub fragment: *mut lxb_dom_node_t,
    pub form: *mut lxb_html_form_element_t,
    pub open_elements: *mut lexbor_array_t,
    pub active_formatting: *mut lexbor_array_t,
    pub template_insertion_modes: *mut lexbor_array_obj_t,
    pub pending_table: lxb_html_tree_pending_table_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub foster_parenting: bool,
    pub frameset_ok: bool,
    pub scripting: bool,
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub mode: lxb_html_tree_insertion_mode_f,
    pub original_mode: lxb_html_tree_insertion_mode_f,
    pub before_append_attr: lxb_html_tree_append_attr_f,
    pub status: lxb_status_t,
    pub ref_count: size_t,
}
pub type lxb_html_tree_append_attr_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tree_t,
        *mut lxb_dom_attr_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lxb_dom_attr_t = lxb_dom_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr {
    pub node: lxb_dom_node_t,
    pub upper_name: lxb_dom_attr_id_t,
    pub qualified_name: lxb_dom_attr_id_t,
    pub value: *mut lexbor_str_t,
    pub owner: *mut lxb_dom_element_t,
    pub next: *mut lxb_dom_attr_t,
    pub prev: *mut lxb_dom_attr_t,
}
pub type lxb_dom_element_t = lxb_dom_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_node_t = lxb_dom_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_node {
    pub event_target: lxb_dom_event_target_t,
    pub local_name: uintptr_t,
    pub prefix: uintptr_t,
    pub ns: uintptr_t,
    pub owner_document: *mut lxb_dom_document_t,
    pub next: *mut lxb_dom_node_t,
    pub prev: *mut lxb_dom_node_t,
    pub parent: *mut lxb_dom_node_t,
    pub first_child: *mut lxb_dom_node_t,
    pub last_child: *mut lxb_dom_node_t,
    pub user: *mut ::core::ffi::c_void,
    pub type_0: lxb_dom_node_type_t,
    pub line: size_t,
}
pub type lxb_dom_node_type_t = ::core::ffi::c_uint;
pub const LXB_DOM_NODE_TYPE_LAST_ENTRY: lxb_dom_node_type_t = 15;
pub const LXB_DOM_NODE_TYPE_SHADOW_ROOT: lxb_dom_node_type_t = 14;
pub const LXB_DOM_NODE_TYPE_CHARACTER_DATA: lxb_dom_node_type_t = 13;
pub const LXB_DOM_NODE_TYPE_NOTATION: lxb_dom_node_type_t = 12;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT: lxb_dom_node_type_t = 11;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_TYPE: lxb_dom_node_type_t = 10;
pub const LXB_DOM_NODE_TYPE_DOCUMENT: lxb_dom_node_type_t = 9;
pub const LXB_DOM_NODE_TYPE_COMMENT: lxb_dom_node_type_t = 8;
pub const LXB_DOM_NODE_TYPE_PROCESSING_INSTRUCTION: lxb_dom_node_type_t = 7;
pub const LXB_DOM_NODE_TYPE_ENTITY: lxb_dom_node_type_t = 6;
pub const LXB_DOM_NODE_TYPE_ENTITY_REFERENCE: lxb_dom_node_type_t = 5;
pub const LXB_DOM_NODE_TYPE_CDATA_SECTION: lxb_dom_node_type_t = 4;
pub const LXB_DOM_NODE_TYPE_TEXT: lxb_dom_node_type_t = 3;
pub const LXB_DOM_NODE_TYPE_ATTRIBUTE: lxb_dom_node_type_t = 2;
pub const LXB_DOM_NODE_TYPE_ELEMENT: lxb_dom_node_type_t = 1;
pub const LXB_DOM_NODE_TYPE_UNDEF: lxb_dom_node_type_t = 0;
pub type lxb_dom_document_t = lxb_dom_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document {
    pub node: lxb_dom_node_t,
    pub compat_mode: lxb_dom_document_cmode_t,
    pub type_0: lxb_dom_document_dtype_t,
    pub doctype: *mut lxb_dom_document_type_t,
    pub element: *mut lxb_dom_element_t,
    pub create_interface: lxb_dom_interface_create_f,
    pub clone_interface: lxb_dom_interface_clone_f,
    pub destroy_interface: lxb_dom_interface_destroy_f,
    pub node_cb: *const lxb_dom_document_node_cb_t,
    pub mraw: *mut lexbor_mraw_t,
    pub text: *mut lexbor_mraw_t,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub prefix: *mut lexbor_hash_t,
    pub ns: *mut lexbor_hash_t,
    pub parser: *mut ::core::ffi::c_void,
    pub user: *mut ::core::ffi::c_void,
    pub css: *mut lxb_dom_document_css_t,
    pub tags_inherited: bool,
    pub ns_inherited: bool,
    pub scripting: bool,
}
pub type lxb_dom_document_css_t = lxb_dom_document_css;
pub type lexbor_hash_t = lexbor_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash {
    pub entries: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub table: *mut *mut lexbor_hash_entry_t,
    pub table_size: size_t,
    pub struct_size: size_t,
}
pub type lexbor_hash_entry_t = lexbor_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_entry {
    pub u: C2RustUnnamed_17,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub long_str: *mut lxb_char_t,
    pub short_str: [lxb_char_t; 17],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_node_cb_t {
    pub insert: lxb_dom_node_cb_insert_f,
    pub remove: lxb_dom_node_cb_remove_f,
    pub destroy: lxb_dom_node_cb_destroy_f,
    pub set_value: lxb_dom_node_cb_set_value_f,
}
pub type lxb_dom_node_cb_set_value_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t, *const lxb_char_t, size_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_destroy_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_remove_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_insert_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_interface_destroy_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_t = ();
pub type lxb_dom_interface_clone_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_create_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        lxb_tag_id_t,
        lxb_ns_id_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_ns_id_t = uintptr_t;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
pub type lxb_dom_event_target_t = lxb_dom_event_target;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_event_target {
    pub events: *mut ::core::ffi::c_void,
}
pub type lxb_html_tree_insertion_mode_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_t {
    pub begin: *const lxb_char_t,
    pub end: *const lxb_char_t,
    pub line: size_t,
    pub column: size_t,
    pub text_start: *const lxb_char_t,
    pub text_end: *const lxb_char_t,
    pub attr_first: *mut lxb_html_token_attr_t,
    pub attr_last: *mut lxb_html_token_attr_t,
    pub base_element: *mut ::core::ffi::c_void,
    pub null_count: size_t,
    pub tag_id: lxb_tag_id_t,
    pub type_0: lxb_html_token_type_t,
}
pub type lxb_html_token_type_t = ::core::ffi::c_int;
pub type lxb_html_token_attr_t = lxb_html_token_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_attr {
    pub name_begin: *const lxb_char_t,
    pub name_end: *const lxb_char_t,
    pub value_begin: *const lxb_char_t,
    pub value_end: *const lxb_char_t,
    pub name: *const lxb_dom_attr_data_t,
    pub value: *mut lxb_char_t,
    pub value_size: size_t,
    pub next: *mut lxb_html_token_attr_t,
    pub prev: *mut lxb_html_token_attr_t,
    pub type_0: lxb_html_token_attr_type_t,
}
pub type lxb_html_token_attr_type_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr_data_t {
    pub entry: lexbor_hash_entry_t,
    pub attr_id: lxb_dom_attr_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_pending_table_t {
    pub text_list: *mut lexbor_array_obj_t,
    pub have_non_ws: bool,
}
pub type lxb_html_form_element_t = lxb_html_form_element;
pub type lxb_html_document_t = lxb_html_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document {
    pub dom_document: lxb_dom_document_t,
    pub iframe_srcdoc: *mut ::core::ffi::c_void,
    pub head: *mut lxb_html_head_element_t,
    pub body: *mut lxb_html_body_element_t,
    pub parse_cb: *const lxb_html_document_parse_cb_t,
    pub done: lxb_html_document_done_cb_f,
    pub ready_state: lxb_html_document_ready_state_t,
    pub opt: lxb_html_document_opt_t,
}
pub type lxb_html_document_opt_t = ::core::ffi::c_uint;
pub type lxb_html_document_ready_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_DOCUMENT_READY_STATE_COMPLETE: lxb_html_document_ready_state_t = 3;
pub const LXB_HTML_DOCUMENT_READY_STATE_INTERACTIVE: lxb_html_document_ready_state_t = 2;
pub const LXB_HTML_DOCUMENT_READY_STATE_LOADING: lxb_html_document_ready_state_t = 1;
pub const LXB_HTML_DOCUMENT_READY_STATE_UNDEF: lxb_html_document_ready_state_t = 0;
pub type lxb_html_document_done_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_document_t) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document_parse_cb_t {
    pub script: lxb_html_document_parse_cb_f,
    pub style: lxb_html_document_parse_cb_f,
}
pub type lxb_html_document_parse_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_html_body_element_t = lxb_html_body_element;
pub type lxb_html_head_element_t = lxb_html_head_element;
pub type lxb_html_tokenizer_token_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *mut lxb_html_token_t,
        *mut ::core::ffi::c_void,
    ) -> *mut lxb_html_token_t,
>;
pub type lxb_html_tokenizer_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *const lxb_char_t,
        *const lxb_char_t,
    ) -> *const lxb_char_t,
>;
pub type lxb_html_tokenizer_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_TOKENIZER_ERROR_LAST_ENTRY: lxb_html_tokenizer_error_id_t = 49;
pub const LXB_HTML_TOKENIZER_ERROR_UNNACHRE: lxb_html_tokenizer_error_id_t = 48;
pub const LXB_HTML_TOKENIZER_ERROR_UNSOINTA: lxb_html_tokenizer_error_id_t = 47;
pub const LXB_HTML_TOKENIZER_ERROR_UNQUMAINOFTANA: lxb_html_tokenizer_error_id_t = 46;
pub const LXB_HTML_TOKENIZER_ERROR_UNNUCH: lxb_html_tokenizer_error_id_t = 45;
pub const LXB_HTML_TOKENIZER_ERROR_UNEQSIBEATNA: lxb_html_tokenizer_error_id_t = 44;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINUNATVA: lxb_html_tokenizer_error_id_t = 43;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINATNA: lxb_html_tokenizer_error_id_t = 42;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHAFDOSYID: lxb_html_tokenizer_error_id_t = 41;
pub const LXB_HTML_TOKENIZER_ERROR_SUININST: lxb_html_tokenizer_error_id_t = 40;
pub const LXB_HTML_TOKENIZER_ERROR_SUCHRE: lxb_html_tokenizer_error_id_t = 39;
pub const LXB_HTML_TOKENIZER_ERROR_NUCHRE: lxb_html_tokenizer_error_id_t = 38;
pub const LXB_HTML_TOKENIZER_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tokenizer_error_id_t = 37;
pub const LXB_HTML_TOKENIZER_ERROR_NOININST: lxb_html_tokenizer_error_id_t = 36;
pub const LXB_HTML_TOKENIZER_ERROR_NOCHRE: lxb_html_tokenizer_error_id_t = 35;
pub const LXB_HTML_TOKENIZER_ERROR_NECO: lxb_html_tokenizer_error_id_t = 34;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDOPUANSYID: lxb_html_tokenizer_error_id_t = 33;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEAT: lxb_html_tokenizer_error_id_t = 32;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDONA: lxb_html_tokenizer_error_id_t = 31;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOSYKE: lxb_html_tokenizer_error_id_t = 30;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOPUKE: lxb_html_tokenizer_error_id_t = 29;
pub const LXB_HTML_TOKENIZER_ERROR_MISEAFCHRE: lxb_html_tokenizer_error_id_t = 28;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID: lxb_html_tokenizer_error_id_t = 27;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOPUID: lxb_html_tokenizer_error_id_t = 26;
pub const LXB_HTML_TOKENIZER_ERROR_MIENTANA: lxb_html_tokenizer_error_id_t = 25;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOSYID: lxb_html_tokenizer_error_id_t = 24;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOPUID: lxb_html_tokenizer_error_id_t = 23;
pub const LXB_HTML_TOKENIZER_ERROR_MIDONA: lxb_html_tokenizer_error_id_t = 22;
pub const LXB_HTML_TOKENIZER_ERROR_MIATVA: lxb_html_tokenizer_error_id_t = 21;
pub const LXB_HTML_TOKENIZER_ERROR_INFICHOFTANA: lxb_html_tokenizer_error_id_t = 20;
pub const LXB_HTML_TOKENIZER_ERROR_INCHSEAFDONA: lxb_html_tokenizer_error_id_t = 19;
pub const LXB_HTML_TOKENIZER_ERROR_INOPCO: lxb_html_tokenizer_error_id_t = 18;
pub const LXB_HTML_TOKENIZER_ERROR_INCLCO: lxb_html_tokenizer_error_id_t = 17;
pub const LXB_HTML_TOKENIZER_ERROR_EOINTA: lxb_html_tokenizer_error_id_t = 16;
pub const LXB_HTML_TOKENIZER_ERROR_EOINSCHTCOLITE: lxb_html_tokenizer_error_id_t = 15;
pub const LXB_HTML_TOKENIZER_ERROR_EOINDO: lxb_html_tokenizer_error_id_t = 14;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCO: lxb_html_tokenizer_error_id_t = 13;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCD: lxb_html_tokenizer_error_id_t = 12;
pub const LXB_HTML_TOKENIZER_ERROR_EOBETANA: lxb_html_tokenizer_error_id_t = 11;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWITRSO: lxb_html_tokenizer_error_id_t = 10;
pub const LXB_HTML_TOKENIZER_ERROR_DUAT: lxb_html_tokenizer_error_id_t = 9;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWIAT: lxb_html_tokenizer_error_id_t = 8;
pub const LXB_HTML_TOKENIZER_ERROR_COCHRE: lxb_html_tokenizer_error_id_t = 7;
pub const LXB_HTML_TOKENIZER_ERROR_COCHININST: lxb_html_tokenizer_error_id_t = 6;
pub const LXB_HTML_TOKENIZER_ERROR_CHREOUUNRA: lxb_html_tokenizer_error_id_t = 5;
pub const LXB_HTML_TOKENIZER_ERROR_CDINHTCO: lxb_html_tokenizer_error_id_t = 4;
pub const LXB_HTML_TOKENIZER_ERROR_ABOFDIINNUCHRE: lxb_html_tokenizer_error_id_t = 3;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOSYID: lxb_html_tokenizer_error_id_t = 2;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOPUID: lxb_html_tokenizer_error_id_t = 1;
pub const LXB_HTML_TOKENIZER_ERROR_ABCLOFEMCO: lxb_html_tokenizer_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tokenizer_error_t {
    pub pos: *const lxb_char_t,
    pub id: lxb_html_tokenizer_error_id_t,
}
pub type lxb_html_tree_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_RULES_ERROR_LAST_ENTRY: lxb_html_tree_error_id_t = 42;
pub const LXB_HTML_RULES_ERROR_OPPAOPOPINSC: lxb_html_tree_error_id_t = 41;
pub const LXB_HTML_RULES_ERROR_OPPAOPINSC: lxb_html_tree_error_id_t = 40;
pub const LXB_HTML_RULES_ERROR_HRPASEOPOPINSC: lxb_html_tree_error_id_t = 39;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPASE: lxb_html_tree_error_id_t = 38;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPAIN: lxb_html_tree_error_id_t = 37;
pub const LXB_HTML_RULES_ERROR_SEINSC: lxb_html_tree_error_id_t = 36;
pub const LXB_HTML_RULES_ERROR_DOTOFOCOMO: lxb_html_tree_error_id_t = 35;
pub const LXB_HTML_RULES_ERROR_DOTOAFFRMO: lxb_html_tree_error_id_t = 34;
pub const LXB_HTML_RULES_ERROR_DOTOINFRMO: lxb_html_tree_error_id_t = 33;
pub const LXB_HTML_RULES_ERROR_DOTOAFBOMO: lxb_html_tree_error_id_t = 32;
pub const LXB_HTML_RULES_ERROR_DOTOINSEMO: lxb_html_tree_error_id_t = 31;
pub const LXB_HTML_RULES_ERROR_DOTOINTAMO: lxb_html_tree_error_id_t = 30;
pub const LXB_HTML_RULES_ERROR_CHINTATE: lxb_html_tree_error_id_t = 29;
pub const LXB_HTML_RULES_ERROR_UNENOFFI: lxb_html_tree_error_id_t = 28;
pub const LXB_HTML_RULES_ERROR_UNELINACFOST: lxb_html_tree_error_id_t = 27;
pub const LXB_HTML_RULES_ERROR_UNELINSC: lxb_html_tree_error_id_t = 26;
pub const LXB_HTML_RULES_ERROR_MIELINSC: lxb_html_tree_error_id_t = 25;
pub const LXB_HTML_RULES_ERROR_NOBOELINSC: lxb_html_tree_error_id_t = 24;
pub const LXB_HTML_RULES_ERROR_MIELINOPELST: lxb_html_tree_error_id_t = 23;
pub const LXB_HTML_RULES_ERROR_UNELINOPELST: lxb_html_tree_error_id_t = 22;
pub const LXB_HTML_RULES_ERROR_OPELISWR: lxb_html_tree_error_id_t = 21;
pub const LXB_HTML_RULES_ERROR_BAENOPELISWR: lxb_html_tree_error_id_t = 20;
pub const LXB_HTML_RULES_ERROR_DOTOINBOMO: lxb_html_tree_error_id_t = 19;
pub const LXB_HTML_RULES_ERROR_HETOAFHEMO: lxb_html_tree_error_id_t = 18;
pub const LXB_HTML_RULES_ERROR_DOTOAFHEMO: lxb_html_tree_error_id_t = 17;
pub const LXB_HTML_RULES_ERROR_DOTOINHENOMO: lxb_html_tree_error_id_t = 16;
pub const LXB_HTML_RULES_ERROR_TEELISNOCUINHEMO: lxb_html_tree_error_id_t = 15;
pub const LXB_HTML_RULES_ERROR_TECLTOWIOPINHEMO: lxb_html_tree_error_id_t = 14;
pub const LXB_HTML_RULES_ERROR_UNCLTOINHEMO: lxb_html_tree_error_id_t = 13;
pub const LXB_HTML_RULES_ERROR_HETOINHEMO: lxb_html_tree_error_id_t = 12;
pub const LXB_HTML_RULES_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tree_error_id_t = 11;
pub const LXB_HTML_RULES_ERROR_DOTOINHEMO: lxb_html_tree_error_id_t = 10;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHEMO: lxb_html_tree_error_id_t = 9;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHEMO: lxb_html_tree_error_id_t = 8;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHTMO: lxb_html_tree_error_id_t = 7;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHTMO: lxb_html_tree_error_id_t = 6;
pub const LXB_HTML_RULES_ERROR_BADOTOININMO: lxb_html_tree_error_id_t = 5;
pub const LXB_HTML_RULES_ERROR_UNTOININMO: lxb_html_tree_error_id_t = 4;
pub const LXB_HTML_RULES_ERROR_UNCHTO: lxb_html_tree_error_id_t = 3;
pub const LXB_HTML_RULES_ERROR_NUCH: lxb_html_tree_error_id_t = 2;
pub const LXB_HTML_RULES_ERROR_UNCLTO: lxb_html_tree_error_id_t = 1;
pub const LXB_HTML_RULES_ERROR_UNTO: lxb_html_tree_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_error_t {
    pub id: lxb_html_tree_error_id_t,
    pub line: size_t,
    pub column: size_t,
    pub length: size_t,
}
pub type lxb_html_parser_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_PARSER_STATE_ERROR: lxb_html_parser_state_t = 4;
pub const LXB_HTML_PARSER_STATE_FRAGMENT_PROCESS: lxb_html_parser_state_t = 3;
pub const LXB_HTML_PARSER_STATE_END: lxb_html_parser_state_t = 2;
pub const LXB_HTML_PARSER_STATE_PROCESS: lxb_html_parser_state_t = 1;
pub const LXB_HTML_PARSER_STATE_BEGIN: lxb_html_parser_state_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_parser_t {
    pub tkz: *mut lxb_html_tokenizer_t,
    pub tree: *mut lxb_html_tree_t,
    pub original_tree: *mut lxb_html_tree_t,
    pub root: *mut lxb_dom_node_t,
    pub form: *mut lxb_dom_node_t,
    pub state: lxb_html_parser_state_t,
    pub status: lxb_status_t,
    pub ref_count: size_t,
}
pub type lexbor_libxml2_bridge_status = ::core::ffi::c_uint;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OOM: lexbor_libxml2_bridge_status = 4;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OVERFLOW: lexbor_libxml2_bridge_status = 3;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_FATAL_PARSE: lexbor_libxml2_bridge_status = 2;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_CANNOT_INIT: lexbor_libxml2_bridge_status = 1;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OK: lexbor_libxml2_bridge_status = 0;
pub type lexbor_libxml2_bridge_tokenizer_error_reporter = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut lxb_html_tokenizer_error_t,
        size_t,
    ) -> (),
>;
pub type lexbor_libxml2_bridge_tree_error_reporter = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut lxb_html_tree_error_t,
        size_t,
        size_t,
        size_t,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_libxml2_bridge_extracted_observations {
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub quirks_mode: php_libxml_quirks_mode,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_libxml2_bridge_parse_context {
    pub tokenizer_error_reporter: lexbor_libxml2_bridge_tokenizer_error_reporter,
    pub tree_error_reporter: lexbor_libxml2_bridge_tree_error_reporter,
    pub observations: lexbor_libxml2_bridge_extracted_observations,
    pub application_data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_html5_serialize_context {
    pub write_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub write_string_len: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            size_t,
        ) -> zend_result,
    >,
    pub application_data: *mut ::core::ffi::c_void,
    pub private_data: *mut php_dom_private_data,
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
    pub u: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_encoding_entry_t {
    pub name: *const lxb_char_t,
    pub end: *const lxb_char_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_encoding_t {
    pub cache: lexbor_array_obj_t,
    pub result: lexbor_array_obj_t,
}
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const LXB_ENCODING_ERROR_CODEPOINT: C2RustUnnamed_19 = 2097151;
pub const LXB_ENCODING_MAX_CODEPOINT: C2RustUnnamed_19 = 1114111;
pub const LXB_ENCODING_REPLACEMENT_CODEPOINT: C2RustUnnamed_19 = 65533;
pub const LXB_ENCODING_REPLACEMENT_SIZE: C2RustUnnamed_19 = 3;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_CONTINUE: C2RustUnnamed_20 = 3145727;
pub const LXB_ENCODING_DECODE_ERROR: C2RustUnnamed_20 = 2097151;
pub const LXB_ENCODING_DECODE_MAX_CODEPOINT: C2RustUnnamed_20 = 1114111;
pub type C2RustUnnamed_21 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_2022_JP_UNSET: C2RustUnnamed_21 = 7;
pub const LXB_ENCODING_DECODE_2022_JP_ESCAPE: C2RustUnnamed_21 = 6;
pub const LXB_ENCODING_DECODE_2022_JP_ESCAPE_START: C2RustUnnamed_21 = 5;
pub const LXB_ENCODING_DECODE_2022_JP_TRAIL: C2RustUnnamed_21 = 4;
pub const LXB_ENCODING_DECODE_2022_JP_LEAD: C2RustUnnamed_21 = 3;
pub const LXB_ENCODING_DECODE_2022_JP_KATAKANA: C2RustUnnamed_21 = 2;
pub const LXB_ENCODING_DECODE_2022_JP_ROMAN: C2RustUnnamed_21 = 1;
pub const LXB_ENCODING_DECODE_2022_JP_ASCII: C2RustUnnamed_21 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_line_column_cache {
    pub last_line: size_t,
    pub last_column: size_t,
    pub last_offset: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_lexbor_libxml2_bridge_application_data {
    pub input_name: *const ::core::ffi::c_char,
    pub current_input_codepoints: *const lxb_codepoint_t,
    pub current_input_characters: *const ::core::ffi::c_char,
    pub current_input_length: size_t,
    pub current_total_offset: size_t,
    pub cache_tokenizer: dom_line_column_cache,
    pub html_no_implied: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_character_encoding_data {
    pub encoding_data: *const lxb_encoding_data_t,
    pub bom_shift: size_t,
}
pub type dom_write_output = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_char,
        size_t,
    ) -> zend_result,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_output_ctx {
    pub encoding_data: *const lxb_encoding_data_t,
    pub decoding_data: *const lxb_encoding_data_t,
    pub encode: *mut lxb_encoding_encode_t,
    pub decode: *mut lxb_encoding_decode_t,
    pub codepoints: *mut lxb_codepoint_t,
    pub encoding_output: *mut lxb_char_t,
    pub output_data: *mut ::core::ffi::c_void,
    pub write_output: dom_write_output,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_decoding_encoding_ctx {
    pub fast_path: bool,
    pub encode: lxb_encoding_encode_t,
    pub decode: lxb_encoding_decode_t,
    pub encode_data: *const lxb_encoding_data_t,
    pub decode_data: *const lxb_encoding_data_t,
    pub encoding_output: [lxb_char_t; 4096],
    pub codepoints: [lxb_codepoint_t; 4096],
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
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
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const DOM_HTML_NO_DEFAULT_NS: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 16149848969199850203;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 16149848969199850203;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        16149848969199850203 => {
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
#[inline]
unsafe extern "C" fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
}
#[inline(always)]
unsafe extern "C" fn php_dom_get_private_data(
    mut intern: *mut dom_object,
) -> *mut php_dom_private_data {
    return (*(*intern).document).private_data as *mut php_dom_private_data;
}
#[inline(always)]
unsafe extern "C" fn php_dom_next_in_tree_order(
    mut nodep: *const xmlNode,
    mut basep: *const xmlNode,
) -> xmlNodePtr {
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*nodep).children.is_null())
    {
        return (*nodep).children as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
        return (*nodep).next as xmlNodePtr
    } else {
        loop {
            nodep = (*nodep).parent;
            if nodep == basep {
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Current node in traversal is not in the document. Please report this as a bug in php-src.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
                break;
            }
        }
        return (*nodep).next as xmlNodePtr;
    };
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_get(
    mut array: *const lexbor_array_obj_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL_0;
    }
    return (*array).list.offset(idx.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_meta_entry(
    mut em: *mut lxb_html_encoding_t,
    mut idx: size_t,
) -> *mut lxb_html_encoding_entry_t {
    return lexbor_array_obj_get(&raw mut (*em).result, idx)
        as *mut lxb_html_encoding_entry_t;
}
#[no_mangle]
pub unsafe extern "C" fn dom_modern_document_implementation_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut cached_implementation: *mut zval = dom_get_prop_checked_offset(
        obj,
        1 as uint32_t,
        b"implementation\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zval_get_type(cached_implementation) as ::core::ffi::c_int == IS_UNDEF {
        php_dom_create_implementation(cached_implementation, true_0 != 0);
    }
    let mut __z: *mut zval = retval;
    let mut __o: *mut zend_object = (*cached_implementation).value.obj
        as *mut zend_object;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn dom_decoding_encoding_ctx_init(
    mut ctx: *mut dom_decoding_encoding_ctx,
) {
    (*ctx).encode_data = lxb_encoding_data(LXB_ENCODING_UTF_8);
    (*ctx).decode_data = (*ctx).encode_data;
    (*ctx).fast_path = true_0 != 0;
    lxb_encoding_encode_init(
        &raw mut (*ctx).encode,
        (*ctx).encode_data,
        &raw mut (*ctx).encoding_output as *mut lxb_char_t,
        (::core::mem::size_of::<[lxb_char_t; 4096]>() as size_t)
            .wrapping_div(::core::mem::size_of::<lxb_char_t>() as size_t),
    );
    lxb_encoding_encode_replace_set(
        &raw mut (*ctx).encode,
        LXB_ENCODING_REPLACEMENT_BYTES,
        LXB_ENCODING_REPLACEMENT_SIZE as ::core::ffi::c_int as size_t,
    );
    lxb_encoding_decode_init(
        &raw mut (*ctx).decode,
        (*ctx).decode_data,
        &raw mut (*ctx).codepoints as *mut lxb_codepoint_t,
        (::core::mem::size_of::<[lxb_codepoint_t; 4096]>() as size_t)
            .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
    );
    let fresh0: lxb_codepoint_t = LXB_ENCODING_REPLACEMENT_CODEPOINT
        as ::core::ffi::c_int as lxb_codepoint_t;
    lxb_encoding_decode_replace_set(
        &raw mut (*ctx).decode,
        &raw const fresh0,
        LXB_ENCODING_REPLACEMENT_BUFFER_LEN as size_t,
    );
}
unsafe extern "C" fn dom_lexbor_tokenizer_error_code_to_string(
    mut id: lxb_html_tokenizer_error_id_t,
) -> *const ::core::ffi::c_char {
    match id as ::core::ffi::c_uint {
        0 => {
            return b"abrupt-closing-of-empty-comment\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        1 => {
            return b"abrupt-doctype-public-identifier\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        2 => {
            return b"abrupt-doctype-system-identifier\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        3 => {
            return b"absence-of-digits-in-numeric-character-reference\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        4 => return b"cdata-in-html-content\0" as *const u8 as *const ::core::ffi::c_char,
        5 => {
            return b"character-reference-outside-unicode-range\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        6 => {
            return b"control-character-in-input-stream\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        7 => {
            return b"control-character-reference\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        8 => {
            return b"end-tag-with-attributes\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        9 => return b"duplicate-attribute\0" as *const u8 as *const ::core::ffi::c_char,
        10 => {
            return b"end-tag-with-trailing-solidus\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        11 => return b"eof-before-tag-name\0" as *const u8 as *const ::core::ffi::c_char,
        12 => return b"eof-in-cdata\0" as *const u8 as *const ::core::ffi::c_char,
        13 => return b"eof-in-comment\0" as *const u8 as *const ::core::ffi::c_char,
        14 => return b"eof-in-doctype\0" as *const u8 as *const ::core::ffi::c_char,
        15 => {
            return b"eof-in-script-html-comment-like-text\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        16 => return b"eof-in-tag\0" as *const u8 as *const ::core::ffi::c_char,
        17 => {
            return b"incorrectly-closed-comment\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        18 => {
            return b"incorrectly-opened-comment\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        19 => {
            return b"invalid-character-sequence-after-doctype-name\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        20 => {
            return b"invalid-first-character-of-tag-name\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        21 => {
            return b"missing-attribute-value\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        22 => return b"missing-doctype-name\0" as *const u8 as *const ::core::ffi::c_char,
        23 => {
            return b"missing-doctype-public-identifier\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        24 => {
            return b"missing-doctype-system-identifier\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        25 => return b"missing-end-tag-name\0" as *const u8 as *const ::core::ffi::c_char,
        26 => {
            return b"missing-quote-before-doctype-public-identifier\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        27 => {
            return b"missing-quote-before-doctype-system-identifier\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        28 => {
            return b"missing-semicolon-after-character-reference\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        29 => {
            return b"missing-whitespace-after-doctype-public-keyword\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        30 => {
            return b"missing-whitespace-after-doctype-system-keyword\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        31 => {
            return b"missing-whitespace-before-doctype-name\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        32 => {
            return b"missing-whitespace-between-attributes\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        33 => {
            return b"missing-whitespace-between-doctype-public-and-system-identifiers\0"
                as *const u8 as *const ::core::ffi::c_char;
        }
        34 => return b"nested-comment\0" as *const u8 as *const ::core::ffi::c_char,
        35 => {
            return b"noncharacter-character-reference\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        36 => {
            return b"noncharacter-in-input-stream\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        37 => {
            return b"non-void-html-element-start-tag-with-trailing-solidus\0"
                as *const u8 as *const ::core::ffi::c_char;
        }
        38 => {
            return b"null-character-reference\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        39 => {
            return b"surrogate-character-reference\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        40 => {
            return b"surrogate-in-input-stream\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        41 => {
            return b"unexpected-character-after-doctype-system-identifier\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        42 => {
            return b"unexpected-character-in-attribute-name\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        43 => {
            return b"unexpected-character-in-unquoted-attribute-value\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        44 => {
            return b"unexpected-equals-sign-before-attribute-name\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        45 => {
            return b"unexpected-null-character\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        46 => {
            return b"unexpected-question-mark-instead-of-tag-name\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        47 => {
            return b"unexpected-solidus-in-tag\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        48 => {
            return b"unknown-named-character-reference\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        _ => return b"unknown error\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn dom_lexbor_tree_error_code_to_string(
    mut id: lxb_html_tree_error_id_t,
) -> *const ::core::ffi::c_char {
    match id as ::core::ffi::c_uint {
        0 => return b"unexpected-token\0" as *const u8 as *const ::core::ffi::c_char,
        1 => {
            return b"unexpected-closed-token\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        2 => return b"null-character\0" as *const u8 as *const ::core::ffi::c_char,
        3 => {
            return b"unexpected-character-token\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        4 => {
            return b"unexpected-token-in-initial-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        5 => {
            return b"bad-doctype-token-in-initial-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        6 => {
            return b"doctype-token-in-before-html-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        7 => {
            return b"unexpected-closed-token-in-before-html-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        8 => {
            return b"doctype-token-in-before-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        9 => {
            return b"unexpected-closed_token-in-before-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        10 => {
            return b"doctype-token-in-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        11 => {
            return b"non-void-html-element-start-tag-with-trailing-solidus\0"
                as *const u8 as *const ::core::ffi::c_char;
        }
        12 => {
            return b"head-token-in-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        13 => {
            return b"unexpected-closed-token-in-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        14 => {
            return b"template-closed-token-without-opening-in-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        15 => {
            return b"template-element-is-not-current-in-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        16 => {
            return b"doctype-token-in-head-noscript-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        17 => {
            return b"doctype-token-after-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        18 => {
            return b"head-token-after-head-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        19 => {
            return b"doctype-token-in-body-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        20 => {
            return b"bad-ending-open-elements-is-wrong\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        21 => {
            return b"open-elements-is-wrong\0" as *const u8 as *const ::core::ffi::c_char;
        }
        22 => {
            return b"unexpected-element-in-open-elements-stack\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        23 => {
            return b"missing-element-in-open-elements-stack\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        24 => {
            return b"no-body-element-in-scope\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        25 => {
            return b"missing-element-in-scope\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        26 => {
            return b"unexpected-element-in-scope\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        27 => {
            return b"unexpected-element-in-active-formatting-stack\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        28 => {
            return b"unexpected-end-of-file\0" as *const u8 as *const ::core::ffi::c_char;
        }
        29 => {
            return b"characters-in-table-text\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        30 => {
            return b"doctype-token-in-table-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        31 => {
            return b"doctype-token-in-select-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        32 => {
            return b"doctype-token-after-body-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        33 => {
            return b"doctype-token-in-frameset-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        34 => {
            return b"doctype-token-after-frameset-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        35 => {
            return b"doctype-token-foreign-content-mode\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        _ => return b"unknown error\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn dom_lexbor_libxml2_bridge_status_code_to_string(
    mut status: lexbor_libxml2_bridge_status,
) -> *const ::core::ffi::c_char {
    match status as ::core::ffi::c_uint {
        1 => {
            return b"cannot initialize data structures\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        2 => {
            return b"fatal error in parsing\0" as *const u8 as *const ::core::ffi::c_char;
        }
        3 => {
            return b"string length overflow\0" as *const u8 as *const ::core::ffi::c_char;
        }
        4 => return b"out of memory\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"unknown error\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn dom_reset_line_column_cache(mut cache: *mut dom_line_column_cache) {
    (*cache).last_line = 1 as size_t;
    (*cache).last_column = 1 as size_t;
    (*cache).last_offset = 0 as size_t;
}
unsafe extern "C" fn dom_find_line_and_column_using_cache(
    mut application_data: *const dom_lexbor_libxml2_bridge_application_data,
    mut cache: *mut dom_line_column_cache,
    mut offset: size_t,
) {
    offset = offset.wrapping_sub((*application_data).current_total_offset);
    if offset > (*application_data).current_input_length {
        offset = (*application_data).current_input_length;
    }
    let mut last_column: size_t = (*cache).last_column;
    let mut last_line: size_t = (*cache).last_line;
    let mut last_offset: size_t = (*cache).last_offset;
    if php_zend_type_core::ptr_is_present((*application_data).current_input_codepoints.is_null()) {
        while last_offset < offset {
            if *(*application_data).current_input_codepoints.offset(last_offset as isize)
                == 0xa as lxb_codepoint_t
            {
                last_line = last_line.wrapping_add(1);
                last_column = 1 as size_t;
            } else {
                last_column = last_column.wrapping_add(1);
            }
            last_offset = last_offset.wrapping_add(1);
        }
    } else {
        while last_offset < offset {
            let current: lxb_char_t = *(*application_data)
                .current_input_characters
                .offset(last_offset as isize) as lxb_char_t;
            if current as ::core::ffi::c_int == '\n' as i32 {
                last_line = last_line.wrapping_add(1);
                last_column = 1 as size_t;
                last_offset = last_offset.wrapping_add(1);
            } else {
                if current as ::core::ffi::c_int & 0o300 as ::core::ffi::c_int
                    != 0o200 as ::core::ffi::c_int
                {
                    last_column = last_column.wrapping_add(1);
                }
                last_offset = last_offset.wrapping_add(1);
            }
        }
    }
    (*cache).last_column = last_column;
    (*cache).last_line = last_line;
    (*cache).last_offset = last_offset;
}
unsafe extern "C" fn dom_lexbor_libxml2_bridge_tokenizer_error_reporter(
    mut application_data_voidptr: *mut ::core::ffi::c_void,
    mut error: *mut lxb_html_tokenizer_error_t,
    mut offset: size_t,
) {
    let mut application_data: *mut dom_lexbor_libxml2_bridge_application_data = application_data_voidptr
        as *mut dom_lexbor_libxml2_bridge_application_data;
    dom_find_line_and_column_using_cache(
        application_data,
        &raw mut (*application_data).cache_tokenizer,
        offset,
    );
    php_libxml_pretend_ctx_error_ex(
        (*application_data).input_name,
        (*application_data).cache_tokenizer.last_line as ::core::ffi::c_int,
        (*application_data).cache_tokenizer.last_column as ::core::ffi::c_int,
        b"tokenizer error %s in %s, line: %zu, column: %zu\n\0" as *const u8
            as *const ::core::ffi::c_char,
        dom_lexbor_tokenizer_error_code_to_string((*error).id),
        (*application_data).input_name,
        (*application_data).cache_tokenizer.last_line,
        (*application_data).cache_tokenizer.last_column,
    );
}
unsafe extern "C" fn dom_lexbor_libxml2_bridge_tree_error_reporter(
    mut application_data_voidptr: *mut ::core::ffi::c_void,
    mut error: *mut lxb_html_tree_error_t,
    mut line: size_t,
    mut column: size_t,
    mut len: size_t,
) {
    let mut application_data: *mut dom_lexbor_libxml2_bridge_application_data = application_data_voidptr
        as *mut dom_lexbor_libxml2_bridge_application_data;
    if php_zend_type_core::value_is_one(line)
        && php_zend_type_core::value_is_nonzero((*application_data).html_no_implied as ::core::ffi::c_int)
        && (*error).id as ::core::ffi::c_uint
            == LXB_HTML_RULES_ERROR_UNTOININMO as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        return;
    }
    if len <= 1 as size_t {
        php_libxml_pretend_ctx_error_ex(
            (*application_data).input_name,
            line as ::core::ffi::c_int,
            column as ::core::ffi::c_int,
            b"tree error %s in %s, line: %zu, column: %zu\n\0" as *const u8
                as *const ::core::ffi::c_char,
            dom_lexbor_tree_error_code_to_string((*error).id),
            (*application_data).input_name,
            line,
            column,
        );
    } else {
        php_libxml_pretend_ctx_error_ex(
            (*application_data).input_name,
            line as ::core::ffi::c_int,
            column as ::core::ffi::c_int,
            b"tree error %s in %s, line: %zu, column: %zu-%zu\n\0" as *const u8
                as *const ::core::ffi::c_char,
            dom_lexbor_tree_error_code_to_string((*error).id),
            (*application_data).input_name,
            line,
            column,
            column.wrapping_add(len).wrapping_sub(1 as size_t),
        );
    };
}
unsafe extern "C" fn dom_search_child(
    mut parent: xmlNodePtr,
    mut searching_for: *const ::core::ffi::c_char,
) -> xmlNodePtr {
    let mut node: xmlNodePtr = (*parent).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && strcmp((*node).name as *const ::core::ffi::c_char, searching_for)
                == 0 as ::core::ffi::c_int
        {
            return node;
        }
        node = (*node).next as xmlNodePtr;
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn dom_place_remove_element_and_hoist_children(
    mut parent: xmlNodePtr,
    mut searching_for: *const ::core::ffi::c_char,
) {
    let mut node: xmlNodePtr = dom_search_child(parent, searching_for);
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        xmlUnlinkNode(node);
        let mut child: xmlNodePtr = (*node).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            xmlUnlinkNode(child);
            xmlAddChild(parent, child);
            child = (*node).children as xmlNodePtr;
        }
        xmlFreeNode(node);
    }
}
unsafe extern "C" fn dom_post_process_html5_loading(
    mut lxml_doc: xmlDocPtr,
    mut options: zend_long,
    mut observations: *const lexbor_libxml2_bridge_extracted_observations,
) {
    if options & HTML_PARSE_NOIMPLIED as ::core::ffi::c_int as zend_long != 0 {
        let mut html_node: xmlNodePtr = dom_search_child(
            lxml_doc as xmlNodePtr,
            b"html\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !(*observations).has_explicit_head_tag {
            dom_place_remove_element_and_hoist_children(
                html_node,
                b"head\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if !(*observations).has_explicit_body_tag {
            dom_place_remove_element_and_hoist_children(
                html_node,
                b"body\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if !(*observations).has_explicit_html_tag {
            dom_place_remove_element_and_hoist_children(
                lxml_doc as xmlNodePtr,
                b"html\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
}
unsafe extern "C" fn dom_determine_encoding(
    mut source: *const ::core::ffi::c_char,
    mut source_len: size_t,
) -> dom_character_encoding_data {
    let mut entry: *mut lxb_html_encoding_entry_t = ::core::ptr::null_mut::<
        lxb_html_encoding_entry_t,
    >();
    let mut result: dom_character_encoding_data = dom_character_encoding_data {
        encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        bom_shift: 0,
    };
    if source_len >= 3 as size_t
        && *source.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == -17i32
        && *source.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == -69i32
        && *source.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == -65i32
    {
        result.encoding_data = lxb_encoding_data(LXB_ENCODING_UTF_8);
        result.bom_shift = 3 as size_t;
        return result;
    } else if source_len >= 2 as size_t {
        if *source.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == -2i32
            && *source.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == -1i32
        {
            result.encoding_data = lxb_encoding_data(LXB_ENCODING_UTF_16BE);
            result.bom_shift = 2 as size_t;
            return result;
        } else if *source.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == -1i32
            && *source.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == -2i32
        {
            result.encoding_data = lxb_encoding_data(LXB_ENCODING_UTF_16LE);
            result.bom_shift = 2 as size_t;
            return result;
        }
    }
    let mut encoding: lxb_html_encoding_t = lxb_html_encoding_t {
        cache: lexbor_array_obj_t {
            list: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            length: 0,
            struct_size: 0,
        },
        result: lexbor_array_obj_t {
            list: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            length: 0,
            struct_size: 0,
        },
    };
    let mut status: lxb_status_t = lxb_html_encoding_init(&raw mut encoding);
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        if source_len > 1024 as size_t {
            source_len = 1024 as size_t;
        }
        status = lxb_html_encoding_determine(
            &raw mut encoding,
            source as *const lxb_char_t,
            (source as *const lxb_char_t).offset(source_len as isize),
        );
        if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
            entry = lxb_html_encoding_meta_entry(&raw mut encoding, 0 as size_t);
            if php_zend_type_core::ptr_is_present(entry.is_null()) {
                result.encoding_data = lxb_encoding_data_by_pre_name(
                    (*entry).name,
                    (*entry).end.offset_from((*entry).name) as ::core::ffi::c_long
                        as size_t,
                );
                if php_zend_type_core::ptr_is_present(result.encoding_data.is_null()) {
                    result.bom_shift = 0 as size_t;
                    lxb_html_encoding_destroy(&raw mut encoding, false_0 != 0);
                    return result;
                }
            }
        }
        lxb_html_encoding_destroy(&raw mut encoding, false_0 != 0);
    }
    result.encoding_data = lxb_encoding_data(LXB_ENCODING_UTF_8);
    result.bom_shift = 0 as size_t;
    return result;
}
unsafe extern "C" fn dom_setup_parser_encoding_manually(
    mut buf_start: *const lxb_char_t,
    mut encoding_data: *const lxb_encoding_data_t,
    mut decoding_encoding_ctx: *mut dom_decoding_encoding_ctx,
    mut application_data: *mut dom_lexbor_libxml2_bridge_application_data,
) {
    static mut replacement_codepoint: lxb_codepoint_t = LXB_ENCODING_REPLACEMENT_CODEPOINT
        as ::core::ffi::c_int as lxb_codepoint_t;
    (*decoding_encoding_ctx).decode_data = encoding_data;
    lxb_encoding_decode_init(
        &raw mut (*decoding_encoding_ctx).decode,
        (*decoding_encoding_ctx).decode_data,
        &raw mut (*decoding_encoding_ctx).codepoints as *mut lxb_codepoint_t,
        (::core::mem::size_of::<[lxb_codepoint_t; 4096]>() as size_t)
            .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
    );
    lxb_encoding_decode_replace_set(
        &raw mut (*decoding_encoding_ctx).decode,
        &raw const replacement_codepoint,
        LXB_ENCODING_REPLACEMENT_BUFFER_LEN as size_t,
    );
    (*decoding_encoding_ctx).fast_path = (*decoding_encoding_ctx).decode_data
        == (*decoding_encoding_ctx).encode_data;
    if (*decoding_encoding_ctx).fast_path {
        (*application_data).current_input_codepoints = ::core::ptr::null::<
            lxb_codepoint_t,
        >();
        (*application_data).current_input_characters = buf_start
            as *const ::core::ffi::c_char;
    } else {
        (*application_data).current_input_codepoints = &raw mut (*decoding_encoding_ctx)
            .codepoints as *mut lxb_codepoint_t;
        (*application_data).current_input_characters = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
    };
}
unsafe extern "C" fn dom_setup_parser_encoding_implicitly(
    mut buf_ref: *mut *const lxb_char_t,
    mut read: *mut size_t,
    mut decoding_encoding_ctx: *mut dom_decoding_encoding_ctx,
    mut application_data: *mut dom_lexbor_libxml2_bridge_application_data,
) {
    let mut buf_start: *const ::core::ffi::c_char = *buf_ref
        as *const ::core::ffi::c_char;
    let mut dom_encoding_data: dom_character_encoding_data = dom_determine_encoding(
        buf_start,
        *read,
    );
    *buf_ref = (*buf_ref).offset(dom_encoding_data.bom_shift as isize);
    *read = (*read).wrapping_sub(dom_encoding_data.bom_shift);
    dom_setup_parser_encoding_manually(
        buf_start as *const lxb_char_t,
        dom_encoding_data.encoding_data,
        decoding_encoding_ctx,
        application_data,
    );
}
unsafe extern "C" fn dom_process_parse_chunk(
    mut ctx: *mut lexbor_libxml2_bridge_parse_context,
    mut document: *mut lxb_html_document_t,
    mut parser: *mut lxb_html_parser_t,
    mut encoded_length: size_t,
    mut encoding_output: *const lxb_char_t,
    mut input_buffer_length: size_t,
    mut tokenizer_error_offset: *mut size_t,
    mut tree_error_offset: *mut size_t,
) -> bool {
    let mut application_data: *mut dom_lexbor_libxml2_bridge_application_data = (*ctx)
        .application_data as *mut dom_lexbor_libxml2_bridge_application_data;
    (*application_data).current_input_length = input_buffer_length;
    let mut lexbor_status: lexbor_status_t = lxb_html_document_parse_chunk(
        document,
        encoding_output,
        encoded_length,
    ) as lexbor_status_t;
    if (lexbor_status as ::core::ffi::c_uint
        != LXB_STATUS_OK as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return false_0 != 0;
    }
    if (*ctx).tokenizer_error_reporter.is_some() || (*ctx).tree_error_reporter.is_some()
    {
        lexbor_libxml2_bridge_report_errors(
            ctx,
            parser,
            encoding_output,
            (*application_data).current_total_offset,
            tokenizer_error_offset,
            tree_error_offset,
        );
        dom_find_line_and_column_using_cache(
            application_data,
            &raw mut (*application_data).cache_tokenizer,
            (*application_data).current_total_offset.wrapping_add(input_buffer_length),
        );
    }
    (*application_data).current_total_offset = (*application_data)
        .current_total_offset
        .wrapping_add(input_buffer_length);
    (*application_data).cache_tokenizer.last_offset = 0 as size_t;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn dom_seek_utf8_non_ascii(
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    while (*data).offset(::core::mem::size_of::<size_t>() as usize as isize) <= end {
        let mut bytes: size_t = 0;
        memcpy(
            &raw mut bytes as *mut ::core::ffi::c_void,
            *data as *const ::core::ffi::c_void,
            ::core::mem::size_of::<size_t>() as size_t,
        );
        if bytes & LEXBOR_SWAR_ONES.wrapping_mul(0x80 as size_t) != 0 as size_t {
            return false_0 != 0;
        }
        *data = (*data).offset(::core::mem::size_of::<size_t>() as usize as isize);
    }
    while *data < end {
        if **data as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int != 0 {
            return false_0 != 0;
        }
        *data = (*data).offset(1);
    }
    return true_0 != 0;
}
unsafe extern "C" fn dom_decode_encode_fast_path(
    mut ctx: *mut lexbor_libxml2_bridge_parse_context,
    mut document: *mut lxb_html_document_t,
    mut parser: *mut lxb_html_parser_t,
    mut buf_ref_ref: *mut *const lxb_char_t,
    mut buf_end: *const lxb_char_t,
    mut decoding_encoding_ctx: *mut dom_decoding_encoding_ctx,
    mut tokenizer_error_offset: *mut size_t,
    mut tree_error_offset: *mut size_t,
) -> bool {
    let mut last_output: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut current_block: u64;
    let mut buf_ref: *const lxb_char_t = *buf_ref_ref;
    if (*decoding_encoding_ctx).decode.status
        == LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t
    {
        let mut buf: [lxb_char_t; 4] = [0; 4];
        let mut buf_ptr: *mut lxb_char_t = &raw mut buf as *mut lxb_char_t;
        let mut codepoint: lxb_codepoint_t = lxb_encoding_decode_utf_8_single(
            &raw mut (*decoding_encoding_ctx).decode,
            &raw mut buf_ref,
            buf_end,
        );
        if lxb_encoding_encode_utf_8_single(
            &raw mut (*decoding_encoding_ctx).encode,
            &raw mut buf_ptr,
            (&raw mut buf as *mut lxb_char_t)
                .offset(::core::mem::size_of::<[lxb_char_t; 4]>() as usize as isize),
            codepoint,
        ) as usize > ::core::mem::size_of::<[lxb_char_t; 4]>() as usize
        {
            buf_ptr = zend_mempcpy(
                &raw mut buf as *mut lxb_char_t as *mut ::core::ffi::c_void,
                LXB_ENCODING_REPLACEMENT_BYTES as *const ::core::ffi::c_void,
                LXB_ENCODING_REPLACEMENT_SIZE as ::core::ffi::c_int as size_t,
            ) as *mut lxb_char_t;
        }
        (*decoding_encoding_ctx).decode.status = LXB_STATUS_OK as ::core::ffi::c_int
            as lxb_status_t;
        if !dom_process_parse_chunk(
            ctx,
            document,
            parser,
            buf_ptr.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long
                as size_t,
            &raw mut buf as *mut lxb_char_t,
            buf_ref.offset_from(*buf_ref_ref) as ::core::ffi::c_long as size_t,
            tokenizer_error_offset,
            tree_error_offset,
        ) {
            current_block = 453239813140414951;
        } else {
            current_block = 11006700562992250127;
        }
    } else {
        current_block = 11006700562992250127;
    }
    match current_block {
        11006700562992250127 => {
            last_output = buf_ref;
            loop {
                if !(buf_ref != buf_end) {
                    current_block = 2668756484064249700;
                    break;
                }
                if (*decoding_encoding_ctx).decode.u.utf_8.need
                    == 0 as ::core::ffi::c_uint
                {
                    if dom_seek_utf8_non_ascii(&raw mut buf_ref, buf_end) {
                        current_block = 2668756484064249700;
                        break;
                    }
                }
                let mut buf_ref_backup: *const lxb_char_t = buf_ref;
                let mut codepoint_0: lxb_codepoint_t = lxb_encoding_decode_utf_8_single(
                    &raw mut (*decoding_encoding_ctx).decode,
                    &raw mut buf_ref,
                    buf_end,
                );
                if !((codepoint_0
                    > LXB_ENCODING_MAX_CODEPOINT as ::core::ffi::c_int
                        as lxb_codepoint_t) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    continue;
                }
                if !dom_process_parse_chunk(
                    ctx,
                    document,
                    parser,
                    buf_ref_backup.offset_from(last_output) as ::core::ffi::c_long
                        as size_t,
                    last_output,
                    buf_ref.offset_from(last_output) as ::core::ffi::c_long as size_t,
                    tokenizer_error_offset,
                    tree_error_offset,
                ) {
                    current_block = 453239813140414951;
                    break;
                }
                if codepoint_0
                    == LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int
                        as lxb_codepoint_t
                {
                    *buf_ref_ref = buf_ref;
                    (*decoding_encoding_ctx).decode.status = LXB_STATUS_CONTINUE
                        as ::core::ffi::c_int as lxb_status_t;
                    return true_0 != 0;
                }
                if !dom_process_parse_chunk(
                    ctx,
                    document,
                    parser,
                    LXB_ENCODING_REPLACEMENT_SIZE as ::core::ffi::c_int as size_t,
                    LXB_ENCODING_REPLACEMENT_BYTES,
                    0 as size_t,
                    tokenizer_error_offset,
                    tree_error_offset,
                ) {
                    current_block = 453239813140414951;
                    break;
                }
                last_output = buf_ref;
            }
            match current_block {
                453239813140414951 => {}
                _ => {
                    if !(buf_ref != last_output
                        && !dom_process_parse_chunk(
                            ctx,
                            document,
                            parser,
                            buf_ref.offset_from(last_output) as ::core::ffi::c_long
                                as size_t,
                            last_output,
                            buf_ref.offset_from(last_output) as ::core::ffi::c_long
                                as size_t,
                            tokenizer_error_offset,
                            tree_error_offset,
                        ))
                    {
                        *buf_ref_ref = buf_ref;
                        return true_0 != 0;
                    }
                }
            }
        }
        _ => {}
    }
    *buf_ref_ref = buf_ref;
    return false_0 != 0;
}
unsafe extern "C" fn dom_decode_encode_slow_path(
    mut ctx: *mut lexbor_libxml2_bridge_parse_context,
    mut document: *mut lxb_html_document_t,
    mut parser: *mut lxb_html_parser_t,
    mut buf_ref_ref: *mut *const lxb_char_t,
    mut buf_end: *const lxb_char_t,
    mut decoding_encoding_ctx: *mut dom_decoding_encoding_ctx,
    mut tokenizer_error_offset: *mut size_t,
    mut tree_error_offset: *mut size_t,
) -> bool {
    let mut current_block: u64;
    let mut buf_ref: *const lxb_char_t = *buf_ref_ref;
    let mut decode_status: lexbor_status_t = LXB_STATUS_OK;
    let mut encode_status: lexbor_status_t = LXB_STATUS_OK;
    's_8: loop {
        decode_status = (*(*decoding_encoding_ctx).decode_data)
            .decode
            .expect(
                "non-null function pointer",
            )(&raw mut (*decoding_encoding_ctx).decode, &raw mut buf_ref, buf_end)
            as lexbor_status_t;
        let mut codepoints_ref: *const lxb_codepoint_t = &raw mut (*decoding_encoding_ctx)
            .codepoints as *mut lxb_codepoint_t as *const lxb_codepoint_t;
        let mut decoding_buffer_used: size_t = lxb_encoding_decode_buf_used(
            &raw mut (*decoding_encoding_ctx).decode,
        );
        let mut codepoints_end: *const lxb_codepoint_t = (&raw mut (*decoding_encoding_ctx)
            .codepoints as *mut lxb_codepoint_t)
            .offset(decoding_buffer_used as isize);
        loop {
            encode_status = (*(*decoding_encoding_ctx).encode_data)
                .encode
                .expect(
                    "non-null function pointer",
                )(
                &raw mut (*decoding_encoding_ctx).encode,
                &raw mut codepoints_ref,
                codepoints_end,
            ) as lexbor_status_t;
            if !dom_process_parse_chunk(
                ctx,
                document,
                parser,
                lxb_encoding_encode_buf_used(&raw mut (*decoding_encoding_ctx).encode),
                &raw mut (*decoding_encoding_ctx).encoding_output as *mut lxb_char_t,
                decoding_buffer_used,
                tokenizer_error_offset,
                tree_error_offset,
            ) {
                current_block = 11656206893477923038;
                break 's_8;
            }
            lxb_encoding_encode_buf_used_set(
                &raw mut (*decoding_encoding_ctx).encode,
                0 as size_t,
            );
            if !(encode_status as ::core::ffi::c_uint
                == LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                break;
            }
        }
        lxb_encoding_decode_buf_used_set(
            &raw mut (*decoding_encoding_ctx).decode,
            0 as size_t,
        );
        if !(decode_status as ::core::ffi::c_uint
            == LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            current_block = 13183875560443969876;
            break;
        }
    }
    match current_block {
        11656206893477923038 => {
            *buf_ref_ref = buf_ref;
            return false_0 != 0;
        }
        _ => {
            *buf_ref_ref = buf_ref;
            return true_0 != 0;
        }
    };
}
unsafe extern "C" fn dom_parse_decode_encode_step(
    mut ctx: *mut lexbor_libxml2_bridge_parse_context,
    mut document: *mut lxb_html_document_t,
    mut parser: *mut lxb_html_parser_t,
    mut buf_ref_ref: *mut *const lxb_char_t,
    mut buf_end: *const lxb_char_t,
    mut decoding_encoding_ctx: *mut dom_decoding_encoding_ctx,
    mut tokenizer_error_offset: *mut size_t,
    mut tree_error_offset: *mut size_t,
) -> bool {
    if (*decoding_encoding_ctx).fast_path {
        return dom_decode_encode_fast_path(
            ctx,
            document,
            parser,
            buf_ref_ref,
            buf_end,
            decoding_encoding_ctx,
            tokenizer_error_offset,
            tree_error_offset,
        )
    } else {
        return dom_decode_encode_slow_path(
            ctx,
            document,
            parser,
            buf_ref_ref,
            buf_end,
            decoding_encoding_ctx,
            tokenizer_error_offset,
            tree_error_offset,
        )
    };
}
unsafe extern "C" fn dom_parse_decode_encode_finish(
    mut ctx: *mut lexbor_libxml2_bridge_parse_context,
    mut document: *mut lxb_html_document_t,
    mut parser: *mut lxb_html_parser_t,
    mut decoding_encoding_ctx: *mut dom_decoding_encoding_ctx,
    mut tokenizer_error_offset: *mut size_t,
    mut tree_error_offset: *mut size_t,
) -> bool {
    let mut status: lxb_status_t = 0;
    status = lxb_encoding_decode_finish(&raw mut (*decoding_encoding_ctx).decode);
    let mut decoding_buffer_size: size_t = lxb_encoding_decode_buf_used(
        &raw mut (*decoding_encoding_ctx).decode,
    );
    if php_zend_type_core::value_is_positive(decoding_buffer_size) {
        let mut codepoints_ref: *const lxb_codepoint_t = &raw mut (*decoding_encoding_ctx)
            .codepoints as *mut lxb_codepoint_t as *const lxb_codepoint_t;
        let mut codepoints_end: *const lxb_codepoint_t = codepoints_ref
            .offset(decoding_buffer_size as isize);
        status = (*(*decoding_encoding_ctx).encode_data)
            .encode
            .expect(
                "non-null function pointer",
            )(
            &raw mut (*decoding_encoding_ctx).encode,
            &raw mut codepoints_ref,
            codepoints_end,
        );
    }
    status = lxb_encoding_encode_finish(&raw mut (*decoding_encoding_ctx).encode);
    if lxb_encoding_encode_buf_used(&raw mut (*decoding_encoding_ctx).encode) != 0
        && !dom_process_parse_chunk(
            ctx,
            document,
            parser,
            lxb_encoding_encode_buf_used(&raw mut (*decoding_encoding_ctx).encode),
            &raw mut (*decoding_encoding_ctx).encoding_output as *mut lxb_char_t,
            lxb_encoding_decode_buf_used(&raw mut (*decoding_encoding_ctx).decode),
            tokenizer_error_offset,
            tree_error_offset,
        )
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn check_options_validity(
    mut arg_num: uint32_t,
    mut options: zend_long,
) -> bool {
    let VALID_OPTIONS: zend_long = ((HTML_PARSE_NOERROR as ::core::ffi::c_int
        | HTML_PARSE_COMPACT as ::core::ffi::c_int
        | HTML_PARSE_NOIMPLIED as ::core::ffi::c_int) as ::core::ffi::c_uint
        | DOM_HTML_NO_DEFAULT_NS) as zend_long;
    if options & !VALID_OPTIONS != 0 as zend_long {
        zend_argument_value_error(
            arg_num,
            b"contains invalid flags (allowed flags: LIBXML_NOERROR, LIBXML_COMPACT, LIBXML_HTML_NOIMPLIED, Dom\\HTML_NO_DEFAULT_NS)\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_HTMLDocument_createEmpty(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut encoding: *const ::core::ffi::c_char = b"UTF-8\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut encoding_len: size_t = strlen(
        b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut encoding,
        &raw mut encoding_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut encoding_data: *const lxb_encoding_data_t = lxb_encoding_data_by_name(
        encoding as *const lxb_char_t,
        encoding_len,
    );
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be a valid document encoding\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut lxml_doc: xmlDocPtr = php_dom_create_html_doc();
    if php_zend_type_core::ptr_is_absent(lxml_doc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    } else {
        (*lxml_doc).encoding = xmlStrdup(encoding as *const xmlChar);
        intern = php_dom_instantiate_object_helper(
            return_value,
            dom_html_document_class_entry,
            lxml_doc as xmlNodePtr,
            ::core::ptr::null_mut::<dom_object>(),
        );
        dom_set_xml_class((*intern).document);
        (*(*intern).document).private_data = php_dom_libxml_private_data_header(
            php_dom_private_data_create(),
        ) as *mut php_libxml_private_data_header;
        return;
    };
}
unsafe extern "C" fn dom_should_register_error_handlers(mut options: zend_long) -> bool {
    if options & XML_PARSE_NOERROR as ::core::ffi::c_int as zend_long != 0 {
        return false_0 != 0;
    }
    return php_zend_type_core::value_is_nonzero(php_libxml_uses_internal_errors() as ::core::ffi::c_int)
        || (executor_globals.error_reporting
            | executor_globals.user_error_handler_error_reporting) & E_WARNING != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_HTMLDocument_createFromString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut lexbor_status: lxb_status_t = 0;
    let mut parser: *mut lxb_html_parser_t = ::core::ptr::null_mut::<
        lxb_html_parser_t,
    >();
    let mut private_data: *mut php_dom_private_data = ::core::ptr::null_mut::<
        php_dom_private_data,
    >();
    let mut lxml_doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut bridge_status: lexbor_libxml2_bridge_status = LEXBOR_LIBXML2_BRIDGE_STATUS_OK;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut current_block: u64;
    let mut source: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut override_encoding: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut source_len: size_t = 0;
    let mut override_encoding_len: size_t = 0;
    let mut options: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|lp!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut source,
        &raw mut source_len,
        &raw mut options,
        &raw mut override_encoding,
        &raw mut override_encoding_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !check_options_validity(2 as uint32_t, options) {
        return;
    }
    let mut application_data: dom_lexbor_libxml2_bridge_application_data = dom_lexbor_libxml2_bridge_application_data {
        input_name: ::core::ptr::null::<::core::ffi::c_char>(),
        current_input_codepoints: ::core::ptr::null::<lxb_codepoint_t>(),
        current_input_characters: ::core::ptr::null::<::core::ffi::c_char>(),
        current_input_length: 0,
        current_total_offset: 0,
        cache_tokenizer: dom_line_column_cache {
            last_line: 0,
            last_column: 0,
            last_offset: 0,
        },
        html_no_implied: false,
    };
    application_data.input_name = b"Entity\0" as *const u8 as *const ::core::ffi::c_char;
    application_data.current_total_offset = 0 as size_t;
    application_data.html_no_implied = options
        & HTML_PARSE_NOIMPLIED as ::core::ffi::c_int as zend_long != 0;
    dom_reset_line_column_cache(&raw mut application_data.cache_tokenizer);
    let mut ctx: lexbor_libxml2_bridge_parse_context = lexbor_libxml2_bridge_parse_context {
        tokenizer_error_reporter: None,
        tree_error_reporter: None,
        observations: lexbor_libxml2_bridge_extracted_observations {
            has_explicit_html_tag: false,
            has_explicit_head_tag: false,
            has_explicit_body_tag: false,
            quirks_mode: PHP_LIBXML_NO_QUIRKS,
        },
        application_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    lexbor_libxml2_bridge_parse_context_init(&raw mut ctx);
    if dom_should_register_error_handlers(options) {
        lexbor_libxml2_bridge_parse_set_error_callbacks(
            &raw mut ctx,
            Some(
                dom_lexbor_libxml2_bridge_tokenizer_error_reporter
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut lxb_html_tokenizer_error_t,
                        size_t,
                    ) -> (),
            ),
            Some(
                dom_lexbor_libxml2_bridge_tree_error_reporter
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut lxb_html_tree_error_t,
                        size_t,
                        size_t,
                        size_t,
                    ) -> (),
            ),
        );
    }
    ctx.application_data = &raw mut application_data as *mut ::core::ffi::c_void;
    let mut tokenizer_error_offset: size_t = 0 as size_t;
    let mut tree_error_offset: size_t = 0 as size_t;
    let mut buf_ref: *const lxb_char_t = source as *const lxb_char_t;
    let mut decoding_encoding_ctx: dom_decoding_encoding_ctx = dom_decoding_encoding_ctx {
        fast_path: false,
        encode: lxb_encoding_encode_t {
            encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
            buffer_out: ::core::ptr::null_mut::<lxb_char_t>(),
            buffer_length: 0,
            buffer_used: 0,
            replace_to: ::core::ptr::null::<lxb_char_t>(),
            replace_len: 0,
            state: 0,
        },
        decode: lxb_encoding_decode_t {
            encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
            buffer_out: ::core::ptr::null_mut::<lxb_codepoint_t>(),
            buffer_length: 0,
            buffer_used: 0,
            replace_to: ::core::ptr::null::<lxb_codepoint_t>(),
            replace_len: 0,
            codepoint: 0,
            second_codepoint: 0,
            prepend: false,
            have_error: false,
            status: 0,
            u: C2RustUnnamed_18 {
                utf_8: lxb_encoding_ctx_utf_8_t {
                    need: 0,
                    lower: 0,
                    upper: 0,
                },
            },
        },
        encode_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        decode_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        encoding_output: [0; 4096],
        codepoints: [0; 4096],
    };
    dom_decoding_encoding_ctx_init(&raw mut decoding_encoding_ctx);
    if php_zend_type_core::ptr_is_present(override_encoding.is_null()) {
        let mut encoding_data: *const lxb_encoding_data_t = lxb_encoding_data_by_name(
            override_encoding as *const lxb_char_t,
            override_encoding_len,
        );
        if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be a valid document encoding\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        dom_setup_parser_encoding_manually(
            buf_ref,
            encoding_data,
            &raw mut decoding_encoding_ctx,
            &raw mut application_data,
        );
    } else {
        dom_setup_parser_encoding_implicitly(
            &raw mut buf_ref,
            &raw mut source_len,
            &raw mut decoding_encoding_ctx,
            &raw mut application_data,
        );
    }
    let mut document: *mut lxb_html_document_t = lxb_html_document_create();
    if !(php_zend_type_core::ptr_is_absent(document.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
        lexbor_status = lxb_html_document_parse_chunk_begin(document);
        if !((lexbor_status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            parser = (*document).dom_document.parser as *mut lxb_html_parser_t;
            loop {
                if !(php_zend_type_core::value_is_positive(source_len)) {
                    current_block = 12997042908615822766;
                    break;
                }
                let mut chunk_size: size_t = source_len;
                let MAX_CHUNK_SIZE: size_t = (::core::mem::size_of::<
                    [lxb_char_t; 4096],
                >() as size_t)
                    .wrapping_div(::core::mem::size_of::<lxb_char_t>() as size_t);
                if chunk_size > MAX_CHUNK_SIZE {
                    chunk_size = MAX_CHUNK_SIZE;
                }
                source_len = source_len.wrapping_sub(chunk_size);
                let mut buf_end: *const lxb_char_t = buf_ref.offset(chunk_size as isize);
                let mut result: bool = dom_parse_decode_encode_step(
                    &raw mut ctx,
                    document,
                    parser,
                    &raw mut buf_ref,
                    buf_end,
                    &raw mut decoding_encoding_ctx,
                    &raw mut tokenizer_error_offset,
                    &raw mut tree_error_offset,
                );
                if !result {
                    current_block = 7554587198663941177;
                    break;
                }
                if php_zend_type_core::ptr_is_present(application_data.current_input_characters.is_null()) {
                    application_data.current_input_characters = application_data
                        .current_input_characters
                        .offset(chunk_size as isize);
                }
            }
            match current_block {
                7554587198663941177 => {}
                _ => {
                    if dom_parse_decode_encode_finish(
                        &raw mut ctx,
                        document,
                        parser,
                        &raw mut decoding_encoding_ctx,
                        &raw mut tokenizer_error_offset,
                        &raw mut tree_error_offset,
                    ) {
                        lexbor_status = lxb_html_document_parse_chunk_end(document);
                        if !(lexbor_status
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
                        {
                            private_data = php_dom_private_data_create();
                            lxml_doc = ::core::ptr::null_mut::<xmlDoc>();
                            bridge_status = lexbor_libxml2_bridge_convert_document(
                                document,
                                &raw mut lxml_doc,
                                options
                                    & XML_PARSE_COMPACT as ::core::ffi::c_int as zend_long != 0,
                                php_zend_type_core::flags_are_clear(options, DOM_HTML_NO_DEFAULT_NS as zend_long),
                                private_data as *mut php_dom_private_data,
                            );
                            lexbor_libxml2_bridge_copy_observations(
                                (*parser).tree,
                                &raw mut ctx.observations,
                            );
                            if (bridge_status as ::core::ffi::c_uint
                                != LEXBOR_LIBXML2_BRIDGE_STATUS_OK as ::core::ffi::c_int
                                    as ::core::ffi::c_uint) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                php_dom_private_data_destroy(private_data);
                                php_libxml_ctx_error(
                                    NULL_0,
                                    b"%s in %s\0" as *const u8 as *const ::core::ffi::c_char,
                                    dom_lexbor_libxml2_bridge_status_code_to_string(
                                        bridge_status,
                                    ),
                                    application_data.input_name,
                                );
                                lxb_html_document_destroy(document);
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                return;
                            }
                            lxb_html_document_destroy(document);
                            dom_post_process_html5_loading(
                                lxml_doc,
                                options,
                                &raw mut ctx.observations,
                            );
                            if php_zend_type_core::ptr_is_present(decoding_encoding_ctx.decode_data.is_null()) {
                                (*lxml_doc).encoding = xmlStrdup(
                                    (*decoding_encoding_ctx.decode_data).name as *const xmlChar,
                                );
                            } else {
                                (*lxml_doc).encoding = xmlStrdup(
                                    b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                                        as *const xmlChar,
                                );
                            }
                            intern = php_dom_instantiate_object_helper(
                                return_value,
                                dom_html_document_class_entry,
                                lxml_doc as xmlNodePtr,
                                ::core::ptr::null_mut::<dom_object>(),
                            );
                            dom_set_xml_class((*intern).document);
                            (*(*intern).document)
                                .set_quirks_mode(
                                    ctx.observations.quirks_mode as php_libxml_quirks_mode,
                                );
                            (*(*intern).document).private_data = php_dom_libxml_private_data_header(
                                private_data,
                            ) as *mut php_libxml_private_data_header;
                            return;
                        }
                    }
                }
            }
        }
    }
    lxb_html_document_destroy(document);
    php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_HTMLDocument_createFromFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut lexbor_status: lxb_status_t = 0;
    let mut tokenizer_error_offset: size_t = 0;
    let mut tree_error_offset: size_t = 0;
    let mut read: ssize_t = 0;
    let mut parser: *mut lxb_html_parser_t = ::core::ptr::null_mut::<
        lxb_html_parser_t,
    >();
    let mut lxml_doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut bridge_status: lexbor_libxml2_bridge_status = LEXBOR_LIBXML2_BRIDGE_STATUS_OK;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut current_block: u64;
    let mut filename: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut override_encoding: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut private_data: *mut php_dom_private_data = ::core::ptr::null_mut::<
        php_dom_private_data,
    >();
    let mut filename_len: size_t = 0;
    let mut override_encoding_len: size_t = 0;
    let mut options: zend_long = 0 as zend_long;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p|lp!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
        &raw mut options,
        &raw mut override_encoding,
        &raw mut override_encoding_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !strstr(filename, b"%00\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        zend_argument_value_error(
            1 as uint32_t,
            b"must not contain percent-encoded NUL bytes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !check_options_validity(2 as uint32_t, options) {
        return;
    }
    let mut application_data: dom_lexbor_libxml2_bridge_application_data = dom_lexbor_libxml2_bridge_application_data {
        input_name: ::core::ptr::null::<::core::ffi::c_char>(),
        current_input_codepoints: ::core::ptr::null::<lxb_codepoint_t>(),
        current_input_characters: ::core::ptr::null::<::core::ffi::c_char>(),
        current_input_length: 0,
        current_total_offset: 0,
        cache_tokenizer: dom_line_column_cache {
            last_line: 0,
            last_column: 0,
            last_offset: 0,
        },
        html_no_implied: false,
    };
    application_data.input_name = filename;
    application_data.current_total_offset = 0 as size_t;
    application_data.html_no_implied = options
        & HTML_PARSE_NOIMPLIED as ::core::ffi::c_int as zend_long != 0;
    dom_reset_line_column_cache(&raw mut application_data.cache_tokenizer);
    let mut ctx: lexbor_libxml2_bridge_parse_context = lexbor_libxml2_bridge_parse_context {
        tokenizer_error_reporter: None,
        tree_error_reporter: None,
        observations: lexbor_libxml2_bridge_extracted_observations {
            has_explicit_html_tag: false,
            has_explicit_head_tag: false,
            has_explicit_body_tag: false,
            quirks_mode: PHP_LIBXML_NO_QUIRKS,
        },
        application_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    lexbor_libxml2_bridge_parse_context_init(&raw mut ctx);
    if dom_should_register_error_handlers(options) {
        lexbor_libxml2_bridge_parse_set_error_callbacks(
            &raw mut ctx,
            Some(
                dom_lexbor_libxml2_bridge_tokenizer_error_reporter
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut lxb_html_tokenizer_error_t,
                        size_t,
                    ) -> (),
            ),
            Some(
                dom_lexbor_libxml2_bridge_tree_error_reporter
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut lxb_html_tree_error_t,
                        size_t,
                        size_t,
                        size_t,
                    ) -> (),
            ),
        );
    }
    ctx.application_data = &raw mut application_data as *mut ::core::ffi::c_void;
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut decoding_encoding_ctx: dom_decoding_encoding_ctx = dom_decoding_encoding_ctx {
        fast_path: false,
        encode: lxb_encoding_encode_t {
            encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
            buffer_out: ::core::ptr::null_mut::<lxb_char_t>(),
            buffer_length: 0,
            buffer_used: 0,
            replace_to: ::core::ptr::null::<lxb_char_t>(),
            replace_len: 0,
            state: 0,
        },
        decode: lxb_encoding_decode_t {
            encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
            buffer_out: ::core::ptr::null_mut::<lxb_codepoint_t>(),
            buffer_length: 0,
            buffer_used: 0,
            replace_to: ::core::ptr::null::<lxb_codepoint_t>(),
            replace_len: 0,
            codepoint: 0,
            second_codepoint: 0,
            prepend: false,
            have_error: false,
            status: 0,
            u: C2RustUnnamed_18 {
                utf_8: lxb_encoding_ctx_utf_8_t {
                    need: 0,
                    lower: 0,
                    upper: 0,
                },
            },
        },
        encode_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        decode_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        encoding_output: [0; 4096],
        codepoints: [0; 4096],
    };
    dom_decoding_encoding_ctx_init(&raw mut decoding_encoding_ctx);
    let mut should_determine_encoding_implicitly: bool = true_0 != 0;
    if php_zend_type_core::ptr_is_present(override_encoding.is_null()) {
        let mut encoding_data: *const lxb_encoding_data_t = lxb_encoding_data_by_name(
            override_encoding as *const lxb_char_t,
            override_encoding_len,
        );
        if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be a valid document encoding\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        should_determine_encoding_implicitly = false_0 != 0;
        dom_setup_parser_encoding_manually(
            &raw mut buf as *mut ::core::ffi::c_char as *const lxb_char_t,
            encoding_data,
            &raw mut decoding_encoding_ctx,
            &raw mut application_data,
        );
    }
    let mut opened_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    stream = _php_stream_open_wrapper_ex(
        filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x8 as ::core::ffi::c_int,
        &raw mut opened_path,
        php_libxml_get_stream_context(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_throw_exception_ex(
                ::core::ptr::null_mut::<zend_class_entry>(),
                0 as zend_long,
                b"Cannot open file '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
        return;
    }
    if should_determine_encoding_implicitly {
        let mut charset: *mut zend_string = php_libxml_sniff_charset_from_stream(stream);
        if php_zend_type_core::ptr_is_present(charset.is_null()) {
            let mut encoding_data_0: *const lxb_encoding_data_t = lxb_encoding_data_by_name(
                &raw mut (*charset).val as *mut ::core::ffi::c_char as *const lxb_char_t,
                (*charset).len,
            );
            if php_zend_type_core::ptr_is_present(encoding_data_0.is_null()) {
                should_determine_encoding_implicitly = false_0 != 0;
                dom_setup_parser_encoding_manually(
                    &raw mut buf as *mut ::core::ffi::c_char as *const lxb_char_t,
                    encoding_data_0,
                    &raw mut decoding_encoding_ctx,
                    &raw mut application_data,
                );
            }
            zend_string_release_ex(charset as *mut zend_string, false_0 != 0);
        }
    }
    let mut document: *mut lxb_html_document_t = lxb_html_document_create();
    if php_zend_type_core::ptr_is_absent(document.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block = 13012216395949575923;
    } else {
        lexbor_status = lxb_html_document_parse_chunk_begin(document);
        if (lexbor_status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            current_block = 13012216395949575923;
        } else {
            tokenizer_error_offset = 0 as size_t;
            tree_error_offset = 0 as size_t;
            read = 0;
            parser = (*document).dom_document.parser as *mut lxb_html_parser_t;
            loop {
                read = _php_stream_read(
                    stream,
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
                );
                if !(php_zend_type_core::value_is_positive(read)) {
                    current_block = 12930649117290160518;
                    break;
                }
                let mut buf_ref: *const lxb_char_t = &raw mut buf
                    as *mut ::core::ffi::c_char as *const lxb_char_t;
                if should_determine_encoding_implicitly {
                    should_determine_encoding_implicitly = false_0 != 0;
                    dom_setup_parser_encoding_implicitly(
                        &raw mut buf_ref,
                        &raw mut read as *mut size_t,
                        &raw mut decoding_encoding_ctx,
                        &raw mut application_data,
                    );
                }
                let mut buf_end: *const lxb_char_t = buf_ref.offset(read as isize);
                let mut result: bool = dom_parse_decode_encode_step(
                    &raw mut ctx,
                    document,
                    parser,
                    &raw mut buf_ref,
                    buf_end,
                    &raw mut decoding_encoding_ctx,
                    &raw mut tokenizer_error_offset,
                    &raw mut tree_error_offset,
                );
                if !result {
                    current_block = 13012216395949575923;
                    break;
                }
            }
            match current_block {
                13012216395949575923 => {}
                _ => {
                    if !dom_parse_decode_encode_finish(
                        &raw mut ctx,
                        document,
                        parser,
                        &raw mut decoding_encoding_ctx,
                        &raw mut tokenizer_error_offset,
                        &raw mut tree_error_offset,
                    ) {
                        current_block = 13012216395949575923;
                    } else {
                        lexbor_status = lxb_html_document_parse_chunk_end(document);
                        if lexbor_status
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            current_block = 13012216395949575923;
                        } else {
                            private_data = php_dom_private_data_create();
                            lxml_doc = ::core::ptr::null_mut::<xmlDoc>();
                            bridge_status = lexbor_libxml2_bridge_convert_document(
                                document,
                                &raw mut lxml_doc,
                                options
                                    & XML_PARSE_COMPACT as ::core::ffi::c_int as zend_long != 0,
                                php_zend_type_core::flags_are_clear(options, DOM_HTML_NO_DEFAULT_NS as zend_long),
                                private_data as *mut php_dom_private_data,
                            );
                            lexbor_libxml2_bridge_copy_observations(
                                (*parser).tree,
                                &raw mut ctx.observations,
                            );
                            if (bridge_status as ::core::ffi::c_uint
                                != LEXBOR_LIBXML2_BRIDGE_STATUS_OK as ::core::ffi::c_int
                                    as ::core::ffi::c_uint) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                php_libxml_ctx_error(
                                    NULL_0,
                                    b"%s in %s\0" as *const u8 as *const ::core::ffi::c_char,
                                    dom_lexbor_libxml2_bridge_status_code_to_string(
                                        bridge_status,
                                    ),
                                    filename,
                                );
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                current_block = 3337198908146842588;
                            } else {
                                lxb_html_document_destroy(document);
                                dom_post_process_html5_loading(
                                    lxml_doc,
                                    options,
                                    &raw mut ctx.observations,
                                );
                                if php_zend_type_core::ptr_is_present(decoding_encoding_ctx.decode_data.is_null()) {
                                    (*lxml_doc).encoding = xmlStrdup(
                                        (*decoding_encoding_ctx.decode_data).name as *const xmlChar,
                                    );
                                } else {
                                    (*lxml_doc).encoding = xmlStrdup(
                                        b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                                            as *const xmlChar,
                                    );
                                }
                                if (*stream).wrapper == &raw mut php_plain_files_wrapper
                                    && php_zend_type_core::ptr_is_present(opened_path.is_null())
                                {
                                    let mut converted: *mut xmlChar = xmlPathToURI(
                                        &raw mut (*opened_path).val as *mut ::core::ffi::c_char
                                            as *const xmlChar,
                                    );
                                    if php_zend_type_core::ptr_is_absent(converted.is_null()) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block = 13012216395949575923;
                                    } else if strncmp(
                                        converted as *const ::core::ffi::c_char,
                                        b"file:/\0" as *const u8 as *const ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                                            as size_t)
                                            .wrapping_sub(1 as size_t),
                                    ) != 0 as ::core::ffi::c_int
                                    {
                                        let mut buffer: *mut xmlChar = xmlStrdup(
                                            b"file://\0" as *const u8 as *const ::core::ffi::c_char
                                                as *const xmlChar,
                                        );
                                        if php_zend_type_core::ptr_is_absent(buffer.is_null()) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            xmlFree
                                                .expect(
                                                    "non-null function pointer",
                                                )(converted as *mut ::core::ffi::c_void);
                                            current_block = 13012216395949575923;
                                        } else {
                                            let mut new_buffer: *mut xmlChar = xmlStrcat(
                                                buffer,
                                                converted,
                                            );
                                            if php_zend_type_core::ptr_is_absent(new_buffer.is_null()) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                xmlFree
                                                    .expect(
                                                        "non-null function pointer",
                                                    )(buffer as *mut ::core::ffi::c_void);
                                                xmlFree
                                                    .expect(
                                                        "non-null function pointer",
                                                    )(converted as *mut ::core::ffi::c_void);
                                                current_block = 13012216395949575923;
                                            } else {
                                                xmlFree
                                                    .expect(
                                                        "non-null function pointer",
                                                    )(converted as *mut ::core::ffi::c_void);
                                                (*lxml_doc).URL = new_buffer;
                                                current_block = 178030534879405462;
                                            }
                                        }
                                    } else {
                                        (*lxml_doc).URL = converted;
                                        current_block = 178030534879405462;
                                    }
                                } else {
                                    (*lxml_doc).URL = xmlStrdup(filename as *const xmlChar);
                                    current_block = 178030534879405462;
                                }
                                match current_block {
                                    13012216395949575923 => {}
                                    _ => {
                                        if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                                            zend_string_release_ex(
                                                opened_path as *mut zend_string,
                                                false_0 != 0,
                                            );
                                        }
                                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                                        stream = ::core::ptr::null_mut::<php_stream>();
                                        intern = php_dom_instantiate_object_helper(
                                            return_value,
                                            dom_html_document_class_entry,
                                            lxml_doc as xmlNodePtr,
                                            ::core::ptr::null_mut::<dom_object>(),
                                        );
                                        dom_set_xml_class((*intern).document);
                                        (*(*intern).document)
                                            .set_quirks_mode(
                                                ctx.observations.quirks_mode as php_libxml_quirks_mode,
                                            );
                                        (*(*intern).document).private_data = php_dom_libxml_private_data_header(
                                            private_data,
                                        ) as *mut php_libxml_private_data_header;
                                        return;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    match current_block {
        13012216395949575923 => {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(private_data.is_null()) {
        php_dom_private_data_destroy(private_data);
    }
    lxb_html_document_destroy(document);
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
        zend_string_release_ex(opened_path as *mut zend_string, false_0 != 0);
    }
}
unsafe extern "C" fn dom_write_output_smart_str(
    mut ctx: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
    mut size: size_t,
) -> zend_result {
    smart_str_appendl(ctx as *mut smart_str, buf, size);
    return SUCCESS;
}
unsafe extern "C" fn dom_write_output_stream(
    mut application_data: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    let mut stream: *mut php_stream = application_data as *mut php_stream;
    if (_php_stream_write(stream, buf, len) < 0 as ssize_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_saveHTML_write_string_len_utf8_output(
    mut application_data: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    let mut output: *mut dom_output_ctx = application_data as *mut dom_output_ctx;
    (*(*output).decode).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    let mut buf_ref: *const lxb_char_t = buf as *const lxb_char_t;
    let mut last_output: *const lxb_char_t = buf_ref;
    let mut buf_end: *const lxb_char_t = buf_ref.offset(len as isize);
    while buf_ref != buf_end {
        let mut buf_ref_backup: *const lxb_char_t = buf_ref;
        let mut codepoint: lxb_codepoint_t = lxb_encoding_decode_utf_8_single(
            (*output).decode,
            &raw mut buf_ref,
            buf_end,
        );
        if (codepoint
            > LXB_ENCODING_MAX_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if ((*output)
                .write_output
                .expect(
                    "non-null function pointer",
                )(
                (*output).output_data,
                last_output as *const ::core::ffi::c_char,
                buf_ref_backup.offset_from(last_output) as ::core::ffi::c_long as size_t,
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            if codepoint
                == LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int as lxb_codepoint_t
            {
                (*(*output).decode).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                    as lxb_status_t;
                return SUCCESS;
            }
            if ((*output)
                .write_output
                .expect(
                    "non-null function pointer",
                )(
                (*output).output_data,
                b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t as *const ::core::ffi::c_char,
                LXB_ENCODING_REPLACEMENT_SIZE as ::core::ffi::c_int as size_t,
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            last_output = buf_ref;
        }
    }
    if buf_ref != last_output {
        if ((*output)
            .write_output
            .expect(
                "non-null function pointer",
            )(
            (*output).output_data,
            last_output as *const ::core::ffi::c_char,
            buf_ref.offset_from(last_output) as ::core::ffi::c_long as size_t,
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_saveHTML_write_string_utf8_output(
    mut application_data: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
) -> zend_result {
    return dom_saveHTML_write_string_len_utf8_output(application_data, buf, strlen(buf));
}
unsafe extern "C" fn dom_saveHTML_write_string_len(
    mut application_data: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    let mut output: *mut dom_output_ctx = application_data as *mut dom_output_ctx;
    let mut decode_status: lxb_status_t = 0;
    let mut encode_status: lxb_status_t = 0;
    let mut buf_ref: *const lxb_char_t = buf as *const lxb_char_t;
    let mut buf_end: *const lxb_char_t = buf_ref.offset(len as isize);
    loop {
        decode_status = lxb_encoding_decode_utf_8(
            (*output).decode,
            &raw mut buf_ref,
            buf_end,
        );
        let mut codepoints_ref: *const lxb_codepoint_t = (*output).codepoints;
        let mut codepoints_end: *const lxb_codepoint_t = codepoints_ref
            .offset(lxb_encoding_decode_buf_used((*output).decode) as isize);
        loop {
            encode_status = (*(*output).encoding_data)
                .encode
                .expect(
                    "non-null function pointer",
                )((*output).encode, &raw mut codepoints_ref, codepoints_end);
            if ((*output)
                .write_output
                .expect(
                    "non-null function pointer",
                )(
                (*output).output_data,
                (*output).encoding_output as *const ::core::ffi::c_char,
                lxb_encoding_encode_buf_used((*output).encode),
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            lxb_encoding_encode_buf_used_set((*output).encode, 0 as size_t);
            if !(encode_status
                == LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t)
            {
                break;
            }
        }
        lxb_encoding_decode_buf_used_set((*output).decode, 0 as size_t);
        if !(decode_status
            == LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t)
        {
            break;
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_saveHTML_write_string(
    mut application_data: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
) -> zend_result {
    return dom_saveHTML_write_string_len(application_data, buf, strlen(buf));
}
unsafe extern "C" fn dom_common_save(
    mut output_ctx: *mut dom_output_ctx,
    mut intern: *mut dom_object,
    mut docp: *const xmlDoc,
    mut node: *const xmlNode,
) -> zend_result {
    let mut decoding_data: *const lxb_encoding_data_t = lxb_encoding_data(
        LXB_ENCODING_UTF_8,
    );
    let mut encoding_data: *const lxb_encoding_data_t = lxb_encoding_data_by_name(
        (*docp).encoding as *const lxb_char_t,
        strlen((*docp).encoding as *const ::core::ffi::c_char),
    );
    let mut encode: lxb_encoding_encode_t = lxb_encoding_encode_t {
        encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        buffer_out: ::core::ptr::null_mut::<lxb_char_t>(),
        buffer_length: 0,
        buffer_used: 0,
        replace_to: ::core::ptr::null::<lxb_char_t>(),
        replace_len: 0,
        state: 0,
    };
    let mut decode: lxb_encoding_decode_t = lxb_encoding_decode_t {
        encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        buffer_out: ::core::ptr::null_mut::<lxb_codepoint_t>(),
        buffer_length: 0,
        buffer_used: 0,
        replace_to: ::core::ptr::null::<lxb_codepoint_t>(),
        replace_len: 0,
        codepoint: 0,
        second_codepoint: 0,
        prepend: false,
        have_error: false,
        status: 0,
        u: C2RustUnnamed_18 {
            utf_8: lxb_encoding_ctx_utf_8_t {
                need: 0,
                lower: 0,
                upper: 0,
            },
        },
    };
    let mut encoding_output: [lxb_char_t; 4096] = [0; 4096];
    let mut codepoints: [lxb_codepoint_t; 4096] = [0; 4096];
    lxb_encoding_encode_init(
        &raw mut encode,
        encoding_data,
        &raw mut encoding_output as *mut lxb_char_t,
        (::core::mem::size_of::<[lxb_char_t; 4096]>() as size_t)
            .wrapping_div(::core::mem::size_of::<lxb_char_t>() as size_t),
    );
    lxb_encoding_decode_init(
        &raw mut decode,
        decoding_data,
        &raw mut codepoints as *mut lxb_codepoint_t,
        (::core::mem::size_of::<[lxb_codepoint_t; 4096]>() as size_t)
            .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
    );
    if (*encoding_data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_UTF_8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_encoding_encode_replace_set(
            &raw mut encode,
            LXB_ENCODING_REPLACEMENT_BYTES,
            LXB_ENCODING_REPLACEMENT_SIZE as ::core::ffi::c_int as size_t,
        );
    } else {
        lxb_encoding_encode_replace_set(
            &raw mut encode,
            b"?\0" as *const u8 as *const ::core::ffi::c_char as *const lxb_char_t,
            1 as size_t,
        );
    }
    let fresh1: lxb_codepoint_t = LXB_ENCODING_REPLACEMENT_CODEPOINT
        as ::core::ffi::c_int as lxb_codepoint_t;
    lxb_encoding_decode_replace_set(
        &raw mut decode,
        &raw const fresh1,
        LXB_ENCODING_REPLACEMENT_BUFFER_LEN as size_t,
    );
    (*output_ctx).encoding_data = encoding_data;
    (*output_ctx).decoding_data = decoding_data;
    (*output_ctx).encode = &raw mut encode;
    (*output_ctx).decode = &raw mut decode;
    (*output_ctx).codepoints = &raw mut codepoints as *mut lxb_codepoint_t;
    (*output_ctx).encoding_output = &raw mut encoding_output as *mut lxb_char_t;
    let mut ctx: dom_html5_serialize_context = dom_html5_serialize_context {
        write_string: None,
        write_string_len: None,
        application_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        private_data: ::core::ptr::null_mut::<php_dom_private_data>(),
    };
    if (*encoding_data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_UTF_8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ctx.write_string_len = Some(
            dom_saveHTML_write_string_len_utf8_output
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
            >;
        ctx.write_string = Some(
            dom_saveHTML_write_string_utf8_output
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
            >;
    } else {
        ctx.write_string_len = Some(
            dom_saveHTML_write_string_len
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
            >;
        ctx.write_string = Some(
            dom_saveHTML_write_string
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
            >;
    }
    ctx.application_data = output_ctx as *mut ::core::ffi::c_void;
    ctx.private_data = php_dom_get_private_data(intern) as *mut php_dom_private_data;
    if (dom_html5_serialize_outer(&raw mut ctx, node) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return FAILURE;
    }
    lxb_encoding_decode_finish(&raw mut decode);
    if lxb_encoding_decode_buf_used(&raw mut decode) != 0 {
        let mut codepoints_ref: *const lxb_codepoint_t = &raw mut codepoints
            as *mut lxb_codepoint_t as *const lxb_codepoint_t;
        (*encoding_data)
            .encode
            .expect(
                "non-null function pointer",
            )(
            &raw mut encode,
            &raw mut codepoints_ref,
            codepoints_ref.offset(lxb_encoding_decode_buf_used(&raw mut decode) as isize),
        );
        if ((*output_ctx)
            .write_output
            .expect(
                "non-null function pointer",
            )(
            (*output_ctx).output_data,
            &raw mut encoding_output as *mut lxb_char_t as *const ::core::ffi::c_char,
            lxb_encoding_encode_buf_used(&raw mut encode),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    lxb_encoding_encode_finish(&raw mut encode);
    if lxb_encoding_encode_buf_used(&raw mut encode) != 0 {
        if ((*output_ctx)
            .write_output
            .expect(
                "non-null function pointer",
            )(
            (*output_ctx).output_data,
            &raw mut encoding_output as *mut lxb_char_t as *const ::core::ffi::c_char,
            lxb_encoding_encode_buf_used(&raw mut encode),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_HTMLDocument_saveHtmlFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut file_len: size_t = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file,
        &raw mut file_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(file_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    let mut stream: *mut php_stream = _php_stream_open_wrapper_ex(
        file,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        php_libxml_get_stream_context(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut output_ctx: dom_output_ctx = dom_output_ctx {
        encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        decoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        encode: ::core::ptr::null_mut::<lxb_encoding_encode_t>(),
        decode: ::core::ptr::null_mut::<lxb_encoding_decode_t>(),
        codepoints: ::core::ptr::null_mut::<lxb_codepoint_t>(),
        encoding_output: ::core::ptr::null_mut::<lxb_char_t>(),
        output_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        write_output: None,
    };
    output_ctx.output_data = stream as *mut ::core::ffi::c_void;
    output_ctx.write_output = Some(
        dom_write_output_stream
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                size_t,
            ) -> zend_result,
    ) as dom_write_output;
    if (dom_common_save(&raw mut output_ctx, intern, docp, docp as *const xmlNode)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut bytes: zend_long = _php_stream_tell(stream) as zend_long;
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = bytes;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_HTMLDocument_saveHtml(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *const xmlDoc = ::core::ptr::null::<xmlDoc>();
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nodeobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|O!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut nodep,
        dom_modern_node_class_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *const xmlDoc;
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        nodeobj = php_dom_obj_from_obj((*nodep).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*nodeobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*nodeobj).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        node = (*((*nodeobj).ptr as *mut php_libxml_node_ptr)).node as *const xmlNode;
        if (*node).doc != docp as *mut _xmlDoc {
            php_dom_throw_error(WRONG_DOCUMENT_ERR, true_0 != 0);
            return;
        }
    } else {
        node = docp as *const xmlNode;
    }
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut output_ctx: dom_output_ctx = dom_output_ctx {
        encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        decoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        encode: ::core::ptr::null_mut::<lxb_encoding_encode_t>(),
        decode: ::core::ptr::null_mut::<lxb_encoding_decode_t>(),
        codepoints: ::core::ptr::null_mut::<lxb_codepoint_t>(),
        encoding_output: ::core::ptr::null_mut::<lxb_char_t>(),
        output_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        write_output: None,
    };
    output_ctx.output_data = &raw mut buf as *mut ::core::ffi::c_void;
    output_ctx.write_output = Some(
        dom_write_output_smart_str
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                size_t,
            ) -> zend_result,
    ) as dom_write_output;
    let mut result: zend_result = dom_common_save(
        &raw mut output_ctx,
        intern,
        docp,
        node,
    );
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = smart_str_extract(&raw mut buf);
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_document_encoding_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut str: *mut zend_string = (*newval).value.str_0 as *mut zend_string;
    let mut encoding_data: *const lxb_encoding_data_t = lxb_encoding_data_by_name(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *const lxb_char_t,
        (*str).len,
    );
    if php_zend_type_core::ptr_is_present(encoding_data.is_null()) {
        xmlFree
            .expect(
                "non-null function pointer",
            )((*docp).encoding as *mut xmlChar as *mut ::core::ffi::c_void);
        (*docp).encoding = xmlStrdup((*encoding_data).name as *const xmlChar);
    } else {
        zend_value_error(
            b"Invalid document encoding\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_html_document_element_read_raw(
    mut docp: *const xmlDoc,
    mut accept: Option<unsafe extern "C" fn(*const xmlChar) -> bool>,
) -> xmlNodePtr {
    let mut root: *const xmlNode = xmlDocGetRootElement(docp) as *const xmlNode;
    if php_zend_type_core::ptr_is_absent(root.is_null())
        || !(php_dom_ns_is_fast(root, php_dom_ns_is_html_magic_token)
            as ::core::ffi::c_int != 0
            && xmlStrEqual(
                (*root).name,
                b"html\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ) != 0)
    {
        return ::core::ptr::null_mut::<xmlNode>();
    }
    let mut cur: xmlNodePtr = (*root).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(cur.is_null()) {
        if (*cur).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_dom_ns_is_fast(cur as *const xmlNode, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
            && accept.expect("non-null function pointer")((*cur).name)
                as ::core::ffi::c_int != 0
        {
            return cur;
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_document_element_read_helper(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
    mut accept: Option<unsafe extern "C" fn(*const xmlChar) -> bool>,
) -> zend_result {
    let mut docp: *const xmlDoc = dom_object_get_node(obj) as *const xmlDoc;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut element: *const xmlNode = dom_html_document_element_read_raw(
        docp as *const xmlDoc,
        accept,
    ) as *const xmlNode;
    php_dom_create_nullable_object(element as xmlNodePtr, retval, obj);
    return SUCCESS;
}
unsafe extern "C" fn dom_accept_body_name(mut name: *const xmlChar) -> bool {
    return xmlStrEqual(
        name,
        b"body\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
    ) != 0
        || xmlStrEqual(
            name,
            b"frameset\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ) != 0;
}
unsafe extern "C" fn dom_accept_head_name(mut name: *const xmlChar) -> bool {
    return xmlStrEqual(
        name,
        b"head\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
    ) != 0;
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_document_body_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    return dom_html_document_element_read_helper(
        obj,
        retval,
        Some(dom_accept_body_name as unsafe extern "C" fn(*const xmlChar) -> bool),
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_document_head_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    return dom_html_document_element_read_helper(
        obj,
        retval,
        Some(dom_accept_head_name as unsafe extern "C" fn(*const xmlChar) -> bool),
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_document_body_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    if zval_get_type(newval) as ::core::ffi::c_int != IS_NULL {
        let mut newval_intern: *mut dom_object = php_dom_obj_from_obj(
            (*newval).value.obj as *mut zend_object,
        );
        if php_zend_type_core::ptr_is_present((*newval_intern).ptr.is_null()) {
            let mut newval_node: xmlNodePtr = (*((*newval_intern).ptr
                as *mut php_libxml_node_ptr))
                .node;
            if dom_accept_body_name((*newval_node).name) {
                let mut current_body_element: *const xmlNode = dom_html_document_element_read_raw(
                    docp as *const xmlDoc,
                    Some(
                        dom_accept_body_name
                            as unsafe extern "C" fn(*const xmlChar) -> bool,
                    ),
                ) as *const xmlNode;
                if current_body_element == newval_node as *const xmlNode {
                    return SUCCESS;
                }
                if php_zend_type_core::ptr_is_present(current_body_element.is_null()) {
                    php_dom_adopt_node(newval_node, obj, docp as xmlDocPtr);
                    let mut old: xmlNodePtr = xmlReplaceNode(
                        current_body_element as xmlNodePtr,
                        newval_node,
                    );
                    if php_zend_type_core::ptr_is_present(old.is_null()) && php_zend_type_core::ptr_is_absent((*old)._private.is_null()) {
                        php_libxml_node_free_resource(old);
                    }
                    return SUCCESS;
                }
                let mut root: xmlNodePtr = xmlDocGetRootElement(docp as *const xmlDoc);
                if php_zend_type_core::ptr_is_absent(root.is_null()) {
                    php_dom_throw_error_with_message(
                        HIERARCHY_REQUEST_ERR,
                        b"A body can only be set if there is a document element\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        true_0 != 0,
                    );
                    return FAILURE;
                }
                php_dom_adopt_node(newval_node, obj, docp as xmlDocPtr);
                xmlAddChild(root, newval_node);
                return SUCCESS;
            }
        }
    }
    php_dom_throw_error_with_message(
        HIERARCHY_REQUEST_ERR,
        b"The new body must either be a body or a frameset tag\0" as *const u8
            as *const ::core::ffi::c_char,
        true_0 != 0,
    );
    return FAILURE;
}
unsafe extern "C" fn dom_get_child_text_content(
    mut node: *const xmlNode,
) -> *mut zend_string {
    let mut content: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut text: *const xmlNode = (*node).children;
    while php_zend_type_core::ptr_is_present(text.is_null()) {
        if ((*text).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*text).type_0 as ::core::ffi::c_uint
                == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
            && php_zend_type_core::ptr_is_present((*text).content.is_null())
        {
            smart_str_appends(
                &raw mut content,
                (*text).content as *const ::core::ffi::c_char,
            );
        }
        text = (*text).next;
    }
    return smart_str_extract(&raw mut content);
}
unsafe extern "C" fn dom_get_title_element(mut doc: *const xmlDoc) -> xmlNodePtr {
    let mut node: xmlNodePtr = (*doc).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_dom_ns_is_fast(node as *const xmlNode, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
                && xmlStrEqual(
                    (*node).name,
                    b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                ) != 0
            {
                break;
            }
        }
        node = php_dom_next_in_tree_order(
            node as *const xmlNode,
            ::core::ptr::null::<xmlNode>(),
        );
    }
    return node;
}
unsafe extern "C" fn dom_get_svg_title_element(mut svg: xmlNodePtr) -> xmlNodePtr {
    let mut cur: xmlNodePtr = (*svg).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(cur.is_null()) {
        if (*cur).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_dom_ns_is_fast(cur as *const xmlNode, php_dom_ns_is_svg_magic_token)
                as ::core::ffi::c_int != 0
            && xmlStrEqual(
                (*cur).name,
                b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            break;
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return cur;
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_document_title_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut docp: *const xmlDoc = dom_object_get_node(obj) as *const xmlDoc;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut root: xmlNodePtr = xmlDocGetRootElement(docp as *const xmlDoc);
    if php_zend_type_core::ptr_is_absent(root.is_null()) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return SUCCESS;
    }
    let mut value: *mut zend_string = zend_empty_string as *mut zend_string;
    if php_dom_ns_is_fast(root as *const xmlNode, php_dom_ns_is_svg_magic_token)
        as ::core::ffi::c_int != 0
        && xmlStrEqual(
            (*root).name,
            b"svg\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        let mut title: *const xmlNode = dom_get_svg_title_element(root)
            as *const xmlNode;
        if php_zend_type_core::ptr_is_present(title.is_null()) {
            value = dom_get_child_text_content(title);
        }
    } else {
        let mut title_0: *const xmlNode = dom_get_title_element(docp as *const xmlDoc)
            as *const xmlNode;
        if php_zend_type_core::ptr_is_present(title_0.is_null()) {
            value = dom_get_child_text_content(title_0);
        }
    }
    value = dom_strip_and_collapse_ascii_whitespace(value);
    let mut __z_0: *mut zval = retval;
    let mut __s_0: *mut zend_string = value;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn dom_string_replace_all(
    mut docp: xmlDocPtr,
    mut element: xmlNodePtr,
    mut zv: *mut zval,
) {
    dom_remove_all_children(element);
    let mut text: *mut xmlNode = xmlNewDocText(
        docp as *const xmlDoc,
        &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char as *mut xmlChar,
    ) as *mut xmlNode;
    xmlAddChild(element, text as xmlNodePtr);
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_document_title_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut root: xmlNodePtr = xmlDocGetRootElement(docp as *const xmlDoc);
    if php_zend_type_core::ptr_is_absent(root.is_null()) {
        return SUCCESS;
    }
    if php_dom_ns_is_fast(root as *const xmlNode, php_dom_ns_is_svg_magic_token)
        as ::core::ffi::c_int != 0
        && xmlStrEqual(
            (*root).name,
            b"svg\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        let mut element: xmlNodePtr = dom_get_svg_title_element(root);
        if php_zend_type_core::ptr_is_absent(element.is_null()) {
            let mut ns: xmlNsPtr = (*root).ns as xmlNsPtr;
            if php_zend_type_core::ptr_is_present((*ns).prefix.is_null()) {
                let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(
                    obj,
                ) as *mut php_dom_libxml_ns_mapper;
                let mut href: *mut zend_string = zend_string_init(
                    b"http://www.w3.org/2000/svg\0" as *const u8
                        as *const ::core::ffi::c_char,
                    strlen(
                        b"http://www.w3.org/2000/svg\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                ns = php_dom_libxml_ns_mapper_get_ns(
                    ns_mapper as *mut php_dom_libxml_ns_mapper,
                    zend_empty_string as *mut zend_string,
                    href,
                );
                zend_string_release_ex(href as *mut zend_string, false_0 != 0);
            }
            element = xmlNewDocNode(
                docp as xmlDocPtr,
                ns,
                b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
            if php_zend_type_core::ptr_is_absent(element.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
                return FAILURE;
            }
            if php_zend_type_core::ptr_is_absent((*root).children.is_null()) {
                (*root).last = element as *mut _xmlNode;
            } else {
                (*element).next = (*root).children;
                (*(*root).children).prev = element as *mut _xmlNode;
            }
            (*root).children = element as *mut _xmlNode;
            (*element).parent = root as *mut _xmlNode;
        }
        dom_string_replace_all(docp as xmlDocPtr, element, newval);
    } else if php_dom_ns_is_fast(
        root as *const xmlNode,
        php_dom_ns_is_html_magic_token,
    ) {
        let mut title: xmlNodePtr = dom_get_title_element(docp as *const xmlDoc);
        let mut head: xmlNodePtr = dom_html_document_element_read_raw(
            docp as *const xmlDoc,
            Some(dom_accept_head_name as unsafe extern "C" fn(*const xmlChar) -> bool),
        );
        if php_zend_type_core::ptr_is_absent(title.is_null()) && php_zend_type_core::ptr_is_absent(head.is_null()) {
            return SUCCESS;
        }
        let mut element_0: xmlNodePtr = title;
        if php_zend_type_core::ptr_is_absent(element_0.is_null()) {
            let mut ns_mapper_0: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(
                obj,
            ) as *mut php_dom_libxml_ns_mapper;
            element_0 = xmlNewDocNode(
                docp as xmlDocPtr,
                php_dom_libxml_ns_mapper_ensure_html_ns(
                    ns_mapper_0 as *mut php_dom_libxml_ns_mapper,
                ),
                b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
            if php_zend_type_core::ptr_is_absent(element_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
                return FAILURE;
            }
            xmlAddChild(head, element_0);
        }
        dom_string_replace_all(docp as xmlDocPtr, element_0, newval);
    }
    return SUCCESS;
}
pub const LXB_ENCODING_REPLACEMENT_BYTES: *mut lxb_char_t = b"\xEF\xBF\xBD\0"
    as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
pub const LXB_ENCODING_REPLACEMENT_BUFFER_LEN: ::core::ffi::c_int = 1
    as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_encoding_encode_init(
    mut encode: *mut lxb_encoding_encode_t,
    mut encoding_data: *const lxb_encoding_data_t,
    mut buffer_out: *mut lxb_char_t,
    mut buffer_length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    memset(
        encode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_encoding_encode_t>() as size_t,
    );
    (*encode).buffer_out = buffer_out;
    (*encode).buffer_length = buffer_length;
    (*encode).encoding_data = encoding_data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_finish(
    mut encode: *mut lxb_encoding_encode_t,
) -> lxb_status_t {
    if (*(*encode).encoding_data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_ISO_2022_JP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_encoding_encode_iso_2022_jp_eof(encode);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_buf_used_set(
    mut encode: *mut lxb_encoding_encode_t,
    mut buffer_used: size_t,
) {
    (*encode).buffer_used = buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_buf_used(
    mut encode: *mut lxb_encoding_encode_t,
) -> size_t {
    return (*encode).buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_replace_set(
    mut encode: *mut lxb_encoding_encode_t,
    mut replace: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*encode).buffer_out.is_null()) || (*encode).buffer_length < length {
        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
    }
    (*encode).replace_to = replace;
    (*encode).replace_len = length;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf_add_to(
    mut decode: *mut lxb_encoding_decode_t,
    mut data: *const lxb_codepoint_t,
    mut length: size_t,
) -> lxb_status_t {
    if (*decode).buffer_used.wrapping_add(length) > (*decode).buffer_length {
        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
    }
    memcpy(
        (*decode).buffer_out.offset((*decode).buffer_used as isize)
            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_codepoint_t>() as size_t).wrapping_mul(length),
    );
    (*decode).buffer_used = (*decode).buffer_used.wrapping_add(length);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_init(
    mut decode: *mut lxb_encoding_decode_t,
    mut encoding_data: *const lxb_encoding_data_t,
    mut buffer_out: *mut lxb_codepoint_t,
    mut buffer_length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    memset(
        decode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_encoding_decode_t>() as size_t,
    );
    (*decode).buffer_out = buffer_out;
    (*decode).buffer_length = buffer_length;
    (*decode).encoding_data = encoding_data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_finish(
    mut decode: *mut lxb_encoding_decode_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if (*decode).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if (*(*decode).encoding_data).encoding as ::core::ffi::c_uint
            == LXB_ENCODING_ISO_2022_JP as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*decode).u.iso_2022_jp.state
                == LXB_ENCODING_DECODE_2022_JP_ASCII as ::core::ffi::c_int
                    as ::core::ffi::c_uint
        {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        if php_zend_type_core::ptr_is_absent((*decode).replace_to.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        status = lxb_encoding_decode_buf_add_to(
            decode,
            (*decode).replace_to,
            (*decode).replace_len,
        );
        if status == LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf_used_set(
    mut decode: *mut lxb_encoding_decode_t,
    mut buffer_used: size_t,
) {
    (*decode).buffer_used = buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf_used(
    mut decode: *mut lxb_encoding_decode_t,
) -> size_t {
    return (*decode).buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_replace_set(
    mut decode: *mut lxb_encoding_decode_t,
    mut replace: *const lxb_codepoint_t,
    mut length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*decode).buffer_out.is_null()) || (*decode).buffer_length < length {
        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
    }
    (*decode).replace_to = replace;
    (*decode).replace_len = length;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
pub const LEXBOR_SWAR_ONES: size_t = (!(0 as ::core::ffi::c_int as size_t))
    .wrapping_div(0xff as size_t);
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
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
