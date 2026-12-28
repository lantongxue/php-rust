// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _zend_mm_heap = php_zend_layout::ZendMmHeap;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn vasprintf(
        __ptr: *mut *mut ::core::ffi::c_char,
        __f: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    static mut phpdbg_globals: zend_phpdbg_globals;
    fn phpdbg_mixed_write(
        fd: ::core::ffi::c_int,
        ptr: *const ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type __builtin_va_list = [__va_list_tag; 1];
pub type __va_list_tag = php_zend_layout::VaListTag;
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
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
pub type timeval = php_zend_layout::Timeval;
pub type timespec = php_zend_layout::Timespec;
pub type pthread_t = ::core::ffi::c_ulong;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type va_list = __gnuc_va_list;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type zend_mm_heap = _zend_mm_heap;
pub type __sigval_t = sigval;
pub type sigval = php_zend_layout::Sigval;
pub type stat = php_zend_layout::Stat;
pub type zend_stream_fsizer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t,
>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        size_t,
    ) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _zend_stream = php_zend_layout::ZendStream;
pub type zend_stream = _zend_stream;
pub type _zend_file_handle = php_zend_layout::ZendFileHandle<C2RustUnnamed_15, zend_string>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15<FILE, zend_stream>;
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
pub type siginfo_t = php_zend_layout::Siginfo<C2RustUnnamed_16>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V4<C2RustUnnamed_25, C2RustUnnamed_24, C2RustUnnamed_23, C2RustUnnamed_22, C2RustUnnamed_19, C2RustUnnamed_18, C2RustUnnamed_17>;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V4;
pub type C2RustUnnamed_18 = php_zend_layout::C2rustunnamed18;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19V2<C2RustUnnamed_20>;
pub type C2RustUnnamed_20 = php_zend_layout::C2rustunnamed20V2<C2RustUnnamed_21, __uint32_t>;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21;
pub type C2RustUnnamed_22 = php_zend_layout::C2rustunnamed22<__pid_t, __uid_t, __clock_t>;
pub type C2RustUnnamed_23 = php_zend_layout::C2rustunnamed23<__pid_t, __uid_t, __sigval_t>;
pub type C2RustUnnamed_24 = php_zend_layout::C2rustunnamed24<__sigval_t>;
pub type C2RustUnnamed_25 = php_zend_layout::C2rustunnamed25<__pid_t, __uid_t>;
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
pub type sigaction = php_zend_layout::Sigaction<C2RustUnnamed_26, __sigset_t>;
pub type C2RustUnnamed_26 = php_zend_layout::C2rustunnamed26<__sighandler_t, siginfo_t>;
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type __jmp_buf_tag = php_zend_layout::JmpBufTag;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_arena = _zend_arena;
pub type _zend_arena = php_zend_layout::ZendArena;
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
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
pub type phpdbg_signal_safe_mem = php_zend_layout::PhpdbgSignalSafeMem<zend_mm_heap>;
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_27 = 7;
pub const P_STDERR: C2RustUnnamed_27 = 6;
pub const P_STDOUT: C2RustUnnamed_27 = 5;
pub const P_WRITE: C2RustUnnamed_27 = 4;
pub const P_WRITELN: C2RustUnnamed_27 = 3;
pub const P_NOTICE: C2RustUnnamed_27 = 2;
pub const P_ERROR: C2RustUnnamed_27 = 1;
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
pub type _zend_phpdbg_globals = php_zend_layout::ZendPhpdbgGlobals<C2RustUnnamed_29, C2RustUnnamed_28, zend_string, zval, HashTable, zend_execute_data, zend_op_array, FILE, zend_object, phpdbg_frame_t, phpdbg_lexer_data, phpdbg_param_t, sigaction, pthread_t, phpdbg_btree, phpdbg_watch_element, zend_file_handle, zend_compile_position, zend_arena, phpdbg_oplog_list, phpdbg_oplog_entry, php_stream, phpdbg_color_t, php_stream_wrapper, phpdbg_signal_safe_mem, sigjmp_buf>;
pub type phpdbg_color_t = _phpdbg_color_t;
pub type _phpdbg_color_t = php_zend_layout::PhpdbgColor;
pub type C2RustUnnamed_28 = php_zend_layout::C2rustunnamed28V4;
pub type C2RustUnnamed_29 = php_zend_layout::C2rustunnamed29V4;
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
pub type _phpdbg_oplog_entry = php_zend_layout::PhpdbgOplogEntry<zend_string, zend_class_entry, zend_op>;
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
pub type _phpdbg_oplog_list = php_zend_layout::PhpdbgOplogList<phpdbg_oplog_entry>;
pub type phpdbg_watch_element = _phpdbg_watch_element;
pub type _phpdbg_watch_element = php_zend_layout::PhpdbgWatchElement<C2RustUnnamed_30, zend_string, HashTable, phpdbg_watchpoint_t>;
pub type C2RustUnnamed_30 = php_zend_layout::C2rustunnamed30V4<zval, HashTable, zend_refcounted>;
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
pub type _phpdbg_watchpoint_t = php_zend_layout::PhpdbgWatchpoint<C2RustUnnamed_32, C2RustUnnamed_31, HashTable, phpdbg_watchtype, zend_refcounted, phpdbg_watch_collision>;
pub type C2RustUnnamed_31 = php_zend_layout::C2rustunnamed31V3<zend_string, zval, HashTable, Bucket, zend_refcounted>;
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
pub type C2RustUnnamed_32 = php_zend_layout::C2rustunnamed32V3<zval, zend_refcounted, Bucket>;
pub type phpdbg_btree = php_zend_layout::PhpdbgBtree<phpdbg_btree_branch>;
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
pub type _phpdbg_btree_branch = php_zend_layout::PhpdbgBtreeBranch<phpdbg_btree_result>;
pub type phpdbg_btree_result = php_zend_layout::PhpdbgBtreeResult;
pub type phpdbg_param_t = _phpdbg_param;
pub type _phpdbg_param = php_zend_layout::PhpdbgParam<C2RustUnnamed_34, C2RustUnnamed_33, phpdbg_param_type>;
pub type C2RustUnnamed_33 = php_zend_layout::C2rustunnamed33V5;
pub type C2RustUnnamed_34 = php_zend_layout::C2rustunnamed34V5;
pub type phpdbg_param_type = ::core::ffi::c_uint;
pub const RUN_PARAM: phpdbg_param_type = 15;
pub const ORIG_PARAM: phpdbg_param_type = 14;
pub const OP_PARAM: phpdbg_param_type = 13;
pub const COND_PARAM: phpdbg_param_type = 12;
pub const SHELL_PARAM: phpdbg_param_type = 11;
pub const EVAL_PARAM: phpdbg_param_type = 10;
pub const STACK_PARAM: phpdbg_param_type = 9;
pub const NUMERIC_METHOD_PARAM: phpdbg_param_type = 8;
pub const NUMERIC_FUNCTION_PARAM: phpdbg_param_type = 7;
pub const NUMERIC_PARAM: phpdbg_param_type = 6;
pub const STR_PARAM: phpdbg_param_type = 5;
pub const METHOD_PARAM: phpdbg_param_type = 4;
pub const NUMERIC_FILE_PARAM: phpdbg_param_type = 3;
pub const FILE_PARAM: phpdbg_param_type = 2;
pub const ADDR_PARAM: phpdbg_param_type = 1;
pub const EMPTY_PARAM: phpdbg_param_type = 0;
pub type phpdbg_lexer_data = php_zend_layout::PhpdbgLexerData;
pub type phpdbg_frame_t = php_zend_layout::PhpdbgFrame<zend_execute_data, zend_generator>;
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
pub type C2RustUnnamed_35 = php_zend_layout::C2rustunnamed35V6<zend_generator>;
pub type C2RustUnnamed_36 = php_zend_layout::C2rustunnamed36V5<HashTable, zend_generator>;
#[no_mangle]
pub unsafe extern "C" fn _phpdbg_asprintf(
    mut buf: *mut *mut ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut va: crate::valist::VaListImpl;
    va = crate::valist::VaListImpl::from_va_list(args.clone());
    ret = vasprintf(buf, format, va.as_va_list());
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_process_print(
    mut fd: ::core::ffi::c_int,
    mut type_0: ::core::ffi::c_int,
    mut msg: *const ::core::ffi::c_char,
    mut msglen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut msgout: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut msgoutlen: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    match type_0 {
        1 => {
            if !phpdbg_globals.last_was_newline {
                phpdbg_mixed_write(
                    fd,
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                );
                phpdbg_globals.last_was_newline = true;
            }
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_COLOURED)
            {
                msgoutlen = _phpdbg_asprintf(
                    &raw mut msgout,
                    b"\x1B[%sm[%.*s]\x1B[0m\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw const (**(&raw mut phpdbg_globals.colors
                        as *mut *const phpdbg_color_t)
                        .offset(PHPDBG_COLOR_ERROR as isize))
                        .code as *const ::core::ffi::c_char,
                    msglen,
                    msg,
                );
            } else {
                msgoutlen = _phpdbg_asprintf(
                    &raw mut msgout,
                    b"[%.*s]\n\0" as *const u8 as *const ::core::ffi::c_char,
                    msglen,
                    msg,
                );
            }
        }
        2 => {
            if !phpdbg_globals.last_was_newline {
                phpdbg_mixed_write(
                    fd,
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                );
                phpdbg_globals.last_was_newline = true;
            }
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_COLOURED)
            {
                msgoutlen = _phpdbg_asprintf(
                    &raw mut msgout,
                    b"\x1B[%sm[%.*s]\x1B[0m\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw const (**(&raw mut phpdbg_globals.colors
                        as *mut *const phpdbg_color_t)
                        .offset(PHPDBG_COLOR_NOTICE as isize))
                        .code as *const ::core::ffi::c_char,
                    msglen,
                    msg,
                );
            } else {
                msgoutlen = _phpdbg_asprintf(
                    &raw mut msgout,
                    b"[%.*s]\n\0" as *const u8 as *const ::core::ffi::c_char,
                    msglen,
                    msg,
                );
            }
        }
        3 => {
            if php_zend_type_core::ptr_is_present(msg.is_null()) {
                msgoutlen = _phpdbg_asprintf(
                    &raw mut msgout,
                    b"%.*s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    msglen,
                    msg,
                );
            } else {
                msgoutlen = 1 as ::core::ffi::c_int;
                msgout = strdup(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            phpdbg_globals.last_was_newline = true;
        }
        4 => {
            if php_zend_type_core::ptr_is_present(msg.is_null()) {
                msgout = if true {
                    zend_strndup(msg, msglen as size_t)
                } else {
                    _estrndup(msg, msglen as size_t)
                };
                msgoutlen = msglen;
                phpdbg_globals.last_was_newline = *msg
                    .offset((msglen - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int == '\n' as i32;
            } else {
                msgoutlen = 0 as ::core::ffi::c_int;
                msgout = strdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
        5 | 6 => {
            if php_zend_type_core::ptr_is_present(msg.is_null()) {
                phpdbg_globals.last_was_newline = *msg
                    .offset((msglen - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int == '\n' as i32;
                phpdbg_mixed_write(fd, msg, msglen);
            }
            return msglen;
        }
        7 => {
            if php_zend_type_core::ptr_is_present(msg.is_null()) {
                let mut tp: timeval = timeval { tv_sec: 0, tv_usec: 0 };
                if gettimeofday(&raw mut tp, NULL) == SUCCESS as ::core::ffi::c_int {
                    msgoutlen = _phpdbg_asprintf(
                        &raw mut msgout,
                        b"[%ld %.8F]: %.*s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        tp.tv_sec,
                        tp.tv_usec as ::core::ffi::c_double / 1000000.0f64,
                        msglen,
                        msg,
                    );
                } else {
                    msgoutlen = FAILURE as ::core::ffi::c_int;
                }
            }
        }
        _ => {
            unreachable!();
        }
    }
    if msgoutlen != FAILURE as ::core::ffi::c_int {
        phpdbg_mixed_write(fd, msgout, msgoutlen);
        free(msgout as *mut ::core::ffi::c_void);
    }
    return msgoutlen;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_vprint(
    mut type_0: ::core::ffi::c_int,
    mut fd: ::core::ffi::c_int,
    mut strfmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut msglen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = 0;
    let mut argcpy: crate::valist::VaListImpl;
    if php_zend_type_core::ptr_is_present(strfmt.is_null()) && strlen(strfmt) > 0 as size_t {
        argcpy = crate::valist::VaListImpl::from_va_list(args.clone());
        msglen = vasprintf(&raw mut msg, strfmt, argcpy.as_va_list());
    }
    if php_zend_type_core::value_is_nonzero(phpdbg_globals.err_buf.active as ::core::ffi::c_int)
        && type_0 != P_STDOUT as ::core::ffi::c_int
        && type_0 != P_STDERR as ::core::ffi::c_int
    {
        phpdbg_free_err_buf();
        phpdbg_globals.err_buf.type_0 = type_0;
        phpdbg_globals.err_buf.fd = fd;
        phpdbg_globals.err_buf.msg = msg;
        phpdbg_globals.err_buf.msglen = msglen;
        return msglen;
    }
    if (msglen == 0 as ::core::ffi::c_int)
    {
        len = 0 as ::core::ffi::c_int;
    } else {
        len = phpdbg_process_print(fd, type_0, msg, msglen);
    }
    if php_zend_type_core::ptr_is_present(msg.is_null()) {
        free(msg as *mut ::core::ffi::c_void);
    }
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_free_err_buf() {
    if phpdbg_globals.err_buf.type_0 == 0 as ::core::ffi::c_int {
        return;
    }
    free(phpdbg_globals.err_buf.msg as *mut ::core::ffi::c_void);
    phpdbg_globals.err_buf.type_0 = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_activate_err_buf(mut active: bool) {
    phpdbg_globals.err_buf.active = active;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_output_err_buf(
    mut strfmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int = 0;
    let mut args_0: crate::valist::VaListImpl;
    let mut errbuf_active: ::core::ffi::c_int = phpdbg_globals.err_buf.active
        as ::core::ffi::c_int;
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_DISCARD_OUTPUT) {
        return 0 as ::core::ffi::c_int;
    }
    phpdbg_globals.err_buf.active = false;
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    len = phpdbg_vprint(
        phpdbg_globals.err_buf.type_0,
        phpdbg_globals.err_buf.fd,
        strfmt,
        args_0.as_va_list(),
    );
    phpdbg_globals.err_buf.active = php_zend_type_core::value_is_nonzero(errbuf_active);
    phpdbg_free_err_buf();
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_print(
    mut type_0: ::core::ffi::c_int,
    mut fd: ::core::ffi::c_int,
    mut strfmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut args_0: crate::valist::VaListImpl;
    let mut len: ::core::ffi::c_int = 0;
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_DISCARD_OUTPUT) {
        return 0 as ::core::ffi::c_int;
    }
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    len = phpdbg_vprint(type_0, fd, strfmt, args_0.as_va_list());
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_log_internal(
    mut fd: ::core::ffi::c_int,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut args_0: crate::valist::VaListImpl;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buflen: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    buflen = vasprintf(&raw mut buffer, fmt, args_0.as_va_list());
    len = phpdbg_mixed_write(fd, buffer, buflen);
    free(buffer as *mut ::core::ffi::c_void);
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_out_internal(
    mut fd: ::core::ffi::c_int,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut args_0: crate::valist::VaListImpl;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buflen: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_DISCARD_OUTPUT) {
        return 0 as ::core::ffi::c_int;
    }
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    buflen = vasprintf(&raw mut buffer, fmt, args_0.as_va_list());
    len = phpdbg_mixed_write(fd, buffer, buflen);
    free(buffer as *mut ::core::ffi::c_void);
    return len;
}
pub const PHPDBG_COLOR_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_COLOR_NOTICE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHPDBG_IS_COLOURED: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 17 as ::core::ffi::c_int;
pub const PHPDBG_DISCARD_OUTPUT: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
