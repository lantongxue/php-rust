pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type ssl_st = php_zend_layout::SslSt;
pub type x509_st = php_zend_layout::X509St;
pub type x509_store_ctx_st = php_zend_layout::X509StoreCtxSt;
pub type ssl_ctx_st = php_zend_layout::SslCtxSt;
#[repr(C)]
pub struct stack_st_X509_NAME {
    _private: [u8; 0],
}
pub type ssl_method_st = php_zend_layout::SslMethodSt;
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_add_ref(p: *mut zval);
    fn _convert_to_string(op: *mut zval);
    fn convert_to_long(op: *mut zval);
    fn zend_is_true(op: *const zval) -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn SSL_CTX_clear_options(ctx: *mut SSL_CTX, op: uint64_t) -> uint64_t;
    fn SSL_CTX_set_options(ctx: *mut SSL_CTX, op: uint64_t) -> uint64_t;
    fn SSL_CTX_set_cipher_list(
        _: *mut SSL_CTX,
        str: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_new(meth: *const SSL_METHOD) -> *mut SSL_CTX;
    fn SSL_CTX_use_PrivateKey_file(
        ctx: *mut SSL_CTX,
        file: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_use_certificate_chain_file(
        ctx: *mut SSL_CTX,
        file: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn SSL_load_client_CA_file(
        file: *const ::core::ffi::c_char,
    ) -> *mut stack_st_X509_NAME;
    fn SSL_CTX_set_verify(
        ctx: *mut SSL_CTX,
        mode: ::core::ffi::c_int,
        callback: SSL_verify_cb,
    );
    fn SSL_CTX_set_verify_depth(ctx: *mut SSL_CTX, depth: ::core::ffi::c_int);
    fn SSL_CTX_set_default_passwd_cb(ctx: *mut SSL_CTX, cb: Option<pem_password_cb>);
    fn SSL_CTX_set_default_passwd_cb_userdata(
        ctx: *mut SSL_CTX,
        u: *mut ::core::ffi::c_void,
    );
    fn SSL_CTX_set_session_id_context(
        ctx: *mut SSL_CTX,
        sid_ctx: *const ::core::ffi::c_uchar,
        sid_ctx_len: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_ctrl(
        ctx: *mut SSL_CTX,
        cmd: ::core::ffi::c_int,
        larg: ::core::ffi::c_long,
        parg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_long;
    fn TLS_server_method() -> *const SSL_METHOD;
    fn TLS_client_method() -> *const SSL_METHOD;
    fn SSL_CTX_set_client_CA_list(ctx: *mut SSL_CTX, name_list: *mut stack_st_X509_NAME);
    fn SSL_CTX_load_verify_locations(
        ctx: *mut SSL_CTX,
        CAfile: *const ::core::ffi::c_char,
        CApath: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn SSL_get_ex_data(
        ssl: *const SSL,
        idx: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn SSL_get_ex_data_X509_STORE_CTX_idx() -> ::core::ffi::c_int;
    static mut php_event_ssl_data_index: ::core::ffi::c_int;
    fn X509_STORE_CTX_get_ex_data(
        ctx: *const X509_STORE_CTX,
        idx: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn X509_STORE_CTX_get_error(ctx: *const X509_STORE_CTX) -> ::core::ffi::c_int;
    fn X509_STORE_CTX_get_current_cert(ctx: *const X509_STORE_CTX) -> *mut X509;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type _zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_object_get_properties_for_t = php_zend_layout::NominalObjectGetPropertiesFor;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = php_zend_layout::NominalObject;
pub type _zend_object = php_zend_layout::NominalObject;
pub type zval = php_zend_layout::NominalZval;
pub type _zval_struct = php_zend_layout::NominalZval;
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = php_zend_layout::NominalZendValue;
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = php_zend_layout::NominalFunction;
pub type _zend_function = php_zend_layout::NominalFunction;
pub type zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type _zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = php_zend_layout::NominalZifHandler;
pub type zend_execute_data = php_zend_layout::NominalExecuteData;
pub type _zend_execute_data = php_zend_layout::NominalExecuteData;
pub type zend_array = php_zend_layout::NominalArray;
pub type _zend_array = php_zend_layout::NominalArray;
pub type dtor_func_t = php_zend_layout::NominalDtorFunc;
pub type C2RustUnnamed_4 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = php_zend_layout::NominalOp;
pub type _zend_op = php_zend_layout::NominalOp;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type _zend_class_entry = php_zend_layout::NominalClassEntry;
pub type C2RustUnnamed_8 = php_zend_layout::NominalClassInfo;
pub type C2RustUnnamed_9 = php_zend_layout::NominalClassInfoInternal;
pub type C2RustUnnamed_10 = php_zend_layout::NominalClassInfoUser;
pub type HashTable = php_zend_layout::NominalArray;
pub type zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type _zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type _zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type _zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type zend_class_name = php_zend_layout::NominalClassName;
pub type _zend_class_name = php_zend_layout::NominalClassName;
pub type C2RustUnnamed_11 = php_zend_layout::NominalClassInterfaces;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type _zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type _zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type C2RustUnnamed_12 = php_zend_layout::NominalClassCreateObject;
pub type zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type _zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type _zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type zend_error_info = php_zend_layout::NominalErrorInfo;
pub type _zend_error_info = php_zend_layout::NominalErrorInfo;
pub type zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type _zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type _zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type C2RustUnnamed_13 = php_zend_layout::NominalClassParent;
pub type zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_op_array = php_zend_layout::NominalOpArray;
pub type _zend_op_array = php_zend_layout::NominalOpArray;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = php_zend_layout::NominalArgInfo;
pub type _zend_arg_info = php_zend_layout::NominalArgInfo;
pub type C2RustUnnamed_14 = php_zend_layout::NominalFunctionCommon;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = php_zend_layout::NominalReference;
pub type _zend_reference = php_zend_layout::NominalReference;
pub type zend_property_info_source_list = php_zend_layout::NominalPropertyInfoSourceList;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_compare_t = php_zend_layout::NominalObjectCompare;
pub type zend_object_do_operation_t = php_zend_layout::NominalObjectDoOperation;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t = php_zend_layout::NominalObjectGetDebugInfo;
pub type zend_object_count_elements_t = php_zend_layout::NominalObjectCountElements;
pub type zend_object_cast_t = php_zend_layout::NominalObjectCastObject;
pub type zend_object_get_class_name_t = php_zend_layout::NominalObjectGetClassName;
pub type zend_object_get_constructor_t = php_zend_layout::NominalObjectGetConstructor;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t = php_zend_layout::NominalObjectGetProperties;
pub type zend_object_unset_dimension_t = php_zend_layout::NominalObjectUnsetDimension;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t = php_zend_layout::NominalObjectWriteDimension;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t = php_zend_layout::NominalObjectCloneObj;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
pub type zend_bool = bool;
pub type X509 = x509_st;
pub type X509_STORE_CTX = x509_store_ctx_st;
pub type SSL = ssl_st;
pub type SSL_CTX = ssl_ctx_st;
pub type pem_password_cb = unsafe extern "C" fn(
    *mut ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type SSL_METHOD = ssl_method_st;
pub type SSL_verify_cb = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut X509_STORE_CTX) -> ::core::ffi::c_int,
>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const PHP_EVENT_OPT_VERIFY_CLIENT_ONCE: C2RustUnnamed_15 = 17;
pub const PHP_EVENT_OPT_REQUIRE_CLIENT_CERT: C2RustUnnamed_15 = 16;
pub const PHP_EVENT_OPT_CIPHER_SERVER_PREFERENCE: C2RustUnnamed_15 = 15;
pub const PHP_EVENT_OPT_NO_TLSv1_2: C2RustUnnamed_15 = 14;
pub const PHP_EVENT_OPT_NO_TLSv1_1: C2RustUnnamed_15 = 13;
pub const PHP_EVENT_OPT_NO_TLSv1: C2RustUnnamed_15 = 12;
pub const PHP_EVENT_OPT_NO_SSLv3: C2RustUnnamed_15 = 11;
pub const PHP_EVENT_OPT_NO_SSLv2: C2RustUnnamed_15 = 10;
pub const PHP_EVENT_OPT_CIPHERS: C2RustUnnamed_15 = 9;
pub const PHP_EVENT_OPT_VERIFY_DEPTH: C2RustUnnamed_15 = 8;
pub const PHP_EVENT_OPT_VERIFY_PEER: C2RustUnnamed_15 = 7;
pub const PHP_EVENT_OPT_ALLOW_SELF_SIGNED: C2RustUnnamed_15 = 6;
pub const PHP_EVENT_OPT_CA_PATH: C2RustUnnamed_15 = 5;
pub const PHP_EVENT_OPT_CA_FILE: C2RustUnnamed_15 = 4;
pub const PHP_EVENT_OPT_PASSPHRASE: C2RustUnnamed_15 = 3;
pub const PHP_EVENT_OPT_LOCAL_PK: C2RustUnnamed_15 = 2;
pub const PHP_EVENT_OPT_LOCAL_CERT: C2RustUnnamed_15 = 1;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const PHP_EVENT_TLSv12_SERVER_METHOD: C2RustUnnamed_16 = 12;
pub const PHP_EVENT_TLSv12_CLIENT_METHOD: C2RustUnnamed_16 = 11;
pub const PHP_EVENT_TLSv11_SERVER_METHOD: C2RustUnnamed_16 = 10;
pub const PHP_EVENT_TLSv11_CLIENT_METHOD: C2RustUnnamed_16 = 9;
pub const PHP_EVENT_TLS_SERVER_METHOD: C2RustUnnamed_16 = 8;
pub const PHP_EVENT_SSLv23_SERVER_METHOD: C2RustUnnamed_16 = 7;
pub const PHP_EVENT_SSLv3_SERVER_METHOD: C2RustUnnamed_16 = 6;
pub const PHP_EVENT_SSLv2_SERVER_METHOD: C2RustUnnamed_16 = 5;
pub const PHP_EVENT_TLS_CLIENT_METHOD: C2RustUnnamed_16 = 4;
pub const PHP_EVENT_SSLv23_CLIENT_METHOD: C2RustUnnamed_16 = 3;
pub const PHP_EVENT_SSLv3_CLIENT_METHOD: C2RustUnnamed_16 = 2;
pub const PHP_EVENT_SSLv2_CLIENT_METHOD: C2RustUnnamed_16 = 1;
pub type _php_event_ssl_context_t = php_zend_layout::PhpEventSslContext<HashTable, SSL_CTX, zend_object>;
pub type php_event_ssl_context_t = _php_event_ssl_context_t;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
pub const X509_FILETYPE_PEM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SSL_FILETYPE_PEM: ::core::ffi::c_int = X509_FILETYPE_PEM;
pub const SSL_OP_TLSEXT_PADDING: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 4 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_SAFARI_ECDHE_ECDSA_BUG: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 6 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS: uint64_t = (1 as ::core::ffi::c_int
    as uint64_t) << 11 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_CIPHER_SERVER_PREFERENCE: uint64_t = (1 as ::core::ffi::c_int
    as uint64_t) << 22 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_CRYPTOPRO_TLSEXT_BUG: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 31 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_ALL: uint64_t = SSL_OP_CRYPTOPRO_TLSEXT_BUG
    | SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS | SSL_OP_TLSEXT_PADDING
    | SSL_OP_SAFARI_ECDHE_ECDSA_BUG;
pub const SSL_VERIFY_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SSL_VERIFY_PEER: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const SSL_VERIFY_FAIL_IF_NO_PEER_CERT: ::core::ffi::c_int = 0x2
    as ::core::ffi::c_int;
pub const SSL_VERIFY_CLIENT_ONCE: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const SSL_CTRL_SET_MIN_PROTO_VERSION: ::core::ffi::c_int = 123 as ::core::ffi::c_int;
pub const SSL_CTRL_SET_MAX_PROTO_VERSION: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn php_event_ssl_context_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_ssl_context_t {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut php_event_ssl_context_t
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
}
pub const X509_V_ERR_DEPTH_ZERO_SELF_SIGNED_CERT: ::core::ffi::c_int = 18
    as ::core::ffi::c_int;
pub const X509_V_ERR_SELF_SIGNED_CERT_IN_CHAIN: ::core::ffi::c_int = 19
    as ::core::ffi::c_int;
unsafe extern "C" fn verify_callback(
    mut ok: ::core::ffi::c_int,
    mut ctx: *mut X509_STORE_CTX,
) -> ::core::ffi::c_int {
    let mut ssl: *mut SSL = ::core::ptr::null_mut::<SSL>();
    let mut err: ::core::ffi::c_int = 0;
    let mut ectx: *mut php_event_ssl_context_t = ::core::ptr::null_mut::<
        php_event_ssl_context_t,
    >();
    ssl = X509_STORE_CTX_get_ex_data(ctx, SSL_get_ex_data_X509_STORE_CTX_idx())
        as *mut SSL;
    ectx = SSL_get_ex_data(ssl, php_event_ssl_data_index)
        as *mut php_event_ssl_context_t;
    X509_STORE_CTX_get_current_cert(ctx);
    err = X509_STORE_CTX_get_error(ctx);
    if ok == 0
        && (err == X509_V_ERR_DEPTH_ZERO_SELF_SIGNED_CERT
            || err == X509_V_ERR_SELF_SIGNED_CERT_IN_CHAIN)
        && (*ectx).allow_self_signed as ::core::ffi::c_int != 0
    {
        ok = 1 as ::core::ffi::c_int;
    }
    return ok;
}
unsafe extern "C" fn passwd_callback(
    mut buf: *mut ::core::ffi::c_char,
    mut num: ::core::ffi::c_int,
    mut verify: ::core::ffi::c_int,
    mut data: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ht: *mut HashTable = data as *mut HashTable;
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    val = zend_hash_index_find(
        ht,
        PHP_EVENT_OPT_PASSPHRASE as ::core::ffi::c_int as zend_ulong,
    ) as *mut zval;
    if !val.is_null() {
        if (*(*val).value.str_0).len < (num - 1 as ::core::ffi::c_int) as size_t {
            memcpy(
                buf as *mut ::core::ffi::c_void,
                &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*(*val).value.str_0).len.wrapping_add(1 as size_t),
            );
            return (*(*val).value.str_0).len as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn set_ca(
    mut ctx: *mut SSL_CTX,
    mut cafile: *const ::core::ffi::c_char,
    mut capath: *const ::core::ffi::c_char,
) {
    if SSL_CTX_load_verify_locations(ctx, cafile, capath) == 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to set verify locations `%s' `%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            cafile,
            capath,
        );
    }
    if !cafile.is_null() {
        SSL_CTX_set_client_CA_list(ctx, SSL_load_client_CA_file(cafile));
    }
}
#[inline(always)]
unsafe extern "C" fn set_ciphers(
    mut ctx: *mut SSL_CTX,
    mut cipher_list: *const ::core::ffi::c_char,
) {
    if SSL_CTX_set_cipher_list(ctx, cipher_list) != 1 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed setting cipher list: `%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            cipher_list,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn _php_event_ssl_ctx_set_private_key(
    mut ctx: *mut SSL_CTX,
    mut private_key: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if !private_key.is_null() {
        let mut resolved_path_buff_pk: [::core::ffi::c_char; 4096] = [0; 4096];
        if !tsrm_realpath(
                private_key,
                &raw mut resolved_path_buff_pk as *mut ::core::ffi::c_char,
            )
            .is_null()
        {
            if SSL_CTX_use_PrivateKey_file(
                ctx,
                &raw mut resolved_path_buff_pk as *mut ::core::ffi::c_char,
                SSL_FILETYPE_PEM,
            ) != 1 as ::core::ffi::c_int
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to set private key file `%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut resolved_path_buff_pk as *mut ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return 0 as ::core::ffi::c_int;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _php_event_ssl_ctx_set_local_cert(
    mut ctx: *mut SSL_CTX,
    mut certfile: *const ::core::ffi::c_char,
    mut private_key: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut resolved_path_buff: [::core::ffi::c_char; 4096] = [0; 4096];
    if !tsrm_realpath(certfile, &raw mut resolved_path_buff as *mut ::core::ffi::c_char)
        .is_null()
    {
        if SSL_CTX_use_certificate_chain_file(
            ctx,
            &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
        ) != 1 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SSL_CTX_use_certificate_chain_file failed, file: `%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                certfile,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if !private_key.is_null() {
            if _php_event_ssl_ctx_set_private_key(ctx, private_key) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
        } else if SSL_CTX_use_PrivateKey_file(
            ctx,
            &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
            SSL_FILETYPE_PEM,
        ) != 1 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to set private key file `%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn set_ssl_ctx_options(mut ectx: *mut php_event_ssl_context_t) {
    let mut ctx: *mut SSL_CTX = (*ectx).ctx;
    let mut ht: *mut HashTable = (*ectx).ht;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut idx: zend_ulong = 0;
    let mut got_ciphers: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut verify_mode: ::core::ffi::c_int = SSL_VERIFY_NONE;
    let mut cafile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut capath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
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
    while _count > 0 as uint32_t {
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
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
        {
            idx = __h;
            key = __key;
            zv = _z;
            if key.is_null() {
                match idx {
                    1 => {
                        let mut zpk: *mut zval = ::core::ptr::null_mut::<zval>();
                        zpk = zend_hash_index_find(
                            ht,
                            PHP_EVENT_OPT_LOCAL_PK as ::core::ffi::c_int as zend_ulong,
                        ) as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(zv as *mut zval);
                        }
                        if !zpk.is_null() {
                            if zval_get_type(zpk) as ::core::ffi::c_int != IS_STRING {
                                _convert_to_string(zpk as *mut zval);
                            }
                        }
                        if !((zval_get_type(zv) as ::core::ffi::c_int
                            != 6 as ::core::ffi::c_int
                            || !zpk.is_null()
                                && zval_get_type(zpk) as ::core::ffi::c_int
                                    != 6 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            if zpk.is_null() {
                                _php_event_ssl_ctx_set_local_cert(
                                    ctx,
                                    &raw mut (*(*zv).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                            } else {
                                _php_event_ssl_ctx_set_local_cert(
                                    ctx,
                                    &raw mut (*(*zv).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*(*zpk).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    2 => {}
                    3 => {
                        if zval_get_type(zv) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(zv as *mut zval);
                        }
                        SSL_CTX_set_default_passwd_cb_userdata(
                            ctx,
                            ht as *mut ::core::ffi::c_void,
                        );
                        SSL_CTX_set_default_passwd_cb(
                            ctx,
                            Some(
                                passwd_callback
                                    as unsafe extern "C" fn(
                                        *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                        ::core::ffi::c_int,
                                        *mut ::core::ffi::c_void,
                                    ) -> ::core::ffi::c_int,
                            ),
                        );
                    }
                    4 => {
                        if zval_get_type(zv) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(zv as *mut zval);
                        }
                        cafile = &raw mut (*(*zv).value.str_0).val
                            as *mut ::core::ffi::c_char;
                    }
                    5 => {
                        if zval_get_type(zv) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(zv as *mut zval);
                        }
                        capath = &raw mut (*(*zv).value.str_0).val
                            as *mut ::core::ffi::c_char;
                    }
                    12 => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_DEPRECATED,
                            b"OPT_NO_TLSv1 is deprecated, use EventSslContext::setMinProtoVersion instead. Setting minimal protocol version to %d\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if zend_is_true(zv) as ::core::ffi::c_int != 0 {
                                TLS1_VERSION
                            } else {
                                0 as ::core::ffi::c_int
                            },
                        );
                        SSL_CTX_ctrl(
                            ctx,
                            SSL_CTRL_SET_MIN_PROTO_VERSION,
                            (if zend_is_true(zv) as ::core::ffi::c_int != 0 {
                                0x301 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }) as ::core::ffi::c_long,
                            NULL,
                        );
                    }
                    13 => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_DEPRECATED,
                            b"OPT_NO_TLSv1_1 is deprecated, use EventSslContext::setMinProtoVersion instead. Setting minimal protocol version to %d\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if zend_is_true(zv) as ::core::ffi::c_int != 0 {
                                TLS1_1_VERSION
                            } else {
                                0 as ::core::ffi::c_int
                            },
                        );
                        SSL_CTX_ctrl(
                            ctx,
                            SSL_CTRL_SET_MIN_PROTO_VERSION,
                            (if zend_is_true(zv) as ::core::ffi::c_int != 0 {
                                0x302 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }) as ::core::ffi::c_long,
                            NULL,
                        );
                    }
                    14 => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_DEPRECATED,
                            b"OPT_NO_TLSv1_2 is deprecated, use EventSslContext::setMinProtoVersion instead. Setting minimal protocol version to %d\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if zend_is_true(zv) as ::core::ffi::c_int != 0 {
                                TLS1_2_VERSION
                            } else {
                                0 as ::core::ffi::c_int
                            },
                        );
                        SSL_CTX_ctrl(
                            ctx,
                            SSL_CTRL_SET_MIN_PROTO_VERSION,
                            (if zend_is_true(zv) as ::core::ffi::c_int != 0 {
                                0x303 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }) as ::core::ffi::c_long,
                            NULL,
                        );
                    }
                    15 => {
                        if zend_is_true(zv) {
                            SSL_CTX_set_options(ctx, SSL_OP_CIPHER_SERVER_PREFERENCE);
                        } else {
                            SSL_CTX_clear_options(ctx, SSL_OP_CIPHER_SERVER_PREFERENCE);
                        }
                    }
                    6 => {
                        (*ectx).allow_self_signed = zend_is_true(zv);
                    }
                    7 => {
                        if zend_is_true(zv) {
                            verify_mode |= SSL_VERIFY_PEER;
                        } else {
                            verify_mode &= !SSL_VERIFY_PEER;
                        }
                    }
                    8 => {
                        convert_to_long(zv as *mut zval);
                        SSL_CTX_set_verify_depth(
                            ctx,
                            (*zv).value.lval as ::core::ffi::c_int,
                        );
                    }
                    9 => {
                        got_ciphers = 1 as ::core::ffi::c_int != 0;
                        if zval_get_type(zv) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(zv as *mut zval);
                        }
                        set_ciphers(
                            ctx,
                            &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
                        );
                    }
                    16 => {
                        if zend_is_true(zv) {
                            verify_mode |= SSL_VERIFY_FAIL_IF_NO_PEER_CERT;
                        }
                    }
                    17 => {
                        if zend_is_true(zv) {
                            verify_mode |= SSL_VERIFY_CLIENT_ONCE;
                        }
                    }
                    _ => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Unknown option %ld\0" as *const u8
                                as *const ::core::ffi::c_char,
                            idx,
                        );
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    SSL_CTX_set_verify(
        ctx,
        verify_mode,
        Some(
            verify_callback
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut X509_STORE_CTX,
                ) -> ::core::ffi::c_int,
        ),
    );
    if got_ciphers as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        set_ciphers(ctx, b"DEFAULT\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if !cafile.is_null() || !capath.is_null() {
        (*ectx).allow_self_signed = 0 as ::core::ffi::c_int != 0;
        set_ca(ctx, cafile, capath);
    }
}
#[inline(always)]
unsafe extern "C" fn get_ssl_method(mut in_method: zend_long) -> *mut SSL_METHOD {
    let mut method: *mut SSL_METHOD = ::core::ptr::null_mut::<SSL_METHOD>();
    match in_method {
        1 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SSLv2 support is not compiled into the OpenSSL library PHP is linked against\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<SSL_METHOD>();
        }
        2 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SSLv3 support is not compiled into the OpenSSL library PHP is linked against\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<SSL_METHOD>();
        }
        3 => {
            method = TLS_client_method() as *mut SSL_METHOD;
        }
        4 => {
            method = TLS_client_method() as *mut SSL_METHOD;
        }
        5 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SSLv2 support is not compiled into the OpenSSL library PHP is linked against\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<SSL_METHOD>();
        }
        6 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SSLv3 support is not compiled into the OpenSSL library PHP is linked against\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<SSL_METHOD>();
        }
        7 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"SSLv23_SERVER_METHOD is deprecated, use TLS_SERVER_METHOD instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            method = TLS_server_method() as *mut SSL_METHOD;
        }
        8 => {
            method = TLS_server_method() as *mut SSL_METHOD;
        }
        9 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"TLSv11_CLIENT_METHOD is deprecated, use TLS_CLIENT_METHOD instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            method = TLS_client_method() as *mut SSL_METHOD;
        }
        10 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"TLSv11_SERVER_METHOD is deprecated, use TLS_SERVER_METHOD instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            method = TLS_server_method() as *mut SSL_METHOD;
        }
        11 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"TLSv12_CLIENT_METHOD is deprecated, use TLS_CLIENT_METHOD instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            method = TLS_client_method() as *mut SSL_METHOD;
        }
        12 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"TLSv12_SERVER_METHOD is deprecated, use TLS_SERVER_METHOD instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            method = TLS_server_method() as *mut SSL_METHOD;
        }
        _ => return ::core::ptr::null_mut::<SSL_METHOD>(),
    }
    return method;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventSslContext___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ectx: *mut php_event_ssl_context_t = ::core::ptr::null_mut::<
        php_event_ssl_context_t,
    >();
    let mut ht_options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut in_method: zend_long = 0;
    let mut method: *mut SSL_METHOD = ::core::ptr::null_mut::<SSL_METHOD>();
    let mut ctx: *mut SSL_CTX = ::core::ptr::null_mut::<SSL_CTX>();
    let mut options: zend_long = SSL_OP_ALL as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lh\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut in_method,
        &raw mut ht_options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    method = get_ssl_method(in_method);
    if method.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid method passed: %ld\0" as *const u8 as *const ::core::ffi::c_char,
            in_method,
        );
        return;
    }
    ctx = SSL_CTX_new(method);
    if ctx.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Creation of a new SSL_CTX object failed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ectx = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null()
    {
        php_event_ssl_context_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
    (*ectx).ctx = ctx;
    (*ectx).ht = (if 0 != 0 {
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
        (*ectx).ht,
        zend_hash_num_elements(ht_options),
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_copy(
        (*ectx).ht,
        ht_options,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zval) -> ()>,
            copy_ctor_func_t,
        >(Some(zval_add_ref as unsafe extern "C" fn(*mut zval) -> ())),
    );
    SSL_CTX_set_options((*ectx).ctx, options as uint64_t);
    set_ssl_ctx_options(ectx);
    SSL_CTX_set_session_id_context(
        (*ectx).ctx,
        (*ectx).ctx as *mut ::core::ffi::c_void as *mut ::core::ffi::c_uchar,
        ::core::mem::size_of::<*mut SSL_CTX>() as ::core::ffi::c_uint,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventSslContext_setMinProtoVersion(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ectx: *mut php_event_ssl_context_t = ::core::ptr::null_mut::<
        php_event_ssl_context_t,
    >();
    let mut proto: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut proto,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ectx = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null()
    {
        php_event_ssl_context_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
    if SSL_CTX_ctrl(
        (*ectx).ctx,
        SSL_CTRL_SET_MIN_PROTO_VERSION,
        proto as ::core::ffi::c_long,
        NULL,
    ) == 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventSslContext_setMaxProtoVersion(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ectx: *mut php_event_ssl_context_t = ::core::ptr::null_mut::<
        php_event_ssl_context_t,
    >();
    let mut proto: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut proto,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ectx = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null()
    {
        php_event_ssl_context_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
    if SSL_CTX_ctrl(
        (*ectx).ctx,
        SSL_CTRL_SET_MAX_PROTO_VERSION,
        proto as ::core::ffi::c_long,
        NULL,
    ) == 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const TLS1_VERSION: ::core::ffi::c_int = 0x301 as ::core::ffi::c_int;
pub const TLS1_1_VERSION: ::core::ffi::c_int = 0x302 as ::core::ffi::c_int;
pub const TLS1_2_VERSION: ::core::ffi::c_int = 0x303 as ::core::ffi::c_int;
