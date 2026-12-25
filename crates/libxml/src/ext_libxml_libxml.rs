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
#[repr(C)]
pub struct _xmlBuf {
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
#[repr(C)]
pub struct _xmlHashTable {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlStartTag {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlAutomataState {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlAutomata {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlValidState {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlSaveCtxt {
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_get_callable_name(callable: *mut zval) -> *mut zend_string;
    fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        property: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_property_info;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_assoc_null_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_property_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        l: zend_long,
    );
    fn add_property_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_property_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_get_callable_zval_from_fcc(
        fcc: *const zend_fcall_info_cache,
        callable: *mut zval,
    );
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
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
    fn zend_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_destroy(l: *mut zend_llist);
    fn zend_llist_clean(l: *mut zend_llist);
    fn zend_llist_count(l: *mut zend_llist) -> size_t;
    fn zend_llist_get_first_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_last_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_next_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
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
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn _try_convert_to_string(op: *mut zval) -> bool;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn get_active_function_or_method_name() -> *mut zend_string;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_fetch_resource_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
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
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_le_stream_context() -> ::core::ffi::c_int;
    fn php_stream_context_alloc() -> *mut php_stream_context;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn php_stream_locate_url_wrapper(
        path: *const ::core::ffi::c_char,
        path_for_open: *mut *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> *mut php_stream_wrapper;
    static mut sapi_module: sapi_module_struct;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut core_globals: _php_core_globals;
    static mut file_globals: php_file_globals;
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrncmp(
        str1: *const xmlChar,
        str2: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlFreeDtd(cur: xmlDtdPtr);
    fn xmlFreeNs(cur: xmlNsPtr);
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlFreeProp(cur: xmlAttrPtr);
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlFreeNodeList(cur: xmlNodePtr);
    fn xmlFreeNode(cur: xmlNodePtr);
    fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar;
    fn xmlReconciliateNs(doc: xmlDocPtr, tree: xmlNodePtr) -> ::core::ffi::c_int;
    fn xmlNodeDumpOutput(
        buf: xmlOutputBufferPtr,
        doc: xmlDocPtr,
        cur: xmlNodePtr,
        level: ::core::ffi::c_int,
        format: ::core::ffi::c_int,
        encoding: *const ::core::ffi::c_char,
    );
    fn xmlSaveFormatFileEnc(
        filename: *const ::core::ffi::c_char,
        cur: xmlDocPtr,
        encoding: *const ::core::ffi::c_char,
        format: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlAllocParserInputBuffer(enc: xmlCharEncoding) -> xmlParserInputBufferPtr;
    fn xmlParserInputBufferCreateIO(
        ioread: xmlInputReadCallback,
        ioclose: xmlInputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        enc: xmlCharEncoding,
    ) -> xmlParserInputBufferPtr;
    fn xmlFreeParserInputBuffer(in_0: xmlParserInputBufferPtr);
    fn xmlOutputBufferCreateFilename(
        URI: *const ::core::ffi::c_char,
        encoder: xmlCharEncodingHandlerPtr,
        compression: ::core::ffi::c_int,
    ) -> xmlOutputBufferPtr;
    fn xmlOutputBufferCreateIO(
        iowrite: xmlOutputWriteCallback,
        ioclose: xmlOutputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        encoder: xmlCharEncodingHandlerPtr,
    ) -> xmlOutputBufferPtr;
    fn xmlOutputBufferFlush(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlOutputBufferClose(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlParseCharEncoding(name: *const ::core::ffi::c_char) -> xmlCharEncoding;
    fn xmlCharEncCloseFunc(handler: *mut xmlCharEncodingHandler) -> ::core::ffi::c_int;
    fn xmlInitParser();
    fn xmlNewIOInputStream(
        ctxt: xmlParserCtxtPtr,
        input: xmlParserInputBufferPtr,
        enc: xmlCharEncoding,
    ) -> xmlParserInputPtr;
    fn xmlSetExternalEntityLoader(f: xmlExternalEntityLoader);
    fn xmlGetExternalEntityLoader() -> xmlExternalEntityLoader;
    fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> ::core::ffi::c_int;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    fn xmlSetGenericErrorFunc(
        ctx: *mut ::core::ffi::c_void,
        handler: xmlGenericErrorFunc,
    );
    fn xmlSetStructuredErrorFunc(
        ctx: *mut ::core::ffi::c_void,
        handler: xmlStructuredErrorFunc,
    );
    fn xmlGetLastError() -> xmlErrorPtr;
    fn xmlResetLastError();
    fn xmlResetError(err: xmlErrorPtr);
    fn xmlCopyError(from: xmlErrorPtr, to: xmlErrorPtr) -> ::core::ffi::c_int;
    fn xmlRemoveID(doc: xmlDocPtr, attr: xmlAttrPtr) -> ::core::ffi::c_int;
    fn xmlHashRemoveEntry(
        table: xmlHashTablePtr,
        name: *const xmlChar,
        f: xmlHashDeallocator,
    ) -> ::core::ffi::c_int;
    fn xmlHashLookup(
        table: xmlHashTablePtr,
        name: *const xmlChar,
    ) -> *mut ::core::ffi::c_void;
    fn xmlHashScan(
        table: xmlHashTablePtr,
        f: xmlHashScanner,
        data: *mut ::core::ffi::c_void,
    );
    fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
    fn xmlParserInputBufferCreateFilenameDefault(
        func: xmlParserInputBufferCreateFilenameFunc,
    ) -> xmlParserInputBufferCreateFilenameFunc;
    fn xmlOutputBufferCreateFilenameDefault(
        func: xmlOutputBufferCreateFilenameFunc,
    ) -> xmlOutputBufferCreateFilenameFunc;
    static mut xmlMalloc: xmlMallocFunc;
    static mut xmlFree: xmlFreeFunc;
    fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
    fn __xmlStructuredError() -> *mut xmlStructuredErrorFunc;
    fn __xmlParserVersion() -> *mut *const ::core::ffi::c_char;
    fn xmlParseURI(str: *const ::core::ffi::c_char) -> xmlURIPtr;
    fn xmlURIUnescapeString(
        str: *const ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        target: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn xmlFreeURI(uri: xmlURIPtr);
    fn xmlNewInputFromFile(
        ctxt: xmlParserCtxtPtr,
        filename: *const ::core::ffi::c_char,
    ) -> xmlParserInputPtr;
    fn xmlSaveToIO(
        iowrite: xmlOutputWriteCallback,
        ioclose: xmlOutputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        encoding: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> xmlSaveCtxtPtr;
    fn xmlSaveDoc(ctxt: xmlSaveCtxtPtr, doc: xmlDocPtr) -> ::core::ffi::c_long;
    fn xmlSaveClose(ctxt: xmlSaveCtxtPtr) -> ::core::ffi::c_int;
    fn xmlRelaxNGCleanupTypes();
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_libxml_sniff_charset_from_stream(s: *const php_stream) -> *mut zend_string;
    fn php_libxml_register_image_svg_handler();
    fn php_libxml_unregister_image_svg_handler() -> zend_result;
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
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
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
pub type zend_llist_position = *mut zend_llist_element;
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
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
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
// Hand-written bitfield accessors (round 491; storage field
// corrected round 499 — was c2rust_padding, dom exposed it): c2rust-bitfields derive dropped, layout mirrors C.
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
    pub startup: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub shutdown: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> (),
    >,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<
        unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
    >,
    pub send_header: Option<
        unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> (),
    >,
    pub read_post: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> (),
    >,
    pub get_request_time: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result,
    >,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut zval,
        ) -> (),
    >,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: uint32_t,
    pub lineno: uint32_t,
    pub offset: uint32_t,
    pub argc: uint32_t,
    pub args: [zend_attribute_arg; 1],
}
pub type zend_attribute = _zend_attribute;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserInputBuffer {
    pub context: *mut ::core::ffi::c_void,
    pub readcallback: xmlInputReadCallback,
    pub closecallback: xmlInputCloseCallback,
    pub encoder: xmlCharEncodingHandlerPtr,
    pub buffer: xmlBufPtr,
    pub raw: xmlBufPtr,
    pub compressed: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
    pub rawconsumed: ::core::ffi::c_ulong,
}
pub type xmlBufPtr = *mut xmlBuf;
pub type xmlBuf = _xmlBuf;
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
pub type xmlInputCloseCallback = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type xmlInputReadCallback = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlParserInputBuffer = _xmlParserInputBuffer;
pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlOutputBuffer {
    pub context: *mut ::core::ffi::c_void,
    pub writecallback: xmlOutputWriteCallback,
    pub closecallback: xmlOutputCloseCallback,
    pub encoder: xmlCharEncodingHandlerPtr,
    pub buffer: xmlBufPtr,
    pub conv: xmlBufPtr,
    pub written: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
}
pub type xmlOutputCloseCallback = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type xmlOutputWriteCallback = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlOutputBuffer = _xmlOutputBuffer;
pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserInput {
    pub buf: xmlParserInputBufferPtr,
    pub filename: *const ::core::ffi::c_char,
    pub directory: *const ::core::ffi::c_char,
    pub base: *const xmlChar,
    pub cur: *const xmlChar,
    pub end: *const xmlChar,
    pub length: ::core::ffi::c_int,
    pub line: ::core::ffi::c_int,
    pub col: ::core::ffi::c_int,
    pub consumed: ::core::ffi::c_ulong,
    pub free: xmlParserInputDeallocate,
    pub encoding: *const xmlChar,
    pub version: *const xmlChar,
    pub standalone: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
    pub parentConsumed: ::core::ffi::c_ulong,
    pub entity: xmlEntityPtr,
}
pub type xmlEntityPtr = *mut xmlEntity;
pub type xmlEntity = _xmlEntity;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlEntity {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDtd,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub orig: *mut xmlChar,
    pub content: *mut xmlChar,
    pub length: ::core::ffi::c_int,
    pub etype: xmlEntityType,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub nexte: *mut _xmlEntity,
    pub URI: *const xmlChar,
    pub owner: ::core::ffi::c_int,
    pub checked: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
    pub expandedSize: ::core::ffi::c_ulong,
}
pub type xmlEntityType = ::core::ffi::c_uint;
pub const XML_INTERNAL_PREDEFINED_ENTITY: xmlEntityType = 6;
pub const XML_EXTERNAL_PARAMETER_ENTITY: xmlEntityType = 5;
pub const XML_INTERNAL_PARAMETER_ENTITY: xmlEntityType = 4;
pub const XML_EXTERNAL_GENERAL_UNPARSED_ENTITY: xmlEntityType = 3;
pub const XML_EXTERNAL_GENERAL_PARSED_ENTITY: xmlEntityType = 2;
pub const XML_INTERNAL_GENERAL_ENTITY: xmlEntityType = 1;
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
pub type xmlParserInputDeallocate = Option<unsafe extern "C" fn(*mut xmlChar) -> ()>;
pub type xmlParserInput = _xmlParserInput;
pub type xmlParserInputPtr = *mut xmlParserInput;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserCtxt {
    pub sax: *mut _xmlSAXHandler,
    pub userData: *mut ::core::ffi::c_void,
    pub myDoc: xmlDocPtr,
    pub wellFormed: ::core::ffi::c_int,
    pub replaceEntities: ::core::ffi::c_int,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub standalone: ::core::ffi::c_int,
    pub html: ::core::ffi::c_int,
    pub input: xmlParserInputPtr,
    pub inputNr: ::core::ffi::c_int,
    pub inputMax: ::core::ffi::c_int,
    pub inputTab: *mut xmlParserInputPtr,
    pub node: xmlNodePtr,
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
    pub record_info: ::core::ffi::c_int,
    pub node_seq: xmlParserNodeInfoSeq,
    pub errNo: ::core::ffi::c_int,
    pub hasExternalSubset: ::core::ffi::c_int,
    pub hasPErefs: ::core::ffi::c_int,
    pub external: ::core::ffi::c_int,
    pub valid: ::core::ffi::c_int,
    pub validate: ::core::ffi::c_int,
    pub vctxt: xmlValidCtxt,
    pub instate: xmlParserInputState,
    pub token: ::core::ffi::c_int,
    pub directory: *mut ::core::ffi::c_char,
    pub name: *const xmlChar,
    pub nameNr: ::core::ffi::c_int,
    pub nameMax: ::core::ffi::c_int,
    pub nameTab: *mut *const xmlChar,
    pub nbChars: ::core::ffi::c_long,
    pub checkIndex: ::core::ffi::c_long,
    pub keepBlanks: ::core::ffi::c_int,
    pub disableSAX: ::core::ffi::c_int,
    pub inSubset: ::core::ffi::c_int,
    pub intSubName: *const xmlChar,
    pub extSubURI: *mut xmlChar,
    pub extSubSystem: *mut xmlChar,
    pub space: *mut ::core::ffi::c_int,
    pub spaceNr: ::core::ffi::c_int,
    pub spaceMax: ::core::ffi::c_int,
    pub spaceTab: *mut ::core::ffi::c_int,
    pub depth: ::core::ffi::c_int,
    pub entity: xmlParserInputPtr,
    pub charset: ::core::ffi::c_int,
    pub nodelen: ::core::ffi::c_int,
    pub nodemem: ::core::ffi::c_int,
    pub pedantic: ::core::ffi::c_int,
    pub _private: *mut ::core::ffi::c_void,
    pub loadsubset: ::core::ffi::c_int,
    pub linenumbers: ::core::ffi::c_int,
    pub catalogs: *mut ::core::ffi::c_void,
    pub recovery: ::core::ffi::c_int,
    pub progressive: ::core::ffi::c_int,
    pub dict: xmlDictPtr,
    pub atts: *mut *const xmlChar,
    pub maxatts: ::core::ffi::c_int,
    pub docdict: ::core::ffi::c_int,
    pub str_xml: *const xmlChar,
    pub str_xmlns: *const xmlChar,
    pub str_xml_ns: *const xmlChar,
    pub sax2: ::core::ffi::c_int,
    pub nsNr: ::core::ffi::c_int,
    pub nsMax: ::core::ffi::c_int,
    pub nsTab: *mut *const xmlChar,
    pub attallocs: *mut ::core::ffi::c_int,
    pub pushTab: *mut xmlStartTag,
    pub attsDefault: xmlHashTablePtr,
    pub attsSpecial: xmlHashTablePtr,
    pub nsWellFormed: ::core::ffi::c_int,
    pub options: ::core::ffi::c_int,
    pub dictNames: ::core::ffi::c_int,
    pub freeElemsNr: ::core::ffi::c_int,
    pub freeElems: xmlNodePtr,
    pub freeAttrsNr: ::core::ffi::c_int,
    pub freeAttrs: xmlAttrPtr,
    pub lastError: xmlError,
    pub parseMode: xmlParserMode,
    pub nbentities: ::core::ffi::c_ulong,
    pub sizeentities: ::core::ffi::c_ulong,
    pub nodeInfo: *mut xmlParserNodeInfo,
    pub nodeInfoNr: ::core::ffi::c_int,
    pub nodeInfoMax: ::core::ffi::c_int,
    pub nodeInfoTab: *mut xmlParserNodeInfo,
    pub input_id: ::core::ffi::c_int,
    pub sizeentcopy: ::core::ffi::c_ulong,
}
pub type xmlParserNodeInfo = _xmlParserNodeInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserNodeInfo {
    pub node: *const _xmlNode,
    pub begin_pos: ::core::ffi::c_ulong,
    pub begin_line: ::core::ffi::c_ulong,
    pub end_pos: ::core::ffi::c_ulong,
    pub end_line: ::core::ffi::c_ulong,
}
pub type xmlParserMode = ::core::ffi::c_uint;
pub const XML_PARSE_READER: xmlParserMode = 5;
pub const XML_PARSE_PUSH_SAX: xmlParserMode = 4;
pub const XML_PARSE_PUSH_DOM: xmlParserMode = 3;
pub const XML_PARSE_SAX: xmlParserMode = 2;
pub const XML_PARSE_DOM: xmlParserMode = 1;
pub const XML_PARSE_UNKNOWN: xmlParserMode = 0;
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
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlHashTable = _xmlHashTable;
pub type xmlStartTag = _xmlStartTag;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlParserInputState = ::core::ffi::c_int;
pub const XML_PARSER_PUBLIC_LITERAL: xmlParserInputState = 16;
pub const XML_PARSER_IGNORE: xmlParserInputState = 15;
pub const XML_PARSER_EPILOG: xmlParserInputState = 14;
pub const XML_PARSER_SYSTEM_LITERAL: xmlParserInputState = 13;
pub const XML_PARSER_ATTRIBUTE_VALUE: xmlParserInputState = 12;
pub const XML_PARSER_ENTITY_VALUE: xmlParserInputState = 11;
pub const XML_PARSER_ENTITY_DECL: xmlParserInputState = 10;
pub const XML_PARSER_END_TAG: xmlParserInputState = 9;
pub const XML_PARSER_CDATA_SECTION: xmlParserInputState = 8;
pub const XML_PARSER_CONTENT: xmlParserInputState = 7;
pub const XML_PARSER_START_TAG: xmlParserInputState = 6;
pub const XML_PARSER_COMMENT: xmlParserInputState = 5;
pub const XML_PARSER_PROLOG: xmlParserInputState = 4;
pub const XML_PARSER_DTD: xmlParserInputState = 3;
pub const XML_PARSER_PI: xmlParserInputState = 2;
pub const XML_PARSER_MISC: xmlParserInputState = 1;
pub const XML_PARSER_START: xmlParserInputState = 0;
pub const XML_PARSER_EOF: xmlParserInputState = -1;
pub type xmlValidCtxt = _xmlValidCtxt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlValidCtxt {
    pub userData: *mut ::core::ffi::c_void,
    pub error: xmlValidityErrorFunc,
    pub warning: xmlValidityWarningFunc,
    pub node: xmlNodePtr,
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
    pub finishDtd: ::core::ffi::c_uint,
    pub doc: xmlDocPtr,
    pub valid: ::core::ffi::c_int,
    pub vstate: *mut xmlValidState,
    pub vstateNr: ::core::ffi::c_int,
    pub vstateMax: ::core::ffi::c_int,
    pub vstateTab: *mut xmlValidState,
    pub am: xmlAutomataPtr,
    pub state: xmlAutomataStatePtr,
}
pub type xmlAutomataStatePtr = *mut xmlAutomataState;
pub type xmlAutomataState = _xmlAutomataState;
pub type xmlAutomataPtr = *mut xmlAutomata;
pub type xmlAutomata = _xmlAutomata;
pub type xmlValidState = _xmlValidState;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlValidityWarningFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlValidityErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlParserNodeInfoSeq = _xmlParserNodeInfoSeq;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserNodeInfoSeq {
    pub maximum: ::core::ffi::c_ulong,
    pub length: ::core::ffi::c_ulong,
    pub buffer: *mut xmlParserNodeInfo,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlSAXHandler {
    pub internalSubset: internalSubsetSAXFunc,
    pub isStandalone: isStandaloneSAXFunc,
    pub hasInternalSubset: hasInternalSubsetSAXFunc,
    pub hasExternalSubset: hasExternalSubsetSAXFunc,
    pub resolveEntity: resolveEntitySAXFunc,
    pub getEntity: getEntitySAXFunc,
    pub entityDecl: entityDeclSAXFunc,
    pub notationDecl: notationDeclSAXFunc,
    pub attributeDecl: attributeDeclSAXFunc,
    pub elementDecl: elementDeclSAXFunc,
    pub unparsedEntityDecl: unparsedEntityDeclSAXFunc,
    pub setDocumentLocator: setDocumentLocatorSAXFunc,
    pub startDocument: startDocumentSAXFunc,
    pub endDocument: endDocumentSAXFunc,
    pub startElement: startElementSAXFunc,
    pub endElement: endElementSAXFunc,
    pub reference: referenceSAXFunc,
    pub characters: charactersSAXFunc,
    pub ignorableWhitespace: ignorableWhitespaceSAXFunc,
    pub processingInstruction: processingInstructionSAXFunc,
    pub comment: commentSAXFunc,
    pub warning: warningSAXFunc,
    pub error: errorSAXFunc,
    pub fatalError: fatalErrorSAXFunc,
    pub getParameterEntity: getParameterEntitySAXFunc,
    pub cdataBlock: cdataBlockSAXFunc,
    pub externalSubset: externalSubsetSAXFunc,
    pub initialized: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
    pub startElementNs: startElementNsSAX2Func,
    pub endElementNs: endElementNsSAX2Func,
    pub serror: xmlStructuredErrorFunc,
}
pub type xmlStructuredErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
>;
pub type xmlErrorPtr = *mut xmlError;
pub type endElementNsSAX2Func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type startElementNsSAX2Func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        ::core::ffi::c_int,
        *mut *const xmlChar,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut *const xmlChar,
    ) -> (),
>;
pub type externalSubsetSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type cdataBlockSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type getParameterEntitySAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
>;
pub type fatalErrorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type errorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type warningSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type commentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type processingInstructionSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar, *const xmlChar) -> (),
>;
pub type ignorableWhitespaceSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type charactersSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type referenceSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type endElementSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type startElementSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *mut *const xmlChar,
    ) -> (),
>;
pub type endDocumentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type startDocumentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type setDocumentLocatorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlSAXLocatorPtr) -> (),
>;
pub type xmlSAXLocatorPtr = *mut xmlSAXLocator;
pub type xmlSAXLocator = _xmlSAXLocator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlSAXLocator {
    pub getPublicId: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *const xmlChar,
    >,
    pub getSystemId: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *const xmlChar,
    >,
    pub getLineNumber: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
    pub getColumnNumber: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
}
pub type unparsedEntityDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type elementDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
        xmlElementContentPtr,
    ) -> (),
>;
pub type xmlElementContentPtr = *mut xmlElementContent;
pub type xmlElementContent = _xmlElementContent;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlElementContent {
    pub type_0: xmlElementContentType,
    pub ocur: xmlElementContentOccur,
    pub name: *const xmlChar,
    pub c1: *mut _xmlElementContent,
    pub c2: *mut _xmlElementContent,
    pub parent: *mut _xmlElementContent,
    pub prefix: *const xmlChar,
}
pub type xmlElementContentOccur = ::core::ffi::c_uint;
pub const XML_ELEMENT_CONTENT_PLUS: xmlElementContentOccur = 4;
pub const XML_ELEMENT_CONTENT_MULT: xmlElementContentOccur = 3;
pub const XML_ELEMENT_CONTENT_OPT: xmlElementContentOccur = 2;
pub const XML_ELEMENT_CONTENT_ONCE: xmlElementContentOccur = 1;
pub type xmlElementContentType = ::core::ffi::c_uint;
pub const XML_ELEMENT_CONTENT_OR: xmlElementContentType = 4;
pub const XML_ELEMENT_CONTENT_SEQ: xmlElementContentType = 3;
pub const XML_ELEMENT_CONTENT_ELEMENT: xmlElementContentType = 2;
pub const XML_ELEMENT_CONTENT_PCDATA: xmlElementContentType = 1;
pub type attributeDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *const xmlChar,
        xmlEnumerationPtr,
    ) -> (),
>;
pub type xmlEnumerationPtr = *mut xmlEnumeration;
pub type xmlEnumeration = _xmlEnumeration;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlEnumeration {
    pub next: *mut _xmlEnumeration,
    pub name: *const xmlChar,
}
pub type notationDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type entityDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
        *const xmlChar,
        *const xmlChar,
        *mut xmlChar,
    ) -> (),
>;
pub type getEntitySAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
>;
pub type resolveEntitySAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlParserInputPtr,
>;
pub type hasExternalSubsetSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type hasInternalSubsetSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type isStandaloneSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type internalSubsetSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type xmlParserCtxt = _xmlParserCtxt;
pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlDtd = _xmlDtd;
pub type xmlDtdPtr = *mut xmlDtd;
pub type xmlHashDeallocator = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type xmlHashScanner = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        *const xmlChar,
    ) -> (),
>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const XML_BUF_OVERFLOW: C2RustUnnamed_15 = 7000;
pub const XML_I18N_NO_OUTPUT: C2RustUnnamed_15 = 6004;
pub const XML_I18N_CONV_FAILED: C2RustUnnamed_15 = 6003;
pub const XML_I18N_EXCESS_HANDLER: C2RustUnnamed_15 = 6002;
pub const XML_I18N_NO_HANDLER: C2RustUnnamed_15 = 6001;
pub const XML_I18N_NO_NAME: C2RustUnnamed_15 = 6000;
pub const XML_CHECK_NAME_NOT_NULL: C2RustUnnamed_15 = 5037;
pub const XML_CHECK_WRONG_NAME: C2RustUnnamed_15 = 5036;
pub const XML_CHECK_OUTSIDE_DICT: C2RustUnnamed_15 = 5035;
pub const XML_CHECK_NOT_NCNAME: C2RustUnnamed_15 = 5034;
pub const XML_CHECK_NO_DICT: C2RustUnnamed_15 = 5033;
pub const XML_CHECK_NOT_UTF8: C2RustUnnamed_15 = 5032;
pub const XML_CHECK_NS_ANCESTOR: C2RustUnnamed_15 = 5031;
pub const XML_CHECK_NS_SCOPE: C2RustUnnamed_15 = 5030;
pub const XML_CHECK_WRONG_PARENT: C2RustUnnamed_15 = 5029;
pub const XML_CHECK_NO_HREF: C2RustUnnamed_15 = 5028;
pub const XML_CHECK_NOT_NS_DECL: C2RustUnnamed_15 = 5027;
pub const XML_CHECK_NOT_ENTITY_DECL: C2RustUnnamed_15 = 5026;
pub const XML_CHECK_NOT_ELEM_DECL: C2RustUnnamed_15 = 5025;
pub const XML_CHECK_NOT_ATTR_DECL: C2RustUnnamed_15 = 5024;
pub const XML_CHECK_NOT_ATTR: C2RustUnnamed_15 = 5023;
pub const XML_CHECK_NOT_DTD: C2RustUnnamed_15 = 5022;
pub const XML_CHECK_WRONG_NEXT: C2RustUnnamed_15 = 5021;
pub const XML_CHECK_NO_NEXT: C2RustUnnamed_15 = 5020;
pub const XML_CHECK_WRONG_PREV: C2RustUnnamed_15 = 5019;
pub const XML_CHECK_NO_PREV: C2RustUnnamed_15 = 5018;
pub const XML_CHECK_WRONG_DOC: C2RustUnnamed_15 = 5017;
pub const XML_CHECK_NO_ELEM: C2RustUnnamed_15 = 5016;
pub const XML_CHECK_NO_NAME: C2RustUnnamed_15 = 5015;
pub const XML_CHECK_NO_DOC: C2RustUnnamed_15 = 5014;
pub const XML_CHECK_NO_PARENT: C2RustUnnamed_15 = 5013;
pub const XML_CHECK_ENTITY_TYPE: C2RustUnnamed_15 = 5012;
pub const XML_CHECK_UNKNOWN_NODE: C2RustUnnamed_15 = 5011;
pub const XML_CHECK_FOUND_NOTATION: C2RustUnnamed_15 = 5010;
pub const XML_CHECK_FOUND_FRAGMENT: C2RustUnnamed_15 = 5009;
pub const XML_CHECK_FOUND_DOCTYPE: C2RustUnnamed_15 = 5008;
pub const XML_CHECK_FOUND_COMMENT: C2RustUnnamed_15 = 5007;
pub const XML_CHECK_FOUND_PI: C2RustUnnamed_15 = 5006;
pub const XML_CHECK_FOUND_ENTITY: C2RustUnnamed_15 = 5005;
pub const XML_CHECK_FOUND_ENTITYREF: C2RustUnnamed_15 = 5004;
pub const XML_CHECK_FOUND_CDATA: C2RustUnnamed_15 = 5003;
pub const XML_CHECK_FOUND_TEXT: C2RustUnnamed_15 = 5002;
pub const XML_CHECK_FOUND_ATTRIBUTE: C2RustUnnamed_15 = 5001;
pub const XML_CHECK_FOUND_ELEMENT: C2RustUnnamed_15 = 5000;
pub const XML_MODULE_CLOSE: C2RustUnnamed_15 = 4901;
pub const XML_MODULE_OPEN: C2RustUnnamed_15 = 4900;
pub const XML_SCHEMATRONV_REPORT: C2RustUnnamed_15 = 4001;
pub const XML_SCHEMATRONV_ASSERT: C2RustUnnamed_15 = 4000;
pub const XML_SCHEMAP_COS_ALL_LIMITED: C2RustUnnamed_15 = 3091;
pub const XML_SCHEMAP_A_PROPS_CORRECT_3: C2RustUnnamed_15 = 3090;
pub const XML_SCHEMAP_AU_PROPS_CORRECT: C2RustUnnamed_15 = 3089;
pub const XML_SCHEMAP_COS_CT_EXTENDS_1_2: C2RustUnnamed_15 = 3088;
pub const XML_SCHEMAP_AG_PROPS_CORRECT: C2RustUnnamed_15 = 3087;
pub const XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH: C2RustUnnamed_15 = 3086;
pub const XML_SCHEMAP_WARN_ATTR_REDECL_PROH: C2RustUnnamed_15 = 3085;
pub const XML_SCHEMAP_WARN_UNLOCATED_SCHEMA: C2RustUnnamed_15 = 3084;
pub const XML_SCHEMAP_WARN_SKIP_SCHEMA: C2RustUnnamed_15 = 3083;
pub const XML_SCHEMAP_SRC_IMPORT: C2RustUnnamed_15 = 3082;
pub const XML_SCHEMAP_SRC_REDEFINE: C2RustUnnamed_15 = 3081;
pub const XML_SCHEMAP_C_PROPS_CORRECT: C2RustUnnamed_15 = 3080;
pub const XML_SCHEMAP_A_PROPS_CORRECT_2: C2RustUnnamed_15 = 3079;
pub const XML_SCHEMAP_AU_PROPS_CORRECT_2: C2RustUnnamed_15 = 3078;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3: C2RustUnnamed_15 = 3077;
pub const XML_SCHEMAP_SRC_CT_1: C2RustUnnamed_15 = 3076;
pub const XML_SCHEMAP_MG_PROPS_CORRECT_2: C2RustUnnamed_15 = 3075;
pub const XML_SCHEMAP_MG_PROPS_CORRECT_1: C2RustUnnamed_15 = 3074;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3: C2RustUnnamed_15 = 3073;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2: C2RustUnnamed_15 = 3072;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1: C2RustUnnamed_15 = 3071;
pub const XML_SCHEMAP_NOT_DETERMINISTIC: C2RustUnnamed_15 = 3070;
pub const XML_SCHEMAP_INTERNAL: C2RustUnnamed_15 = 3069;
pub const XML_SCHEMAP_SRC_IMPORT_2_2: C2RustUnnamed_15 = 3068;
pub const XML_SCHEMAP_SRC_IMPORT_2_1: C2RustUnnamed_15 = 3067;
pub const XML_SCHEMAP_SRC_IMPORT_2: C2RustUnnamed_15 = 3066;
pub const XML_SCHEMAP_SRC_IMPORT_1_2: C2RustUnnamed_15 = 3065;
pub const XML_SCHEMAP_SRC_IMPORT_1_1: C2RustUnnamed_15 = 3064;
pub const XML_SCHEMAP_COS_CT_EXTENDS_1_1: C2RustUnnamed_15 = 3063;
pub const XML_SCHEMAP_CVC_SIMPLE_TYPE: C2RustUnnamed_15 = 3062;
pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2: C2RustUnnamed_15 = 3061;
pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1: C2RustUnnamed_15 = 3060;
pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_1: C2RustUnnamed_15 = 3059;
pub const XML_SCHEMAP_COS_VALID_DEFAULT_1: C2RustUnnamed_15 = 3058;
pub const XML_SCHEMAP_NO_XSI: C2RustUnnamed_15 = 3057;
pub const XML_SCHEMAP_NO_XMLNS: C2RustUnnamed_15 = 3056;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_4: C2RustUnnamed_15 = 3055;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_2: C2RustUnnamed_15 = 3054;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_1: C2RustUnnamed_15 = 3053;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_2: C2RustUnnamed_15 = 3052;
pub const XML_SCHEMAP_SRC_ATTRIBUTE_1: C2RustUnnamed_15 = 3051;
pub const XML_SCHEMAP_SRC_INCLUDE: C2RustUnnamed_15 = 3050;
pub const XML_SCHEMAP_E_PROPS_CORRECT_6: C2RustUnnamed_15 = 3049;
pub const XML_SCHEMAP_E_PROPS_CORRECT_5: C2RustUnnamed_15 = 3048;
pub const XML_SCHEMAP_E_PROPS_CORRECT_4: C2RustUnnamed_15 = 3047;
pub const XML_SCHEMAP_E_PROPS_CORRECT_3: C2RustUnnamed_15 = 3046;
pub const XML_SCHEMAP_E_PROPS_CORRECT_2: C2RustUnnamed_15 = 3045;
pub const XML_SCHEMAP_P_PROPS_CORRECT_2_2: C2RustUnnamed_15 = 3044;
pub const XML_SCHEMAP_P_PROPS_CORRECT_2_1: C2RustUnnamed_15 = 3043;
pub const XML_SCHEMAP_P_PROPS_CORRECT_1: C2RustUnnamed_15 = 3042;
pub const XML_SCHEMAP_SRC_ELEMENT_3: C2RustUnnamed_15 = 3041;
pub const XML_SCHEMAP_SRC_ELEMENT_2_2: C2RustUnnamed_15 = 3040;
pub const XML_SCHEMAP_SRC_ELEMENT_2_1: C2RustUnnamed_15 = 3039;
pub const XML_SCHEMAP_SRC_ELEMENT_1: C2RustUnnamed_15 = 3038;
pub const XML_SCHEMAP_S4S_ATTR_INVALID_VALUE: C2RustUnnamed_15 = 3037;
pub const XML_SCHEMAP_S4S_ATTR_MISSING: C2RustUnnamed_15 = 3036;
pub const XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED: C2RustUnnamed_15 = 3035;
pub const XML_SCHEMAP_S4S_ELEM_MISSING: C2RustUnnamed_15 = 3034;
pub const XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED: C2RustUnnamed_15 = 3033;
pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_2: C2RustUnnamed_15 = 3032;
pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_1: C2RustUnnamed_15 = 3031;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5: C2RustUnnamed_15 = 3030;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4: C2RustUnnamed_15 = 3029;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3: C2RustUnnamed_15 = 3028;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1: C2RustUnnamed_15 = 3027;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2: C2RustUnnamed_15 = 3026;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2: C2RustUnnamed_15 = 3025;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1: C2RustUnnamed_15 = 3024;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_1: C2RustUnnamed_15 = 3023;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5: C2RustUnnamed_15 = 3022;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4: C2RustUnnamed_15 = 3021;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3: C2RustUnnamed_15 = 3020;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2: C2RustUnnamed_15 = 3019;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1: C2RustUnnamed_15 = 3018;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2: C2RustUnnamed_15 = 3017;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1: C2RustUnnamed_15 = 3016;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_1: C2RustUnnamed_15 = 3015;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2: C2RustUnnamed_15 = 3014;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1: C2RustUnnamed_15 = 3013;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_2: C2RustUnnamed_15 = 3012;
pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_1: C2RustUnnamed_15 = 3011;
pub const XML_SCHEMAP_ST_PROPS_CORRECT_3: C2RustUnnamed_15 = 3010;
pub const XML_SCHEMAP_ST_PROPS_CORRECT_2: C2RustUnnamed_15 = 3009;
pub const XML_SCHEMAP_ST_PROPS_CORRECT_1: C2RustUnnamed_15 = 3008;
pub const XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES: C2RustUnnamed_15 = 3007;
pub const XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE: C2RustUnnamed_15 = 3006;
pub const XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE: C2RustUnnamed_15 = 3005;
pub const XML_SCHEMAP_SRC_RESOLVE: C2RustUnnamed_15 = 3004;
pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_4: C2RustUnnamed_15 = 3003;
pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_3: C2RustUnnamed_15 = 3002;
pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_2: C2RustUnnamed_15 = 3001;
pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_1: C2RustUnnamed_15 = 3000;
pub const XML_HTTP_UNKNOWN_HOST: C2RustUnnamed_15 = 2022;
pub const XML_HTTP_USE_IP: C2RustUnnamed_15 = 2021;
pub const XML_HTTP_URL_SYNTAX: C2RustUnnamed_15 = 2020;
pub const XML_FTP_URL_SYNTAX: C2RustUnnamed_15 = 2003;
pub const XML_FTP_ACCNT: C2RustUnnamed_15 = 2002;
pub const XML_FTP_EPSV_ANSWER: C2RustUnnamed_15 = 2001;
pub const XML_FTP_PASV_ANSWER: C2RustUnnamed_15 = 2000;
pub const XML_C14N_RELATIVE_NAMESPACE: C2RustUnnamed_15 = 1955;
pub const XML_C14N_UNKNOW_NODE: C2RustUnnamed_15 = 1954;
pub const XML_C14N_INVALID_NODE: C2RustUnnamed_15 = 1953;
pub const XML_C14N_CREATE_STACK: C2RustUnnamed_15 = 1952;
pub const XML_C14N_REQUIRES_UTF8: C2RustUnnamed_15 = 1951;
pub const XML_C14N_CREATE_CTXT: C2RustUnnamed_15 = 1950;
pub const XML_XPTR_EXTRA_OBJECTS: C2RustUnnamed_15 = 1903;
pub const XML_XPTR_EVAL_FAILED: C2RustUnnamed_15 = 1902;
pub const XML_XPTR_CHILDSEQ_START: C2RustUnnamed_15 = 1901;
pub const XML_XPTR_UNKNOWN_SCHEME: C2RustUnnamed_15 = 1900;
pub const XML_SCHEMAV_MISC: C2RustUnnamed_15 = 1879;
pub const XML_SCHEMAV_CVC_WILDCARD: C2RustUnnamed_15 = 1878;
pub const XML_SCHEMAV_CVC_IDC: C2RustUnnamed_15 = 1877;
pub const XML_SCHEMAV_CVC_TYPE_2: C2RustUnnamed_15 = 1876;
pub const XML_SCHEMAV_CVC_TYPE_1: C2RustUnnamed_15 = 1875;
pub const XML_SCHEMAV_CVC_AU: C2RustUnnamed_15 = 1874;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_1: C2RustUnnamed_15 = 1873;
pub const XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING: C2RustUnnamed_15 = 1872;
pub const XML_SCHEMAV_ELEMENT_CONTENT: C2RustUnnamed_15 = 1871;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2: C2RustUnnamed_15 = 1870;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1: C2RustUnnamed_15 = 1869;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_4: C2RustUnnamed_15 = 1868;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2: C2RustUnnamed_15 = 1867;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: C2RustUnnamed_15 = 1866;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1: C2RustUnnamed_15 = 1865;
pub const XML_SCHEMAV_CVC_ATTRIBUTE_4: C2RustUnnamed_15 = 1864;
pub const XML_SCHEMAV_CVC_ATTRIBUTE_3: C2RustUnnamed_15 = 1863;
pub const XML_SCHEMAV_CVC_ATTRIBUTE_2: C2RustUnnamed_15 = 1862;
pub const XML_SCHEMAV_CVC_ATTRIBUTE_1: C2RustUnnamed_15 = 1861;
pub const XML_SCHEMAV_CVC_ELT_7: C2RustUnnamed_15 = 1860;
pub const XML_SCHEMAV_CVC_ELT_6: C2RustUnnamed_15 = 1859;
pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_2: C2RustUnnamed_15 = 1858;
pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_1: C2RustUnnamed_15 = 1857;
pub const XML_SCHEMAV_CVC_ELT_5_2_2_1: C2RustUnnamed_15 = 1856;
pub const XML_SCHEMAV_CVC_ELT_5_2_1: C2RustUnnamed_15 = 1855;
pub const XML_SCHEMAV_CVC_ELT_5_1_2: C2RustUnnamed_15 = 1854;
pub const XML_SCHEMAV_CVC_ELT_5_1_1: C2RustUnnamed_15 = 1853;
pub const XML_SCHEMAV_CVC_ELT_4_3: C2RustUnnamed_15 = 1852;
pub const XML_SCHEMAV_CVC_ELT_4_2: C2RustUnnamed_15 = 1851;
pub const XML_SCHEMAV_CVC_ELT_4_1: C2RustUnnamed_15 = 1850;
pub const XML_SCHEMAV_CVC_ELT_3_2_2: C2RustUnnamed_15 = 1849;
pub const XML_SCHEMAV_CVC_ELT_3_2_1: C2RustUnnamed_15 = 1848;
pub const XML_SCHEMAV_CVC_ELT_3_1: C2RustUnnamed_15 = 1847;
pub const XML_SCHEMAV_CVC_ELT_2: C2RustUnnamed_15 = 1846;
pub const XML_SCHEMAV_CVC_ELT_1: C2RustUnnamed_15 = 1845;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4: C2RustUnnamed_15 = 1844;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: C2RustUnnamed_15 = 1843;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2: C2RustUnnamed_15 = 1842;
pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: C2RustUnnamed_15 = 1841;
pub const XML_SCHEMAV_CVC_ENUMERATION_VALID: C2RustUnnamed_15 = 1840;
pub const XML_SCHEMAV_CVC_PATTERN_VALID: C2RustUnnamed_15 = 1839;
pub const XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID: C2RustUnnamed_15 = 1838;
pub const XML_SCHEMAV_CVC_TOTALDIGITS_VALID: C2RustUnnamed_15 = 1837;
pub const XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID: C2RustUnnamed_15 = 1836;
pub const XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID: C2RustUnnamed_15 = 1835;
pub const XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID: C2RustUnnamed_15 = 1834;
pub const XML_SCHEMAV_CVC_MININCLUSIVE_VALID: C2RustUnnamed_15 = 1833;
pub const XML_SCHEMAV_CVC_MAXLENGTH_VALID: C2RustUnnamed_15 = 1832;
pub const XML_SCHEMAV_CVC_MINLENGTH_VALID: C2RustUnnamed_15 = 1831;
pub const XML_SCHEMAV_CVC_LENGTH_VALID: C2RustUnnamed_15 = 1830;
pub const XML_SCHEMAV_CVC_FACET_VALID: C2RustUnnamed_15 = 1829;
pub const XML_SCHEMAV_CVC_TYPE_3_1_2: C2RustUnnamed_15 = 1828;
pub const XML_SCHEMAV_CVC_TYPE_3_1_1: C2RustUnnamed_15 = 1827;
pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3: C2RustUnnamed_15 = 1826;
pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2: C2RustUnnamed_15 = 1825;
pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: C2RustUnnamed_15 = 1824;
pub const XML_SCHEMAV_FACET: C2RustUnnamed_15 = 1823;
pub const XML_SCHEMAV_VALUE: C2RustUnnamed_15 = 1822;
pub const XML_SCHEMAV_ATTRINVALID: C2RustUnnamed_15 = 1821;
pub const XML_SCHEMAV_ATTRUNKNOWN: C2RustUnnamed_15 = 1820;
pub const XML_SCHEMAV_NOTSIMPLE: C2RustUnnamed_15 = 1819;
pub const XML_SCHEMAV_INTERNAL: C2RustUnnamed_15 = 1818;
pub const XML_SCHEMAV_CONSTRUCT: C2RustUnnamed_15 = 1817;
pub const XML_SCHEMAV_NOTDETERMINIST: C2RustUnnamed_15 = 1816;
pub const XML_SCHEMAV_INVALIDELEM: C2RustUnnamed_15 = 1815;
pub const XML_SCHEMAV_INVALIDATTR: C2RustUnnamed_15 = 1814;
pub const XML_SCHEMAV_EXTRACONTENT: C2RustUnnamed_15 = 1813;
pub const XML_SCHEMAV_NOTNILLABLE: C2RustUnnamed_15 = 1812;
pub const XML_SCHEMAV_HAVEDEFAULT: C2RustUnnamed_15 = 1811;
pub const XML_SCHEMAV_ELEMCONT: C2RustUnnamed_15 = 1810;
pub const XML_SCHEMAV_NOTEMPTY: C2RustUnnamed_15 = 1809;
pub const XML_SCHEMAV_ISABSTRACT: C2RustUnnamed_15 = 1808;
pub const XML_SCHEMAV_NOROLLBACK: C2RustUnnamed_15 = 1807;
pub const XML_SCHEMAV_NOTYPE: C2RustUnnamed_15 = 1806;
pub const XML_SCHEMAV_WRONGELEM: C2RustUnnamed_15 = 1805;
pub const XML_SCHEMAV_MISSING: C2RustUnnamed_15 = 1804;
pub const XML_SCHEMAV_NOTTOPLEVEL: C2RustUnnamed_15 = 1803;
pub const XML_SCHEMAV_UNDECLAREDELEM: C2RustUnnamed_15 = 1802;
pub const XML_SCHEMAV_NOROOT: C2RustUnnamed_15 = 1801;
pub const XML_SCHEMAP_COS_CT_EXTENDS_1_3: C2RustUnnamed_15 = 1800;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3: C2RustUnnamed_15 = 1799;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2: C2RustUnnamed_15 = 1798;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1: C2RustUnnamed_15 = 1797;
pub const XML_SCHEMAP_SRC_IMPORT_3_2: C2RustUnnamed_15 = 1796;
pub const XML_SCHEMAP_SRC_IMPORT_3_1: C2RustUnnamed_15 = 1795;
pub const XML_SCHEMAP_UNION_NOT_EXPRESSIBLE: C2RustUnnamed_15 = 1794;
pub const XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE: C2RustUnnamed_15 = 1793;
pub const XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER: C2RustUnnamed_15 = 1792;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3: C2RustUnnamed_15 = 1791;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2: C2RustUnnamed_15 = 1790;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2: C2RustUnnamed_15 = 1789;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1: C2RustUnnamed_15 = 1788;
pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1: C2RustUnnamed_15 = 1787;
pub const XML_SCHEMAP_CT_PROPS_CORRECT_5: C2RustUnnamed_15 = 1786;
pub const XML_SCHEMAP_CT_PROPS_CORRECT_4: C2RustUnnamed_15 = 1785;
pub const XML_SCHEMAP_CT_PROPS_CORRECT_3: C2RustUnnamed_15 = 1784;
pub const XML_SCHEMAP_CT_PROPS_CORRECT_2: C2RustUnnamed_15 = 1783;
pub const XML_SCHEMAP_CT_PROPS_CORRECT_1: C2RustUnnamed_15 = 1782;
pub const XML_SCHEMAP_REF_AND_CONTENT: C2RustUnnamed_15 = 1781;
pub const XML_SCHEMAP_INVALID_ATTR_NAME: C2RustUnnamed_15 = 1780;
pub const XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD: C2RustUnnamed_15 = 1779;
pub const XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION: C2RustUnnamed_15 = 1778;
pub const XML_SCHEMAP_INVALID_ATTR_COMBINATION: C2RustUnnamed_15 = 1777;
pub const XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE: C2RustUnnamed_15 = 1776;
pub const XML_SCHEMAP_RECURSIVE: C2RustUnnamed_15 = 1775;
pub const XML_SCHEMAP_INVALID_ATTR_USE: C2RustUnnamed_15 = 1774;
pub const XML_SCHEMAP_UNKNOWN_MEMBER_TYPE: C2RustUnnamed_15 = 1773;
pub const XML_SCHEMAP_NOT_SCHEMA: C2RustUnnamed_15 = 1772;
pub const XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI: C2RustUnnamed_15 = 1771;
pub const XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI: C2RustUnnamed_15 = 1770;
pub const XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD: C2RustUnnamed_15 = 1769;
pub const XML_SCHEMAP_DEF_AND_PREFIX: C2RustUnnamed_15 = 1768;
pub const XML_SCHEMAP_UNKNOWN_PREFIX: C2RustUnnamed_15 = 1767;
pub const XML_SCHEMAP_FAILED_PARSE: C2RustUnnamed_15 = 1766;
pub const XML_SCHEMAP_REDEFINED_NOTATION: C2RustUnnamed_15 = 1765;
pub const XML_SCHEMAP_REDEFINED_ATTR: C2RustUnnamed_15 = 1764;
pub const XML_SCHEMAP_REDEFINED_ATTRGROUP: C2RustUnnamed_15 = 1763;
pub const XML_SCHEMAP_REDEFINED_ELEMENT: C2RustUnnamed_15 = 1762;
pub const XML_SCHEMAP_REDEFINED_TYPE: C2RustUnnamed_15 = 1761;
pub const XML_SCHEMAP_REDEFINED_GROUP: C2RustUnnamed_15 = 1760;
pub const XML_SCHEMAP_NOROOT: C2RustUnnamed_15 = 1759;
pub const XML_SCHEMAP_NOTHING_TO_PARSE: C2RustUnnamed_15 = 1758;
pub const XML_SCHEMAP_FAILED_LOAD: C2RustUnnamed_15 = 1757;
pub const XML_SCHEMAP_REGEXP_INVALID: C2RustUnnamed_15 = 1756;
pub const XML_SCHEMAP_ELEM_DEFAULT_FIXED: C2RustUnnamed_15 = 1755;
pub const XML_SCHEMAP_UNKNOWN_UNION_CHILD: C2RustUnnamed_15 = 1754;
pub const XML_SCHEMAP_UNKNOWN_TYPE: C2RustUnnamed_15 = 1753;
pub const XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD: C2RustUnnamed_15 = 1752;
pub const XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD: C2RustUnnamed_15 = 1751;
pub const XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD: C2RustUnnamed_15 = 1750;
pub const XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD: C2RustUnnamed_15 = 1749;
pub const XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD: C2RustUnnamed_15 = 1748;
pub const XML_SCHEMAP_UNKNOWN_REF: C2RustUnnamed_15 = 1747;
pub const XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD: C2RustUnnamed_15 = 1746;
pub const XML_SCHEMAP_UNKNOWN_NOTATION_CHILD: C2RustUnnamed_15 = 1745;
pub const XML_SCHEMAP_UNKNOWN_LIST_CHILD: C2RustUnnamed_15 = 1744;
pub const XML_SCHEMAP_UNKNOWN_IMPORT_CHILD: C2RustUnnamed_15 = 1743;
pub const XML_SCHEMAP_UNKNOWN_GROUP_CHILD: C2RustUnnamed_15 = 1742;
pub const XML_SCHEMAP_UNKNOWN_FACET_TYPE: C2RustUnnamed_15 = 1741;
pub const XML_SCHEMAP_UNKNOWN_FACET_CHILD: C2RustUnnamed_15 = 1740;
pub const XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD: C2RustUnnamed_15 = 1739;
pub const XML_SCHEMAP_UNKNOWN_ELEM_CHILD: C2RustUnnamed_15 = 1738;
pub const XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD: C2RustUnnamed_15 = 1737;
pub const XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD: C2RustUnnamed_15 = 1736;
pub const XML_SCHEMAP_UNKNOWN_CHOICE_CHILD: C2RustUnnamed_15 = 1735;
pub const XML_SCHEMAP_UNKNOWN_BASE_TYPE: C2RustUnnamed_15 = 1734;
pub const XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP: C2RustUnnamed_15 = 1733;
pub const XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD: C2RustUnnamed_15 = 1732;
pub const XML_SCHEMAP_UNKNOWN_ATTR_CHILD: C2RustUnnamed_15 = 1731;
pub const XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD: C2RustUnnamed_15 = 1730;
pub const XML_SCHEMAP_UNKNOWN_ALL_CHILD: C2RustUnnamed_15 = 1729;
pub const XML_SCHEMAP_TYPE_AND_SUBTYPE: C2RustUnnamed_15 = 1728;
pub const XML_SCHEMAP_SIMPLETYPE_NONAME: C2RustUnnamed_15 = 1727;
pub const XML_SCHEMAP_RESTRICTION_NONAME_NOREF: C2RustUnnamed_15 = 1726;
pub const XML_SCHEMAP_REF_AND_SUBTYPE: C2RustUnnamed_15 = 1725;
pub const XML_SCHEMAP_NOTYPE_NOREF: C2RustUnnamed_15 = 1724;
pub const XML_SCHEMAP_NOTATION_NO_NAME: C2RustUnnamed_15 = 1723;
pub const XML_SCHEMAP_NOATTR_NOREF: C2RustUnnamed_15 = 1722;
pub const XML_SCHEMAP_INVALID_WHITE_SPACE: C2RustUnnamed_15 = 1721;
pub const XML_SCHEMAP_INVALID_REF_AND_SUBTYPE: C2RustUnnamed_15 = 1720;
pub const XML_SCHEMAP_INVALID_MINOCCURS: C2RustUnnamed_15 = 1719;
pub const XML_SCHEMAP_INVALID_MAXOCCURS: C2RustUnnamed_15 = 1718;
pub const XML_SCHEMAP_INVALID_FACET_VALUE: C2RustUnnamed_15 = 1717;
pub const XML_SCHEMAP_INVALID_FACET: C2RustUnnamed_15 = 1716;
pub const XML_SCHEMAP_INVALID_ENUM: C2RustUnnamed_15 = 1715;
pub const XML_SCHEMAP_INVALID_BOOLEAN: C2RustUnnamed_15 = 1714;
pub const XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI: C2RustUnnamed_15 = 1713;
pub const XML_SCHEMAP_IMPORT_REDEFINE_NSNAME: C2RustUnnamed_15 = 1712;
pub const XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI: C2RustUnnamed_15 = 1711;
pub const XML_SCHEMAP_GROUP_NONAME_NOREF: C2RustUnnamed_15 = 1710;
pub const XML_SCHEMAP_FAILED_BUILD_IMPORT: C2RustUnnamed_15 = 1709;
pub const XML_SCHEMAP_FACET_NO_VALUE: C2RustUnnamed_15 = 1708;
pub const XML_SCHEMAP_EXTENSION_NO_BASE: C2RustUnnamed_15 = 1707;
pub const XML_SCHEMAP_ELEM_NONAME_NOREF: C2RustUnnamed_15 = 1706;
pub const XML_SCHEMAP_ELEMFORMDEFAULT_VALUE: C2RustUnnamed_15 = 1705;
pub const XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF: C2RustUnnamed_15 = 1704;
pub const XML_SCHEMAP_ATTR_NONAME_NOREF: C2RustUnnamed_15 = 1703;
pub const XML_SCHEMAP_ATTRGRP_NONAME_NOREF: C2RustUnnamed_15 = 1702;
pub const XML_SCHEMAP_ATTRFORMDEFAULT_VALUE: C2RustUnnamed_15 = 1701;
pub const XML_SCHEMAP_PREFIX_UNDEFINED: C2RustUnnamed_15 = 1700;
pub const XML_CATALOG_RECURSION: C2RustUnnamed_15 = 1654;
pub const XML_CATALOG_NOT_CATALOG: C2RustUnnamed_15 = 1653;
pub const XML_CATALOG_PREFER_VALUE: C2RustUnnamed_15 = 1652;
pub const XML_CATALOG_ENTRY_BROKEN: C2RustUnnamed_15 = 1651;
pub const XML_CATALOG_MISSING_ATTR: C2RustUnnamed_15 = 1650;
pub const XML_XINCLUDE_FRAGMENT_ID: C2RustUnnamed_15 = 1618;
pub const XML_XINCLUDE_DEPRECATED_NS: C2RustUnnamed_15 = 1617;
pub const XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE: C2RustUnnamed_15 = 1616;
pub const XML_XINCLUDE_FALLBACKS_IN_INCLUDE: C2RustUnnamed_15 = 1615;
pub const XML_XINCLUDE_INCLUDE_IN_INCLUDE: C2RustUnnamed_15 = 1614;
pub const XML_XINCLUDE_XPTR_RESULT: C2RustUnnamed_15 = 1613;
pub const XML_XINCLUDE_XPTR_FAILED: C2RustUnnamed_15 = 1612;
pub const XML_XINCLUDE_MULTIPLE_ROOT: C2RustUnnamed_15 = 1611;
pub const XML_XINCLUDE_UNKNOWN_ENCODING: C2RustUnnamed_15 = 1610;
pub const XML_XINCLUDE_BUILD_FAILED: C2RustUnnamed_15 = 1609;
pub const XML_XINCLUDE_INVALID_CHAR: C2RustUnnamed_15 = 1608;
pub const XML_XINCLUDE_TEXT_DOCUMENT: C2RustUnnamed_15 = 1607;
pub const XML_XINCLUDE_TEXT_FRAGMENT: C2RustUnnamed_15 = 1606;
pub const XML_XINCLUDE_HREF_URI: C2RustUnnamed_15 = 1605;
pub const XML_XINCLUDE_NO_FALLBACK: C2RustUnnamed_15 = 1604;
pub const XML_XINCLUDE_NO_HREF: C2RustUnnamed_15 = 1603;
pub const XML_XINCLUDE_ENTITY_DEF_MISMATCH: C2RustUnnamed_15 = 1602;
pub const XML_XINCLUDE_PARSE_VALUE: C2RustUnnamed_15 = 1601;
pub const XML_XINCLUDE_RECURSION: C2RustUnnamed_15 = 1600;
pub const XML_IO_EAFNOSUPPORT: C2RustUnnamed_15 = 1556;
pub const XML_IO_EALREADY: C2RustUnnamed_15 = 1555;
pub const XML_IO_EADDRINUSE: C2RustUnnamed_15 = 1554;
pub const XML_IO_ENETUNREACH: C2RustUnnamed_15 = 1553;
pub const XML_IO_ECONNREFUSED: C2RustUnnamed_15 = 1552;
pub const XML_IO_EISCONN: C2RustUnnamed_15 = 1551;
pub const XML_IO_ENOTSOCK: C2RustUnnamed_15 = 1550;
pub const XML_IO_LOAD_ERROR: C2RustUnnamed_15 = 1549;
pub const XML_IO_BUFFER_FULL: C2RustUnnamed_15 = 1548;
pub const XML_IO_NO_INPUT: C2RustUnnamed_15 = 1547;
pub const XML_IO_WRITE: C2RustUnnamed_15 = 1546;
pub const XML_IO_FLUSH: C2RustUnnamed_15 = 1545;
pub const XML_IO_ENCODER: C2RustUnnamed_15 = 1544;
pub const XML_IO_NETWORK_ATTEMPT: C2RustUnnamed_15 = 1543;
pub const XML_IO_EXDEV: C2RustUnnamed_15 = 1542;
pub const XML_IO_ETIMEDOUT: C2RustUnnamed_15 = 1541;
pub const XML_IO_ESRCH: C2RustUnnamed_15 = 1540;
pub const XML_IO_ESPIPE: C2RustUnnamed_15 = 1539;
pub const XML_IO_EROFS: C2RustUnnamed_15 = 1538;
pub const XML_IO_ERANGE: C2RustUnnamed_15 = 1537;
pub const XML_IO_EPIPE: C2RustUnnamed_15 = 1536;
pub const XML_IO_EPERM: C2RustUnnamed_15 = 1535;
pub const XML_IO_ENXIO: C2RustUnnamed_15 = 1534;
pub const XML_IO_ENOTTY: C2RustUnnamed_15 = 1533;
pub const XML_IO_ENOTSUP: C2RustUnnamed_15 = 1532;
pub const XML_IO_ENOTEMPTY: C2RustUnnamed_15 = 1531;
pub const XML_IO_ENOTDIR: C2RustUnnamed_15 = 1530;
pub const XML_IO_ENOSYS: C2RustUnnamed_15 = 1529;
pub const XML_IO_ENOSPC: C2RustUnnamed_15 = 1528;
pub const XML_IO_ENOMEM: C2RustUnnamed_15 = 1527;
pub const XML_IO_ENOLCK: C2RustUnnamed_15 = 1526;
pub const XML_IO_ENOEXEC: C2RustUnnamed_15 = 1525;
pub const XML_IO_ENOENT: C2RustUnnamed_15 = 1524;
pub const XML_IO_ENODEV: C2RustUnnamed_15 = 1523;
pub const XML_IO_ENFILE: C2RustUnnamed_15 = 1522;
pub const XML_IO_ENAMETOOLONG: C2RustUnnamed_15 = 1521;
pub const XML_IO_EMSGSIZE: C2RustUnnamed_15 = 1520;
pub const XML_IO_EMLINK: C2RustUnnamed_15 = 1519;
pub const XML_IO_EMFILE: C2RustUnnamed_15 = 1518;
pub const XML_IO_EISDIR: C2RustUnnamed_15 = 1517;
pub const XML_IO_EIO: C2RustUnnamed_15 = 1516;
pub const XML_IO_EINVAL: C2RustUnnamed_15 = 1515;
pub const XML_IO_EINTR: C2RustUnnamed_15 = 1514;
pub const XML_IO_EINPROGRESS: C2RustUnnamed_15 = 1513;
pub const XML_IO_EFBIG: C2RustUnnamed_15 = 1512;
pub const XML_IO_EFAULT: C2RustUnnamed_15 = 1511;
pub const XML_IO_EEXIST: C2RustUnnamed_15 = 1510;
pub const XML_IO_EDOM: C2RustUnnamed_15 = 1509;
pub const XML_IO_EDEADLK: C2RustUnnamed_15 = 1508;
pub const XML_IO_ECHILD: C2RustUnnamed_15 = 1507;
pub const XML_IO_ECANCELED: C2RustUnnamed_15 = 1506;
pub const XML_IO_EBUSY: C2RustUnnamed_15 = 1505;
pub const XML_IO_EBADMSG: C2RustUnnamed_15 = 1504;
pub const XML_IO_EBADF: C2RustUnnamed_15 = 1503;
pub const XML_IO_EAGAIN: C2RustUnnamed_15 = 1502;
pub const XML_IO_EACCES: C2RustUnnamed_15 = 1501;
pub const XML_IO_UNKNOWN: C2RustUnnamed_15 = 1500;
pub const XML_REGEXP_COMPILE_ERROR: C2RustUnnamed_15 = 1450;
pub const XML_SAVE_UNKNOWN_ENCODING: C2RustUnnamed_15 = 1403;
pub const XML_SAVE_NO_DOCTYPE: C2RustUnnamed_15 = 1402;
pub const XML_SAVE_CHAR_INVALID: C2RustUnnamed_15 = 1401;
pub const XML_SAVE_NOT_UTF8: C2RustUnnamed_15 = 1400;
pub const XML_TREE_NOT_UTF8: C2RustUnnamed_15 = 1303;
pub const XML_TREE_UNTERMINATED_ENTITY: C2RustUnnamed_15 = 1302;
pub const XML_TREE_INVALID_DEC: C2RustUnnamed_15 = 1301;
pub const XML_TREE_INVALID_HEX: C2RustUnnamed_15 = 1300;
pub const XML_XPATH_INVALID_CHAR_ERROR: C2RustUnnamed_15 = 1221;
pub const XML_XPATH_ENCODING_ERROR: C2RustUnnamed_15 = 1220;
pub const XML_XPATH_UNDEF_PREFIX_ERROR: C2RustUnnamed_15 = 1219;
pub const XML_XPTR_SUB_RESOURCE_ERROR: C2RustUnnamed_15 = 1218;
pub const XML_XPTR_RESOURCE_ERROR: C2RustUnnamed_15 = 1217;
pub const XML_XPTR_SYNTAX_ERROR: C2RustUnnamed_15 = 1216;
pub const XML_XPATH_MEMORY_ERROR: C2RustUnnamed_15 = 1215;
pub const XML_XPATH_INVALID_CTXT_POSITION: C2RustUnnamed_15 = 1214;
pub const XML_XPATH_INVALID_CTXT_SIZE: C2RustUnnamed_15 = 1213;
pub const XML_XPATH_INVALID_ARITY: C2RustUnnamed_15 = 1212;
pub const XML_XPATH_INVALID_TYPE: C2RustUnnamed_15 = 1211;
pub const XML_XPATH_INVALID_OPERAND: C2RustUnnamed_15 = 1210;
pub const XML_XPATH_UNKNOWN_FUNC_ERROR: C2RustUnnamed_15 = 1209;
pub const XML_XPATH_UNCLOSED_ERROR: C2RustUnnamed_15 = 1208;
pub const XML_XPATH_EXPR_ERROR: C2RustUnnamed_15 = 1207;
pub const XML_XPATH_INVALID_PREDICATE_ERROR: C2RustUnnamed_15 = 1206;
pub const XML_XPATH_UNDEF_VARIABLE_ERROR: C2RustUnnamed_15 = 1205;
pub const XML_XPATH_VARIABLE_REF_ERROR: C2RustUnnamed_15 = 1204;
pub const XML_XPATH_START_LITERAL_ERROR: C2RustUnnamed_15 = 1203;
pub const XML_XPATH_UNFINISHED_LITERAL_ERROR: C2RustUnnamed_15 = 1202;
pub const XML_XPATH_NUMBER_ERROR: C2RustUnnamed_15 = 1201;
pub const XML_XPATH_EXPRESSION_OK: C2RustUnnamed_15 = 1200;
pub const XML_RNGP_XML_NS: C2RustUnnamed_15 = 1122;
pub const XML_RNGP_XMLNS_NAME: C2RustUnnamed_15 = 1121;
pub const XML_RNGP_VALUE_NO_CONTENT: C2RustUnnamed_15 = 1120;
pub const XML_RNGP_VALUE_EMPTY: C2RustUnnamed_15 = 1119;
pub const XML_RNGP_URI_NOT_ABSOLUTE: C2RustUnnamed_15 = 1118;
pub const XML_RNGP_URI_FRAGMENT: C2RustUnnamed_15 = 1117;
pub const XML_RNGP_UNKNOWN_TYPE_LIB: C2RustUnnamed_15 = 1116;
pub const XML_RNGP_UNKNOWN_CONSTRUCT: C2RustUnnamed_15 = 1115;
pub const XML_RNGP_UNKNOWN_COMBINE: C2RustUnnamed_15 = 1114;
pub const XML_RNGP_UNKNOWN_ATTRIBUTE: C2RustUnnamed_15 = 1113;
pub const XML_RNGP_TYPE_VALUE: C2RustUnnamed_15 = 1112;
pub const XML_RNGP_TYPE_NOT_FOUND: C2RustUnnamed_15 = 1111;
pub const XML_RNGP_TYPE_MISSING: C2RustUnnamed_15 = 1110;
pub const XML_RNGP_TEXT_HAS_CHILD: C2RustUnnamed_15 = 1109;
pub const XML_RNGP_TEXT_EXPECTED: C2RustUnnamed_15 = 1108;
pub const XML_RNGP_START_MISSING: C2RustUnnamed_15 = 1107;
pub const XML_RNGP_START_EMPTY: C2RustUnnamed_15 = 1106;
pub const XML_RNGP_START_CONTENT: C2RustUnnamed_15 = 1105;
pub const XML_RNGP_START_CHOICE_AND_INTERLEAVE: C2RustUnnamed_15 = 1104;
pub const XML_RNGP_REF_NOT_EMPTY: C2RustUnnamed_15 = 1103;
pub const XML_RNGP_REF_NO_NAME: C2RustUnnamed_15 = 1102;
pub const XML_RNGP_REF_NO_DEF: C2RustUnnamed_15 = 1101;
pub const XML_RNGP_REF_NAME_INVALID: C2RustUnnamed_15 = 1100;
pub const XML_RNGP_REF_CYCLE: C2RustUnnamed_15 = 1099;
pub const XML_RNGP_REF_CREATE_FAILED: C2RustUnnamed_15 = 1098;
pub const XML_RNGP_PREFIX_UNDEFINED: C2RustUnnamed_15 = 1097;
pub const XML_RNGP_PAT_START_VALUE: C2RustUnnamed_15 = 1096;
pub const XML_RNGP_PAT_START_TEXT: C2RustUnnamed_15 = 1095;
pub const XML_RNGP_PAT_START_ONEMORE: C2RustUnnamed_15 = 1094;
pub const XML_RNGP_PAT_START_LIST: C2RustUnnamed_15 = 1093;
pub const XML_RNGP_PAT_START_INTERLEAVE: C2RustUnnamed_15 = 1092;
pub const XML_RNGP_PAT_START_GROUP: C2RustUnnamed_15 = 1091;
pub const XML_RNGP_PAT_START_EMPTY: C2RustUnnamed_15 = 1090;
pub const XML_RNGP_PAT_START_DATA: C2RustUnnamed_15 = 1089;
pub const XML_RNGP_PAT_START_ATTR: C2RustUnnamed_15 = 1088;
pub const XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR: C2RustUnnamed_15 = 1087;
pub const XML_RNGP_PAT_ONEMORE_GROUP_ATTR: C2RustUnnamed_15 = 1086;
pub const XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME: C2RustUnnamed_15 = 1085;
pub const XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME: C2RustUnnamed_15 = 1084;
pub const XML_RNGP_PAT_LIST_TEXT: C2RustUnnamed_15 = 1083;
pub const XML_RNGP_PAT_LIST_REF: C2RustUnnamed_15 = 1082;
pub const XML_RNGP_PAT_LIST_LIST: C2RustUnnamed_15 = 1081;
pub const XML_RNGP_PAT_LIST_INTERLEAVE: C2RustUnnamed_15 = 1080;
pub const XML_RNGP_PAT_LIST_ELEM: C2RustUnnamed_15 = 1079;
pub const XML_RNGP_PAT_LIST_ATTR: C2RustUnnamed_15 = 1078;
pub const XML_RNGP_PAT_DATA_EXCEPT_TEXT: C2RustUnnamed_15 = 1077;
pub const XML_RNGP_PAT_DATA_EXCEPT_REF: C2RustUnnamed_15 = 1076;
pub const XML_RNGP_PAT_DATA_EXCEPT_ONEMORE: C2RustUnnamed_15 = 1075;
pub const XML_RNGP_PAT_DATA_EXCEPT_LIST: C2RustUnnamed_15 = 1074;
pub const XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE: C2RustUnnamed_15 = 1073;
pub const XML_RNGP_PAT_DATA_EXCEPT_GROUP: C2RustUnnamed_15 = 1072;
pub const XML_RNGP_PAT_DATA_EXCEPT_EMPTY: C2RustUnnamed_15 = 1071;
pub const XML_RNGP_PAT_DATA_EXCEPT_ELEM: C2RustUnnamed_15 = 1070;
pub const XML_RNGP_PAT_DATA_EXCEPT_ATTR: C2RustUnnamed_15 = 1069;
pub const XML_RNGP_PAT_ATTR_ELEM: C2RustUnnamed_15 = 1068;
pub const XML_RNGP_PAT_ATTR_ATTR: C2RustUnnamed_15 = 1067;
pub const XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME: C2RustUnnamed_15 = 1066;
pub const XML_RNGP_PARSE_ERROR: C2RustUnnamed_15 = 1065;
pub const XML_RNGP_PARENTREF_NOT_EMPTY: C2RustUnnamed_15 = 1064;
pub const XML_RNGP_PARENTREF_NO_PARENT: C2RustUnnamed_15 = 1063;
pub const XML_RNGP_PARENTREF_NO_NAME: C2RustUnnamed_15 = 1062;
pub const XML_RNGP_PARENTREF_NAME_INVALID: C2RustUnnamed_15 = 1061;
pub const XML_RNGP_PARENTREF_CREATE_FAILED: C2RustUnnamed_15 = 1060;
pub const XML_RNGP_PARAM_NAME_MISSING: C2RustUnnamed_15 = 1059;
pub const XML_RNGP_PARAM_FORBIDDEN: C2RustUnnamed_15 = 1058;
pub const XML_RNGP_NSNAME_NO_NS: C2RustUnnamed_15 = 1057;
pub const XML_RNGP_NSNAME_ATTR_ANCESTOR: C2RustUnnamed_15 = 1056;
pub const XML_RNGP_NOTALLOWED_NOT_EMPTY: C2RustUnnamed_15 = 1055;
pub const XML_RNGP_NEED_COMBINE: C2RustUnnamed_15 = 1054;
pub const XML_RNGP_NAME_MISSING: C2RustUnnamed_15 = 1053;
pub const XML_RNGP_MISSING_HREF: C2RustUnnamed_15 = 1052;
pub const XML_RNGP_INVALID_VALUE: C2RustUnnamed_15 = 1051;
pub const XML_RNGP_INVALID_URI: C2RustUnnamed_15 = 1050;
pub const XML_RNGP_INVALID_DEFINE_NAME: C2RustUnnamed_15 = 1049;
pub const XML_RNGP_INTERLEAVE_NO_CONTENT: C2RustUnnamed_15 = 1048;
pub const XML_RNGP_INTERLEAVE_EMPTY: C2RustUnnamed_15 = 1047;
pub const XML_RNGP_INTERLEAVE_CREATE_FAILED: C2RustUnnamed_15 = 1046;
pub const XML_RNGP_INTERLEAVE_ADD: C2RustUnnamed_15 = 1045;
pub const XML_RNGP_INCLUDE_RECURSE: C2RustUnnamed_15 = 1044;
pub const XML_RNGP_INCLUDE_FAILURE: C2RustUnnamed_15 = 1043;
pub const XML_RNGP_INCLUDE_EMPTY: C2RustUnnamed_15 = 1042;
pub const XML_RNGP_HREF_ERROR: C2RustUnnamed_15 = 1041;
pub const XML_RNGP_GROUP_ATTR_CONFLICT: C2RustUnnamed_15 = 1040;
pub const XML_RNGP_GRAMMAR_NO_START: C2RustUnnamed_15 = 1039;
pub const XML_RNGP_GRAMMAR_MISSING: C2RustUnnamed_15 = 1038;
pub const XML_RNGP_GRAMMAR_EMPTY: C2RustUnnamed_15 = 1037;
pub const XML_RNGP_GRAMMAR_CONTENT: C2RustUnnamed_15 = 1036;
pub const XML_RNGP_FOREIGN_ELEMENT: C2RustUnnamed_15 = 1035;
pub const XML_RNGP_FORBIDDEN_ATTRIBUTE: C2RustUnnamed_15 = 1034;
pub const XML_RNGP_EXTERNALREF_RECURSE: C2RustUnnamed_15 = 1033;
pub const XML_RNGP_EXTERNAL_REF_FAILURE: C2RustUnnamed_15 = 1032;
pub const XML_RNGP_EXTERNALREF_EMTPY: C2RustUnnamed_15 = 1031;
pub const XML_RNGP_EXCEPT_NO_CONTENT: C2RustUnnamed_15 = 1030;
pub const XML_RNGP_EXCEPT_MULTIPLE: C2RustUnnamed_15 = 1029;
pub const XML_RNGP_EXCEPT_MISSING: C2RustUnnamed_15 = 1028;
pub const XML_RNGP_EXCEPT_EMPTY: C2RustUnnamed_15 = 1027;
pub const XML_RNGP_ERROR_TYPE_LIB: C2RustUnnamed_15 = 1026;
pub const XML_RNGP_EMPTY_NOT_EMPTY: C2RustUnnamed_15 = 1025;
pub const XML_RNGP_EMPTY_CONTENT: C2RustUnnamed_15 = 1024;
pub const XML_RNGP_EMPTY_CONSTRUCT: C2RustUnnamed_15 = 1023;
pub const XML_RNGP_EMPTY: C2RustUnnamed_15 = 1022;
pub const XML_RNGP_ELEM_TEXT_CONFLICT: C2RustUnnamed_15 = 1021;
pub const XML_RNGP_ELEMENT_NO_CONTENT: C2RustUnnamed_15 = 1020;
pub const XML_RNGP_ELEMENT_NAME: C2RustUnnamed_15 = 1019;
pub const XML_RNGP_ELEMENT_CONTENT: C2RustUnnamed_15 = 1018;
pub const XML_RNGP_ELEMENT_EMPTY: C2RustUnnamed_15 = 1017;
pub const XML_RNGP_ELEM_CONTENT_ERROR: C2RustUnnamed_15 = 1016;
pub const XML_RNGP_ELEM_CONTENT_EMPTY: C2RustUnnamed_15 = 1015;
pub const XML_RNGP_DEFINE_NAME_MISSING: C2RustUnnamed_15 = 1014;
pub const XML_RNGP_DEFINE_MISSING: C2RustUnnamed_15 = 1013;
pub const XML_RNGP_DEFINE_EMPTY: C2RustUnnamed_15 = 1012;
pub const XML_RNGP_DEFINE_CREATE_FAILED: C2RustUnnamed_15 = 1011;
pub const XML_RNGP_DEF_CHOICE_AND_INTERLEAVE: C2RustUnnamed_15 = 1010;
pub const XML_RNGP_DATA_CONTENT: C2RustUnnamed_15 = 1009;
pub const XML_RNGP_CREATE_FAILURE: C2RustUnnamed_15 = 1008;
pub const XML_RNGP_CHOICE_EMPTY: C2RustUnnamed_15 = 1007;
pub const XML_RNGP_CHOICE_CONTENT: C2RustUnnamed_15 = 1006;
pub const XML_RNGP_ATTRIBUTE_NOOP: C2RustUnnamed_15 = 1005;
pub const XML_RNGP_ATTRIBUTE_EMPTY: C2RustUnnamed_15 = 1004;
pub const XML_RNGP_ATTRIBUTE_CONTENT: C2RustUnnamed_15 = 1003;
pub const XML_RNGP_ATTRIBUTE_CHILDREN: C2RustUnnamed_15 = 1002;
pub const XML_RNGP_ATTR_CONFLICT: C2RustUnnamed_15 = 1001;
pub const XML_RNGP_ANYNAME_ATTR_ANCESTOR: C2RustUnnamed_15 = 1000;
pub const XML_HTML_UNKNOWN_TAG: C2RustUnnamed_15 = 801;
pub const XML_HTML_STRUCURE_ERROR: C2RustUnnamed_15 = 800;
pub const XML_DTD_DUP_TOKEN: C2RustUnnamed_15 = 541;
pub const XML_DTD_XMLID_TYPE: C2RustUnnamed_15 = 540;
pub const XML_DTD_XMLID_VALUE: C2RustUnnamed_15 = 539;
pub const XML_DTD_STANDALONE_DEFAULTED: C2RustUnnamed_15 = 538;
pub const XML_DTD_UNKNOWN_NOTATION: C2RustUnnamed_15 = 537;
pub const XML_DTD_UNKNOWN_ID: C2RustUnnamed_15 = 536;
pub const XML_DTD_UNKNOWN_ENTITY: C2RustUnnamed_15 = 535;
pub const XML_DTD_UNKNOWN_ELEM: C2RustUnnamed_15 = 534;
pub const XML_DTD_UNKNOWN_ATTRIBUTE: C2RustUnnamed_15 = 533;
pub const XML_DTD_STANDALONE_WHITE_SPACE: C2RustUnnamed_15 = 532;
pub const XML_DTD_ROOT_NAME: C2RustUnnamed_15 = 531;
pub const XML_DTD_NOT_STANDALONE: C2RustUnnamed_15 = 530;
pub const XML_DTD_NOT_PCDATA: C2RustUnnamed_15 = 529;
pub const XML_DTD_NOT_EMPTY: C2RustUnnamed_15 = 528;
pub const XML_DTD_NOTATION_VALUE: C2RustUnnamed_15 = 527;
pub const XML_DTD_NOTATION_REDEFINED: C2RustUnnamed_15 = 526;
pub const XML_DTD_NO_ROOT: C2RustUnnamed_15 = 525;
pub const XML_DTD_NO_PREFIX: C2RustUnnamed_15 = 524;
pub const XML_DTD_NO_ELEM_NAME: C2RustUnnamed_15 = 523;
pub const XML_DTD_NO_DTD: C2RustUnnamed_15 = 522;
pub const XML_DTD_NO_DOC: C2RustUnnamed_15 = 521;
pub const XML_DTD_MULTIPLE_ID: C2RustUnnamed_15 = 520;
pub const XML_DTD_MIXED_CORRUPT: C2RustUnnamed_15 = 519;
pub const XML_DTD_MISSING_ATTRIBUTE: C2RustUnnamed_15 = 518;
pub const XML_DTD_LOAD_ERROR: C2RustUnnamed_15 = 517;
pub const XML_DTD_INVALID_DEFAULT: C2RustUnnamed_15 = 516;
pub const XML_DTD_INVALID_CHILD: C2RustUnnamed_15 = 515;
pub const XML_DTD_ID_SUBSET: C2RustUnnamed_15 = 514;
pub const XML_DTD_ID_REDEFINED: C2RustUnnamed_15 = 513;
pub const XML_DTD_ID_FIXED: C2RustUnnamed_15 = 512;
pub const XML_DTD_ENTITY_TYPE: C2RustUnnamed_15 = 511;
pub const XML_DTD_EMPTY_NOTATION: C2RustUnnamed_15 = 510;
pub const XML_DTD_ELEM_REDEFINED: C2RustUnnamed_15 = 509;
pub const XML_DTD_ELEM_NAMESPACE: C2RustUnnamed_15 = 508;
pub const XML_DTD_ELEM_DEFAULT_NAMESPACE: C2RustUnnamed_15 = 507;
pub const XML_DTD_DIFFERENT_PREFIX: C2RustUnnamed_15 = 506;
pub const XML_DTD_CONTENT_NOT_DETERMINIST: C2RustUnnamed_15 = 505;
pub const XML_DTD_CONTENT_MODEL: C2RustUnnamed_15 = 504;
pub const XML_DTD_CONTENT_ERROR: C2RustUnnamed_15 = 503;
pub const XML_DTD_ATTRIBUTE_VALUE: C2RustUnnamed_15 = 502;
pub const XML_DTD_ATTRIBUTE_REDEFINED: C2RustUnnamed_15 = 501;
pub const XML_DTD_ATTRIBUTE_DEFAULT: C2RustUnnamed_15 = 500;
pub const XML_NS_ERR_COLON: C2RustUnnamed_15 = 205;
pub const XML_NS_ERR_EMPTY: C2RustUnnamed_15 = 204;
pub const XML_NS_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_15 = 203;
pub const XML_NS_ERR_QNAME: C2RustUnnamed_15 = 202;
pub const XML_NS_ERR_UNDEFINED_NAMESPACE: C2RustUnnamed_15 = 201;
pub const XML_NS_ERR_XML_NAMESPACE: C2RustUnnamed_15 = 200;
pub const XML_ERR_USER_STOP: C2RustUnnamed_15 = 111;
pub const XML_ERR_NAME_TOO_LONG: C2RustUnnamed_15 = 110;
pub const XML_ERR_VERSION_MISMATCH: C2RustUnnamed_15 = 109;
pub const XML_ERR_UNKNOWN_VERSION: C2RustUnnamed_15 = 108;
pub const XML_WAR_ENTITY_REDEFINED: C2RustUnnamed_15 = 107;
pub const XML_WAR_NS_COLUMN: C2RustUnnamed_15 = 106;
pub const XML_ERR_NOTATION_PROCESSING: C2RustUnnamed_15 = 105;
pub const XML_ERR_ENTITY_PROCESSING: C2RustUnnamed_15 = 104;
pub const XML_ERR_NOT_STANDALONE: C2RustUnnamed_15 = 103;
pub const XML_WAR_SPACE_VALUE: C2RustUnnamed_15 = 102;
pub const XML_ERR_MISSING_ENCODING: C2RustUnnamed_15 = 101;
pub const XML_WAR_NS_URI_RELATIVE: C2RustUnnamed_15 = 100;
pub const XML_WAR_NS_URI: C2RustUnnamed_15 = 99;
pub const XML_WAR_LANG_VALUE: C2RustUnnamed_15 = 98;
pub const XML_WAR_UNKNOWN_VERSION: C2RustUnnamed_15 = 97;
pub const XML_ERR_VERSION_MISSING: C2RustUnnamed_15 = 96;
pub const XML_ERR_CONDSEC_INVALID_KEYWORD: C2RustUnnamed_15 = 95;
pub const XML_ERR_NO_DTD: C2RustUnnamed_15 = 94;
pub const XML_WAR_CATALOG_PI: C2RustUnnamed_15 = 93;
pub const XML_ERR_URI_FRAGMENT: C2RustUnnamed_15 = 92;
pub const XML_ERR_INVALID_URI: C2RustUnnamed_15 = 91;
pub const XML_ERR_ENTITY_BOUNDARY: C2RustUnnamed_15 = 90;
pub const XML_ERR_ENTITY_LOOP: C2RustUnnamed_15 = 89;
pub const XML_ERR_ENTITY_PE_INTERNAL: C2RustUnnamed_15 = 88;
pub const XML_ERR_ENTITY_CHAR_ERROR: C2RustUnnamed_15 = 87;
pub const XML_ERR_EXTRA_CONTENT: C2RustUnnamed_15 = 86;
pub const XML_ERR_NOT_WELL_BALANCED: C2RustUnnamed_15 = 85;
pub const XML_ERR_VALUE_REQUIRED: C2RustUnnamed_15 = 84;
pub const XML_ERR_CONDSEC_INVALID: C2RustUnnamed_15 = 83;
pub const XML_ERR_EXT_ENTITY_STANDALONE: C2RustUnnamed_15 = 82;
pub const XML_ERR_INVALID_ENCODING: C2RustUnnamed_15 = 81;
pub const XML_ERR_HYPHEN_IN_COMMENT: C2RustUnnamed_15 = 80;
pub const XML_ERR_ENCODING_NAME: C2RustUnnamed_15 = 79;
pub const XML_ERR_STANDALONE_VALUE: C2RustUnnamed_15 = 78;
pub const XML_ERR_TAG_NOT_FINISHED: C2RustUnnamed_15 = 77;
pub const XML_ERR_TAG_NAME_MISMATCH: C2RustUnnamed_15 = 76;
pub const XML_ERR_EQUAL_REQUIRED: C2RustUnnamed_15 = 75;
pub const XML_ERR_LTSLASH_REQUIRED: C2RustUnnamed_15 = 74;
pub const XML_ERR_GT_REQUIRED: C2RustUnnamed_15 = 73;
pub const XML_ERR_LT_REQUIRED: C2RustUnnamed_15 = 72;
pub const XML_ERR_PUBID_REQUIRED: C2RustUnnamed_15 = 71;
pub const XML_ERR_URI_REQUIRED: C2RustUnnamed_15 = 70;
pub const XML_ERR_PCDATA_REQUIRED: C2RustUnnamed_15 = 69;
pub const XML_ERR_NAME_REQUIRED: C2RustUnnamed_15 = 68;
pub const XML_ERR_NMTOKEN_REQUIRED: C2RustUnnamed_15 = 67;
pub const XML_ERR_SEPARATOR_REQUIRED: C2RustUnnamed_15 = 66;
pub const XML_ERR_SPACE_REQUIRED: C2RustUnnamed_15 = 65;
pub const XML_ERR_RESERVED_XML_NAME: C2RustUnnamed_15 = 64;
pub const XML_ERR_CDATA_NOT_FINISHED: C2RustUnnamed_15 = 63;
pub const XML_ERR_MISPLACED_CDATA_END: C2RustUnnamed_15 = 62;
pub const XML_ERR_DOCTYPE_NOT_FINISHED: C2RustUnnamed_15 = 61;
pub const XML_ERR_EXT_SUBSET_NOT_FINISHED: C2RustUnnamed_15 = 60;
pub const XML_ERR_CONDSEC_NOT_FINISHED: C2RustUnnamed_15 = 59;
pub const XML_ERR_CONDSEC_NOT_STARTED: C2RustUnnamed_15 = 58;
pub const XML_ERR_XMLDECL_NOT_FINISHED: C2RustUnnamed_15 = 57;
pub const XML_ERR_XMLDECL_NOT_STARTED: C2RustUnnamed_15 = 56;
pub const XML_ERR_ELEMCONTENT_NOT_FINISHED: C2RustUnnamed_15 = 55;
pub const XML_ERR_ELEMCONTENT_NOT_STARTED: C2RustUnnamed_15 = 54;
pub const XML_ERR_MIXED_NOT_FINISHED: C2RustUnnamed_15 = 53;
pub const XML_ERR_MIXED_NOT_STARTED: C2RustUnnamed_15 = 52;
pub const XML_ERR_ATTLIST_NOT_FINISHED: C2RustUnnamed_15 = 51;
pub const XML_ERR_ATTLIST_NOT_STARTED: C2RustUnnamed_15 = 50;
pub const XML_ERR_NOTATION_NOT_FINISHED: C2RustUnnamed_15 = 49;
pub const XML_ERR_NOTATION_NOT_STARTED: C2RustUnnamed_15 = 48;
pub const XML_ERR_PI_NOT_FINISHED: C2RustUnnamed_15 = 47;
pub const XML_ERR_PI_NOT_STARTED: C2RustUnnamed_15 = 46;
pub const XML_ERR_COMMENT_NOT_FINISHED: C2RustUnnamed_15 = 45;
pub const XML_ERR_LITERAL_NOT_FINISHED: C2RustUnnamed_15 = 44;
pub const XML_ERR_LITERAL_NOT_STARTED: C2RustUnnamed_15 = 43;
pub const XML_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_15 = 42;
pub const XML_ERR_ATTRIBUTE_WITHOUT_VALUE: C2RustUnnamed_15 = 41;
pub const XML_ERR_ATTRIBUTE_NOT_FINISHED: C2RustUnnamed_15 = 40;
pub const XML_ERR_ATTRIBUTE_NOT_STARTED: C2RustUnnamed_15 = 39;
pub const XML_ERR_LT_IN_ATTRIBUTE: C2RustUnnamed_15 = 38;
pub const XML_ERR_ENTITY_NOT_FINISHED: C2RustUnnamed_15 = 37;
pub const XML_ERR_ENTITY_NOT_STARTED: C2RustUnnamed_15 = 36;
pub const XML_ERR_NS_DECL_ERROR: C2RustUnnamed_15 = 35;
pub const XML_ERR_STRING_NOT_CLOSED: C2RustUnnamed_15 = 34;
pub const XML_ERR_STRING_NOT_STARTED: C2RustUnnamed_15 = 33;
pub const XML_ERR_UNSUPPORTED_ENCODING: C2RustUnnamed_15 = 32;
pub const XML_ERR_UNKNOWN_ENCODING: C2RustUnnamed_15 = 31;
pub const XML_ERR_ENTITY_IS_PARAMETER: C2RustUnnamed_15 = 30;
pub const XML_ERR_ENTITY_IS_EXTERNAL: C2RustUnnamed_15 = 29;
pub const XML_ERR_UNPARSED_ENTITY: C2RustUnnamed_15 = 28;
pub const XML_WAR_UNDECLARED_ENTITY: C2RustUnnamed_15 = 27;
pub const XML_ERR_UNDECLARED_ENTITY: C2RustUnnamed_15 = 26;
pub const XML_ERR_PEREF_SEMICOL_MISSING: C2RustUnnamed_15 = 25;
pub const XML_ERR_PEREF_NO_NAME: C2RustUnnamed_15 = 24;
pub const XML_ERR_ENTITYREF_SEMICOL_MISSING: C2RustUnnamed_15 = 23;
pub const XML_ERR_ENTITYREF_NO_NAME: C2RustUnnamed_15 = 22;
pub const XML_ERR_PEREF_IN_INT_SUBSET: C2RustUnnamed_15 = 21;
pub const XML_ERR_PEREF_IN_EPILOG: C2RustUnnamed_15 = 20;
pub const XML_ERR_PEREF_IN_PROLOG: C2RustUnnamed_15 = 19;
pub const XML_ERR_PEREF_AT_EOF: C2RustUnnamed_15 = 18;
pub const XML_ERR_ENTITYREF_IN_DTD: C2RustUnnamed_15 = 17;
pub const XML_ERR_ENTITYREF_IN_EPILOG: C2RustUnnamed_15 = 16;
pub const XML_ERR_ENTITYREF_IN_PROLOG: C2RustUnnamed_15 = 15;
pub const XML_ERR_ENTITYREF_AT_EOF: C2RustUnnamed_15 = 14;
pub const XML_ERR_CHARREF_IN_DTD: C2RustUnnamed_15 = 13;
pub const XML_ERR_CHARREF_IN_EPILOG: C2RustUnnamed_15 = 12;
pub const XML_ERR_CHARREF_IN_PROLOG: C2RustUnnamed_15 = 11;
pub const XML_ERR_CHARREF_AT_EOF: C2RustUnnamed_15 = 10;
pub const XML_ERR_INVALID_CHAR: C2RustUnnamed_15 = 9;
pub const XML_ERR_INVALID_CHARREF: C2RustUnnamed_15 = 8;
pub const XML_ERR_INVALID_DEC_CHARREF: C2RustUnnamed_15 = 7;
pub const XML_ERR_INVALID_HEX_CHARREF: C2RustUnnamed_15 = 6;
pub const XML_ERR_DOCUMENT_END: C2RustUnnamed_15 = 5;
pub const XML_ERR_DOCUMENT_EMPTY: C2RustUnnamed_15 = 4;
pub const XML_ERR_DOCUMENT_START: C2RustUnnamed_15 = 3;
pub const XML_ERR_NO_MEMORY: C2RustUnnamed_15 = 2;
pub const XML_ERR_INTERNAL_ERROR: C2RustUnnamed_15 = 1;
pub const XML_ERR_OK: C2RustUnnamed_15 = 0;
pub type xmlGenericErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlExternalEntityLoader = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        xmlParserCtxtPtr,
    ) -> xmlParserInputPtr,
>;
pub type xmlCharEncoding = ::core::ffi::c_int;
pub const XML_CHAR_ENCODING_ASCII: xmlCharEncoding = 22;
pub const XML_CHAR_ENCODING_EUC_JP: xmlCharEncoding = 21;
pub const XML_CHAR_ENCODING_SHIFT_JIS: xmlCharEncoding = 20;
pub const XML_CHAR_ENCODING_2022_JP: xmlCharEncoding = 19;
pub const XML_CHAR_ENCODING_8859_9: xmlCharEncoding = 18;
pub const XML_CHAR_ENCODING_8859_8: xmlCharEncoding = 17;
pub const XML_CHAR_ENCODING_8859_7: xmlCharEncoding = 16;
pub const XML_CHAR_ENCODING_8859_6: xmlCharEncoding = 15;
pub const XML_CHAR_ENCODING_8859_5: xmlCharEncoding = 14;
pub const XML_CHAR_ENCODING_8859_4: xmlCharEncoding = 13;
pub const XML_CHAR_ENCODING_8859_3: xmlCharEncoding = 12;
pub const XML_CHAR_ENCODING_8859_2: xmlCharEncoding = 11;
pub const XML_CHAR_ENCODING_8859_1: xmlCharEncoding = 10;
pub const XML_CHAR_ENCODING_UCS2: xmlCharEncoding = 9;
pub const XML_CHAR_ENCODING_UCS4_3412: xmlCharEncoding = 8;
pub const XML_CHAR_ENCODING_UCS4_2143: xmlCharEncoding = 7;
pub const XML_CHAR_ENCODING_EBCDIC: xmlCharEncoding = 6;
pub const XML_CHAR_ENCODING_UCS4BE: xmlCharEncoding = 5;
pub const XML_CHAR_ENCODING_UCS4LE: xmlCharEncoding = 4;
pub const XML_CHAR_ENCODING_UTF16BE: xmlCharEncoding = 3;
pub const XML_CHAR_ENCODING_UTF16LE: xmlCharEncoding = 2;
pub const XML_CHAR_ENCODING_UTF8: xmlCharEncoding = 1;
pub const XML_CHAR_ENCODING_NONE: xmlCharEncoding = 0;
pub const XML_CHAR_ENCODING_ERROR: xmlCharEncoding = -1;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type xmlMallocFunc = Option<
    unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
>;
pub type xmlParserInputBufferCreateFilenameFunc = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        xmlCharEncoding,
    ) -> xmlParserInputBufferPtr,
>;
pub type xmlOutputBufferCreateFilenameFunc = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        xmlCharEncodingHandlerPtr,
        ::core::ffi::c_int,
    ) -> xmlOutputBufferPtr,
>;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const XML_PARSE_BIG_LINES: C2RustUnnamed_16 = 4194304;
pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_16 = 2097152;
pub const XML_PARSE_OLDSAX: C2RustUnnamed_16 = 1048576;
pub const XML_PARSE_HUGE: C2RustUnnamed_16 = 524288;
pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_16 = 262144;
pub const XML_PARSE_OLD10: C2RustUnnamed_16 = 131072;
pub const XML_PARSE_COMPACT: C2RustUnnamed_16 = 65536;
pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_16 = 32768;
pub const XML_PARSE_NOCDATA: C2RustUnnamed_16 = 16384;
pub const XML_PARSE_NSCLEAN: C2RustUnnamed_16 = 8192;
pub const XML_PARSE_NODICT: C2RustUnnamed_16 = 4096;
pub const XML_PARSE_NONET: C2RustUnnamed_16 = 2048;
pub const XML_PARSE_XINCLUDE: C2RustUnnamed_16 = 1024;
pub const XML_PARSE_SAX1: C2RustUnnamed_16 = 512;
pub const XML_PARSE_NOBLANKS: C2RustUnnamed_16 = 256;
pub const XML_PARSE_PEDANTIC: C2RustUnnamed_16 = 128;
pub const XML_PARSE_NOWARNING: C2RustUnnamed_16 = 64;
pub const XML_PARSE_NOERROR: C2RustUnnamed_16 = 32;
pub const XML_PARSE_DTDVALID: C2RustUnnamed_16 = 16;
pub const XML_PARSE_DTDATTR: C2RustUnnamed_16 = 8;
pub const XML_PARSE_DTDLOAD: C2RustUnnamed_16 = 4;
pub const XML_PARSE_NOENT: C2RustUnnamed_16 = 2;
pub const XML_PARSE_RECOVER: C2RustUnnamed_16 = 1;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const HTML_PARSE_IGNORE_ENC: C2RustUnnamed_17 = 2097152;
pub const HTML_PARSE_COMPACT: C2RustUnnamed_17 = 65536;
pub const HTML_PARSE_NOIMPLIED: C2RustUnnamed_17 = 8192;
pub const HTML_PARSE_NONET: C2RustUnnamed_17 = 2048;
pub const HTML_PARSE_NOBLANKS: C2RustUnnamed_17 = 256;
pub const HTML_PARSE_PEDANTIC: C2RustUnnamed_17 = 128;
pub const HTML_PARSE_NOWARNING: C2RustUnnamed_17 = 64;
pub const HTML_PARSE_NOERROR: C2RustUnnamed_17 = 32;
pub const HTML_PARSE_NODEFDTD: C2RustUnnamed_17 = 4;
pub const HTML_PARSE_RECOVER: C2RustUnnamed_17 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlURI {
    pub scheme: *mut ::core::ffi::c_char,
    pub opaque: *mut ::core::ffi::c_char,
    pub authority: *mut ::core::ffi::c_char,
    pub server: *mut ::core::ffi::c_char,
    pub user: *mut ::core::ffi::c_char,
    pub port: ::core::ffi::c_int,
    pub path: *mut ::core::ffi::c_char,
    pub query: *mut ::core::ffi::c_char,
    pub fragment: *mut ::core::ffi::c_char,
    pub cleanup: ::core::ffi::c_int,
    pub query_raw: *mut ::core::ffi::c_char,
}
pub type xmlURI = _xmlURI;
pub type xmlURIPtr = *mut xmlURI;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const XML_SAVE_WSNONSIG: C2RustUnnamed_18 = 128;
pub const XML_SAVE_AS_HTML: C2RustUnnamed_18 = 64;
pub const XML_SAVE_AS_XML: C2RustUnnamed_18 = 32;
pub const XML_SAVE_XHTML: C2RustUnnamed_18 = 16;
pub const XML_SAVE_NO_XHTML: C2RustUnnamed_18 = 8;
pub const XML_SAVE_NO_EMPTY: C2RustUnnamed_18 = 4;
pub const XML_SAVE_NO_DECL: C2RustUnnamed_18 = 2;
pub const XML_SAVE_FORMAT: C2RustUnnamed_18 = 1;
pub type xmlSaveCtxt = _xmlSaveCtxt;
pub type xmlSaveCtxtPtr = *mut xmlSaveCtxt;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const XML_SCHEMA_VAL_VC_I_CREATE: C2RustUnnamed_19 = 1;
pub type zend_libxml_globals = _zend_libxml_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_libxml_globals {
    pub stream_context: zval,
    pub error_buffer: smart_str,
    pub error_list: *mut zend_llist,
    pub entity_loader_callback: zend_fcall_info_cache,
    pub entity_loader_disabled: bool,
}
pub type php_libxml_error_level = ::core::ffi::c_uint;
pub const PHP_LIBXML_CTX_WARNING: php_libxml_error_level = 2;
pub const PHP_LIBXML_CTX_ERROR: php_libxml_error_level = 1;
pub const PHP_LIBXML_ERROR: php_libxml_error_level = 0;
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
// Hand-written bitfield accessors (round 491): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct _php_libxml_node_object {
    pub node: *mut php_libxml_node_ptr,
    pub document: *mut php_libxml_ref_obj,
    pub std: zend_object,
}
pub type php_libxml_node_object = _php_libxml_node_object;
pub type php_libxml_export_node = Option<
    unsafe extern "C" fn(*mut zval) -> *mut ::core::ffi::c_void,
>;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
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
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn add_property_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_property_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_property_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_property_string_ex(arg, key, strlen(key), str);
}
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe extern "C" fn zend_fcc_addref(mut fcc: *mut zend_fcall_info_cache) {
    if ((*fcc).function_handler == &raw mut executor_globals.trampoline)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut copy: *mut zend_function = (if 0 != 0 {
            if ::core::mem::size_of::<zend_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            copy as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        (*(*fcc).function_handler).common.function_name = ::core::ptr::null_mut::<
            zend_string,
        >();
        (*fcc).function_handler = copy;
    }
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).object).gc);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).closure).gc);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dup(
    mut dest: *mut zend_fcall_info_cache,
    mut src: *const zend_fcall_info_cache,
) {
    memcpy(
        dest as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
    );
    zend_fcc_addref(dest);
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dtor(mut fcc: *mut zend_fcall_info_cache) {
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_object_release((*fcc).object);
    }
    zend_release_fcall_info_cache(fcc);
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_object_release((*fcc).closure);
    }
    *fcc = empty_fcall_info_cache;
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_fcc(
    mut fcc: *const zend_fcall_info_cache,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
    mut named_params: *mut HashTable,
) {
    let mut func: *mut zend_function = (*fcc).function_handler;
    if ((*func).common.fn_flags
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        func = (if 0 != 0 {
            if ::core::mem::size_of::<zend_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            func as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        zend_string_addref((*func).op_array.function_name as *mut zend_string);
    }
    zend_call_known_function(
        func,
        (*fcc).object,
        (*fcc).called_scope,
        retval_ptr,
        param_count,
        params,
        named_params,
    );
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12
    as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_parse_arg_resource(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 9 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_func(
    mut arg: *mut zval,
    mut dest_fci: *mut zend_fcall_info,
    mut dest_fcc: *mut zend_fcall_info_cache,
    mut check_null: bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut free_trampoline: bool,
) -> bool {
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*dest_fci).size = 0 as size_t;
        (*dest_fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else if (zend_fcall_info_init(
        arg,
        0 as uint32_t,
        dest_fci,
        dest_fcc,
        ::core::ptr::null_mut::<*mut zend_string>(),
        error,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    }
    if free_trampoline {
        zend_release_fcall_info_cache(dest_fcc);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_llist_get_first(
    mut l: *mut zend_llist,
) -> *mut ::core::ffi::c_void {
    return zend_llist_get_first_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
}
#[inline(always)]
unsafe extern "C" fn zend_llist_get_last(
    mut l: *mut zend_llist,
) -> *mut ::core::ffi::c_void {
    return zend_llist_get_last_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
}
#[inline(always)]
unsafe extern "C" fn zend_llist_get_next(
    mut l: *mut zend_llist,
) -> *mut ::core::ffi::c_void {
    return zend_llist_get_next_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const PHP_STREAM_FLAG_NO_FCLOSE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_URL_STAT_QUIET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LIBXML_DOTTED_VERSION: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"2.9.14\0")
};
pub const LIBXML_VERSION: ::core::ffi::c_int = 20914 as ::core::ffi::c_int;
pub const XML_XML_NAMESPACE: *const xmlChar = b"http://www.w3.org/XML/1998/namespace\0"
    as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_function_attribute(
    mut func: *mut zend_function,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int
        != ZEND_USER_FUNCTION
    {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*func).common.attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    );
}
static mut php_libxml_initialized: bool = false_0 != 0;
static mut php_libxml_per_request_initialization: bool = true_0 != 0;
static mut php_libxml_default_entity_loader: xmlExternalEntityLoader = None;
static mut php_libxml_exports: HashTable = _zend_array {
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
pub static mut libxml_globals: zend_libxml_globals = _zend_libxml_globals {
    stream_context: _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    },
    error_buffer: smart_str {
        s: ::core::ptr::null::<zend_string>() as *mut zend_string,
        a: 0,
    },
    error_list: ::core::ptr::null::<zend_llist>() as *mut zend_llist,
    entity_loader_callback: _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    },
    entity_loader_disabled: false,
};
static mut libxmlerror_class_entry: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut libxml_deps: [zend_module_dep; 2] = [
    _zend_module_dep {
        name: b"standard\0" as *const u8 as *const ::core::ffi::c_char,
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
pub static mut libxml_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const libxml_deps as *const _zend_module_dep,
        name: b"libxml\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_libxml
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_libxml
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: Some(
            zm_activate_libxml
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_shutdown_func: Some(
            zm_deactivate_libxml
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        info_func: Some(
            zm_info_libxml as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_LIBXML_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_libxml_globals>() as size_t,
        globals_ptr: &raw const libxml_globals as *mut zend_libxml_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_libxml_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_libxml
                    as unsafe extern "C" fn(*mut zend_libxml_globals) -> (),
            ),
        ),
        globals_dtor: None,
        post_deactivate_func: Some(
            php_libxml_post_deactivate as unsafe extern "C" fn() -> zend_result,
        ),
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_1,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
static mut php_libxml_default_document_handlers: php_libxml_document_handlers = unsafe {
    php_libxml_document_handlers {
        dump_node_to_str: Some(
            php_libxml_default_dump_node_to_str
                as unsafe extern "C" fn(
                    xmlDocPtr,
                    xmlNodePtr,
                    bool,
                    *const ::core::ffi::c_char,
                ) -> *mut zend_string,
        ),
        dump_doc_to_str: Some(
            php_libxml_default_dump_doc_to_str
                as unsafe extern "C" fn(
                    xmlDocPtr,
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_char,
                ) -> *mut zend_string,
        ),
        dump_node_to_file: Some(
            php_libxml_dump_node_to_file
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    xmlDocPtr,
                    xmlNodePtr,
                    bool,
                    *const ::core::ffi::c_char,
                ) -> zend_long,
        ),
        dump_doc_to_file: Some(
            php_libxml_default_dump_doc_to_file
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    xmlDocPtr,
                    bool,
                    *const ::core::ffi::c_char,
                ) -> zend_long,
        ),
    }
};
unsafe extern "C" fn php_libxml_set_old_ns_list(
    mut doc: xmlDocPtr,
    mut first: xmlNsPtr,
    mut last: xmlNsPtr,
) {
    if php_zend_type_core::ptr_is_absent(doc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*doc).oldNs.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*doc).oldNs = xmlMalloc
            .expect(
                "non-null function pointer",
            )(::core::mem::size_of::<xmlNs>() as size_t) as xmlNsPtr as *mut _xmlNs;
        if php_zend_type_core::ptr_is_absent((*doc).oldNs.is_null()) {
            return;
        }
        memset(
            (*doc).oldNs as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<xmlNs>() as size_t,
        );
        (*(*doc).oldNs).type_0 = XML_NAMESPACE_DECL;
        (*(*doc).oldNs).href = xmlStrdup(XML_XML_NAMESPACE);
        (*(*doc).oldNs).prefix = xmlStrdup(
            b"xml\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
        );
    } else {
        (*last).next = (*(*doc).oldNs).next;
    }
    (*(*doc).oldNs).next = first as *mut _xmlNs;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_set_old_ns(mut doc: xmlDocPtr, mut ns: xmlNsPtr) {
    php_libxml_set_old_ns_list(doc, ns, ns);
}
unsafe extern "C" fn php_libxml_unlink_entity(
    mut data: *mut ::core::ffi::c_void,
    mut table: *mut ::core::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut entity: xmlEntityPtr = data as xmlEntityPtr;
    if php_zend_type_core::ptr_is_present((*entity)._private.is_null()) {
        xmlHashRemoveEntry(table as xmlHashTablePtr, name, None);
    }
}
unsafe extern "C" fn php_libxml_unregister_node(mut nodep: xmlNodePtr) {
    let mut nodeptr: *mut php_libxml_node_ptr = (*nodep)._private
        as *mut php_libxml_node_ptr;
    if php_zend_type_core::ptr_is_present(nodeptr.is_null()) {
        let mut wrapper: *mut php_libxml_node_object = (*nodeptr)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present(wrapper.is_null()) {
            php_libxml_decrement_node_ptr(wrapper);
            php_libxml_decrement_doc_ref(wrapper);
        } else {
            if (*nodep).type_0 as ::core::ffi::c_uint
                != XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*nodep)._private = NULL_1;
            }
            (*nodeptr).node = ::core::ptr::null_mut::<xmlNode>();
        }
    }
}
unsafe extern "C" fn php_libxml_unlink_entity_decl(mut entity: xmlEntityPtr) {
    let mut dtd: xmlDtdPtr = (*entity).parent as xmlDtdPtr;
    if php_zend_type_core::ptr_is_present(dtd.is_null()) {
        if xmlHashLookup((*dtd).entities as xmlHashTablePtr, (*entity).name)
            == entity as *mut ::core::ffi::c_void
        {
            xmlHashRemoveEntry((*dtd).entities as xmlHashTablePtr, (*entity).name, None);
        }
        if xmlHashLookup((*dtd).pentities as xmlHashTablePtr, (*entity).name)
            == entity as *mut ::core::ffi::c_void
        {
            xmlHashRemoveEntry(
                (*dtd).pentities as xmlHashTablePtr,
                (*entity).name,
                None,
            );
        }
    }
}
unsafe extern "C" fn php_libxml_sync_entity_reference(
    mut doc: xmlDocPtr,
    mut reference: xmlNodePtr,
) {
    let mut entity: xmlEntityPtr = xmlGetDocEntity(
        doc as *const xmlDoc,
        (*reference).name,
    );
    (*reference).children = entity as xmlNodePtr as *mut _xmlNode;
    (*reference).last = entity as xmlNodePtr as *mut _xmlNode;
    (*reference).content = if php_zend_type_core::ptr_is_present(entity.is_null()) {
        (*entity).content
    } else {
        ::core::ptr::null_mut::<xmlChar>()
    };
}
unsafe extern "C" fn php_libxml_sync_entity_references(mut doc: xmlDocPtr) {
    let mut node: xmlNodePtr = (*doc).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_libxml_sync_entity_reference(doc, node);
        } else if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
            while php_zend_type_core::ptr_is_present(attr.is_null()) {
                let mut child: xmlNodePtr = (*attr).children as xmlNodePtr;
                while php_zend_type_core::ptr_is_present(child.is_null()) {
                    if (*child).type_0 as ::core::ffi::c_uint
                        == XML_ENTITY_REF_NODE as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        php_libxml_sync_entity_reference(doc, child);
                    }
                    child = (*child).next as xmlNodePtr;
                }
                attr = (*attr).next as xmlAttrPtr;
            }
            if php_zend_type_core::ptr_is_present((*node).children.is_null()) {
                node = (*node).children as xmlNodePtr;
                continue;
            }
        }
        while php_zend_type_core::ptr_is_absent((*node).next.is_null()) {
            node = (*node).parent as xmlNodePtr;
            if php_zend_type_core::ptr_is_absent(node.is_null()) || node == doc as xmlNodePtr {
                return;
            }
        }
        node = (*node).next as xmlNodePtr;
    }
}
unsafe extern "C" fn php_libxml_node_free(mut node: xmlNodePtr) {
    if php_zend_type_core::ptr_is_present((*node)._private.is_null()) {
        let ref mut fresh2 = (*((*node)._private as *mut php_libxml_node_ptr)).node;
        *fresh2 = ::core::ptr::null_mut::<xmlNode>();
    }
    match (*node).type_0 as ::core::ffi::c_uint {
        2 => {
            xmlFreeProp(node as xmlAttrPtr);
        }
        17 => {
            let mut entity: xmlEntityPtr = node as xmlEntityPtr;
            if (*entity).etype as ::core::ffi::c_uint
                != XML_INTERNAL_PREDEFINED_ENTITY as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                php_libxml_unlink_entity_decl(entity);
                if php_zend_type_core::ptr_is_present((*entity).children.is_null()) && (*entity).owner != 0
                    && entity == (*(*entity).children).parent as xmlEntityPtr
                {
                    xmlFreeNodeList((*entity).children as xmlNodePtr);
                }
                let mut dict: xmlDictPtr = if php_zend_type_core::ptr_is_present((*entity).doc.is_null()) {
                    (*(*entity).doc).dict as xmlDictPtr
                } else {
                    ::core::ptr::null_mut::<xmlDict>()
                };
                if php_zend_type_core::ptr_is_absent(dict.is_null()) || xmlDictOwns(dict, (*entity).name) == 0 {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )((*entity).name as *mut xmlChar as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_absent(dict.is_null()) || xmlDictOwns(dict, (*entity).ExternalID) == 0 {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )(
                        (*entity).ExternalID as *mut xmlChar as *mut ::core::ffi::c_void,
                    );
                }
                if php_zend_type_core::ptr_is_absent(dict.is_null()) || xmlDictOwns(dict, (*entity).SystemID) == 0 {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )(
                        (*entity).SystemID as *mut xmlChar as *mut ::core::ffi::c_void,
                    );
                }
                if php_zend_type_core::ptr_is_absent(dict.is_null()) || xmlDictOwns(dict, (*entity).URI) == 0 {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )((*entity).URI as *mut xmlChar as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_absent(dict.is_null()) || xmlDictOwns(dict, (*entity).content) == 0 {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )((*entity).content as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_absent(dict.is_null()) || xmlDictOwns(dict, (*entity).orig) == 0 {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )((*entity).orig as *mut ::core::ffi::c_void);
                }
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(entity as *mut ::core::ffi::c_void);
            }
        }
        12 => {
            let mut entity_0: xmlEntityPtr = node as xmlEntityPtr;
            if php_zend_type_core::ptr_is_present((*node).name.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(
                    (*node).name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                );
            }
            if php_zend_type_core::ptr_is_present((*entity_0).ExternalID.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(
                    (*entity_0).ExternalID as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            if php_zend_type_core::ptr_is_present((*entity_0).SystemID.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(
                    (*entity_0).SystemID as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            xmlFree
                .expect("non-null function pointer")(node as *mut ::core::ffi::c_void);
        }
        15 | 16 => {}
        18 => {
            if php_zend_type_core::ptr_is_present((*node).ns.is_null()) {
                xmlFreeNs((*node).ns as xmlNsPtr);
                (*node).ns = ::core::ptr::null_mut::<xmlNs>();
            }
            (*node).type_0 = XML_ELEMENT_NODE;
            xmlFreeNode(node);
        }
        14 => {
            let mut dtd: xmlDtdPtr = node as xmlDtdPtr;
            if php_zend_type_core::ptr_is_present((*dtd).doc.is_null()) {
                php_libxml_sync_entity_references((*dtd).doc as xmlDocPtr);
            }
            if php_zend_type_core::ptr_is_absent((*dtd)._private.is_null()) {
                xmlHashScan(
                    (*dtd).entities as xmlHashTablePtr,
                    Some(
                        php_libxml_unlink_entity
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                *const xmlChar,
                            ) -> (),
                    ),
                    (*dtd).entities,
                );
                xmlHashScan(
                    (*dtd).pentities as xmlHashTablePtr,
                    Some(
                        php_libxml_unlink_entity
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_void,
                                *const xmlChar,
                            ) -> (),
                    ),
                    (*dtd).pentities,
                );
            }
            xmlFreeDtd(dtd);
        }
        1 => {
            if php_zend_type_core::ptr_is_present((*node).ns.is_null())
                && (*(*node).ns)._private as uintptr_t
                    & 1 as ::core::ffi::c_int as uintptr_t
                    == LIBXML_NS_TAG_HOOK as uintptr_t
            {
                let mut header: *mut php_libxml_private_data_header = ((*(*node).ns)
                    ._private as uintptr_t & !(1 as ::core::ffi::c_int) as uintptr_t)
                    as *mut php_libxml_private_data_header;
                (*header)
                    .ns_hook
                    .expect(
                        "non-null function pointer",
                    )(header as *mut php_libxml_private_data_header, node);
            }
            if php_zend_type_core::ptr_is_present((*node).nsDef.is_null()) && php_zend_type_core::ptr_is_present((*node).doc.is_null()) {
                let mut ns: xmlNsPtr = (*node).nsDef as xmlNsPtr;
                let mut last: xmlNsPtr = ns;
                while php_zend_type_core::ptr_is_present((*last).next.is_null()) {
                    last = (*last).next as xmlNsPtr;
                }
                php_libxml_set_old_ns_list((*node).doc as xmlDocPtr, ns, last);
                (*node).nsDef = ::core::ptr::null_mut::<xmlNs>();
            }
            xmlFreeNode(node);
        }
        _ => {
            xmlFreeNode(node);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_node_free_list(mut node: xmlNodePtr) {
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        let mut curnode: xmlNodePtr = node;
        while php_zend_type_core::ptr_is_present(curnode.is_null()) {
            if php_zend_type_core::ptr_is_present((*curnode)._private.is_null()) {
                let mut next: xmlNodePtr = (*curnode).next as xmlNodePtr;
                xmlUnlinkNode(curnode);
                if (*curnode).type_0 as ::core::ffi::c_uint
                    == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut ptr: *const php_libxml_node_ptr = (*curnode)._private
                        as *const php_libxml_node_ptr;
                    if php_zend_type_core::ptr_is_present((*ptr)._private.is_null()) {
                        let mut obj: *const php_libxml_node_object = (*ptr)._private
                            as *const php_libxml_node_object;
                        if php_zend_type_core::ptr_is_absent((*obj).document.is_null())
                            || ((*(*obj).document).class_type() as ::core::ffi::c_int)
                                < PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int
                        {
                            if LIBXML_VERSION < 21300 as ::core::ffi::c_int
                                && php_zend_type_core::ptr_is_absent((*curnode).doc.is_null()) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                            {
                                let mut dummy: xmlDoc = _xmlDoc {
                                    _private: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                    type_0: 0 as xmlElementType,
                                    name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                    children: ::core::ptr::null_mut::<_xmlNode>(),
                                    last: ::core::ptr::null_mut::<_xmlNode>(),
                                    parent: ::core::ptr::null_mut::<_xmlNode>(),
                                    next: ::core::ptr::null_mut::<_xmlNode>(),
                                    prev: ::core::ptr::null_mut::<_xmlNode>(),
                                    doc: ::core::ptr::null_mut::<_xmlDoc>(),
                                    compression: 0,
                                    standalone: 0,
                                    intSubset: ::core::ptr::null_mut::<_xmlDtd>(),
                                    extSubset: ::core::ptr::null_mut::<_xmlDtd>(),
                                    oldNs: ::core::ptr::null_mut::<_xmlNs>(),
                                    version: ::core::ptr::null::<xmlChar>(),
                                    encoding: ::core::ptr::null::<xmlChar>(),
                                    ids: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                    refs: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                    URL: ::core::ptr::null::<xmlChar>(),
                                    charset: 0,
                                    dict: ::core::ptr::null_mut::<_xmlDict>(),
                                    psvi: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                    parseFlags: 0,
                                    properties: 0,
                                };
                                memset(
                                    &raw mut dummy as *mut ::core::ffi::c_void,
                                    0 as ::core::ffi::c_int,
                                    ::core::mem::size_of::<xmlDoc>() as size_t,
                                );
                                dummy.type_0 = XML_DOCUMENT_NODE;
                                (*curnode).doc = &raw mut dummy as *mut _xmlDoc;
                                xmlReconciliateNs((*curnode).doc as xmlDocPtr, curnode);
                                (*curnode).doc = ::core::ptr::null_mut::<_xmlDoc>();
                                if php_zend_type_core::ptr_is_present(dummy.oldNs.is_null()) {
                                    let mut old: xmlNsPtr = (*curnode).nsDef as xmlNsPtr;
                                    (*curnode).nsDef = dummy.oldNs as *mut xmlNs;
                                    (*dummy.oldNs).next = old as *mut _xmlNs;
                                }
                            } else {
                                xmlReconciliateNs((*curnode).doc as xmlDocPtr, curnode);
                            }
                        }
                    }
                }
                curnode = next;
            } else {
                node = curnode;
                let mut current_block_30: u64;
                match (*node).type_0 as ::core::ffi::c_uint {
                    5 | 12 => {
                        current_block_30 = 14136749492126903395;
                    }
                    17 => {
                        php_libxml_unlink_entity_decl(node as xmlEntityPtr);
                        current_block_30 = 14136749492126903395;
                    }
                    2 => {
                        if php_zend_type_core::ptr_is_present((*node).doc.is_null())
                            && (*(node as xmlAttrPtr)).atype as ::core::ffi::c_uint
                                == XML_ATTRIBUTE_ID as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                        {
                            xmlRemoveID((*node).doc as xmlDocPtr, node as xmlAttrPtr);
                        }
                        current_block_30 = 9628170973398313459;
                    }
                    16 | 14 | 10 | 18 | 3 => {
                        current_block_30 = 9628170973398313459;
                    }
                    _ => {
                        php_libxml_node_free_list((*node).children as xmlNodePtr);
                        php_libxml_node_free_list((*node).properties as xmlNodePtr);
                        current_block_30 = 14136749492126903395;
                    }
                }
                match current_block_30 {
                    9628170973398313459 => {
                        php_libxml_node_free_list((*node).children as xmlNodePtr);
                    }
                    _ => {}
                }
                curnode = (*node).next as xmlNodePtr;
                xmlUnlinkNode(node);
                php_libxml_unregister_node(node);
                php_libxml_node_free(node);
            }
        }
    }
}
pub unsafe extern "C" fn zm_globals_ctor_libxml(
    mut libxml_globals_0: *mut zend_libxml_globals,
) {
    (*libxml_globals_0).stream_context.u1.type_info = IS_UNDEF as uint32_t;
    (*libxml_globals_0).error_buffer.s = ::core::ptr::null_mut::<zend_string>();
    (*libxml_globals_0).error_list = ::core::ptr::null_mut::<zend_llist>();
    (*libxml_globals_0).entity_loader_callback = empty_fcall_info_cache;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_get_stream_context() -> *mut php_stream_context {
    return (if !if zval_get_type(&raw mut libxml_globals.stream_context)
        as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        &raw mut libxml_globals.stream_context
    }
        .is_null()
    {
        zend_fetch_resource_ex(
            if zval_get_type(&raw mut libxml_globals.stream_context)
                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            {
                ::core::ptr::null_mut::<zval>()
            } else {
                &raw mut libxml_globals.stream_context
            },
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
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
}
unsafe extern "C" fn php_libxml_streams_IO_open_wrapper(
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    read_only: bool,
) -> *mut ::core::ffi::c_void {
    let mut ssbuf: php_stream_statbuf = _php_stream_statbuf {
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
    let mut resolved_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut path_to_open: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut is_escaped: bool = false_0 != 0;
    if !strstr(filename, b"%00\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"URI must not contain percent-encoded NUL bytes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return NULL_1;
    }
    let mut uri: *mut xmlURI = xmlParseURI(filename) as *mut xmlURI;
    if php_zend_type_core::ptr_is_present(uri.is_null())
        && (php_zend_type_core::ptr_is_absent((*uri).scheme.is_null())
            || xmlStrncmp(
                (*uri).scheme as *mut xmlChar,
                b"file\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                4 as ::core::ffi::c_int,
            ) == 0 as ::core::ffi::c_int)
    {
        resolved_path = xmlURIUnescapeString(
            filename,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
        );
        is_escaped = true_0 != 0;
    } else {
        resolved_path = filename as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(uri.is_null()) {
        xmlFreeURI(uri as xmlURIPtr);
    }
    if php_zend_type_core::ptr_is_absent(resolved_path.is_null()) {
        return NULL_1;
    }
    let mut wrapper: *mut php_stream_wrapper = php_stream_locate_url_wrapper(
        resolved_path,
        &raw mut path_to_open,
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(wrapper.is_null()) && php_zend_type_core::value_is_nonzero(read_only as ::core::ffi::c_int)
        && (*(*wrapper).wops).url_stat.is_some()
    {
        if (*(*wrapper).wops)
            .url_stat
            .expect(
                "non-null function pointer",
            )(
            wrapper,
            path_to_open,
            PHP_STREAM_URL_STAT_QUIET,
            &raw mut ssbuf,
            ::core::ptr::null_mut::<php_stream_context>(),
        ) == -(1 as ::core::ffi::c_int)
        {
            if is_escaped {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(resolved_path as *mut ::core::ffi::c_void);
            }
            return NULL_1;
        }
    }
    let mut context: *mut php_stream_context = php_libxml_get_stream_context();
    let mut ret_val: *mut php_stream = _php_stream_open_wrapper_ex(
        path_to_open,
        mode,
        0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
    );
    if php_zend_type_core::ptr_is_present(ret_val.is_null()) {
        (*ret_val).flags |= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
    }
    if is_escaped {
        xmlFree
            .expect(
                "non-null function pointer",
            )(resolved_path as *mut ::core::ffi::c_void);
    }
    return ret_val as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn php_libxml_streams_IO_open_read_wrapper(
    mut filename: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    return php_libxml_streams_IO_open_wrapper(
        filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        true_0 != 0,
    );
}
unsafe extern "C" fn php_libxml_streams_IO_open_write_wrapper(
    mut filename: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    return php_libxml_streams_IO_open_wrapper(
        filename,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        false_0 != 0,
    );
}
unsafe extern "C" fn php_libxml_streams_IO_read(
    mut context: *mut ::core::ffi::c_void,
    mut buffer: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return _php_stream_read(context as *mut php_stream, buffer, len as size_t)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn php_libxml_streams_IO_write(
    mut context: *mut ::core::ffi::c_void,
    mut buffer: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return _php_stream_write(context as *mut php_stream, buffer, len as size_t)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn php_libxml_streams_IO_close(
    mut context: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return _php_stream_free(context as *mut php_stream, PHP_STREAM_FREE_CLOSE);
}
unsafe extern "C" fn php_libxml_input_buffer_create_filename(
    mut URI: *const ::core::ffi::c_char,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = ::core::ptr::null_mut::<
        xmlParserInputBuffer,
    >();
    let mut context: *mut ::core::ffi::c_void = NULL_1;
    if libxml_globals.entity_loader_disabled {
        return ::core::ptr::null_mut::<xmlParserInputBuffer>();
    }
    if php_zend_type_core::ptr_is_absent(URI.is_null()) {
        return ::core::ptr::null_mut::<xmlParserInputBuffer>();
    }
    context = php_libxml_streams_IO_open_read_wrapper(URI);
    if php_zend_type_core::ptr_is_absent(context.is_null()) {
        return ::core::ptr::null_mut::<xmlParserInputBuffer>();
    }
    if enc as ::core::ffi::c_int == XML_CHAR_ENCODING_NONE as ::core::ffi::c_int {
        let mut s: *const php_stream = context as *mut php_stream;
        let mut charset: *mut zend_string = php_libxml_sniff_charset_from_stream(s);
        if php_zend_type_core::ptr_is_present(charset.is_null()) {
            enc = xmlParseCharEncoding(
                &raw mut (*charset).val as *mut ::core::ffi::c_char,
            );
            if enc as ::core::ffi::c_int <= XML_CHAR_ENCODING_NONE as ::core::ffi::c_int
            {
                enc = XML_CHAR_ENCODING_NONE;
            }
            zend_string_release_ex(charset as *mut zend_string, false_0 != 0);
        }
    }
    ret = xmlParserInputBufferCreateIO(
        Some(
            php_libxml_streams_IO_read
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        Some(
            php_libxml_streams_IO_close
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
        context,
        enc,
    );
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        php_libxml_streams_IO_close(context);
    }
    return ret;
}
unsafe extern "C" fn php_libxml_output_buffer_create_filename(
    mut URI: *const ::core::ffi::c_char,
    mut encoder: xmlCharEncodingHandlerPtr,
    mut compression: ::core::ffi::c_int,
) -> xmlOutputBufferPtr {
    ({
        let mut __x: ::core::ffi::c_int = compression as ::core::ffi::c_int;
    });
    let mut ret: xmlOutputBufferPtr = ::core::ptr::null_mut::<xmlOutputBuffer>();
    let mut puri: xmlURIPtr = ::core::ptr::null_mut::<xmlURI>();
    let mut context: *mut ::core::ffi::c_void = NULL_1;
    let mut unescaped: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(URI.is_null()) {
        if !strstr(URI, b"%00\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"URI must not contain percent-encoded NUL bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            puri = xmlParseURI(URI);
            if php_zend_type_core::ptr_is_present(puri.is_null()) {
                if php_zend_type_core::ptr_is_present((*puri).scheme.is_null()) {
                    unescaped = xmlURIUnescapeString(
                        URI,
                        0 as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
                xmlFreeURI(puri);
            }
            if php_zend_type_core::ptr_is_present(unescaped.is_null()) {
                context = php_libxml_streams_IO_open_write_wrapper(unescaped);
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(unescaped as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_absent(context.is_null()) {
                context = php_libxml_streams_IO_open_write_wrapper(URI);
            }
            if php_zend_type_core::ptr_is_present(context.is_null()) {
                ret = xmlOutputBufferCreateIO(
                    Some(
                        php_libxml_streams_IO_write
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *const ::core::ffi::c_char,
                                ::core::ffi::c_int,
                            ) -> ::core::ffi::c_int,
                    ),
                    Some(
                        php_libxml_streams_IO_close
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                            ) -> ::core::ffi::c_int,
                    ),
                    context,
                    encoder,
                );
                if php_zend_type_core::ptr_is_absent(ret.is_null()) {
                    php_libxml_streams_IO_close(context);
                } else {
                    return ret
                }
            }
        }
    }
    xmlCharEncCloseFunc(encoder as *mut xmlCharEncodingHandler);
    return ::core::ptr::null_mut::<xmlOutputBuffer>();
}
unsafe extern "C" fn php_libxml_free_error(mut ptr: *mut ::core::ffi::c_void) {
    xmlResetError(ptr as xmlErrorPtr);
}
unsafe extern "C" fn php_list_set_error_structure(
    mut error: *mut xmlError,
    mut msg: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
    mut column: ::core::ffi::c_int,
) {
    let mut error_copy: xmlError = _xmlError {
        domain: 0,
        code: 0,
        message: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        level: XML_ERR_NONE,
        file: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        line: 0,
        str1: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        str2: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        str3: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        int1: 0,
        int2: 0,
        ctxt: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        node: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut error_copy as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlError>() as size_t,
    );
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        ret = xmlCopyError(error as xmlErrorPtr, &raw mut error_copy);
    } else {
        error_copy.code = XML_ERR_INTERNAL_ERROR as ::core::ffi::c_int;
        error_copy.level = XML_ERR_ERROR;
        error_copy.line = line;
        error_copy.int2 = column;
        error_copy.message = xmlStrdup(msg as *const xmlChar)
            as *mut ::core::ffi::c_char;
        ret = 0 as ::core::ffi::c_int;
    }
    if ret == 0 as ::core::ffi::c_int {
        zend_llist_add_element(
            libxml_globals.error_list,
            &raw mut error_copy as *const ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn php_libxml_ctx_error_level(
    mut level: ::core::ffi::c_int,
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) {
    let mut parser: xmlParserCtxtPtr = ::core::ptr::null_mut::<xmlParserCtxt>();
    parser = ctx as xmlParserCtxtPtr;
    if php_zend_type_core::ptr_is_present(parser.is_null()) && php_zend_type_core::ptr_is_present((*parser).input.is_null()) {
        if !(*(*parser).input).filename.is_null() {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                level,
                b"%s in %s, line: %d\0" as *const u8 as *const ::core::ffi::c_char,
                msg,
                (*(*parser).input).filename,
                line,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                level,
                b"%s in Entity, line: %d\0" as *const u8 as *const ::core::ffi::c_char,
                msg,
                line,
            );
        }
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            msg,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_issue_error(
    mut level: ::core::ffi::c_int,
    mut msg: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
        php_list_set_error_structure(
            ::core::ptr::null_mut::<xmlError>(),
            msg,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            level,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            msg,
        );
    };
}
unsafe extern "C" fn php_libxml_internal_error_handler_ex(
    mut error_type: php_libxml_error_level,
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList<'_>,
    mut line: ::core::ffi::c_int,
    mut column: ::core::ffi::c_int,
) {
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut output: bool = false_0 != 0;
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut len: size_t = zend_vspprintf(
        &raw mut buf,
        0 as size_t,
        msg,
        ap.clone(),
    );
    let mut len_iter: size_t = len;
    while len_iter != 0
        && {
            len_iter = len_iter.wrapping_sub(1);
            *buf.offset(len_iter as isize) as ::core::ffi::c_int == '\n' as i32
        }
    {
        *buf.offset(len_iter as isize) = '\0' as i32 as ::core::ffi::c_char;
        output = true_0 != 0;
    }
    smart_str_appendl(&raw mut libxml_globals.error_buffer, buf, len);
    _efree(buf as *mut ::core::ffi::c_void);
    if output {
        if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
            php_list_set_error_structure(
                ::core::ptr::null_mut::<xmlError>(),
                &raw mut (*libxml_globals.error_buffer.s).val
                    as *mut ::core::ffi::c_char,
                line,
                column,
            );
        } else if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            match error_type as ::core::ffi::c_uint {
                1 => {
                    php_libxml_ctx_error_level(
                        E_WARNING,
                        ctx,
                        &raw mut (*libxml_globals.error_buffer.s).val
                            as *mut ::core::ffi::c_char,
                        line,
                    );
                }
                2 => {
                    php_libxml_ctx_error_level(
                        E_NOTICE,
                        ctx,
                        &raw mut (*libxml_globals.error_buffer.s).val
                            as *mut ::core::ffi::c_char,
                        line,
                    );
                }
                _ => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*libxml_globals.error_buffer.s).val
                            as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        smart_str_free(&raw mut libxml_globals.error_buffer);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_error_handler_va(
    mut error_type: php_libxml_error_level,
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList<'_>,
) {
    let mut line: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut column: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut parser: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if error_type as ::core::ffi::c_uint
        != PHP_LIBXML_ERROR as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(parser.is_null()) && php_zend_type_core::ptr_is_present((*parser).input.is_null())
    {
        line = (*(*parser).input).line;
        column = (*(*parser).input).col;
    }
    php_libxml_internal_error_handler_ex(
        error_type,
        ctx,
        msg,
        ap,
        line,
        column,
    );
}
unsafe extern "C" fn php_libxml_external_entity_loader(
    mut URL: *const ::core::ffi::c_char,
    mut ID: *const ::core::ffi::c_char,
    mut context: xmlParserCtxtPtr,
) -> xmlParserInputPtr {
    let mut ret: xmlParserInputPtr = ::core::ptr::null_mut::<xmlParserInput>();
    let mut resource: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ctxzv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut params: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    if php_zend_type_core::ptr_is_absent(libxml_globals.entity_loader_callback.function_handler.is_null()) {
        return php_libxml_default_entity_loader
            .expect("non-null function pointer")(URL, ID, context);
    }
    if php_zend_type_core::ptr_is_present(ID.is_null()) {
        let mut _s: *const ::core::ffi::c_char = ID;
        let mut __z: *mut zval = (&raw mut params as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        params[0 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(URL.is_null()) {
        let mut _s_0: *const ::core::ffi::c_char = URL;
        let mut __z_0: *mut zval = (&raw mut params as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        params[1 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    }
    ctxzv = (&raw mut params as *mut zval).offset(2 as ::core::ffi::c_int as isize)
        as *mut zval;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 4 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(4 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(4 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = ctxzv;
    (*__z_1).value.arr = __arr as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    if php_zend_type_core::ptr_is_absent((*context).directory.is_null()) {
        add_assoc_null_ex(
            ctxzv,
            b"directory\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
    } else {
        add_assoc_string_ex(
            ctxzv,
            b"directory\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            (*context).directory,
        );
    }
    if php_zend_type_core::ptr_is_absent((*context).intSubName.is_null()) {
        add_assoc_null_ex(
            ctxzv,
            b"intSubName\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
    } else {
        add_assoc_string_ex(
            ctxzv,
            b"intSubName\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            (*context).intSubName as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent((*context).extSubURI.is_null()) {
        add_assoc_null_ex(
            ctxzv,
            b"extSubURI\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
    } else {
        add_assoc_string_ex(
            ctxzv,
            b"extSubURI\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            (*context).extSubURI as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent((*context).extSubSystem.is_null()) {
        add_assoc_null_ex(
            ctxzv,
            b"extSubSystem\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
    } else {
        add_assoc_string_ex(
            ctxzv,
            b"extSubSystem\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
            (*context).extSubSystem as *mut ::core::ffi::c_char,
        );
    }
    zend_call_known_fcc(
        &raw mut libxml_globals.entity_loader_callback,
        &raw mut retval,
        3 as uint32_t,
        &raw mut params as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
        php_libxml_ctx_error(
            context as *mut ::core::ffi::c_void,
            b"Call to user entity loader callback '%s' has failed\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*libxml_globals.entity_loader_callback.function_handler)
                .common
                .function_name)
                .val as *mut ::core::ffi::c_char,
        );
    } else {
        let mut current_block_80: u64;
        if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_STRING {
            current_block_80 = 14597225903802316015;
        } else if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_RESOURCE {
            let mut stream: *mut php_stream = zend_fetch_resource2_ex(
                &raw mut retval,
                ::core::ptr::null::<::core::ffi::c_char>(),
                php_file_le_stream(),
                php_file_le_pstream(),
            ) as *mut php_stream;
            if php_zend_type_core::ptr_is_absent(stream.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                let mut callable: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                zend_get_callable_zval_from_fcc(
                    &raw mut libxml_globals.entity_loader_callback,
                    &raw mut callable,
                );
                let mut callable_name: *mut zend_string = zend_get_callable_name(
                    &raw mut callable,
                );
                let mut func_name: *mut zend_string = get_active_function_or_method_name();
                zend_type_error(
                    b"%s(): The user entity loader callback \"%s\" has returned a resource, but it is not a stream\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*func_name).val as *mut ::core::ffi::c_char,
                    &raw mut (*callable_name).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(func_name as *mut zend_string);
                zend_string_release(callable_name as *mut zend_string);
                zval_ptr_dtor(&raw mut callable);
            } else {
                let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
                let mut pib: xmlParserInputBufferPtr = xmlAllocParserInputBuffer(enc);
                if php_zend_type_core::ptr_is_absent(pib.is_null()) {
                    php_libxml_ctx_error(
                        context as *mut ::core::ffi::c_void,
                        b"Could not allocate parser input buffer\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                } else {
                    zend_gc_addref(&raw mut (*(*stream).res).gc);
                    (*pib).context = stream as *mut ::core::ffi::c_void;
                    (*pib).readcallback = Some(
                        php_libxml_streams_IO_read
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut ::core::ffi::c_char,
                                ::core::ffi::c_int,
                            ) -> ::core::ffi::c_int,
                    ) as xmlInputReadCallback;
                    (*pib).closecallback = Some(
                        php_libxml_streams_IO_close
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                            ) -> ::core::ffi::c_int,
                    ) as xmlInputCloseCallback;
                    ret = xmlNewIOInputStream(context, pib, enc);
                    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
                        xmlFreeParserInputBuffer(pib);
                    }
                }
            }
            current_block_80 = 1352918242886884122;
        } else if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_NULL {
            if try_convert_to_string(&raw mut retval) {
                current_block_80 = 14597225903802316015;
            } else {
                current_block_80 = 1352918242886884122;
            }
        } else {
            current_block_80 = 1352918242886884122;
        }
        match current_block_80 {
            14597225903802316015 => {
                resource = &raw mut (*retval.value.str_0).val
                    as *mut ::core::ffi::c_char;
            }
            _ => {}
        }
    }
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        if php_zend_type_core::ptr_is_absent(resource.is_null()) {
            if php_zend_type_core::ptr_is_absent(ID.is_null()) {
                php_libxml_ctx_error(
                    context as *mut ::core::ffi::c_void,
                    b"Failed to load external entity because the resolver function returned null\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                php_libxml_ctx_error(
                    context as *mut ::core::ffi::c_void,
                    b"Failed to load external entity \"%s\"\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ID,
                );
            }
        } else {
            ret = xmlNewInputFromFile(context, resource);
        }
    }
    zval_ptr_dtor(
        (&raw mut params as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut params as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut params as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor(&raw mut retval);
    return ret;
}
unsafe extern "C" fn php_libxml_pre_ext_ent_loader(
    mut URL: *const ::core::ffi::c_char,
    mut ID: *const ::core::ffi::c_char,
    mut context: xmlParserCtxtPtr,
) -> xmlParserInputPtr {
    if *__xmlGenericError()
        == Some(
            php_libxml_error_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ) && php_zend_type_core::value_is_nonzero(core_globals.modules_activated as ::core::ffi::c_int)
    {
        return php_libxml_external_entity_loader(URL, ID, context)
    } else {
        return php_libxml_default_entity_loader
            .expect("non-null function pointer")(URL, ID, context)
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_pretend_ctx_error_ex(
    mut file: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
    mut column: ::core::ffi::c_int,
    mut msg: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaList<'_>;
    args_0 = args.clone();
    php_libxml_internal_error_handler_ex(
        PHP_LIBXML_CTX_ERROR,
        NULL_1,
        msg,
        args_0,
        line,
        column,
    );
    if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
        let mut last: xmlErrorPtr = zend_llist_get_last(libxml_globals.error_list)
            as xmlErrorPtr;
        if php_zend_type_core::ptr_is_present(last.is_null()) && php_zend_type_core::ptr_is_absent((*last).file.is_null()) {
            (*last).file = strdup(file);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_ctx_error(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaList<'_>;
    args_0 = args.clone();
    php_libxml_error_handler_va(PHP_LIBXML_CTX_ERROR, ctx, msg, args_0);
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_ctx_warning(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaList<'_>;
    args_0 = args.clone();
    php_libxml_error_handler_va(PHP_LIBXML_CTX_WARNING, ctx, msg, args_0);
}
unsafe extern "C" fn php_libxml_structured_error_handler(
    mut userData: *mut ::core::ffi::c_void,
    mut error: xmlErrorPtr,
) {
    php_list_set_error_structure(
        error as *mut xmlError,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_error_handler(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaList<'_>;
    args_0 = args.clone();
    php_libxml_error_handler_va(PHP_LIBXML_ERROR, ctx, msg, args_0);
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_initialize() {
    if !php_libxml_initialized {
        xmlInitParser();
        php_libxml_default_entity_loader = xmlGetExternalEntityLoader();
        xmlSetExternalEntityLoader(
            Some(
                php_libxml_pre_ext_ent_loader
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                        xmlParserCtxtPtr,
                    ) -> xmlParserInputPtr,
            ),
        );
        _zend_hash_init(
            &raw mut php_libxml_exports,
            0 as uint32_t,
            None,
            1 as ::core::ffi::c_int != 0,
        );
        php_libxml_initialized = true_0 != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_shutdown() {
    if php_libxml_initialized {
        xmlRelaxNGCleanupTypes();
        zend_hash_destroy(&raw mut php_libxml_exports);
        xmlSetExternalEntityLoader(php_libxml_default_entity_loader);
        php_libxml_initialized = false_0 != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_switch_context(
    mut context: *const zval,
    mut oldcontext: *mut zval,
) {
    if php_zend_type_core::ptr_is_present(oldcontext.is_null()) {
        let mut _z1: *mut zval = oldcontext;
        let mut _z2: *const zval = &raw mut libxml_globals.stream_context;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
    if php_zend_type_core::ptr_is_present(context.is_null()) {
        let mut _z1_0: *mut zval = &raw mut libxml_globals.stream_context;
        let mut _z2_0: *const zval = context;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
    }
}
pub unsafe extern "C" fn zm_startup_libxml(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    php_libxml_initialize();
    register_libxml_symbols(module_number);
    libxmlerror_class_entry = register_class_LibXMLError();
    if php_zend_type_core::ptr_is_present(sapi_module.name.is_null()) {
        static mut supported_sapis: [*const ::core::ffi::c_char; 3] = [
            b"cgi-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
            b"litespeed\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        ];
        let mut sapi_name: *const *const ::core::ffi::c_char = ::core::ptr::null::<
            *const ::core::ffi::c_char,
        >();
        sapi_name = &raw const supported_sapis as *const *const ::core::ffi::c_char;
        while php_zend_type_core::ptr_is_present((*sapi_name).is_null()) {
            if strcmp(sapi_module.name, *sapi_name) == 0 as ::core::ffi::c_int {
                php_libxml_per_request_initialization = false_0 != 0;
                break;
            } else {
                sapi_name = sapi_name.offset(1);
            }
        }
    }
    if !php_libxml_per_request_initialization {
        xmlSetGenericErrorFunc(
            NULL_1,
            Some(
                php_libxml_error_handler
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                        ...
                    ) -> (),
            ),
        );
        xmlParserInputBufferCreateFilenameDefault(
            Some(
                php_libxml_input_buffer_create_filename
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        xmlCharEncoding,
                    ) -> xmlParserInputBufferPtr,
            ),
        );
        xmlOutputBufferCreateFilenameDefault(
            Some(
                php_libxml_output_buffer_create_filename
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        xmlCharEncodingHandlerPtr,
                        ::core::ffi::c_int,
                    ) -> xmlOutputBufferPtr,
            ),
        );
    }
    php_libxml_register_image_svg_handler();
    return SUCCESS;
}
pub unsafe extern "C" fn zm_activate_libxml(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if php_libxml_per_request_initialization {
        xmlSetGenericErrorFunc(
            NULL_1,
            Some(
                php_libxml_error_handler
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                        ...
                    ) -> (),
            ),
        );
        xmlParserInputBufferCreateFilenameDefault(
            Some(
                php_libxml_input_buffer_create_filename
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        xmlCharEncoding,
                    ) -> xmlParserInputBufferPtr,
            ),
        );
        xmlOutputBufferCreateFilenameDefault(
            Some(
                php_libxml_output_buffer_create_filename
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        xmlCharEncodingHandlerPtr,
                        ::core::ffi::c_int,
                    ) -> xmlOutputBufferPtr,
            ),
        );
    }
    libxml_globals.entity_loader_disabled = false_0 != 0;
    return SUCCESS;
}
pub unsafe extern "C" fn zm_deactivate_libxml(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(libxml_globals.entity_loader_callback.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut libxml_globals.entity_loader_callback);
    }
    return SUCCESS;
}
pub unsafe extern "C" fn zm_shutdown_libxml(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if !php_libxml_per_request_initialization {
        xmlSetGenericErrorFunc(NULL_1, None);
        xmlParserInputBufferCreateFilenameDefault(None);
        xmlOutputBufferCreateFilenameDefault(None);
    }
    php_libxml_shutdown();
    return php_libxml_unregister_image_svg_handler();
}
pub unsafe extern "C" fn php_libxml_post_deactivate() -> zend_result {
    if php_libxml_per_request_initialization {
        xmlSetGenericErrorFunc(NULL_1, None);
        xmlParserInputBufferCreateFilenameDefault(None);
        xmlOutputBufferCreateFilenameDefault(None);
    }
    xmlSetStructuredErrorFunc(NULL_1, None);
    libxml_globals.stream_context.u1.type_info = IS_UNDEF as uint32_t;
    smart_str_free(&raw mut libxml_globals.error_buffer);
    if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
        zend_llist_destroy(libxml_globals.error_list);
        _efree(libxml_globals.error_list as *mut ::core::ffi::c_void);
        libxml_globals.error_list = ::core::ptr::null_mut::<zend_llist>();
    }
    xmlResetLastError();
    return SUCCESS;
}
unsafe extern "C" fn zm_info_libxml(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"libXML support\0" as *const u8 as *const ::core::ffi::c_char,
        b"active\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"libXML Compiled Version\0" as *const u8 as *const ::core::ffi::c_char,
        LIBXML_DOTTED_VERSION.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"libXML Loaded Version\0" as *const u8 as *const ::core::ffi::c_char,
        *__xmlParserVersion() as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"libXML streams\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_set_streams_context(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_41: u64;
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
                if !zend_parse_arg_resource(
                    _arg,
                    &raw mut arg,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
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
    if !if php_zend_type_core::ptr_is_present(arg.is_null()) {
        zend_fetch_resource_ex(
            arg,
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
    }
        .is_null()
    {
        if !(zval_get_type(&raw mut libxml_globals.stream_context) as ::core::ffi::c_int
            == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut libxml_globals.stream_context);
        }
        let mut _z1: *mut zval = &raw mut libxml_globals.stream_context;
        let mut _z2: *const zval = arg;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_uses_internal_errors() -> bool {
    return *__xmlStructuredError()
        == Some(
            php_libxml_structured_error_handler
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
        );
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_use_internal_errors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut use_errors: bool = false;
    let mut use_errors_is_null: bool = true_0 != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_42: u64;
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
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_bool(
                    _arg,
                    &raw mut use_errors,
                    &raw mut use_errors_is_null,
                    1 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_BOOL as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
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
    let mut retval: bool = php_libxml_uses_internal_errors();
    if use_errors_is_null {
        (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(retval as ::core::ffi::c_int) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    }
    if use_errors as ::core::ffi::c_int == false_0 {
        xmlSetStructuredErrorFunc(NULL_1, None);
        if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
            zend_llist_destroy(libxml_globals.error_list);
            _efree(libxml_globals.error_list as *mut ::core::ffi::c_void);
            libxml_globals.error_list = ::core::ptr::null_mut::<zend_llist>();
        }
    } else {
        xmlSetStructuredErrorFunc(
            NULL_1,
            Some(
                php_libxml_structured_error_handler
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
            ),
        );
        if php_zend_type_core::ptr_is_absent(libxml_globals.error_list.is_null()) {
            libxml_globals.error_list = (if 0 != 0 {
                if ::core::mem::size_of::<zend_llist>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_llist>() as usize <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_llist>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_llist>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_llist>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_llist>() as size_t)
            }) as *mut zend_llist;
            zend_llist_init(
                libxml_globals.error_list,
                ::core::mem::size_of::<xmlError>() as size_t,
                Some(
                    php_libxml_free_error
                        as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
                ),
                0 as ::core::ffi::c_uchar,
            );
        }
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(retval as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe extern "C" fn php_libxml_create_error_object(
    mut return_value: *mut zval,
    mut error: *const xmlError,
) {
    object_init_ex(return_value, libxmlerror_class_entry);
    add_property_long(
        return_value,
        b"level\0" as *const u8 as *const ::core::ffi::c_char,
        (*error).level as zend_long,
    );
    add_property_long(
        return_value,
        b"code\0" as *const u8 as *const ::core::ffi::c_char,
        (*error).code as zend_long,
    );
    add_property_long(
        return_value,
        b"column\0" as *const u8 as *const ::core::ffi::c_char,
        (*error).int2 as zend_long,
    );
    if php_zend_type_core::ptr_is_present((*error).message.is_null()) {
        add_property_string(
            return_value,
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            (*error).message,
        );
    } else {
        add_property_str(
            return_value,
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            zend_empty_string as *mut zend_string,
        );
    }
    if php_zend_type_core::ptr_is_present((*error).file.is_null()) {
        add_property_string(
            return_value,
            b"file\0" as *const u8 as *const ::core::ffi::c_char,
            (*error).file,
        );
    } else {
        add_property_str(
            return_value,
            b"file\0" as *const u8 as *const ::core::ffi::c_char,
            zend_empty_string as *mut zend_string,
        );
    }
    add_property_long(
        return_value,
        b"line\0" as *const u8 as *const ::core::ffi::c_char,
        (*error).line as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_get_last_error(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut error: *const xmlError = ::core::ptr::null::<xmlError>();
    if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
        error = zend_llist_get_last(libxml_globals.error_list) as *const xmlError;
    } else {
        error = xmlGetLastError() as *const xmlError;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        php_libxml_create_error_object(return_value, error);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_get_errors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if zend_llist_count(libxml_globals.error_list) as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(zend_llist_count(libxml_globals.error_list) as uint32_t)
                    as *mut zend_array
            }
        } else {
            _zend_new_array(zend_llist_count(libxml_globals.error_list) as uint32_t)
                as *mut zend_array
        };
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        let mut error: xmlErrorPtr = zend_llist_get_first(libxml_globals.error_list)
            as xmlErrorPtr;
        while php_zend_type_core::ptr_is_present(error.is_null())
            && (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long == 0
        {
            let mut z_error: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            php_libxml_create_error_object(&raw mut z_error, error as *const xmlError);
            add_next_index_zval(return_value, &raw mut z_error);
            error = zend_llist_get_next(libxml_globals.error_list) as xmlErrorPtr;
        }
    } else {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_clear_errors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    xmlResetLastError();
    if php_zend_type_core::ptr_is_present(libxml_globals.error_list.is_null()) {
        zend_llist_clean(libxml_globals.error_list);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_disable_entity_loader(mut disable: bool) -> bool {
    let mut old: bool = libxml_globals.entity_loader_disabled;
    libxml_globals.entity_loader_disabled = disable;
    return old;
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_disable_entity_loader(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut disable: bool = true_0 != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_42: u64;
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
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_bool(
                    _arg,
                    &raw mut disable,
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = (if php_libxml_disable_entity_loader(disable)
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_set_external_entity_loader(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_45: u64;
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
                current_block_45 = 16738040538446813684;
            } else {
                current_block_45 = 13797916685926291137;
            }
        } else {
            current_block_45 = 13797916685926291137;
        }
        match current_block_45 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_func(
                    _arg,
                    &raw mut fci,
                    &raw mut fcc,
                    1 as ::core::ffi::c_int != 0,
                    &raw mut _error,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_FUNC as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CALLBACK
                        };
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
    if php_zend_type_core::ptr_is_present(libxml_globals.entity_loader_callback.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut libxml_globals.entity_loader_callback);
    }
    if php_zend_type_core::value_is_nonzero(fci.size) {
        zend_fcc_dup(&raw mut libxml_globals.entity_loader_callback, &raw mut fcc);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_libxml_get_external_entity_loader(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_present(libxml_globals.entity_loader_callback.function_handler.is_null()) {
        zend_get_callable_zval_from_fcc(
            &raw mut libxml_globals.entity_loader_callback,
            return_value,
        );
        return;
    }
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_register_export(
    mut ce: *const zend_class_entry,
    mut export_function: php_libxml_export_node,
) -> *mut zval {
    php_libxml_initialize();
    return zend_hash_add_ptr(
        &raw mut php_libxml_exports,
        (*ce).name as *mut zend_string,
        ::core::mem::transmute::<
            php_libxml_export_node,
            *mut ::core::ffi::c_void,
        >(export_function),
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_import_node(mut object: *mut zval) -> xmlNodePtr {
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if zval_get_type(object) as ::core::ffi::c_int == IS_OBJECT {
        let mut ce: *const zend_class_entry = (*(*object).value.obj).ce;
        while php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
            ce = (*ce).c2rust_unnamed.parent;
        }
        let export_function: php_libxml_export_node = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            php_libxml_export_node,
        >(
            zend_hash_find_ptr(
                &raw mut php_libxml_exports,
                (*ce).name as *mut zend_string,
            ),
        );
        if export_function.is_some() {
            node = export_function.expect("non-null function pointer")(object)
                as xmlNodePtr;
        }
    }
    return node;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_increment_node_ptr(
    mut object: *mut php_libxml_node_object,
    mut node: xmlNodePtr,
    mut private_data: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_uint {
    let mut ret_refcount: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_present(object.is_null()) && php_zend_type_core::ptr_is_present(node.is_null()) {
        if php_zend_type_core::ptr_is_present((*object).node.is_null()) {
            if (*(*object).node).node == node {
                return (*(*object).node).refcount
            } else {
                php_libxml_decrement_node_ptr(object);
            }
        }
        if php_zend_type_core::ptr_is_present((*node)._private.is_null()) {
            (*object).node = (*node)._private as *mut php_libxml_node_ptr;
            (*(*object).node).refcount = (*(*object).node).refcount.wrapping_add(1);
            ret_refcount = (*(*object).node).refcount;
            if (*(*object).node)._private.is_null() {
                (*(*object).node)._private = private_data;
            }
        } else {
            (*object).node = (if 0 != 0 {
                if ::core::mem::size_of::<php_libxml_node_ptr>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_libxml_node_ptr>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<php_libxml_node_ptr>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<php_libxml_node_ptr>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<php_libxml_node_ptr>() as size_t)
            }) as *mut php_libxml_node_ptr;
            ret_refcount = 1 as ::core::ffi::c_uint;
            (*(*object).node).node = node;
            (*(*object).node).refcount = 1 as ::core::ffi::c_uint;
            (*(*object).node)._private = private_data;
            (*node)._private = (*object).node as *mut ::core::ffi::c_void;
        }
    }
    return ret_refcount;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_decrement_node_ptr_ref(
    mut ptr: *mut php_libxml_node_ptr,
) -> ::core::ffi::c_uint {
    (*ptr).refcount = (*ptr).refcount.wrapping_sub(1);
    let mut ret_refcount: ::core::ffi::c_uint = (*ptr).refcount;
    if ret_refcount == 0 as ::core::ffi::c_uint {
        if php_zend_type_core::ptr_is_present((*ptr).node.is_null()) {
            (*(*ptr).node)._private = NULL_1;
        }
        if php_zend_type_core::ptr_is_present((*ptr)._private.is_null()) {
            let mut object: *mut php_libxml_node_object = (*ptr)._private
                as *mut php_libxml_node_object;
            (*object).node = ::core::ptr::null_mut::<php_libxml_node_ptr>();
        }
        _efree(ptr as *mut ::core::ffi::c_void);
    }
    return ret_refcount;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_decrement_node_ptr(
    mut object: *mut php_libxml_node_object,
) -> ::core::ffi::c_uint {
    if php_zend_type_core::ptr_is_present(object.is_null()) && php_zend_type_core::ptr_is_present((*object).node.is_null()) {
        return php_libxml_decrement_node_ptr_ref((*object).node);
    }
    return 0 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_increment_doc_ref(
    mut object: *mut php_libxml_node_object,
    mut docp: xmlDocPtr,
) -> ::core::ffi::c_uint {
    let mut ret_refcount: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_present((*object).document.is_null()) {
        (*(*object).document).refcount = (*(*object).document).refcount.wrapping_add(1);
        ret_refcount = (*(*object).document).refcount;
    } else if php_zend_type_core::ptr_is_present(docp.is_null()) {
        ret_refcount = 1 as ::core::ffi::c_uint;
        (*object).document = (if 0 != 0 {
            if ::core::mem::size_of::<php_libxml_ref_obj>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<php_libxml_ref_obj>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<php_libxml_ref_obj>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<php_libxml_ref_obj>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<php_libxml_ref_obj>() as size_t)
        }) as *mut php_libxml_ref_obj;
        (*(*object).document).ptr = docp as *mut ::core::ffi::c_void;
        (*(*object).document).refcount = ret_refcount;
        (*(*object).document).doc_props = ::core::ptr::null_mut::<libxml_doc_props>();
        (*(*object).document).cache_tag.modification_nr = 1 as size_t;
        (*(*object).document).private_data = ::core::ptr::null_mut::<
            php_libxml_private_data_header,
        >();
        (*(*object).document)
            .set_class_type(PHP_LIBXML_CLASS_UNSET as php_libxml_class_type);
        (*(*object).document).handlers = &raw const php_libxml_default_document_handlers;
        (*(*object).document)
            .set_quirks_mode(PHP_LIBXML_NO_QUIRKS as php_libxml_quirks_mode);
    }
    return ret_refcount;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_decrement_doc_ref_directly(
    mut document: *mut php_libxml_ref_obj,
) -> ::core::ffi::c_uint {
    (*document).refcount = (*document).refcount.wrapping_sub(1);
    let mut ret_refcount: ::core::ffi::c_uint = (*document).refcount;
    if ret_refcount == 0 as ::core::ffi::c_uint {
        if php_zend_type_core::ptr_is_present((*document).private_data.is_null()) {
            (*(*document).private_data)
                .dtor
                .expect(
                    "non-null function pointer",
                )((*document).private_data as *mut php_libxml_private_data_header);
        }
        if php_zend_type_core::ptr_is_present((*document).ptr.is_null()) {
            xmlFreeDoc((*document).ptr as xmlDocPtr);
        }
        if php_zend_type_core::ptr_is_present((*document).doc_props.is_null()) {
            if !(*(*document).doc_props).classmap.is_null() {
                zend_hash_destroy((*(*document).doc_props).classmap);
                if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _efree_8(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _efree_16(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _efree_24(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _efree_32(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _efree_40(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _efree_48(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _efree_56(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _efree_64(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _efree_80(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _efree_96(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _efree_112(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _efree_128(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _efree_160(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _efree_192(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _efree_224(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _efree_256(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _efree_320(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _efree_384(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _efree_448(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _efree_512(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _efree_640(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _efree_768(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _efree_896(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _efree_1024(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _efree_1280(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _efree_1536(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _efree_1792(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _efree_2048(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _efree_2560(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
                        _efree_3072(
                            (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                        );
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _efree_large(
                            (*(*document).doc_props).classmap
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<HashTable>() as size_t,
                        );
                    } else {
                        _efree_huge(
                            (*(*document).doc_props).classmap
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<HashTable>() as size_t,
                        );
                    }
                } else {
                    _efree(
                        (*(*document).doc_props).classmap as *mut ::core::ffi::c_void,
                    );
                }
            }
            _efree((*document).doc_props as *mut ::core::ffi::c_void);
        }
        _efree(document as *mut ::core::ffi::c_void);
    }
    return ret_refcount;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_decrement_doc_ref(
    mut object: *mut php_libxml_node_object,
) -> ::core::ffi::c_uint {
    let mut ret_refcount: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_present(object.is_null()) && php_zend_type_core::ptr_is_present((*object).document.is_null()) {
        ret_refcount = php_libxml_decrement_doc_ref_directly((*object).document);
        (*object).document = ::core::ptr::null_mut::<php_libxml_ref_obj>();
    }
    return ret_refcount;
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_node_free_resource(mut node: xmlNodePtr) {
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return;
    }
    match (*node).type_0 as ::core::ffi::c_uint {
        9 | 13 => {}
        5 => {
            php_libxml_unregister_node(node);
            if php_zend_type_core::ptr_is_absent((*node).parent.is_null()) {
                php_libxml_node_free(node);
            }
        }
        _ => {
            if php_zend_type_core::ptr_is_absent((*node).parent.is_null())
                || (*node).type_0 as ::core::ffi::c_uint
                    == XML_NAMESPACE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    && php_zend_type_core::ptr_is_present((*node).doc.is_null())
                    && (*(node as xmlAttrPtr)).atype as ::core::ffi::c_uint
                        == XML_ATTRIBUTE_ID as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    xmlRemoveID((*node).doc as xmlDocPtr, node as xmlAttrPtr);
                }
                php_libxml_node_free_list((*node).children as xmlNodePtr);
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    php_libxml_node_free_list((*node).properties as xmlNodePtr);
                }
                php_libxml_unregister_node(node);
                php_libxml_node_free(node);
            } else {
                php_libxml_unregister_node(node);
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_node_decrement_resource(
    mut object: *mut php_libxml_node_object,
) {
    if php_zend_type_core::ptr_is_present(object.is_null()) && php_zend_type_core::ptr_is_present((*object).node.is_null()) {
        let mut obj_node: *mut php_libxml_node_ptr = (*object).node;
        let mut nodep: xmlNodePtr = (*obj_node).node;
        let mut ret_refcount: ::core::ffi::c_uint = php_libxml_decrement_node_ptr(
            object,
        );
        if ret_refcount == 0 as ::core::ffi::c_uint {
            php_libxml_node_free_resource(nodep);
        } else if object == (*obj_node)._private as *mut php_libxml_node_object {
            (*obj_node)._private = NULL_1;
        }
        (*object).node = ::core::ptr::null_mut::<php_libxml_node_ptr>();
    }
    if php_zend_type_core::ptr_is_present(object.is_null()) && php_zend_type_core::ptr_is_present((*object).document.is_null()) {
        php_libxml_decrement_doc_ref(object);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_libxml_attr_value(
    mut attr: *const xmlAttr,
    mut free_0: *mut bool,
) -> *mut xmlChar {
    *free_0 = false_0 != 0;
    if php_zend_type_core::ptr_is_absent((*attr).children.is_null()) {
        return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar;
    }
    if (*(*attr).children).type_0 as ::core::ffi::c_uint
        == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(*attr).children).next.is_null()
    {
        if (*(*attr).children).content.is_null() {
            return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar
        } else {
            return (*(*attr).children).content
        }
    }
    let mut value: *mut xmlChar = xmlNodeGetContent(attr as *const xmlNode);
    if php_zend_type_core::ptr_is_absent(value.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar;
    }
    *free_0 = true_0 != 0;
    return value;
}
unsafe extern "C" fn php_libxml_write_smart_str(
    mut context: *mut ::core::ffi::c_void,
    mut buffer: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut str: *mut smart_str = context as *mut smart_str;
    smart_str_appendl(str, buffer, len as size_t);
    return len;
}
unsafe extern "C" fn php_libxml_default_dump_doc_to_str(
    mut doc: xmlDocPtr,
    mut options: ::core::ffi::c_int,
    mut encoding: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut ctxt: xmlSaveCtxtPtr = xmlSaveToIO(
        Some(
            php_libxml_write_smart_str
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        None,
        &raw mut str as *mut ::core::ffi::c_void,
        encoding,
        options,
    );
    if php_zend_type_core::ptr_is_absent(ctxt.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut status: ::core::ffi::c_long = xmlSaveDoc(ctxt, doc);
    status |= xmlSaveClose(ctxt) as ::core::ffi::c_long;
    if status < 0 as ::core::ffi::c_long {
        smart_str_free_ex(&raw mut str, false_0 != 0);
        return ::core::ptr::null_mut::<zend_string>();
    }
    return smart_str_extract(&raw mut str);
}
unsafe extern "C" fn php_libxml_default_dump_node_to_str(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut format: bool,
    mut encoding: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut buf: xmlOutputBufferPtr = xmlOutputBufferCreateIO(
        Some(
            php_libxml_write_smart_str
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        None,
        &raw mut str as *mut ::core::ffi::c_void,
        ::core::ptr::null_mut::<xmlCharEncodingHandler>(),
    );
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    xmlNodeDumpOutput(
        buf,
        doc,
        node,
        0 as ::core::ffi::c_int,
        format as ::core::ffi::c_int,
        encoding,
    );
    if xmlOutputBufferFlush(buf) < 0 as ::core::ffi::c_int {
        smart_str_free_ex(&raw mut str, false_0 != 0);
        xmlOutputBufferClose(buf);
        return ::core::ptr::null_mut::<zend_string>();
    }
    xmlOutputBufferClose(buf);
    return smart_str_extract(&raw mut str);
}
unsafe extern "C" fn php_libxml_default_dump_doc_to_file(
    mut filename: *const ::core::ffi::c_char,
    mut doc: xmlDocPtr,
    mut format: bool,
    mut encoding: *const ::core::ffi::c_char,
) -> zend_long {
    return xmlSaveFormatFileEnc(filename, doc, encoding, format as ::core::ffi::c_int)
        as zend_long;
}
unsafe extern "C" fn php_libxml_dump_node_to_file(
    mut filename: *const ::core::ffi::c_char,
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut format: bool,
    mut encoding: *const ::core::ffi::c_char,
) -> zend_long {
    let mut outbuf: xmlOutputBufferPtr = xmlOutputBufferCreateFilename(
        filename,
        ::core::ptr::null_mut::<xmlCharEncodingHandler>(),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(outbuf.is_null()) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    xmlNodeDumpOutput(
        outbuf,
        doc,
        node,
        0 as ::core::ffi::c_int,
        format as ::core::ffi::c_int,
        encoding,
    );
    return xmlOutputBufferClose(outbuf) as zend_long;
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
        current_block_11 = 4643326483748493499;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 4643326483748493499;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        4643326483748493499 => {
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
pub const PHP_LIBXML_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
pub const LIBXML_NS_TAG_HOOK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut arginfo_libxml_set_streams_context: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_libxml_use_internal_errors: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_libxml_get_last_error: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_libxml_get_errors: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_libxml_clear_errors: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_libxml_disable_entity_loader: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_libxml_set_external_entity_loader: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_libxml_get_external_entity_loader: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
pub static mut ext_functions: [zend_function_entry; 9] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 9];
unsafe extern "C" fn register_libxml_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"LIBXML_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        20914 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LIBXML_DOTTED_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"2.9.14\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LIBXML_LOADED_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        *__xmlParserVersion() as *mut ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_RECOVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_RECOVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NOENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_NOENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_DTDLOAD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_DTDLOAD as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_DTDATTR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_DTDATTR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_DTDVALID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_DTDVALID as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NOERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_NOERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NOWARNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_NOWARNING as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NOBLANKS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_NOBLANKS as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_XINCLUDE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_XINCLUDE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NSCLEAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_NSCLEAN as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NOCDATA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_NOCDATA as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NONET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_NONET as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_PEDANTIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_PEDANTIC as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_COMPACT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_COMPACT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NOXMLDECL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_SAVE_NO_DECL as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_PARSEHUGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_HUGE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_BIGLINES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_PARSE_BIG_LINES as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_NOEMPTYTAG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_SCHEMA_CREATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_SCHEMA_VAL_VC_I_CREATE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_HTML_NOIMPLIED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        HTML_PARSE_NOIMPLIED as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_HTML_NODEFDTD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        HTML_PARSE_NODEFDTD as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_ERR_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERR_NONE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_ERR_WARNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERR_WARNING as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_ERR_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERR_ERROR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LIBXML_ERR_FATAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERR_FATAL as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut attribute_Deprecated_func_libxml_disable_entity_loader_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"libxml_disable_entity_loader\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_libxml_disable_entity_loader_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh0 = (*(&raw mut (*attribute_Deprecated_func_libxml_disable_entity_loader_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_libxml_disable_entity_loader_0_arg1_str: *mut zend_string = zend_string_init(
        b"as external entity loading is disabled by default\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"as external entity loading is disabled by default\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_libxml_disable_entity_loader_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_0: *mut zend_string = attribute_Deprecated_func_libxml_disable_entity_loader_0_arg1_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh1 = (*(&raw mut (*attribute_Deprecated_func_libxml_disable_entity_loader_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
}
unsafe extern "C" fn register_class_LibXMLError() -> *mut zend_class_entry {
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
        b"LibXMLError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"LibXMLError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    let mut property_level_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_level_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_level_name: *mut zend_string = zend_string_init(
        b"level\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_level_name,
        &raw mut property_level_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_level_name as *mut zend_string);
    let mut property_code_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_code_default_value.u1.type_info = IS_UNDEF as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_code_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_column_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_column_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_column_name: *mut zend_string = zend_string_init(
        b"column\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_column_name,
        &raw mut property_column_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_column_name as *mut zend_string);
    let mut property_message_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_message_default_value.u1.type_info = IS_UNDEF as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_message_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_file_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_file_default_value.u1.type_info = IS_UNDEF as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_file_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_line_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_line_default_value.u1.type_info = IS_UNDEF as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_line_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    return class_entry;
}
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
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    ext_functions = [
        _zend_function_entry {
            fname: b"libxml_set_streams_context\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_set_streams_context
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_set_streams_context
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
            fname: b"libxml_use_internal_errors\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_use_internal_errors
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_use_internal_errors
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
            fname: b"libxml_get_last_error\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_get_last_error
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_get_last_error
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
            fname: b"libxml_get_errors\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_get_errors
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_get_errors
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
            fname: b"libxml_clear_errors\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_clear_errors
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_clear_errors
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
            fname: b"libxml_disable_entity_loader\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_disable_entity_loader
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_disable_entity_loader
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"libxml_set_external_entity_loader\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_set_external_entity_loader
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_set_external_entity_loader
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
            fname: b"libxml_get_external_entity_loader\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_libxml_get_external_entity_loader
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_libxml_get_external_entity_loader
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
    arginfo_libxml_get_external_entity_loader = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_libxml_set_external_entity_loader = [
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
            name: b"resolver_function\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_libxml_disable_entity_loader = [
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
        _zend_internal_arg_info {
            name: b"disable\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"true\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_libxml_clear_errors = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
    arginfo_libxml_get_errors = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
    arginfo_libxml_get_last_error = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"LibXMLError\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
    arginfo_libxml_use_internal_errors = [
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
        _zend_internal_arg_info {
            name: b"use_errors\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
    arginfo_libxml_set_streams_context = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
            name: b"context\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
