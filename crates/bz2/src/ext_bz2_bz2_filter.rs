// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;
pub type _zend_fiber = php_zend_layout::ZendFiber;
pub type _zend_fiber_context = php_zend_layout::ZendFiberContext;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zend_is_true(op: *const zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_stream_bucket_new(
        stream: *const php_stream,
        buf: *mut ::core::ffi::c_char,
        buflen: size_t,
        own_buf: uint8_t,
        buf_persistent: uint8_t,
    ) -> *mut php_stream_bucket;
    fn php_stream_bucket_delref(bucket: *mut php_stream_bucket);
    fn php_stream_bucket_append(
        brigade: *mut php_stream_bucket_brigade,
        bucket: *mut php_stream_bucket,
    );
    fn php_stream_bucket_make_writeable(
        bucket: *mut php_stream_bucket,
    ) -> *mut php_stream_bucket;
    fn _php_stream_filter_alloc(
        fops: *const php_stream_filter_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn BZ2_bzCompressInit(
        strm: *mut bz_stream,
        blockSize100k: ::core::ffi::c_int,
        verbosity: ::core::ffi::c_int,
        workFactor: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn BZ2_bzCompress(
        strm: *mut bz_stream,
        action: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn BZ2_bzCompressEnd(strm: *mut bz_stream) -> ::core::ffi::c_int;
    fn BZ2_bzDecompressInit(
        strm: *mut bz_stream,
        verbosity: ::core::ffi::c_int,
        small: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn BZ2_bzDecompress(strm: *mut bz_stream) -> ::core::ffi::c_int;
    fn BZ2_bzDecompressEnd(strm: *mut bz_stream) -> ::core::ffi::c_int;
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
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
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
pub type zend_atomic_bool_s = php_zend_layout::ZendAtomicBool;
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type HashPosition = uint32_t;
pub type _HashTableIterator = php_zend_layout::HashTableIterator<HashTable>;
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
pub type _zend_oom_info = php_zend_layout::ZendOomInfo<zend_string>;
pub type zend_oom_info = _zend_oom_info;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
pub type zend_strtod_state = _zend_strtod_state;
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type __jmp_buf_tag = php_zend_layout::JmpBufTag;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type _zend_executor_globals = php_zend_layout::ZendExecutorGlobals<zval, zend_array, HashTable, _zend_execute_data, zend_class_entry, zend_object, zend_op, _zend_module_entry, zend_ini_entry, zend_string, zend_error_info, zend_fiber_context, zend_fiber, zend_function, zend_strtod_bigint>;
pub type zend_call_stack = _zend_call_stack;
pub type _zend_call_stack = php_zend_layout::ZendCallStack;
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
pub type _zend_objects_store = php_zend_layout::ZendObjectsStore<zend_object>;
pub type zend_vm_stack = *mut _zend_vm_stack;
pub type _zend_vm_stack = php_zend_layout::ZendVmStack<zval>;
pub type zend_executor_globals = _zend_executor_globals;
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
// Hand-written bitfield accessors (round 543, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type _php_stream_filter_factory = php_zend_layout::PhpStreamFilterFactory<zval, php_stream_filter>;
pub type php_stream_filter_factory = _php_stream_filter_factory;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bz_stream {
    pub next_in: *mut ::core::ffi::c_char,
    pub avail_in: ::core::ffi::c_uint,
    pub total_in_lo32: ::core::ffi::c_uint,
    pub total_in_hi32: ::core::ffi::c_uint,
    pub next_out: *mut ::core::ffi::c_char,
    pub avail_out: ::core::ffi::c_uint,
    pub total_out_lo32: ::core::ffi::c_uint,
    pub total_out_hi32: ::core::ffi::c_uint,
    pub state: *mut ::core::ffi::c_void,
    pub bzalloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub bzfree: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
    >,
    pub opaque: *mut ::core::ffi::c_void,
}
pub type php_bz2_filter_data = _php_bz2_filter_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_bz2_filter_data {
    pub strm: bz_stream,
    pub inbuf: *mut ::core::ffi::c_char,
    pub outbuf: *mut ::core::ffi::c_char,
    pub inbuf_len: size_t,
    pub outbuf_len: size_t,
    pub status: strm_status,
    pub small_footprint_expect_concatenated_is_flushed: [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub persistent: ::core::ffi::c_int,
}
// Hand-written bitfield accessors (round 543, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_bz2_filter_data {
    pub fn small_footprint(&self) -> u32 {
        ((u8::from_le_bytes(self.small_footprint_expect_concatenated_is_flushed) >> 0) & 1) as u32
    }
    pub fn set_small_footprint(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.small_footprint_expect_concatenated_is_flushed);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.small_footprint_expect_concatenated_is_flushed = bits.to_le_bytes();
    }
    pub fn expect_concatenated(&self) -> u32 {
        ((u8::from_le_bytes(self.small_footprint_expect_concatenated_is_flushed) >> 1) & 1) as u32
    }
    pub fn set_expect_concatenated(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.small_footprint_expect_concatenated_is_flushed);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.small_footprint_expect_concatenated_is_flushed = bits.to_le_bytes();
    }
    pub fn is_flushed(&self) -> u32 {
        ((u8::from_le_bytes(self.small_footprint_expect_concatenated_is_flushed) >> 2) & 1) as u32
    }
    pub fn set_is_flushed(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.small_footprint_expect_concatenated_is_flushed);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.small_footprint_expect_concatenated_is_flushed = bits.to_le_bytes();
    }
}
pub type strm_status = ::core::ffi::c_uint;
pub const PHP_BZ2_FINISHED: strm_status = 2;
pub const PHP_BZ2_RUNNING: strm_status = 1;
pub const PHP_BZ2_UNINITIALIZED: strm_status = 0;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ind(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) && zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
        if zval_get_type((*zv).value.zv) as ::core::ffi::c_int != IS_UNDEF {
            (*zv).value.zv
        } else {
            ::core::ptr::null_mut::<zval>()
        }
    } else {
        zv
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
pub const PSFS_FLAG_FLUSH_INC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PSFS_FLAG_FLUSH_CLOSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_BZ2_FILTER_DEFAULT_BLOCKSIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_BZ2_FILTER_DEFAULT_WORKFACTOR: ::core::ffi::c_int = 0
    as ::core::ffi::c_int;
pub const BZ_RUN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BZ_FLUSH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BZ_FINISH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BZ_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BZ_RUN_OK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BZ_FLUSH_OK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BZ_FINISH_OK: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const BZ_STREAM_END: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const BZ_DATA_ERROR: ::core::ffi::c_int = -(4 as ::core::ffi::c_int);
unsafe extern "C" fn php_bz2_alloc(
    mut opaque: *mut ::core::ffi::c_void,
    mut items: ::core::ffi::c_int,
    mut size: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    return if (*(opaque as *mut php_bz2_filter_data)).persistent != 0 {
        _safe_malloc(items as size_t, size as size_t, 0 as size_t)
    } else {
        _safe_emalloc(items as size_t, size as size_t, 0 as size_t)
    };
}
unsafe extern "C" fn php_bz2_free(
    mut opaque: *mut ::core::ffi::c_void,
    mut address: *mut ::core::ffi::c_void,
) {
    if (*(opaque as *mut php_bz2_filter_data)).persistent != 0 {
        free(address);
    } else {
        _efree(address);
    };
}
unsafe extern "C" fn php_bz2_decompress_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut data: *mut php_bz2_filter_data = ::core::ptr::null_mut::<
        php_bz2_filter_data,
    >();
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut consumed: size_t = 0 as size_t;
    let mut status: ::core::ffi::c_int = 0;
    let mut exit_status: php_stream_filter_status_t = PSFS_FEED_ME;
    let mut streamp: *mut bz_stream = ::core::ptr::null_mut::<bz_stream>();
    if php_zend_type_core::ptr_is_absent((*thisfilter).abstract_0.value.ptr.is_null()) {
        return PSFS_ERR_FATAL;
    }
    data = (*thisfilter).abstract_0.value.ptr as *mut php_bz2_filter_data;
    streamp = &raw mut (*data).strm;
    while php_zend_type_core::ptr_is_present((*buckets_in).head.is_null()) {
        let mut bin: size_t = 0 as size_t;
        let mut desired: size_t = 0;
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        while bin < (*bucket).buflen {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                break;
            }
            if (*data).status as ::core::ffi::c_uint
                == PHP_BZ2_UNINITIALIZED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                status = BZ2_bzDecompressInit(
                    streamp,
                    0 as ::core::ffi::c_int,
                    (*data).small_footprint() as ::core::ffi::c_int,
                );
                if BZ_OK != status {
                    php_stream_bucket_delref(bucket);
                    return PSFS_ERR_FATAL;
                }
                (*data).status = PHP_BZ2_RUNNING;
            }
            if (*data).status as ::core::ffi::c_uint
                != PHP_BZ2_RUNNING as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                consumed = consumed.wrapping_add((*bucket).buflen);
                break;
            } else {
                desired = (*bucket).buflen.wrapping_sub(bin);
                if desired > (*data).inbuf_len {
                    desired = (*data).inbuf_len;
                }
                memcpy(
                    (*data).strm.next_in as *mut ::core::ffi::c_void,
                    (*bucket).buf.offset(bin as isize) as *const ::core::ffi::c_void,
                    desired,
                );
                (*data).strm.avail_in = desired as ::core::ffi::c_uint;
                status = BZ2_bzDecompress(&raw mut (*data).strm);
                if status == BZ_STREAM_END {
                    BZ2_bzDecompressEnd(&raw mut (*data).strm);
                    if (*data).expect_concatenated() != 0 {
                        (*data).status = PHP_BZ2_UNINITIALIZED;
                    } else {
                        (*data).status = PHP_BZ2_FINISHED;
                    }
                } else if status != BZ_OK {
                    php_stream_bucket_delref(bucket);
                    (*data).strm.next_in = (*data).inbuf;
                    (*data).strm.avail_in = 0 as ::core::ffi::c_uint;
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_NOTICE,
                        b"bzip2 decompression failed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return PSFS_ERR_FATAL;
                }
                desired = desired.wrapping_sub((*data).strm.avail_in as size_t);
                (*data).strm.next_in = (*data).inbuf;
                (*data).strm.avail_in = 0 as ::core::ffi::c_uint;
                consumed = consumed.wrapping_add(desired);
                bin = bin.wrapping_add(desired);
                if ((*data).strm.avail_out as size_t) < (*data).outbuf_len {
                    let mut out_bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
                        php_stream_bucket,
                    >();
                    let mut bucketlen: size_t = (*data)
                        .outbuf_len
                        .wrapping_sub((*data).strm.avail_out as size_t);
                    out_bucket = php_stream_bucket_new(
                        stream,
                        _estrndup((*data).outbuf, bucketlen),
                        bucketlen,
                        1 as uint8_t,
                        0 as uint8_t,
                    );
                    php_stream_bucket_append(buckets_out, out_bucket);
                    (*data).strm.avail_out = (*data).outbuf_len as ::core::ffi::c_uint;
                    (*data).strm.next_out = (*data).outbuf;
                    exit_status = PSFS_PASS_ON;
                } else if status == BZ_STREAM_END
                    && (*data).strm.avail_out as size_t >= (*data).outbuf_len
                {
                    php_stream_bucket_delref(bucket);
                    return PSFS_PASS_ON;
                }
            }
        }
        php_stream_bucket_delref(bucket);
    }
    if (*data).status as ::core::ffi::c_uint
        == PHP_BZ2_RUNNING as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE)
    {
        status = BZ_OK;
        while status == BZ_OK
            && (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint) == false
        {
            status = BZ2_bzDecompress(&raw mut (*data).strm);
            if ((*data).strm.avail_out as size_t) < (*data).outbuf_len {
                let mut bucketlen_0: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*data).strm.avail_out as size_t);
                bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf, bucketlen_0),
                    bucketlen_0,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, bucket);
                (*data).strm.avail_out = (*data).outbuf_len as ::core::ffi::c_uint;
                (*data).strm.next_out = (*data).outbuf;
                exit_status = PSFS_PASS_ON;
            } else if status == BZ_OK {
                break;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(bytes_consumed.is_null()) {
        *bytes_consumed = consumed;
    }
    return exit_status;
}
unsafe extern "C" fn php_bz2_decompress_dtor(mut thisfilter: *mut php_stream_filter) {
    if php_zend_type_core::ptr_is_present(thisfilter.is_null()) && php_zend_type_core::ptr_is_present((*thisfilter).abstract_0.value.ptr.is_null()) {
        let mut data: *mut php_bz2_filter_data = (*thisfilter).abstract_0.value.ptr
            as *mut php_bz2_filter_data;
        if (*data).status as ::core::ffi::c_uint
            == PHP_BZ2_RUNNING as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            BZ2_bzDecompressEnd(&raw mut (*data).strm);
        }
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).inbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).inbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).outbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).outbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
    }
}
static mut php_bz2_decompress_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_bz2_decompress_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(
            php_bz2_decompress_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> (),
        ),
        label: b"bzip2.decompress\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_bz2_compress_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut data: *mut php_bz2_filter_data = ::core::ptr::null_mut::<
        php_bz2_filter_data,
    >();
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut consumed: size_t = 0 as size_t;
    let mut status: ::core::ffi::c_int = 0;
    let mut exit_status: php_stream_filter_status_t = PSFS_FEED_ME;
    if php_zend_type_core::ptr_is_absent((*thisfilter).abstract_0.value.ptr.is_null()) {
        return PSFS_ERR_FATAL;
    }
    data = (*thisfilter).abstract_0.value.ptr as *mut php_bz2_filter_data;
    while php_zend_type_core::ptr_is_present((*buckets_in).head.is_null()) {
        let mut bin: size_t = 0 as size_t;
        let mut desired: size_t = 0;
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        while bin < (*bucket).buflen {
            let mut flush_mode: ::core::ffi::c_int = 0;
            desired = (*bucket).buflen.wrapping_sub(bin);
            if desired > (*data).inbuf_len {
                desired = (*data).inbuf_len;
            }
            memcpy(
                (*data).strm.next_in as *mut ::core::ffi::c_void,
                (*bucket).buf.offset(bin as isize) as *const ::core::ffi::c_void,
                desired,
            );
            (*data).strm.avail_in = desired as ::core::ffi::c_uint;
            flush_mode = if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
                BZ_FINISH
            } else if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_INC) {
                BZ_FLUSH
            } else {
                BZ_RUN
            };
            (*data)
                .set_is_flushed(
                    (flush_mode != BZ_RUN) as ::core::ffi::c_int as ::core::ffi::c_uint
                        as ::core::ffi::c_uint,
                );
            status = BZ2_bzCompress(&raw mut (*data).strm, flush_mode);
            if status != BZ_RUN_OK && status != BZ_FLUSH_OK && status != BZ_FINISH_OK {
                php_stream_bucket_delref(bucket);
                return PSFS_ERR_FATAL;
            }
            desired = desired.wrapping_sub((*data).strm.avail_in as size_t);
            (*data).strm.next_in = (*data).inbuf;
            (*data).strm.avail_in = 0 as ::core::ffi::c_uint;
            consumed = consumed.wrapping_add(desired);
            bin = bin.wrapping_add(desired);
            if ((*data).strm.avail_out as size_t) < (*data).outbuf_len {
                let mut out_bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
                    php_stream_bucket,
                >();
                let mut bucketlen: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*data).strm.avail_out as size_t);
                out_bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf, bucketlen),
                    bucketlen,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, out_bucket);
                (*data).strm.avail_out = (*data).outbuf_len as ::core::ffi::c_uint;
                (*data).strm.next_out = (*data).outbuf;
                exit_status = PSFS_PASS_ON;
            }
        }
        php_stream_bucket_delref(bucket);
    }
    if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE)
        || php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_INC) && (*data).is_flushed() == 0
    {
        loop {
            status = BZ2_bzCompress(
                &raw mut (*data).strm,
                if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) { BZ_FINISH } else { BZ_FLUSH },
            );
            (*data).set_is_flushed(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            if ((*data).strm.avail_out as size_t) < (*data).outbuf_len {
                let mut bucketlen_0: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*data).strm.avail_out as size_t);
                bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf, bucketlen_0),
                    bucketlen_0,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, bucket);
                (*data).strm.avail_out = (*data).outbuf_len as ::core::ffi::c_uint;
                (*data).strm.next_out = (*data).outbuf;
                exit_status = PSFS_PASS_ON;
            }
            if !(status
                == (if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
                    BZ_FINISH_OK
                } else {
                    BZ_FLUSH_OK
                }))
            {
                break;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(bytes_consumed.is_null()) {
        *bytes_consumed = consumed;
    }
    return exit_status;
}
unsafe extern "C" fn php_bz2_compress_dtor(mut thisfilter: *mut php_stream_filter) {
    if php_zend_type_core::ptr_is_present((*thisfilter).abstract_0.value.ptr.is_null()) {
        let mut data: *mut php_bz2_filter_data = (*thisfilter).abstract_0.value.ptr
            as *mut php_bz2_filter_data;
        BZ2_bzCompressEnd(&raw mut (*data).strm);
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).inbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).inbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free((*data).outbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).outbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero((*data).persistent) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
    }
}
static mut php_bz2_compress_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_bz2_compress_filter
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_filter,
                    *mut php_stream_bucket_brigade,
                    *mut php_stream_bucket_brigade,
                    *mut size_t,
                    ::core::ffi::c_int,
                ) -> php_stream_filter_status_t,
        ),
        dtor: Some(
            php_bz2_compress_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> (),
        ),
        label: b"bzip2.compress\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_bz2_filter_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut fops: *const php_stream_filter_ops = ::core::ptr::null::<
        php_stream_filter_ops,
    >();
    let mut data: *mut php_bz2_filter_data = ::core::ptr::null_mut::<
        php_bz2_filter_data,
    >();
    let mut status: ::core::ffi::c_int = BZ_OK;
    data = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<php_bz2_filter_data>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_bz2_filter_data>() as size_t)
    }) as *mut php_bz2_filter_data;
    (*data).strm.opaque = data as *mut ::core::ffi::c_void;
    (*data).strm.bzalloc = Some(
        php_bz2_alloc
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                ::core::ffi::c_int,
            ) -> *mut ::core::ffi::c_void,
    )
        as Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                ::core::ffi::c_int,
            ) -> *mut ::core::ffi::c_void,
        >;
    (*data).strm.bzfree = Some(
        php_bz2_free
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> (),
        >;
    (*data).persistent = persistent as ::core::ffi::c_int;
    (*data).inbuf_len = 2048 as size_t;
    (*data).outbuf_len = (*data).inbuf_len;
    (*data).strm.avail_out = (*data).outbuf_len as ::core::ffi::c_uint;
    (*data).inbuf = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc((*data).inbuf_len)
    } else if 0 != 0 {
        if (*data).inbuf_len <= 8 as size_t {
            _emalloc_8()
        } else if (*data).inbuf_len <= 16 as size_t {
            _emalloc_16()
        } else if (*data).inbuf_len <= 24 as size_t {
            _emalloc_24()
        } else if (*data).inbuf_len <= 32 as size_t {
            _emalloc_32()
        } else if (*data).inbuf_len <= 40 as size_t {
            _emalloc_40()
        } else if (*data).inbuf_len <= 48 as size_t {
            _emalloc_48()
        } else if (*data).inbuf_len <= 56 as size_t {
            _emalloc_56()
        } else if (*data).inbuf_len <= 64 as size_t {
            _emalloc_64()
        } else if (*data).inbuf_len <= 80 as size_t {
            _emalloc_80()
        } else if (*data).inbuf_len <= 96 as size_t {
            _emalloc_96()
        } else if (*data).inbuf_len <= 112 as size_t {
            _emalloc_112()
        } else if (*data).inbuf_len <= 128 as size_t {
            _emalloc_128()
        } else if (*data).inbuf_len <= 160 as size_t {
            _emalloc_160()
        } else if (*data).inbuf_len <= 192 as size_t {
            _emalloc_192()
        } else if (*data).inbuf_len <= 224 as size_t {
            _emalloc_224()
        } else if (*data).inbuf_len <= 256 as size_t {
            _emalloc_256()
        } else if (*data).inbuf_len <= 320 as size_t {
            _emalloc_320()
        } else if (*data).inbuf_len <= 384 as size_t {
            _emalloc_384()
        } else if (*data).inbuf_len <= 448 as size_t {
            _emalloc_448()
        } else if (*data).inbuf_len <= 512 as size_t {
            _emalloc_512()
        } else if (*data).inbuf_len <= 640 as size_t {
            _emalloc_640()
        } else if (*data).inbuf_len <= 768 as size_t {
            _emalloc_768()
        } else if (*data).inbuf_len <= 896 as size_t {
            _emalloc_896()
        } else if (*data).inbuf_len <= 1024 as size_t {
            _emalloc_1024()
        } else if (*data).inbuf_len <= 1280 as size_t {
            _emalloc_1280()
        } else if (*data).inbuf_len <= 1536 as size_t {
            _emalloc_1536()
        } else if (*data).inbuf_len <= 1792 as size_t {
            _emalloc_1792()
        } else if (*data).inbuf_len <= 2048 as size_t {
            _emalloc_2048()
        } else if (*data).inbuf_len <= 2560 as size_t {
            _emalloc_2560()
        } else if (*data).inbuf_len <= 3072 as size_t {
            _emalloc_3072()
        } else if (*data).inbuf_len <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*data).inbuf_len)
        } else {
            _emalloc_huge((*data).inbuf_len)
        }
    } else {
        _emalloc((*data).inbuf_len)
    }) as *mut ::core::ffi::c_char;
    (*data).strm.next_in = (*data).inbuf;
    (*data).strm.avail_in = 0 as ::core::ffi::c_uint;
    (*data).outbuf = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc((*data).outbuf_len)
    } else if 0 != 0 {
        if (*data).outbuf_len <= 8 as size_t {
            _emalloc_8()
        } else if (*data).outbuf_len <= 16 as size_t {
            _emalloc_16()
        } else if (*data).outbuf_len <= 24 as size_t {
            _emalloc_24()
        } else if (*data).outbuf_len <= 32 as size_t {
            _emalloc_32()
        } else if (*data).outbuf_len <= 40 as size_t {
            _emalloc_40()
        } else if (*data).outbuf_len <= 48 as size_t {
            _emalloc_48()
        } else if (*data).outbuf_len <= 56 as size_t {
            _emalloc_56()
        } else if (*data).outbuf_len <= 64 as size_t {
            _emalloc_64()
        } else if (*data).outbuf_len <= 80 as size_t {
            _emalloc_80()
        } else if (*data).outbuf_len <= 96 as size_t {
            _emalloc_96()
        } else if (*data).outbuf_len <= 112 as size_t {
            _emalloc_112()
        } else if (*data).outbuf_len <= 128 as size_t {
            _emalloc_128()
        } else if (*data).outbuf_len <= 160 as size_t {
            _emalloc_160()
        } else if (*data).outbuf_len <= 192 as size_t {
            _emalloc_192()
        } else if (*data).outbuf_len <= 224 as size_t {
            _emalloc_224()
        } else if (*data).outbuf_len <= 256 as size_t {
            _emalloc_256()
        } else if (*data).outbuf_len <= 320 as size_t {
            _emalloc_320()
        } else if (*data).outbuf_len <= 384 as size_t {
            _emalloc_384()
        } else if (*data).outbuf_len <= 448 as size_t {
            _emalloc_448()
        } else if (*data).outbuf_len <= 512 as size_t {
            _emalloc_512()
        } else if (*data).outbuf_len <= 640 as size_t {
            _emalloc_640()
        } else if (*data).outbuf_len <= 768 as size_t {
            _emalloc_768()
        } else if (*data).outbuf_len <= 896 as size_t {
            _emalloc_896()
        } else if (*data).outbuf_len <= 1024 as size_t {
            _emalloc_1024()
        } else if (*data).outbuf_len <= 1280 as size_t {
            _emalloc_1280()
        } else if (*data).outbuf_len <= 1536 as size_t {
            _emalloc_1536()
        } else if (*data).outbuf_len <= 1792 as size_t {
            _emalloc_1792()
        } else if (*data).outbuf_len <= 2048 as size_t {
            _emalloc_2048()
        } else if (*data).outbuf_len <= 2560 as size_t {
            _emalloc_2560()
        } else if (*data).outbuf_len <= 3072 as size_t {
            _emalloc_3072()
        } else if (*data).outbuf_len <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*data).outbuf_len)
        } else {
            _emalloc_huge((*data).outbuf_len)
        }
    } else {
        _emalloc((*data).outbuf_len)
    }) as *mut ::core::ffi::c_char;
    (*data).strm.next_out = (*data).outbuf;
    if strcasecmp(
        filtername,
        b"bzip2.decompress\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        (*data).set_small_footprint(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*data).set_expect_concatenated(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        if php_zend_type_core::ptr_is_present(filterparams.is_null()) {
            let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
            if zval_get_type(filterparams) as ::core::ffi::c_int == IS_ARRAY
                || zval_get_type(filterparams) as ::core::ffi::c_int == IS_OBJECT
            {
                let mut ht: *mut HashTable = if zval_get_type(filterparams)
                    as ::core::ffi::c_int == IS_ARRAY
                {
                    (*filterparams).value.arr as *mut HashTable
                } else if zval_get_type(filterparams) as ::core::ffi::c_int == IS_OBJECT
                {
                    (*(*(*filterparams).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*filterparams).value.obj as *mut zend_object)
                } else {
                    ::core::ptr::null_mut::<HashTable>()
                };
                tmpzval = zend_hash_str_find_ind(
                    ht,
                    b"concatenated\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(tmpzval.is_null()) {
                    (*data)
                        .set_expect_concatenated(
                            zend_is_true(tmpzval) as ::core::ffi::c_uint
                                as ::core::ffi::c_uint,
                        );
                    tmpzval = ::core::ptr::null_mut::<zval>();
                }
                tmpzval = zend_hash_str_find_ind(
                    ht,
                    b"small\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
            } else {
                tmpzval = filterparams;
            }
            if php_zend_type_core::ptr_is_present(tmpzval.is_null()) {
                (*data)
                    .set_small_footprint(
                        zend_is_true(tmpzval) as ::core::ffi::c_uint
                            as ::core::ffi::c_uint,
                    );
            }
        }
        (*data).status = PHP_BZ2_UNINITIALIZED;
        fops = &raw const php_bz2_decompress_ops;
    } else if strcasecmp(
        filtername,
        b"bzip2.compress\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut blockSize100k: ::core::ffi::c_int = PHP_BZ2_FILTER_DEFAULT_BLOCKSIZE;
        let mut workFactor: ::core::ffi::c_int = PHP_BZ2_FILTER_DEFAULT_WORKFACTOR;
        if php_zend_type_core::ptr_is_present(filterparams.is_null()) {
            let mut tmpzval_0: *mut zval = ::core::ptr::null_mut::<zval>();
            if zval_get_type(filterparams) as ::core::ffi::c_int == IS_ARRAY
                || zval_get_type(filterparams) as ::core::ffi::c_int == IS_OBJECT
            {
                let mut ht_0: *mut HashTable = if zval_get_type(filterparams)
                    as ::core::ffi::c_int == IS_ARRAY
                {
                    (*filterparams).value.arr as *mut HashTable
                } else if zval_get_type(filterparams) as ::core::ffi::c_int == IS_OBJECT
                {
                    (*(*(*filterparams).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*filterparams).value.obj as *mut zend_object)
                } else {
                    ::core::ptr::null_mut::<HashTable>()
                };
                tmpzval_0 = zend_hash_str_find_ind(
                    ht_0,
                    b"blocks\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                    let mut blocks: zend_long = zval_get_long(tmpzval_0);
                    if blocks < 1 as zend_long || blocks > 9 as zend_long {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Invalid parameter given for number of blocks to allocate (%ld)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            blocks,
                        );
                    } else {
                        blockSize100k = blocks as ::core::ffi::c_int;
                    }
                }
                tmpzval_0 = zend_hash_str_find_ind(
                    ht_0,
                    b"work\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                    let mut work: zend_long = zval_get_long(tmpzval_0);
                    if php_zend_type_core::value_is_negative(work) || work > 250 as zend_long {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Invalid parameter given for work factor (%ld)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            work,
                        );
                    } else {
                        workFactor = work as ::core::ffi::c_int;
                    }
                }
            }
        }
        status = BZ2_bzCompressInit(
            &raw mut (*data).strm,
            blockSize100k,
            0 as ::core::ffi::c_int,
            workFactor,
        );
        (*data).set_is_flushed(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        fops = &raw const php_bz2_compress_ops;
    } else {
        status = BZ_DATA_ERROR;
    }
    if status != BZ_OK {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*data).strm.next_in as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).strm.next_in as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*data).strm.next_out as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).strm.next_out as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    return _php_stream_filter_alloc(fops, data as *mut ::core::ffi::c_void, persistent);
}
#[no_mangle]
pub static mut php_bz2_filter_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            php_bz2_filter_create
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut zval,
                    uint8_t,
                ) -> *mut php_stream_filter,
        ),
    }
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
