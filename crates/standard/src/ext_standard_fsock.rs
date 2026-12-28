// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_codecvt = php_zend_layout::IoCodecvt;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_marker = php_zend_layout::IoMarker;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_try_assign_typed_ref_long(ref_0: *mut zend_reference, lval: zend_long) -> zend_result;
    fn zend_try_assign_typed_ref_empty_string(ref_0: *mut zend_reference) -> zend_result;
    fn zend_try_assign_typed_ref_str(
        ref_0: *mut zend_reference,
        str: *mut zend_string,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_double_slow(
        arg: *const zval,
        dest: *mut ::core::ffi::c_double,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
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
    fn _php_stream_xport_create(
        name: *const ::core::ffi::c_char,
        namelen: size_t,
        options: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        persistent_id: *const ::core::ffi::c_char,
        timeout: *mut timeval,
        context: *mut php_stream_context,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
    ) -> *mut php_stream;
    static mut file_globals: php_file_globals;
    fn php_stream_escape_persistent_key(
        host: *const ::core::ffi::c_char,
        hostlen: size_t,
    ) -> *mut zend_string;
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
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
pub type timeval = php_zend_layout::Timeval;
pub type timespec = php_zend_layout::Timespec;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type _zend_object_handlers = php_zend_layout::NominalHandlers;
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
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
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
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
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
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_wrapper = _php_stream_wrapper;
pub type _php_stream_wrapper = php_zend_layout::PhpStreamWrapper<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
pub type _php_stream_wrapper_ops = php_zend_layout::PhpStreamWrapperOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_context = _php_stream_context;
pub type _php_stream_context = php_zend_layout::PhpStreamContext<zval, zend_resource, ssize_t>;
pub type php_stream_notifier = _php_stream_notifier;
pub type _php_stream_notifier = php_zend_layout::PhpStreamNotifier<zval, zend_resource, ssize_t>;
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
pub type _php_stream_statbuf = php_zend_layout::PhpStreamStatbuf;
pub type php_stream_filter_chain = _php_stream_filter_chain;
pub type _php_stream_filter_chain = php_zend_layout::PhpStreamFilterChain<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_filter = _php_stream_filter;
pub type _php_stream_filter = php_zend_layout::PhpStreamFilter<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
pub type _php_stream_bucket_brigade = php_zend_layout::PhpStreamBucketBrigade;
pub type php_stream_bucket = _php_stream_bucket;
pub type _php_stream_bucket = php_zend_layout::PhpStreamBucket;
pub type php_stream_filter_ops = _php_stream_filter_ops;
pub type _php_stream_filter_ops = php_zend_layout::PhpStreamFilterOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
pub type _php_stream_ops = php_zend_layout::PhpStreamOps<zval, zend_resource, zend_string, ssize_t>;
pub type hostent = php_zend_layout::Hostent;
pub type php_file_globals = php_zend_layout::PhpFileGlobals<HashTable, php_stream_context, hostent>;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int =
    IS_RESOURCE | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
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
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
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
        *is_null = false;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = true;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_double(
    mut arg: *const zval,
    mut dest: *mut ::core::ffi::c_double,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if check_null {
        *is_null = false;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 5 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.dval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = true;
        *dest = 0.0f64;
    } else {
        return zend_parse_arg_double_slow(arg, dest, arg_num);
    }
    return true;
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
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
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
        return false;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null())
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub const PHP_TIMEOUT_ULL_MAX: ::core::ffi::c_ulonglong = ULLONG_MAX;
unsafe extern "C" fn php_fsockopen_format_host_port(
    mut message: *mut *mut ::core::ffi::c_char,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_len: size_t,
    mut host: *const ::core::ffi::c_char,
    mut host_len: size_t,
    mut port: zend_long,
) -> size_t {
    let mut portbuf: [::core::ffi::c_char; 32] = [0; 32];
    let mut portlen: ::core::ffi::c_int = ap_php_snprintf(
        &raw mut portbuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
        b":%ld\0" as *const u8 as *const ::core::ffi::c_char,
        port,
    );
    let mut total_len: size_t = prefix_len
        .wrapping_add(host_len)
        .wrapping_add(portlen as size_t);
    let mut result: *mut ::core::ffi::c_char = (if false {
        if total_len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if total_len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if total_len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if total_len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if total_len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if total_len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if total_len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if total_len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if total_len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if total_len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if total_len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if total_len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if total_len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if total_len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if total_len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if total_len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if total_len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if total_len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if total_len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if total_len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if total_len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if total_len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if total_len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if total_len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if total_len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if total_len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if total_len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if total_len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if total_len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if total_len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if total_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(total_len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(total_len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(total_len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    if php_zend_type_core::value_is_positive(prefix_len) {
        memcpy(
            result as *mut ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_len,
        );
    }
    memcpy(
        result.offset(prefix_len as isize) as *mut ::core::ffi::c_void,
        host as *const ::core::ffi::c_void,
        host_len,
    );
    memcpy(
        result.offset(prefix_len as isize).offset(host_len as isize) as *mut ::core::ffi::c_void,
        &raw mut portbuf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        portlen as size_t,
    );
    *result.offset(total_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    *message = result;
    return total_len;
}
unsafe extern "C" fn php_fsockopen_stream(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut persistent: ::core::ffi::c_int,
) {
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut host_len: size_t = 0;
    let mut port: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut zerrno: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zerrstr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut timeout: ::core::ffi::c_double = 0.;
    let mut timeout_is_null: bool = true;
    let mut conv: time_t = 0;
    let mut tv: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut hashkey: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut err: ::core::ffi::c_int = 0;
    let mut hostname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hostname_len: size_t = 0;
    let mut errstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_156: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_156 = 10975999085361321042;
            } else {
                current_block_156 = 2719512138335094285;
            }
        } else {
            current_block_156 = 2719512138335094285;
        }
        match current_block_156 {
            10975999085361321042 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut host,
                    &raw mut host_len,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = true;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) {
                            current_block_156 = 10975999085361321042;
                        } else {
                            current_block_156 = 13281731871476506071;
                        }
                    } else {
                        current_block_156 = 13281731871476506071;
                    }
                    match current_block_156 {
                        10975999085361321042 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut port,
                                &raw mut _dummy,
                                false,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args)
                                    {
                                        current_block_156 = 10975999085361321042;
                                    } else {
                                        current_block_156 = 54079586644752974;
                                    }
                                } else {
                                    current_block_156 = 54079586644752974;
                                }
                                match current_block_156 {
                                    10975999085361321042 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        zend_parse_arg_zval_deref(
                                            _arg,
                                            &raw mut zerrno,
                                            false,
                                        );
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                current_block_156 = 10975999085361321042;
                                            } else {
                                                current_block_156 = 3575278370434307847;
                                            }
                                        } else {
                                            current_block_156 = 3575278370434307847;
                                        }
                                        match current_block_156 {
                                            10975999085361321042 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                zend_parse_arg_zval_deref(
                                                    _arg,
                                                    &raw mut zerrstr,
                                                    false,
                                                );
                                                _i = _i.wrapping_add(1);
                                                if _optional {
                                                    if (_i > _num_args) as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        current_block_156 = 10975999085361321042;
                                                    } else {
                                                        current_block_156 = 7761909515536616543;
                                                    }
                                                } else {
                                                    current_block_156 = 7761909515536616543;
                                                }
                                                match current_block_156 {
                                                    10975999085361321042 => {}
                                                    _ => {
                                                        _real_arg = _real_arg.offset(1);
                                                        _arg = _real_arg;
                                                        if !zend_parse_arg_double(
                                                            _arg,
                                                            &raw mut timeout,
                                                            &raw mut timeout_is_null,
                                                            true,
                                                            _i,
                                                        )
                                                            as ::core::ffi::c_int
                                                            as ::core::ffi::c_long
                                                            != 0
                                                        {
                                                            _expected_type =
                                                                (if true {
                                                                    Z_EXPECTED_DOUBLE_OR_NULL
                                                                        as ::core::ffi::c_int
                                                                } else {
                                                                    Z_EXPECTED_DOUBLE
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
    }
    if (_error_code != 0 as ::core::ffi::c_int) {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
    if timeout_is_null {
        timeout = file_globals.default_socket_timeout as ::core::ffi::c_double;
    }
    if php_zend_type_core::value_is_nonzero(persistent) {
        let mut escaped: *mut zend_string = php_stream_escape_persistent_key(host, host_len);
        zend_spprintf(
            &raw mut hashkey,
            0 as size_t,
            b"pfsockopen__%s:%ld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*escaped).val as *mut ::core::ffi::c_char,
            port,
        );
        zend_string_release_ex(escaped as *mut zend_string, php_zend_type_core::value_is_nonzero(false_0));
    }
    if php_zend_type_core::value_is_positive(port) {
        hostname_len = php_fsockopen_format_host_port(
            &raw mut hostname,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
            host,
            host_len,
            port,
        );
    } else {
        hostname_len = host_len;
        hostname = host;
    }
    if timeout != -1.0f64
        && !(timeout >= 0.0f64
            && timeout <= PHP_TIMEOUT_ULL_MAX as ::core::ffi::c_double / 1000000.0f64)
    {
        if php_zend_type_core::value_is_positive(port) {
            _efree(hostname as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(hashkey.is_null()) {
            _efree(hashkey as *mut ::core::ffi::c_void);
        }
        zend_argument_value_error(
            5 as uint32_t,
            b"must be -1 or between 0 and %lu\0" as *const u8 as *const ::core::ffi::c_char,
            (PHP_TIMEOUT_ULL_MAX as ::core::ffi::c_double / 1000000.0f64) as uint64_t,
        );
        return;
    } else {
        conv = (timeout * 1000000.0f64) as time_t;
        tv.tv_sec = (conv / 1000000 as time_t) as __time_t;
        tv.tv_usec = (conv % 1000000 as time_t) as __suseconds_t;
    }
    stream = _php_stream_xport_create(
        hostname,
        hostname_len,
        0x8 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
        hashkey,
        &raw mut tv,
        ::core::ptr::null_mut::<php_stream_context>(),
        &raw mut errstr,
        &raw mut err,
    );
    if php_zend_type_core::value_is_positive(port) {
        _efree(hostname as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to connect to %s:%ld (%s)\0" as *const u8 as *const ::core::ffi::c_char,
            host,
            port,
            if php_zend_type_core::ptr_is_absent(errstr.is_null()) {
                b"Unknown error\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                &raw mut (*errstr).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
            },
        );
    }
    if php_zend_type_core::ptr_is_present(hashkey.is_null()) {
        _efree(hashkey as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        if php_zend_type_core::ptr_is_present(zerrno.is_null()) {
            let mut current_block_217: u64;
            let mut _zv_4: *mut zval = zerrno;
            if true
                || (zval_get_type(_zv_4) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            {
                let mut ref_0: *mut zend_reference = (*_zv_4).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null())
                {
                    zend_try_assign_typed_ref_long(ref_0, err as zend_long);
                    current_block_217 = 162359820444412279;
                } else {
                    _zv_4 = &raw mut (*ref_0).val as *mut zval;
                    current_block_217 = 11611889268825773381;
                }
            } else {
                current_block_217 = 11611889268825773381;
            }
            match current_block_217 {
                11611889268825773381 => {
                    zval_ptr_safe_dtor(_zv_4 as *mut zval);
                    let mut __z_4: *mut zval = _zv_4;
                    (*__z_4).value.lval = err as zend_long;
                    (*__z_4).u1.type_info = IS_LONG as uint32_t;
                }
                _ => {}
            }
        }
        if php_zend_type_core::ptr_is_present(errstr.is_null()) {
            if php_zend_type_core::ptr_is_present(zerrstr.is_null()) {
                let mut current_block_230: u64;
                let mut _zv_5: *mut zval = zerrstr;
                if true
                    || (zval_get_type(_zv_5) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                {
                    let mut ref_1: *mut zend_reference = (*_zv_5).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null())
                    {
                        zend_try_assign_typed_ref_str(ref_1, errstr);
                        current_block_230 = 11364608634565542496;
                    } else {
                        _zv_5 = &raw mut (*ref_1).val as *mut zval;
                        current_block_230 = 4290490916767178696;
                    }
                } else {
                    current_block_230 = 4290490916767178696;
                }
                match current_block_230 {
                    4290490916767178696 => {
                        zval_ptr_safe_dtor(_zv_5 as *mut zval);
                        let mut __z_5: *mut zval = _zv_5;
                        let mut __s: *mut zend_string = errstr;
                        (*__z_5).value.str_0 = __s as *mut zend_string;
                        (*__z_5).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                    }
                    _ => {}
                }
            } else {
                zend_string_release(errstr as *mut zend_string);
            }
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(zerrno.is_null()) {
        let mut current_block_255: u64;
        let mut _zv_6: *mut zval = zerrno;
        if true
            || (zval_get_type(_zv_6) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        {
            let mut ref_2: *mut zend_reference = (*_zv_6).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) {
                zend_try_assign_typed_ref_long(ref_2, 0 as zend_long);
                current_block_255 = 10405964186021900795;
            } else {
                _zv_6 = &raw mut (*ref_2).val as *mut zval;
                current_block_255 = 13267105165099174640;
            }
        } else {
            current_block_255 = 13267105165099174640;
        }
        match current_block_255 {
            13267105165099174640 => {
                zval_ptr_safe_dtor(_zv_6 as *mut zval);
                let mut __z_6: *mut zval = _zv_6;
                (*__z_6).value.lval = 0 as zend_long;
                (*__z_6).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
    if php_zend_type_core::ptr_is_present(zerrstr.is_null()) {
        let mut current_block_270: u64;
        let mut _zv_7: *mut zval = zerrstr;
        if true
            || (zval_get_type(_zv_7) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        {
            let mut ref_3: *mut zend_reference = (*_zv_7).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) {
                zend_try_assign_typed_ref_empty_string(ref_3);
                current_block_270 = 8169728755214547442;
            } else {
                _zv_7 = &raw mut (*ref_3).val as *mut zval;
                current_block_270 = 4079266766334011328;
            }
        } else {
            current_block_270 = 4079266766334011328;
        }
        match current_block_270 {
            4079266766334011328 => {
                zval_ptr_safe_dtor(_zv_7 as *mut zval);
                let mut __z_7: *mut zval = _zv_7;
                let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
                (*__z_7).value.str_0 = __s_0 as *mut zend_string;
                (*__z_7).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            }
            _ => {}
        }
    }
    if php_zend_type_core::ptr_is_present(errstr.is_null()) {
        zend_string_release_ex(errstr as *mut zend_string, false);
    }
    let mut __z_8: *mut zval = return_value;
    (*__z_8).value.res = (*stream).res;
    (*__z_8).u1.type_info = IS_RESOURCE_EX as uint32_t;
    (*stream).set___exposed(1 as uint16_t as uint16_t);
}
#[no_mangle]
pub unsafe extern "C" fn zif_fsockopen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_fsockopen_stream(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_pfsockopen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_fsockopen_stream(execute_data, return_value, 1 as ::core::ffi::c_int);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const ULLONG_MAX: ::core::ffi::c_ulonglong = (__LONG_LONG_MAX__ as ::core::ffi::c_ulonglong)
    .wrapping_mul(2 as ::core::ffi::c_ulonglong)
    .wrapping_add(1 as ::core::ffi::c_ulonglong);
pub const __LONG_LONG_MAX__: ::core::ffi::c_longlong =
    9223372036854775807 as ::core::ffi::c_longlong;
