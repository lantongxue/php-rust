pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;
pub type _zend_fiber = php_zend_layout::ZendFiber;
pub type _zend_fiber_context = php_zend_layout::ZendFiberContext;
#[repr(C)]
pub struct internal_state {
    _private: [u8; 0],
}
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn deflate(strm: z_streamp, flush: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn deflateEnd(strm: z_streamp) -> ::core::ffi::c_int;
    fn deflateInit2_(
        strm: z_streamp,
        level: ::core::ffi::c_int,
        method: ::core::ffi::c_int,
        windowBits: ::core::ffi::c_int,
        memLevel: ::core::ffi::c_int,
        strategy: ::core::ffi::c_int,
        version: *const ::core::ffi::c_char,
        stream_size: ::core::ffi::c_int,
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
// Hand-written bitfield accessors (round 488): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type Byte = ::core::ffi::c_uchar;
pub type uInt = ::core::ffi::c_uint;
pub type uLong = ::core::ffi::c_ulong;
pub type Bytef = Byte;
pub type voidpf = *mut ::core::ffi::c_void;
pub type alloc_func = Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>;
pub type free_func = Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct z_stream_s {
    pub next_in: *mut Bytef,
    pub avail_in: uInt,
    pub total_in: uLong,
    pub next_out: *mut Bytef,
    pub avail_out: uInt,
    pub total_out: uLong,
    pub msg: *mut ::core::ffi::c_char,
    pub state: *mut internal_state,
    pub zalloc: alloc_func,
    pub zfree: free_func,
    pub opaque: voidpf,
    pub data_type: ::core::ffi::c_int,
    pub adler: uLong,
    pub reserved: uLong,
}
pub type z_stream = z_stream_s;
pub type z_streamp = *mut z_stream;
pub type php_zlib_filter_data = _php_zlib_filter_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_zlib_filter_data {
    pub strm: z_stream,
    inflate_stream: ::core::mem::MaybeUninit<zlib_rs::c_api::z_stream>,
    pub inbuf: *mut ::core::ffi::c_uchar,
    pub inbuf_len: size_t,
    pub outbuf: *mut ::core::ffi::c_uchar,
    pub outbuf_len: size_t,
    pub persistent: ::core::ffi::c_int,
    pub finished: bool,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
pub const MAX_MEM_LEVEL: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const MAX_WBITS: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const ZLIB_VERSION: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"1.3\0")
};
pub const Z_NO_FLUSH: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const Z_SYNC_FLUSH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const Z_FULL_FLUSH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const Z_FINISH: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Z_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const Z_STREAM_END: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Z_DATA_ERROR: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const Z_BUF_ERROR: ::core::ffi::c_int = -(5 as ::core::ffi::c_int);
pub const Z_DEFAULT_COMPRESSION: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const Z_TEXT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Z_ASCII: ::core::ffi::c_int = Z_TEXT;
unsafe extern "C" fn php_zlib_alloc(
    mut opaque: voidpf,
    mut items: uInt,
    mut size: uInt,
) -> voidpf {
    return if (*(opaque as *mut php_zlib_filter_data)).persistent != 0 {
        _safe_malloc(items as size_t, size as size_t, 0 as size_t)
    } else {
        _safe_emalloc(items as size_t, size as size_t, 0 as size_t)
    };
}
unsafe extern "C" fn php_zlib_free(mut opaque: voidpf, mut address: voidpf) {
    if (*(opaque as *mut php_zlib_filter_data)).persistent != 0 {
        free(address);
    } else {
        _efree(address);
    };
}
// The filter owns the stream until its destructor; bucket pointers stay live
// for the duration of each call into the decoder.
unsafe fn run_inflate_filter(
    stream: *mut zlib_rs::c_api::z_stream,
    flush: zlib_rs::InflateFlush,
) -> ::core::ffi::c_int {
    match unsafe { zlib_rs::inflate::InflateStream::from_stream_mut(stream) } {
        Some(state) => (unsafe { zlib_rs::inflate::inflate(state, flush) }) as ::core::ffi::c_int,
        None => zlib_rs::ReturnCode::StreamError as ::core::ffi::c_int,
    }
}
unsafe extern "C" fn php_zlib_inflate_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut data: *mut php_zlib_filter_data = ::core::ptr::null_mut::<
        php_zlib_filter_data,
    >();
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut consumed: size_t = 0 as size_t;
    let mut status: ::core::ffi::c_int = 0;
    let mut exit_status: php_stream_filter_status_t = PSFS_FEED_ME;
    if php_zend_type_core::ptr_is_absent(thisfilter.is_null()) || php_zend_type_core::ptr_is_absent((*thisfilter).abstract_0.value.ptr.is_null()) {
        return PSFS_ERR_FATAL;
    }
    data = (*thisfilter).abstract_0.value.ptr as *mut php_zlib_filter_data;
    let decoder = (*data).inflate_stream.as_mut_ptr();
    while php_zend_type_core::ptr_is_present((*buckets_in).head.is_null()) {
        let mut bin: size_t = 0 as size_t;
        let mut desired: size_t = 0;
        bucket = php_stream_bucket_make_writeable((*buckets_in).head);
        while bin < (*bucket).buflen as ::core::ffi::c_uint as size_t
            && !(*data).finished
        {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                break;
            }
            desired = (*bucket).buflen.wrapping_sub(bin);
            if desired > (*data).inbuf_len {
                desired = (*data).inbuf_len;
            }
            memcpy(
                (*decoder).next_in as *mut ::core::ffi::c_void,
                (*bucket).buf.offset(bin as isize) as *const ::core::ffi::c_void,
                desired,
            );
            (*decoder).avail_in = desired as uInt;
            let flush = if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
                zlib_rs::InflateFlush::Finish
            } else {
                zlib_rs::InflateFlush::SyncFlush
            };
            status = run_inflate_filter(decoder, flush);
            if status == Z_STREAM_END {
                zlib_rs::inflate::end(&mut (*data).inflate_stream);
                (*data).finished = '\u{1}' as i32 != 0;
                exit_status = PSFS_PASS_ON;
            } else if status != Z_OK && status != Z_BUF_ERROR {
                php_stream_bucket_delref(bucket);
                (*decoder).next_in = (*data).inbuf as *mut Bytef;
                (*decoder).avail_in = 0 as uInt;
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"zlib: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    zlib_rs::ReturnCode::from(status).error_message(),
                );
                return PSFS_ERR_FATAL;
            }
            desired = desired.wrapping_sub((*decoder).avail_in as size_t);
            (*decoder).next_in = (*data).inbuf as *mut Bytef;
            (*decoder).avail_in = 0 as uInt;
            bin = bin.wrapping_add(desired);
            if ((*decoder).avail_out as size_t) < (*data).outbuf_len {
                let mut out_bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
                    php_stream_bucket,
                >();
                let mut bucketlen: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*decoder).avail_out as size_t);
                out_bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen),
                    bucketlen,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, out_bucket);
                (*decoder).avail_out = (*data).outbuf_len as uInt;
                (*decoder).next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_delref(bucket);
    }
    if !(*data).finished && php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
        status = Z_OK;
        while status == Z_OK
            && (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint) == false
        {
            status = run_inflate_filter(decoder, zlib_rs::InflateFlush::Finish);
            if ((*decoder).avail_out as size_t) < (*data).outbuf_len {
                let mut bucketlen_0: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*decoder).avail_out as size_t);
                bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen_0),
                    bucketlen_0,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, bucket);
                (*decoder).avail_out = (*data).outbuf_len as uInt;
                (*decoder).next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(bytes_consumed.is_null()) {
        *bytes_consumed = consumed;
    }
    return exit_status;
}
unsafe extern "C" fn php_zlib_inflate_dtor(mut thisfilter: *mut php_stream_filter) {
    if php_zend_type_core::ptr_is_present(thisfilter.is_null()) && php_zend_type_core::ptr_is_present((*thisfilter).abstract_0.value.ptr.is_null()) {
        let mut data: *mut php_zlib_filter_data = (*thisfilter).abstract_0.value.ptr
            as *mut php_zlib_filter_data;
        if !(*data).finished {
            zlib_rs::inflate::end(&mut (*data).inflate_stream);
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
static mut php_zlib_inflate_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_zlib_inflate_filter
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
            php_zlib_inflate_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> (),
        ),
        label: b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_zlib_deflate_filter(
    mut stream: *mut php_stream,
    mut thisfilter: *mut php_stream_filter,
    mut buckets_in: *mut php_stream_bucket_brigade,
    mut buckets_out: *mut php_stream_bucket_brigade,
    mut bytes_consumed: *mut size_t,
    mut flags: ::core::ffi::c_int,
) -> php_stream_filter_status_t {
    let mut data: *mut php_zlib_filter_data = ::core::ptr::null_mut::<
        php_zlib_filter_data,
    >();
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<
        php_stream_bucket,
    >();
    let mut consumed: size_t = 0 as size_t;
    let mut status: ::core::ffi::c_int = 0;
    let mut exit_status: php_stream_filter_status_t = PSFS_FEED_ME;
    if php_zend_type_core::ptr_is_absent(thisfilter.is_null()) || php_zend_type_core::ptr_is_absent((*thisfilter).abstract_0.value.ptr.is_null()) {
        return PSFS_ERR_FATAL;
    }
    data = (*thisfilter).abstract_0.value.ptr as *mut php_zlib_filter_data;
    while php_zend_type_core::ptr_is_present((*buckets_in).head.is_null()) {
        let mut bin: size_t = 0 as size_t;
        let mut desired: size_t = 0;
        bucket = (*buckets_in).head;
        bucket = php_stream_bucket_make_writeable(bucket);
        while bin < (*bucket).buflen as ::core::ffi::c_uint as size_t {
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
            (*data).strm.avail_in = desired as uInt;
            flush_mode = if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) {
                Z_FULL_FLUSH
            } else if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_INC) {
                Z_SYNC_FLUSH
            } else {
                Z_NO_FLUSH
            };
            (*data).finished = flush_mode != Z_NO_FLUSH;
            status = deflate(&raw mut (*data).strm, flush_mode);
            if status != Z_OK {
                php_stream_bucket_delref(bucket);
                return PSFS_ERR_FATAL;
            }
            desired = desired.wrapping_sub((*data).strm.avail_in as size_t);
            (*data).strm.next_in = (*data).inbuf as *mut Bytef;
            (*data).strm.avail_in = 0 as uInt;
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
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen),
                    bucketlen,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, out_bucket);
                (*data).strm.avail_out = (*data).outbuf_len as uInt;
                (*data).strm.next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
        consumed = consumed.wrapping_add((*bucket).buflen);
        php_stream_bucket_delref(bucket);
    }
    if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE)
        || php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_INC) && !(*data).finished
    {
        status = Z_OK;
        while status == Z_OK {
            status = deflate(
                &raw mut (*data).strm,
                if php_zend_type_core::flags_any_set(flags, PSFS_FLAG_FLUSH_CLOSE) { Z_FINISH } else { Z_SYNC_FLUSH },
            );
            (*data).finished = true;
            if ((*data).strm.avail_out as size_t) < (*data).outbuf_len {
                let mut bucketlen_0: size_t = (*data)
                    .outbuf_len
                    .wrapping_sub((*data).strm.avail_out as size_t);
                bucket = php_stream_bucket_new(
                    stream,
                    _estrndup((*data).outbuf as *mut ::core::ffi::c_char, bucketlen_0),
                    bucketlen_0,
                    1 as uint8_t,
                    0 as uint8_t,
                );
                php_stream_bucket_append(buckets_out, bucket);
                (*data).strm.avail_out = (*data).outbuf_len as uInt;
                (*data).strm.next_out = (*data).outbuf as *mut Bytef;
                exit_status = PSFS_PASS_ON;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(bytes_consumed.is_null()) {
        *bytes_consumed = consumed;
    }
    return exit_status;
}
unsafe extern "C" fn php_zlib_deflate_dtor(mut thisfilter: *mut php_stream_filter) {
    if php_zend_type_core::ptr_is_present(thisfilter.is_null()) && php_zend_type_core::ptr_is_present((*thisfilter).abstract_0.value.ptr.is_null()) {
        let mut data: *mut php_zlib_filter_data = (*thisfilter).abstract_0.value.ptr
            as *mut php_zlib_filter_data;
        deflateEnd(&raw mut (*data).strm);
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
static mut php_zlib_deflate_ops: php_stream_filter_ops = unsafe {
    _php_stream_filter_ops {
        filter: Some(
            php_zlib_deflate_filter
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
            php_zlib_deflate_dtor as unsafe extern "C" fn(*mut php_stream_filter) -> (),
        ),
        label: b"zlib.deflate\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_zlib_filter_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut fops: *const php_stream_filter_ops = ::core::ptr::null::<
        php_stream_filter_ops,
    >();
    let mut data: *mut php_zlib_filter_data = ::core::ptr::null_mut::<
        php_zlib_filter_data,
    >();
    let mut status: ::core::ffi::c_int = 0;
    data = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<php_zlib_filter_data>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<php_zlib_filter_data>() as size_t)
    }) as *mut php_zlib_filter_data;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed allocating %zd bytes\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<php_zlib_filter_data>(),
        );
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    (*data).strm.opaque = data as voidpf;
    (*data).strm.zalloc = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>,
        alloc_func,
    >(Some(php_zlib_alloc as unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf));
    (*data).strm.zfree = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>,
        free_func,
    >(Some(php_zlib_free as unsafe extern "C" fn(voidpf, voidpf) -> ()));
    (*data).inbuf_len = 0x8000 as size_t;
    (*data).outbuf_len = (*data).inbuf_len;
    (*data).strm.avail_out = (*data).outbuf_len as uInt;
    (*data).inbuf = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc((*data).inbuf_len)
    } else if false {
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
    }) as *mut Bytef as *mut ::core::ffi::c_uchar;
    (*data).strm.next_in = (*data).inbuf as *mut Bytef;
    if php_zend_type_core::ptr_is_absent((*data).inbuf.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed allocating %zd bytes\0" as *const u8 as *const ::core::ffi::c_char,
            (*data).inbuf_len,
        );
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    (*data).strm.avail_in = 0 as uInt;
    (*data).outbuf = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc((*data).outbuf_len)
    } else if false {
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
    }) as *mut Bytef as *mut ::core::ffi::c_uchar;
    (*data).strm.next_out = (*data).outbuf as *mut Bytef;
    if php_zend_type_core::ptr_is_absent((*data).outbuf.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed allocating %zd bytes\0" as *const u8 as *const ::core::ffi::c_char,
            (*data).outbuf_len,
        );
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*data).inbuf as *mut ::core::ffi::c_void);
        } else {
            _efree((*data).inbuf as *mut ::core::ffi::c_void);
        };
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(data as *mut ::core::ffi::c_void);
        } else {
            _efree(data as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    (*data).strm.data_type = Z_ASCII;
    if strcasecmp(
        filtername,
        b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut windowBits: ::core::ffi::c_int = -MAX_WBITS;
        if php_zend_type_core::ptr_is_present(filterparams.is_null()) {
            let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
            if (zval_get_type(filterparams) as ::core::ffi::c_int == IS_ARRAY
                || zval_get_type(filterparams) as ::core::ffi::c_int == IS_OBJECT)
                && {
                    tmpzval = zend_hash_str_find_ind(
                        (if zval_get_type(filterparams) as ::core::ffi::c_int == IS_ARRAY
                        {
                            (*filterparams).value.arr as *mut _zend_array
                        } else {
                            (if zval_get_type(filterparams) as ::core::ffi::c_int
                                == IS_OBJECT
                            {
                                (*(*(*filterparams).value.obj).handlers)
                                    .get_properties
                                    .expect(
                                        "non-null function pointer",
                                    )((*filterparams).value.obj as *mut zend_object)
                                    as *mut _zend_array
                            } else {
                                ::core::ptr::null_mut::<_zend_array>()
                            })
                        }),
                        b"window\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    php_zend_type_core::ptr_is_present(tmpzval.is_null())
                }
            {
                let mut tmp: zend_long = zval_get_long(tmpzval);
                if tmp < -MAX_WBITS as zend_long
                    || tmp > (MAX_WBITS + 32 as ::core::ffi::c_int) as zend_long
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Invalid parameter given for window size (%ld)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tmp,
                    );
                } else {
                    windowBits = tmp as ::core::ffi::c_int;
                }
            }
        }
        (*data).finished = '\0' as i32 != 0;
        (*data).persistent = persistent.into();
        let decoder = (*data).inflate_stream.write(zlib_rs::c_api::z_stream {
            next_in: (*data).inbuf,
            next_out: (*data).outbuf,
            avail_out: (*data).outbuf_len as uInt,
            data_type: Z_ASCII,
            opaque: data.cast(),
            zalloc: Some(php_zlib_alloc),
            zfree: Some(php_zlib_free),
            ..zlib_rs::c_api::z_stream::default()
        });
        status = zlib_rs::inflate::init(decoder, zlib_rs::InflateConfig {
            window_bits: windowBits,
        }) as ::core::ffi::c_int;
        fops = &raw const php_zlib_inflate_ops;
    } else if strcasecmp(
        filtername,
        b"zlib.deflate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut level: ::core::ffi::c_int = Z_DEFAULT_COMPRESSION;
        let mut windowBits_0: ::core::ffi::c_int = -MAX_WBITS;
        let mut memLevel: ::core::ffi::c_int = MAX_MEM_LEVEL;
        if php_zend_type_core::ptr_is_present(filterparams.is_null()) {
            let mut tmpzval_0: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut tmp_0: zend_long = 0;
            let mut current_block_60: u64;
            match zval_get_type(filterparams) as ::core::ffi::c_int {
                IS_ARRAY | IS_OBJECT => {
                    let mut ht: *mut HashTable = if zval_get_type(filterparams)
                        as ::core::ffi::c_int == IS_ARRAY
                    {
                        (*filterparams).value.arr as *mut HashTable
                    } else if zval_get_type(filterparams) as ::core::ffi::c_int
                        == IS_OBJECT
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
                        ht,
                        b"memory\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                        tmp_0 = zval_get_long(tmpzval_0);
                        if tmp_0 < 1 as zend_long || tmp_0 > MAX_MEM_LEVEL as zend_long {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Invalid parameter given for memory level (%ld)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                tmp_0,
                            );
                        } else {
                            memLevel = tmp_0 as ::core::ffi::c_int;
                        }
                    }
                    tmpzval_0 = zend_hash_str_find_ind(
                        ht,
                        b"window\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                        tmp_0 = zval_get_long(tmpzval_0);
                        if tmp_0 < -MAX_WBITS as zend_long
                            || tmp_0
                                > (MAX_WBITS + 16 as ::core::ffi::c_int) as zend_long
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Invalid parameter given for window size (%ld)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                tmp_0,
                            );
                        } else {
                            windowBits_0 = tmp_0 as ::core::ffi::c_int;
                        }
                    }
                    tmpzval_0 = zend_hash_str_find_ind(
                        ht,
                        b"level\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmpzval_0.is_null()) {
                        tmp_0 = zval_get_long(tmpzval_0);
                        current_block_60 = 12153676801065683938;
                    } else {
                        current_block_60 = 8545136480011357681;
                    }
                }
                IS_STRING | IS_DOUBLE | IS_LONG => {
                    tmp_0 = zval_get_long(filterparams);
                    current_block_60 = 12153676801065683938;
                }
                _ => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Invalid filter parameter, ignored\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block_60 = 8545136480011357681;
                }
            }
            match current_block_60 {
                12153676801065683938 => {
                    if tmp_0 < -(1 as ::core::ffi::c_int) as zend_long
                        || tmp_0 > 9 as zend_long
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Invalid compression level specified. (%ld)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            tmp_0,
                        );
                    } else {
                        level = tmp_0 as ::core::ffi::c_int;
                    }
                }
                _ => {}
            }
        }
        status = deflateInit2_(
            &raw mut (*data).strm,
            level,
            8 as ::core::ffi::c_int,
            windowBits_0,
            memLevel,
            0 as ::core::ffi::c_int,
            ZLIB_VERSION.as_ptr(),
            ::core::mem::size_of::<z_stream>() as ::core::ffi::c_int,
        );
        (*data).finished = true;
        fops = &raw const php_zlib_deflate_ops;
    } else {
        status = Z_DATA_ERROR;
    }
    if status != Z_OK {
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
pub static mut php_zlib_filter_factory: php_stream_filter_factory = unsafe {
    _php_stream_filter_factory {
        create_filter: Some(
            php_zlib_filter_create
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
