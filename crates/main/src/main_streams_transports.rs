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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_fiber = php_zend_layout::ZendFiber;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_fiber_context = php_zend_layout::ZendFiberContext;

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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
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
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn php_stream_context_get_option(
        context: *const php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn php_stream_context_set(
        stream: *mut php_stream,
        context: *mut php_stream_context,
    ) -> *mut php_stream_context;
    fn php_stream_from_persistent_id(
        persistent_id: *const ::core::ffi::c_char,
        stream: *mut *mut php_stream,
    ) -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    static mut file_globals: php_file_globals;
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
pub type __socklen_t = ::core::ffi::c_uint;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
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
pub type zend_atomic_bool_s = php_zend_layout::ZendAtomicBool;
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type socklen_t = __socklen_t;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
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
pub type sa_family_t = ::core::ffi::c_ushort;
pub type sockaddr = php_zend_layout::Sockaddr<sa_family_t>;
pub type php_stream_transport_factory_func = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut timeval,
    *mut php_stream_context,
) -> *mut php_stream;
pub type php_stream_transport_factory = Option<php_stream_transport_factory_func>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V36<zend_string, php_stream, sockaddr, socklen_t>;
pub type php_stream_xport_param = _php_stream_xport_param;
pub type _php_stream_xport_param = php_zend_layout::PhpStreamXportParamV2<C2RustUnnamed_18, C2RustUnnamed_17, C2RustUnnamed_16>;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V30<timeval, sockaddr, socklen_t>;

// Hand-written bitfield accessors (round 7): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/streams/transports.c; the storage field holds the
// low byte of the u32.
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const STREAM_XPORT_OP_SHUTDOWN: C2RustUnnamed_18 = 9;
pub const STREAM_XPORT_OP_SEND: C2RustUnnamed_18 = 8;
pub const STREAM_XPORT_OP_RECV: C2RustUnnamed_18 = 7;
pub const STREAM_XPORT_OP_GET_PEER_NAME: C2RustUnnamed_18 = 6;
pub const STREAM_XPORT_OP_GET_NAME: C2RustUnnamed_18 = 5;
pub const STREAM_XPORT_OP_CONNECT_ASYNC: C2RustUnnamed_18 = 4;
pub const STREAM_XPORT_OP_ACCEPT: C2RustUnnamed_18 = 3;
pub const STREAM_XPORT_OP_LISTEN: C2RustUnnamed_18 = 2;
pub const STREAM_XPORT_OP_CONNECT: C2RustUnnamed_18 = 1;
pub const STREAM_XPORT_OP_BIND: C2RustUnnamed_18 = 0;
pub type php_file_globals = php_zend_layout::PhpFileGlobals<HashTable, php_stream_context, hostent>;
pub type hostent = php_zend_layout::Hostent;
pub type php_stream_xport_send_recv_flags = ::core::ffi::c_uint;
pub const STREAM_PEEK: php_stream_xport_send_recv_flags = 2;
pub const STREAM_OOB: php_stream_xport_send_recv_flags = 1;
pub type stream_shutdown_t = ::core::ffi::c_uint;
pub const STREAM_SHUT_RDWR: stream_shutdown_t = 2;
pub const STREAM_SHUT_WR: stream_shutdown_t = 1;
pub const STREAM_SHUT_RD: stream_shutdown_t = 0;
pub type php_stream_xport_crypt_method_t = ::core::ffi::c_uint;
pub const STREAM_CRYPTO_METHOD_ANY_SERVER: php_stream_xport_crypt_method_t = 126;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLS_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_SERVER: php_stream_xport_crypt_method_t = 64;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_SERVER: php_stream_xport_crypt_method_t = 32;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_SERVER: php_stream_xport_crypt_method_t = 16;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_SERVER: php_stream_xport_crypt_method_t = 8;
pub const STREAM_CRYPTO_METHOD_SSLv23_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_SSLv3_SERVER: php_stream_xport_crypt_method_t = 4;
pub const STREAM_CRYPTO_METHOD_SSLv2_SERVER: php_stream_xport_crypt_method_t = 2;
pub const STREAM_CRYPTO_METHOD_ANY_CLIENT: php_stream_xport_crypt_method_t = 127;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLS_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT: php_stream_xport_crypt_method_t = 65;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT: php_stream_xport_crypt_method_t = 33;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT: php_stream_xport_crypt_method_t = 17;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT: php_stream_xport_crypt_method_t = 9;
pub const STREAM_CRYPTO_METHOD_SSLv23_CLIENT: php_stream_xport_crypt_method_t = 57;
pub const STREAM_CRYPTO_METHOD_SSLv3_CLIENT: php_stream_xport_crypt_method_t = 5;
pub const STREAM_CRYPTO_METHOD_SSLv2_CLIENT: php_stream_xport_crypt_method_t = 3;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19V20;
pub type php_stream_xport_crypto_param = _php_stream_xport_crypto_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_xport_crypto_param {
    pub inputs: C2RustUnnamed_21,
    pub outputs: C2RustUnnamed_19,
    pub op: C2RustUnnamed_20,
}
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const STREAM_XPORT_CRYPTO_OP_ENABLE: C2RustUnnamed_20 = 1;
pub const STREAM_XPORT_CRYPTO_OP_SETUP: C2RustUnnamed_20 = 0;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21V13<php_stream, php_stream_xport_crypt_method_t>;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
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
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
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
pub const PHP_STREAM_FLAG_NO_IO: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const PHP_STREAM_PERSISTENT_SUCCESS: ::core::ffi::c_int = 0;
pub const PHP_STREAM_PERSISTENT_FAILURE: ::core::ffi::c_int = 1;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_PERSISTENT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_FREE_CLOSE_PERSISTENT: ::core::ffi::c_int =
    PHP_STREAM_FREE_CLOSE | PHP_STREAM_FREE_PERSISTENT;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STREAM_XPORT_SERVER: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STREAM_XPORT_CONNECT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const STREAM_XPORT_BIND: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const STREAM_XPORT_LISTEN: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const STREAM_XPORT_CONNECT_ASYNC: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
static mut xport_hash: HashTable = _zend_array {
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
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_get_hash() -> *mut HashTable {
    return &raw mut xport_hash;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_register(
    mut protocol: *const ::core::ffi::c_char,
    mut factory: php_stream_transport_factory,
) -> ::core::ffi::c_int {
    let mut str: *mut zend_string = zend_string_init_interned.expect("non-null function pointer")(
        protocol,
        strlen(protocol),
        true,
    ) as *mut zend_string;
    zend_hash_update_ptr(
        &raw mut xport_hash,
        str as *mut zend_string,
        ::core::mem::transmute::<php_stream_transport_factory, *mut ::core::ffi::c_void>(factory),
    );
    zend_string_release_ex(str as *mut zend_string, true);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_unregister(
    mut protocol: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return zend_hash_str_del(&raw mut xport_hash, protocol, strlen(protocol))
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_xport_create(
    mut name: *const ::core::ffi::c_char,
    mut namelen: size_t,
    mut options: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut persistent_id: *const ::core::ffi::c_char,
    mut timeout: *mut timeval,
    mut context: *mut php_stream_context,
    mut error_string: *mut *mut zend_string,
    mut error_code: *mut ::core::ffi::c_int,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut factory: php_stream_transport_factory = None;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut protocol: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut orig_path: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut n: size_t = 0 as size_t;
    let mut failed: bool = false_0 != 0;
    let mut bailout: bool = false_0 != 0;
    let mut error_text: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut default_timeout: timeval = timeval {
        tv_sec: 0 as __time_t,
        tv_usec: 0 as __suseconds_t,
    };
    default_timeout.tv_sec = file_globals.default_socket_timeout as __time_t;
    if php_zend_type_core::ptr_is_absent(timeout.is_null()) {
        timeout = &raw mut default_timeout;
    }
    if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        match php_stream_from_persistent_id(persistent_id, &raw mut stream) {
            PHP_STREAM_PERSISTENT_SUCCESS => {
                if PHP_STREAM_OPTION_RETURN_OK
                    == _php_stream_set_option(
                        stream,
                        12 as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    )
                {
                    return stream;
                }
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE_PERSISTENT);
                stream = ::core::ptr::null_mut::<php_stream>();
            }
            PHP_STREAM_PERSISTENT_FAILURE | _ => {}
        }
    }
    orig_path = name;
    p = name;
    while *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
        || *p as ::core::ffi::c_int == '+' as i32
        || *p as ::core::ffi::c_int == '-' as i32
        || *p as ::core::ffi::c_int == '.' as i32
    {
        n = n.wrapping_add(1);
        p = p.offset(1);
    }
    if *p as ::core::ffi::c_int == ':' as i32
        && n > 1 as size_t
        && strncmp(
            b"://\0" as *const u8 as *const ::core::ffi::c_char,
            p,
            3 as size_t,
        ) == 0
    {
        protocol = name;
        name = p.offset(3 as ::core::ffi::c_int as isize);
        namelen = namelen.wrapping_sub(n.wrapping_add(3 as size_t));
    } else {
        protocol = b"tcp\0" as *const u8 as *const ::core::ffi::c_char;
        n = 3 as size_t;
    }
    if php_zend_type_core::ptr_is_present(protocol.is_null()) {
        factory = ::core::mem::transmute::<*mut ::core::ffi::c_void, php_stream_transport_factory>(
            zend_hash_str_find_ptr(&raw mut xport_hash, protocol, n),
        );
        if factory.is_none() {
            let mut wrapper_name: [::core::ffi::c_char; 32] = [0; 32];
            if n >= ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize {
                n = (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
            let mut php_str_len: size_t = 0;
            if n >= ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize {
                php_str_len = (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            } else {
                php_str_len = n;
            }
            memcpy(
                &raw mut wrapper_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                protocol as *const ::core::ffi::c_void,
                php_str_len,
            );
            wrapper_name[php_str_len as usize] = '\0' as i32 as ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(error_string.is_null()) {
                *error_string = zend_strpprintf(
                    0 as size_t,
                    b"Unable to find the socket transport \"%s\" - did you forget to enable it when you configured PHP?\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut wrapper_name as *mut ::core::ffi::c_char,
                );
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to find the socket transport \"%s\" - did you forget to enable it when you configured PHP?\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut wrapper_name as *mut ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut::<php_stream>();
        }
    }
    if factory.is_none() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Could not find a factory !?\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    stream = factory.expect("non-null function pointer")(
        protocol,
        n,
        name,
        namelen,
        persistent_id,
        options,
        flags,
        timeout,
        context,
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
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
            php_stream_context_set(stream, context);
            (*stream).orig_path = if if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } != 0
            {
                __zend_strdup(orig_path)
            } else {
                _estrdup(orig_path)
            };
            if php_zend_type_core::flags_are_clear(flags, STREAM_XPORT_SERVER) {
                if flags & (STREAM_XPORT_CONNECT | STREAM_XPORT_CONNECT_ASYNC) != 0 {
                    if -(1 as ::core::ffi::c_int)
                        == php_stream_xport_connect(
                            stream,
                            name,
                            namelen,
                            (if php_zend_type_core::flags_any_set(flags, STREAM_XPORT_CONNECT_ASYNC) {
                                1 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }),
                            timeout,
                            &raw mut error_text,
                            error_code,
                        )
                    {
                        if php_zend_type_core::ptr_is_present(error_string.is_null()) {
                            *error_string = error_text;
                        } else {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"connect() failed: %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                if php_zend_type_core::ptr_is_present(error_text.is_null()) {
                                    &raw mut (*error_text).val as *mut ::core::ffi::c_char
                                        as *const ::core::ffi::c_char
                                } else {
                                    b"Unspecified error\0" as *const u8
                                        as *const ::core::ffi::c_char
                                },
                            );
                            if php_zend_type_core::ptr_is_present(error_text.is_null()) {
                                zend_string_release_ex(
                                    error_text as *mut zend_string,
                                    false,
                                );
                                error_text = ::core::ptr::null_mut::<zend_string>();
                            }
                        }
                        failed = true_0 != 0;
                    }
                }
            } else if php_zend_type_core::flags_any_set(flags, STREAM_XPORT_BIND) {
                if 0 as ::core::ffi::c_int
                    != php_stream_xport_bind(stream, name, namelen, &raw mut error_text)
                {
                    if php_zend_type_core::ptr_is_present(error_string.is_null()) {
                        *error_string = error_text;
                    } else {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"bind() failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
                            if php_zend_type_core::ptr_is_present(error_text.is_null()) {
                                &raw mut (*error_text).val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_char
                            } else {
                                b"Unspecified error\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                        if php_zend_type_core::ptr_is_present(error_text.is_null()) {
                            zend_string_release_ex(
                                error_text as *mut zend_string,
                                false,
                            );
                            error_text = ::core::ptr::null_mut::<zend_string>();
                        }
                    }
                    failed = true_0 != 0;
                } else if php_zend_type_core::flags_any_set(flags, STREAM_XPORT_LISTEN) {
                    let mut zbacklog: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut backlog: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
                    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL_0
                    }) as *mut php_stream_context)
                        .is_null()
                        && {
                            zbacklog = php_stream_context_get_option(
                                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                                    (*(*stream).ctx).ptr
                                } else {
                                    NULL_0
                                }) as *mut php_stream_context,
                                b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                                b"backlog\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            php_zend_type_core::ptr_is_present(zbacklog.is_null())
                        }
                    {
                        backlog = zval_get_long(zbacklog) as ::core::ffi::c_int;
                    }
                    if 0 as ::core::ffi::c_int
                        != php_stream_xport_listen(stream, backlog, &raw mut error_text)
                    {
                        if php_zend_type_core::ptr_is_present(error_string.is_null()) {
                            *error_string = error_text;
                        } else {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"listen() failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                if php_zend_type_core::ptr_is_present(error_text.is_null()) {
                                    &raw mut (*error_text).val as *mut ::core::ffi::c_char
                                        as *const ::core::ffi::c_char
                                } else {
                                    b"Unspecified error\0" as *const u8
                                        as *const ::core::ffi::c_char
                                },
                            );
                            if php_zend_type_core::ptr_is_present(error_text.is_null()) {
                                zend_string_release_ex(
                                    error_text as *mut zend_string,
                                    false,
                                );
                                error_text = ::core::ptr::null_mut::<zend_string>();
                            }
                        }
                        failed = true_0 != 0;
                    }
                }
                if !failed {
                    (*stream).flags |= PHP_STREAM_FLAG_NO_IO as uint32_t;
                }
            }
        } else {
            executor_globals.bailout = __orig_bailout;
            bailout = true_0 != 0;
        }
        executor_globals.bailout = __orig_bailout;
    }
    if failed as ::core::ffi::c_int != 0 || php_zend_type_core::value_is_nonzero(bailout as ::core::ffi::c_int) {
        if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE_PERSISTENT);
        } else {
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        }
        stream = ::core::ptr::null_mut::<php_stream>();
        if bailout {
            _zend_bailout(
                b"/home/hatch/workspace/php-src/main/streams/transports.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                193 as uint32_t,
            );
        }
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_bind(
    mut stream: *mut php_stream,
    mut name: *const ::core::ffi::c_char,
    mut namelen: size_t,
    mut error_text: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = STREAM_XPORT_OP_BIND;
    param.inputs.name = name as *mut ::core::ffi::c_char;
    param.inputs.namelen = namelen;
    param.set_want_errortext(
        (if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            *error_text = param.outputs.error_text;
        }
        return param.outputs.returncode;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_connect(
    mut stream: *mut php_stream,
    mut name: *const ::core::ffi::c_char,
    mut namelen: size_t,
    mut asynchronous: ::core::ffi::c_int,
    mut timeout: *mut timeval,
    mut error_text: *mut *mut zend_string,
    mut error_code: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = (if php_zend_type_core::value_is_nonzero(asynchronous) {
        STREAM_XPORT_OP_CONNECT_ASYNC as ::core::ffi::c_int
    } else {
        STREAM_XPORT_OP_CONNECT as ::core::ffi::c_int
    }) as C2RustUnnamed_18;
    param.inputs.name = name as *mut ::core::ffi::c_char;
    param.inputs.namelen = namelen;
    param.inputs.timeout = timeout;
    param.set_want_errortext(
        (if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            *error_text = param.outputs.error_text;
        }
        if php_zend_type_core::ptr_is_present(error_code.is_null()) {
            *error_code = param.outputs.error_code;
        }
        return param.outputs.returncode;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_listen(
    mut stream: *mut php_stream,
    mut backlog: ::core::ffi::c_int,
    mut error_text: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = STREAM_XPORT_OP_LISTEN;
    param.inputs.backlog = backlog;
    param.set_want_errortext(
        (if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            *error_text = param.outputs.error_text;
        }
        return param.outputs.returncode;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_accept(
    mut stream: *mut php_stream,
    mut client: *mut *mut php_stream,
    mut textaddr: *mut *mut zend_string,
    mut addr: *mut *mut ::core::ffi::c_void,
    mut addrlen: *mut socklen_t,
    mut timeout: *mut timeval,
    mut error_text: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = STREAM_XPORT_OP_ACCEPT;
    param.inputs.timeout = timeout;
    param.set_want_addr(
        (if php_zend_type_core::ptr_is_present(addr.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    param.set_want_textaddr(
        (if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    param.set_want_errortext(
        (if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        *client = param.outputs.client;
        if php_zend_type_core::ptr_is_present(addr.is_null()) {
            *addr = param.outputs.addr as *mut ::core::ffi::c_void;
            *addrlen = param.outputs.addrlen;
        }
        if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
            *textaddr = param.outputs.textaddr;
        }
        if php_zend_type_core::ptr_is_present(error_text.is_null()) {
            *error_text = param.outputs.error_text;
        }
        return param.outputs.returncode;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_get_name(
    mut stream: *mut php_stream,
    mut want_peer: ::core::ffi::c_int,
    mut textaddr: *mut *mut zend_string,
    mut addr: *mut *mut ::core::ffi::c_void,
    mut addrlen: *mut socklen_t,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = (if php_zend_type_core::value_is_nonzero(want_peer) {
        STREAM_XPORT_OP_GET_PEER_NAME as ::core::ffi::c_int
    } else {
        STREAM_XPORT_OP_GET_NAME as ::core::ffi::c_int
    }) as C2RustUnnamed_18;
    param.set_want_addr(
        (if php_zend_type_core::ptr_is_present(addr.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    param.set_want_textaddr(
        (if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        if php_zend_type_core::ptr_is_present(addr.is_null()) {
            *addr = param.outputs.addr as *mut ::core::ffi::c_void;
            *addrlen = param.outputs.addrlen;
        }
        if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
            *textaddr = param.outputs.textaddr;
        }
        return param.outputs.returncode;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_crypto_setup(
    mut stream: *mut php_stream,
    mut crypto_method: php_stream_xport_crypt_method_t,
    mut session_stream: *mut php_stream,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_crypto_param = _php_stream_xport_crypto_param {
        inputs: C2RustUnnamed_21 {
            session: ::core::ptr::null_mut::<php_stream>(),
            activate: 0,
            method: 0 as php_stream_xport_crypt_method_t,
        },
        outputs: C2RustUnnamed_19 { returncode: 0 },
        op: STREAM_XPORT_CRYPTO_OP_SETUP,
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_crypto_param>() as size_t,
    );
    param.op = STREAM_XPORT_CRYPTO_OP_SETUP;
    param.inputs.method = crypto_method;
    param.inputs.session = session_stream;
    ret = _php_stream_set_option(
        stream,
        8 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        return param.outputs.returncode;
    }
    php_error_docref(
        b"streams.crypto\0" as *const u8 as *const ::core::ffi::c_char,
        E_WARNING,
        b"This stream does not support SSL/crypto\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_crypto_enable(
    mut stream: *mut php_stream,
    mut activate: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_crypto_param = _php_stream_xport_crypto_param {
        inputs: C2RustUnnamed_21 {
            session: ::core::ptr::null_mut::<php_stream>(),
            activate: 0,
            method: 0 as php_stream_xport_crypt_method_t,
        },
        outputs: C2RustUnnamed_19 { returncode: 0 },
        op: STREAM_XPORT_CRYPTO_OP_SETUP,
    };
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_crypto_param>() as size_t,
    );
    param.op = STREAM_XPORT_CRYPTO_OP_ENABLE;
    param.inputs.activate = activate;
    ret = _php_stream_set_option(
        stream,
        8 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        return param.outputs.returncode;
    }
    php_error_docref(
        b"streams.crypto\0" as *const u8 as *const ::core::ffi::c_char,
        E_WARNING,
        b"This stream does not support SSL/crypto\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_recvfrom(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut buflen: size_t,
    mut flags: ::core::ffi::c_int,
    mut addr: *mut *mut ::core::ffi::c_void,
    mut addrlen: *mut socklen_t,
    mut textaddr: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut recvd_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = STREAM_XPORT_OP_RECV;
    param.set_want_addr(
        (if php_zend_type_core::ptr_is_present(addr.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    param.set_want_textaddr(
        (if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    param.inputs.buf = buf;
    param.inputs.buflen = buflen;
    param.inputs.flags = flags;
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        if php_zend_type_core::ptr_is_present(addr.is_null()) {
            *addr = param.outputs.addr as *mut ::core::ffi::c_void;
            *addrlen = param.outputs.addrlen;
        }
        if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
            *textaddr = param.outputs.textaddr;
        }
        return recvd_len + param.outputs.returncode;
    }
    return if php_zend_type_core::value_is_nonzero(recvd_len) {
        recvd_len
    } else {
        -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_sendto(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut buflen: size_t,
    mut flags: ::core::ffi::c_int,
    mut addr: *mut ::core::ffi::c_void,
    mut addrlen: socklen_t,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut oob: ::core::ffi::c_int = 0;
    oob = (flags & STREAM_OOB as ::core::ffi::c_int == STREAM_OOB as ::core::ffi::c_int)
        as ::core::ffi::c_int;
    if (php_zend_type_core::value_is_nonzero(oob) || php_zend_type_core::ptr_is_present(addr.is_null())) && php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot write OOB data, or data to a targeted address on a filtered stream\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = STREAM_XPORT_OP_SEND;
    param.set_want_addr(
        (if php_zend_type_core::ptr_is_present(addr.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    param.inputs.buf = buf as *mut ::core::ffi::c_char;
    param.inputs.buflen = buflen;
    param.inputs.flags = flags;
    param.inputs.addr = addr as *mut sockaddr;
    param.inputs.addrlen = addrlen;
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        return param.outputs.returncode;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_xport_shutdown(
    mut stream: *mut php_stream,
    mut how: stream_shutdown_t,
) -> ::core::ffi::c_int {
    let mut param: php_stream_xport_param = _php_stream_xport_param {
        op: STREAM_XPORT_OP_BIND,
        want_addr_want_textaddr_want_errortext_how: [0; 1],
        c2rust_padding: [0; 3],
        inputs: C2RustUnnamed_17 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            namelen: 0,
            timeout: ::core::ptr::null_mut::<timeval>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buflen: 0,
            addrlen: 0,
            backlog: 0,
            flags: 0,
        },
        outputs: C2RustUnnamed_16 {
            client: ::core::ptr::null_mut::<php_stream>(),
            addr: ::core::ptr::null_mut::<sockaddr>(),
            addrlen: 0,
            textaddr: ::core::ptr::null_mut::<zend_string>(),
            error_text: ::core::ptr::null_mut::<zend_string>(),
            returncode: 0,
            error_code: 0,
        },
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    memset(
        &raw mut param as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_xport_param>() as size_t,
    );
    param.op = STREAM_XPORT_OP_SHUTDOWN;
    param.set_how(how as ::core::ffi::c_uint as ::core::ffi::c_uint);
    ret = _php_stream_set_option(
        stream,
        7 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut param as *mut ::core::ffi::c_void,
    );
    if ret == PHP_STREAM_OPTION_RETURN_OK {
        return param.outputs.returncode;
    }
    return -(1 as ::core::ffi::c_int);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
