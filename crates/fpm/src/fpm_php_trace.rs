// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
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
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    static mut sapi_globals: sapi_globals_struct;
    fn fpm_trace_ready(pid: pid_t) -> ::core::ffi::c_int;
    fn fpm_trace_close(pid: pid_t) -> ::core::ffi::c_int;
    fn fpm_trace_get_long(
        addr: ::core::ffi::c_long,
        data: *mut ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn fpm_trace_get_strz(
        buf: *mut ::core::ffi::c_char,
        sz: size_t,
        addr: ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn fpm_scoreboard_update(
        idle: ::core::ffi::c_int,
        active: ::core::ffi::c_int,
        lq: ::core::ffi::c_int,
        lq_len: ::core::ffi::c_int,
        requests: ::core::ffi::c_int,
        max_children_reached: ::core::ffi::c_int,
        slow_rq: ::core::ffi::c_int,
        memory_max: size_t,
        action: ::core::ffi::c_int,
        scoreboard: *mut fpm_scoreboard_s,
    );
    fn zlog_print_time(
        tv: *mut timeval,
        timebuf: *mut ::core::ffi::c_char,
        timebuf_len: size_t,
    ) -> size_t;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn fpm_pctl_kill(pid: pid_t, how: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type clock_t = __clock_t;
pub type time_t = __time_t;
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
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type _zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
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
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type sapi_headers_struct = php_zend_layout::SapiHeaders<zend_llist>;
pub type _sapi_post_entry = php_zend_layout::SapiPostEntry;
pub type sapi_post_entry = _sapi_post_entry;
pub type sapi_request_info = php_zend_layout::SapiRequestInfo<_php_stream, sapi_post_entry>;
pub type sapi_request_parse_body_context = php_zend_layout::SapiRequestParseBodyContext<C2RustUnnamed_15>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V5;
pub type _sapi_globals_struct = php_zend_layout::SapiGlobals<sapi_request_info, sapi_headers_struct, zend_stat_t, HashTable, zval, zend_fcall_info_cache, sapi_request_parse_body_context>;
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_child_s {
    pub prev: *mut fpm_child_s,
    pub next: *mut fpm_child_s,
    pub started: timeval,
    pub wp: *mut fpm_worker_pool_s,
    pub ev_stdout: fpm_event_s,
    pub ev_stderr: fpm_event_s,
    pub ev_free: fpm_event_s,
    pub shm_slot_i: ::core::ffi::c_int,
    pub fd_stdout: ::core::ffi::c_int,
    pub fd_stderr: ::core::ffi::c_int,
    pub tracer: Option<unsafe extern "C" fn(*mut fpm_child_s) -> ()>,
    pub slow_logged: timeval,
    pub idle_kill: bool,
    pub postponed_free: bool,
    pub pid: pid_t,
    pub scoreboard_i: ::core::ffi::c_int,
    pub log_stream: *mut zlog_stream,
}
pub type zlog_stream = php_zend_layout::ZlogStreamV3<zlog_stream_buffer>;
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
pub type zlog_stream_buffer = php_zend_layout::ZlogStreamBuffer;
pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
pub type fpm_worker_pool_s = php_zend_layout::FpmWorkerPoolSV2<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_child_s, fpm_scoreboard_s, fpm_event_s>;
pub type fpm_scoreboard_s = php_zend_layout::FpmScoreboardS<C2RustUnnamed_17, atomic_t, time_t, fpm_scoreboard_proc_s>;
pub type fpm_scoreboard_proc_s = php_zend_layout::FpmScoreboardProcS<C2RustUnnamed_16, time_t, pid_t, fpm_request_stage_e, timeval, tms>;
pub type tms = php_zend_layout::Tms<clock_t>;
pub type fpm_request_stage_e = ::core::ffi::c_uint;
pub const FPM_REQUEST_FINISHED: fpm_request_stage_e = 6;
pub const FPM_REQUEST_END: fpm_request_stage_e = 5;
pub const FPM_REQUEST_EXECUTING: fpm_request_stage_e = 4;
pub const FPM_REQUEST_INFO: fpm_request_stage_e = 3;
pub const FPM_REQUEST_READING_HEADERS: fpm_request_stage_e = 2;
pub const FPM_REQUEST_ACCEPTING: fpm_request_stage_e = 1;
pub const FPM_REQUEST_CREATING: fpm_request_stage_e = 0;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V17<atomic_t>;
pub type atomic_t = ::core::ffi::c_ulong;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V11<atomic_t>;
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
pub type key_value_s = php_zend_layout::KeyValueS;
pub const ZLOG_NOTICE: C2RustUnnamed_18 = 2;
pub const FPM_PCTL_CONT: C2RustUnnamed_19 = 2;
pub const ZLOG_ERROR: C2RustUnnamed_18 = 4;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_18 = 5;
pub const ZLOG_WARNING: C2RustUnnamed_18 = 3;
pub const ZLOG_DEBUG: C2RustUnnamed_18 = 1;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const FPM_PCTL_KILL: C2RustUnnamed_19 = 4;
pub const FPM_PCTL_QUIT: C2RustUnnamed_19 = 3;
pub const FPM_PCTL_STOP: C2RustUnnamed_19 = 1;
pub const FPM_PCTL_TERM: C2RustUnnamed_19 = 0;
pub const ZEND_CALL_CODE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 16 as ::core::ffi::c_int;
pub const ZEND_CALL_NESTED: ::core::ffi::c_int = (0 as ::core::ffi::c_int)
    << 17 as ::core::ffi::c_int;
pub const ZEND_CALL_TOP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 17 as ::core::ffi::c_int;
pub const ZEND_CALL_NESTED_CODE: ::core::ffi::c_int = ZEND_CALL_CODE | ZEND_CALL_NESTED;
pub const ZEND_CALL_TOP_CODE: ::core::ffi::c_int = ZEND_CALL_CODE | ZEND_CALL_TOP;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn fpm_php_trace_dump(
    mut child: *mut fpm_child_s,
    mut slowlog: *mut FILE,
) -> ::core::ffi::c_int {
    let mut callers_limit: ::core::ffi::c_int = (*(*(*child).wp).config)
        .request_slowlog_trace_depth;
    let mut pid: pid_t = (*child).pid;
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut execute_data: ::core::ffi::c_long = 0;
    let mut path_translated: ::core::ffi::c_long = 0;
    let mut l: ::core::ffi::c_long = 0;
    gettimeofday(&raw mut tv, ::core::ptr::null_mut::<::core::ffi::c_void>());
    zlog_print_time(
        &raw mut tv,
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
    );
    fprintf(
        slowlog,
        b"\n%s [pool %s] pid %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
        (*(*(*child).wp).config).name,
        pid,
    );
    if 0 as ::core::ffi::c_int
        > fpm_trace_get_long(
            &raw mut sapi_globals.request_info.path_translated as ::core::ffi::c_long,
            &raw mut l,
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    path_translated = l;
    if 0 as ::core::ffi::c_int
        > fpm_trace_get_strz(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            path_translated,
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    fprintf(
        slowlog,
        b"script_filename = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
    );
    if 0 as ::core::ffi::c_int
        > fpm_trace_get_long(
            &raw mut executor_globals.current_execute_data as ::core::ffi::c_long,
            &raw mut l,
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    execute_data = l;
    while php_zend_type_core::value_is_nonzero(execute_data) {
        let mut function: ::core::ffi::c_long = 0;
        let mut function_name: ::core::ffi::c_long = 0;
        let mut file_name: ::core::ffi::c_long = 0;
        let mut prev: ::core::ffi::c_long = 0;
        let mut lineno: uint32_t = 0 as uint32_t;
        if 0 as ::core::ffi::c_int
            > fpm_trace_get_long(
                (execute_data as ::core::ffi::c_ulong)
                    .wrapping_add(24 as ::core::ffi::c_ulong) as ::core::ffi::c_long,
                &raw mut l,
            )
        {
            return -(1 as ::core::ffi::c_int);
        }
        function = l;
        if php_zend_type_core::value_is_nonzero(function)
            && 0 as usize
                == function as usize
                    & (::core::mem::size_of::<::core::ffi::c_long>() as usize)
                        .wrapping_sub(1 as usize)
        {
            if 0 as ::core::ffi::c_int
                > fpm_trace_get_long(
                    (function as ::core::ffi::c_ulong)
                        .wrapping_add(8 as ::core::ffi::c_ulong) as ::core::ffi::c_long,
                    &raw mut l,
                )
            {
                return -(1 as ::core::ffi::c_int);
            }
            function_name = l;
            if function_name == 0 as ::core::ffi::c_long {
                let mut call_info: *mut uint32_t = &raw mut l as *mut uint32_t;
                if 0 as ::core::ffi::c_int
                    > fpm_trace_get_long(
                        (execute_data as ::core::ffi::c_ulong)
                            .wrapping_add(40 as ::core::ffi::c_ulong)
                            as ::core::ffi::c_long,
                        &raw mut l,
                    )
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if *call_info & (ZEND_CALL_CODE | ZEND_CALL_TOP) as uint32_t
                    == ZEND_CALL_TOP_CODE as uint32_t
                {
                    return 0 as ::core::ffi::c_int
                } else if *call_info & (ZEND_CALL_CODE | ZEND_CALL_TOP) as uint32_t
                    == ZEND_CALL_NESTED_CODE as uint32_t
                {
                    memcpy(
                        &raw mut buf as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        b"[INCLUDE_OR_EVAL]\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t,
                    );
                } else {
                    unreachable!();
                }
            } else if 0 as ::core::ffi::c_int
                > fpm_trace_get_strz(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
                    (function_name as ::core::ffi::c_ulong)
                        .wrapping_add(24 as ::core::ffi::c_ulong) as ::core::ffi::c_long,
                )
            {
                return -(1 as ::core::ffi::c_int)
            }
        } else {
            memcpy(
                &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                b"???\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
            );
        }
        fprintf(
            slowlog,
            b"[0x%016lx] \0" as *const u8 as *const ::core::ffi::c_char,
            execute_data,
        );
        fprintf(
            slowlog,
            b"%s()\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut buf as *mut ::core::ffi::c_char,
        );
        *(&raw mut buf as *mut ::core::ffi::c_char) = '\0' as i32 as ::core::ffi::c_char;
        if 0 as ::core::ffi::c_int
            > fpm_trace_get_long(
                (execute_data as ::core::ffi::c_ulong)
                    .wrapping_add(48 as ::core::ffi::c_ulong) as ::core::ffi::c_long,
                &raw mut l,
            )
        {
            return -(1 as ::core::ffi::c_int);
        }
        prev = l;
        execute_data = prev;
        while php_zend_type_core::value_is_nonzero(prev) {
            let mut type_0: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
            if 0 as ::core::ffi::c_int
                > fpm_trace_get_long(
                    (prev as ::core::ffi::c_ulong)
                        .wrapping_add(24 as ::core::ffi::c_ulong) as ::core::ffi::c_long,
                    &raw mut l,
                )
            {
                return -(1 as ::core::ffi::c_int);
            }
            function = l;
            if !(php_zend_type_core::value_is_nonzero(function)
                && 0 as usize
                    == function as usize
                        & (::core::mem::size_of::<::core::ffi::c_long>() as usize)
                            .wrapping_sub(1 as usize))
            {
                break;
            }
            type_0 = &raw mut l as *mut zend_uchar;
            if 0 as ::core::ffi::c_int
                > fpm_trace_get_long(
                    (function as ::core::ffi::c_ulong)
                        .wrapping_add(0 as ::core::ffi::c_ulong) as ::core::ffi::c_long,
                    &raw mut l,
                )
            {
                return -(1 as ::core::ffi::c_int);
            }
            if *type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
                if 0 as ::core::ffi::c_int
                    > fpm_trace_get_long(
                        (function as ::core::ffi::c_ulong)
                            .wrapping_add(168 as ::core::ffi::c_ulong)
                            as ::core::ffi::c_long,
                        &raw mut l,
                    )
                {
                    return -(1 as ::core::ffi::c_int);
                }
                file_name = l;
                if 0 as ::core::ffi::c_int
                    > fpm_trace_get_strz(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
                        (file_name as ::core::ffi::c_ulong)
                            .wrapping_add(24 as ::core::ffi::c_ulong)
                            as ::core::ffi::c_long,
                    )
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if 0 as ::core::ffi::c_int
                    > fpm_trace_get_long(
                        (prev as ::core::ffi::c_ulong)
                            .wrapping_add(0 as ::core::ffi::c_ulong)
                            as ::core::ffi::c_long,
                        &raw mut l,
                    )
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if php_zend_type_core::value_is_nonzero(l)
                    && 0 as usize
                        == l as usize
                            & (::core::mem::size_of::<::core::ffi::c_long>() as usize)
                                .wrapping_sub(1 as usize)
                {
                    let mut opline: ::core::ffi::c_long = l;
                    let mut lu: *mut uint32_t = &raw mut l as *mut uint32_t;
                    if 0 as ::core::ffi::c_int
                        > fpm_trace_get_long(
                            (opline as ::core::ffi::c_ulong)
                                .wrapping_add(24 as ::core::ffi::c_ulong)
                                as ::core::ffi::c_long,
                            &raw mut l,
                        )
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    lineno = *lu;
                }
                break;
            } else {
                if 0 as ::core::ffi::c_int
                    > fpm_trace_get_long(
                        (prev as ::core::ffi::c_ulong)
                            .wrapping_add(48 as ::core::ffi::c_ulong)
                            as ::core::ffi::c_long,
                        &raw mut l,
                    )
                {
                    return -(1 as ::core::ffi::c_int);
                }
                prev = l;
            }
        }
        fprintf(
            slowlog,
            b" %s:%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            if *(&raw mut buf as *mut ::core::ffi::c_char) as ::core::ffi::c_int != 0 {
                &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
            } else {
                b"unknown\0" as *const u8 as *const ::core::ffi::c_char
            },
            lineno,
        );
        callers_limit -= 1;
        if 0 as ::core::ffi::c_int == callers_limit {
            break;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_php_trace(mut child: *mut fpm_child_s) {
    fpm_scoreboard_update(
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as size_t,
        FPM_SCOREBOARD_ACTION_INC,
        (*(*child).wp).scoreboard as *mut fpm_scoreboard_s,
    );
    let mut slowlog: *mut FILE = ::core::ptr::null_mut::<FILE>();
    zlog_ex(
        b"fpm_php_trace\0" as *const u8 as *const ::core::ffi::c_char,
        195 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"about to trace %d\0" as *const u8 as *const ::core::ffi::c_char,
        (*child).pid,
    );
    slowlog = fopen(
        (*(*(*child).wp).config).slowlog,
        b"a+\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if php_zend_type_core::ptr_is_absent(slowlog.is_null()) {
        zlog_ex(
            b"fpm_php_trace\0" as *const u8 as *const ::core::ffi::c_char,
            200 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"unable to open slowlog (%s)\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*(*child).wp).config).slowlog,
        );
    } else {
        if !(0 as ::core::ffi::c_int > fpm_trace_ready((*child).pid)) {
            if 0 as ::core::ffi::c_int > fpm_php_trace_dump(child, slowlog) {
                fprintf(
                    slowlog,
                    b"+++ dump failed\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            0 as ::core::ffi::c_int > fpm_trace_close((*child).pid);
        }
        fclose(slowlog);
    }
    fpm_pctl_kill((*child).pid, FPM_PCTL_CONT as ::core::ffi::c_int);
    (*child).tracer = None;
    zlog_ex(
        b"fpm_php_trace\0" as *const u8 as *const ::core::ffi::c_char,
        223 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"finished trace of %d\0" as *const u8 as *const ::core::ffi::c_char,
        (*child).pid,
    );
}
pub const FPM_SCOREBOARD_ACTION_INC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
