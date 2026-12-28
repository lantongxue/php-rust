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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn phpdbg_print(
        severity: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_get_param_type(_: *const phpdbg_param_t) -> *const ::core::ffi::c_char;
    fn phpdbg_get_color(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
    ) -> *const phpdbg_color_t;
    fn phpdbg_set_color(element: ::core::ffi::c_int, color: *const phpdbg_color_t);
    fn phpdbg_get_element(
        name: *const ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn phpdbg_set_prompt(_: *const ::core::ffi::c_char);
    fn phpdbg_get_prompt() -> *const ::core::ffi::c_char;
    fn phpdbg_enable_breakpoints();
    fn phpdbg_enable_breakpoint(id: zend_ulong);
    fn phpdbg_disable_breakpoint(id: zend_ulong);
    fn phpdbg_disable_breakpoints();
    fn phpdbg_find_breakbase(id: zend_ulong) -> *mut phpdbg_breakbase_t;
    static mut phpdbg_globals: zend_phpdbg_globals;
    static phpdbg_prompt_commands: [phpdbg_command_t; 0];
}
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
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type size_t = usize;
pub type ssize_t = isize;
pub type __sigset_t = php_zend_layout::Sigset;
pub type timespec = php_zend_layout::Timespec;
pub type pthread_t = ::core::ffi::c_ulong;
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
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
pub type C2RustUnnamed_28 = php_zend_layout::C2rustunnamed28<zend_generator>;
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
pub type C2RustUnnamed_29 = php_zend_layout::C2rustunnamed29<HashTable, zend_generator>;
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
pub type _phpdbg_param = php_zend_layout::PhpdbgParam<C2RustUnnamed_31, C2RustUnnamed_30, phpdbg_param_type>;
pub type phpdbg_param_t = _phpdbg_param;
pub type C2RustUnnamed_30 = php_zend_layout::C2rustunnamed30;
pub type C2RustUnnamed_31 = php_zend_layout::C2rustunnamed31;
pub type phpdbg_command_handler_t = Option<
    unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
>;
pub type _phpdbg_command_t = php_zend_layout::PhpdbgCommand<phpdbg_command_handler_t>;
pub type phpdbg_command_t = _phpdbg_command_t;
pub type phpdbg_frame_t = php_zend_layout::PhpdbgFrame<zend_execute_data, zend_generator>;
pub type phpdbg_lexer_data = php_zend_layout::PhpdbgLexerData;
pub type _phpdbg_color_t = php_zend_layout::PhpdbgColor;
pub type phpdbg_color_t = _phpdbg_color_t;
pub type phpdbg_btree_result = php_zend_layout::PhpdbgBtreeResult;
pub type _phpdbg_btree_branch = php_zend_layout::PhpdbgBtreeBranch<phpdbg_btree_result>;
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
pub type phpdbg_btree = php_zend_layout::PhpdbgBtree<phpdbg_btree_branch>;
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
pub type _phpdbg_watchpoint_t = php_zend_layout::PhpdbgWatchpoint<C2RustUnnamed_33, C2RustUnnamed_32, HashTable, phpdbg_watchtype, zend_refcounted, phpdbg_watch_collision>;
pub type C2RustUnnamed_32 = php_zend_layout::C2rustunnamed32<zend_string, zval, HashTable, Bucket, zend_refcounted>;
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
pub type C2RustUnnamed_33 = php_zend_layout::C2rustunnamed33<zval, zend_refcounted, Bucket>;
pub type _phpdbg_watch_element = php_zend_layout::PhpdbgWatchElement<C2RustUnnamed_34, zend_string, HashTable, phpdbg_watchpoint_t>;
pub type C2RustUnnamed_34 = php_zend_layout::C2rustunnamed34<zval, HashTable, zend_refcounted>;
pub type phpdbg_watch_element = _phpdbg_watch_element;
pub type _phpdbg_breakbase_t = php_zend_layout::PhpdbgBreakbase;
pub type phpdbg_breakbase_t = _phpdbg_breakbase_t;
pub type _phpdbg_oplog_entry = php_zend_layout::PhpdbgOplogEntry<zend_string, zend_class_entry, zend_op>;
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
pub type _phpdbg_oplog_list = php_zend_layout::PhpdbgOplogList<phpdbg_oplog_entry>;
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
pub type _zend_phpdbg_globals = php_zend_layout::ZendPhpdbgGlobals<C2RustUnnamed_36, C2RustUnnamed_35, zend_string, zval, HashTable, zend_execute_data, zend_op_array, FILE, zend_object, phpdbg_frame_t, phpdbg_lexer_data, phpdbg_param_t, sigaction, pthread_t, phpdbg_btree, phpdbg_watch_element, zend_file_handle, zend_compile_position, zend_arena, phpdbg_oplog_list, phpdbg_oplog_entry, php_stream, phpdbg_color_t, php_stream_wrapper, phpdbg_signal_safe_mem, sigjmp_buf>;
pub type C2RustUnnamed_35 = php_zend_layout::C2rustunnamed35;
pub type C2RustUnnamed_36 = php_zend_layout::C2rustunnamed36;
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
pub const PHPDBG_COLOR_PROMPT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_COLOR_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_COLOR_NOTICE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHPDBG_STEP_OPCODE: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 14 as ::core::ffi::c_int;
pub const PHPDBG_IS_QUIET: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 15 as ::core::ffi::c_int;
pub const PHPDBG_IS_COLOURED: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 17 as ::core::ffi::c_int;
pub const PHPDBG_IS_BP_ENABLED: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 29 as ::core::ffi::c_int;
pub const PHPDBG_SHOW_REFCOUNTS: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 30 as ::core::ffi::c_int;
pub const PHPDBG_HAS_PAGINATION: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 33 as ::core::ffi::c_int;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut phpdbg_set_commands: [phpdbg_command_t; 11] = [_phpdbg_command_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    tip: ::core::ptr::null::<::core::ffi::c_char>(),
    tip_len: 0,
    alias: 0,
    handler: None,
    subs: ::core::ptr::null::<phpdbg_command_t>(),
    args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    parent: ::core::ptr::null::<phpdbg_command_t>(),
    flags: false,
}; 11];
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_prompt(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Current prompt: %s\0" as *const u8 as *const ::core::ffi::c_char,
            phpdbg_get_prompt(),
        );
    } else {
        phpdbg_set_prompt((*param).str_0);
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_pagination(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Pagination %s\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_HAS_PAGINATION)
            {
                b"on\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            6 => {
                if php_zend_type_core::value_is_nonzero((*param).num) {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_HAS_PAGINATION) as uint64_t;
                } else {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & !PHPDBG_HAS_PAGINATION)
                        as uint64_t;
                }
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"set pagination used incorrectly: set pagination <on|off>\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_lines(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Lines %lu\0" as *const u8 as *const ::core::ffi::c_char,
            phpdbg_globals.lines,
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            6 => {
                phpdbg_globals.lines = (*param).num as zend_ulong;
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"set lines used incorrectly: set lines <number>\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_break(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    match (*param).type_0 as ::core::ffi::c_uint {
        6 => {
            if php_zend_type_core::ptr_is_present((*param).next.is_null()) {
                if (*(*param).next).num != 0 {
                    phpdbg_enable_breakpoint((*param).num as zend_ulong);
                } else {
                    phpdbg_disable_breakpoint((*param).num as zend_ulong);
                }
            } else {
                let mut brake: *mut phpdbg_breakbase_t = phpdbg_find_breakbase(
                    (*param).num as zend_ulong,
                );
                if php_zend_type_core::ptr_is_present(brake.is_null()) {
                    phpdbg_print(
                        P_WRITELN as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Breakpoint #%ld %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*param).num,
                        if php_zend_type_core::value_is_nonzero((*brake).disabled as ::core::ffi::c_int) {
                            b"off\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"on\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                } else {
                    phpdbg_print(
                        P_ERROR as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Failed to find breakpoint #%ld\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*param).num,
                    );
                }
            }
        }
        _ => {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"set break used incorrectly: set break [id] <on|off>\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_breaks(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Breakpoints %s\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_BP_ENABLED)
            {
                b"on\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            6 => {
                if php_zend_type_core::value_is_nonzero((*param).num) {
                    phpdbg_enable_breakpoints();
                } else {
                    phpdbg_disable_breakpoints();
                }
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"set breaks used incorrectly: set breaks <on|off>\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_color(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut color: *const phpdbg_color_t = phpdbg_get_color(
        (*(*param).next).str_0,
        (*(*param).next).len,
    );
    if php_zend_type_core::ptr_is_absent(color.is_null()) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Failed to find the requested color (%s)\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*param).next).str_0,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    match phpdbg_get_element((*param).str_0, (*param).len) {
        PHPDBG_COLOR_PROMPT => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"setting prompt color to %s (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*color).name,
                &raw const (*color).code as *const ::core::ffi::c_char,
            );
            if !phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize].is_null() {
                free(
                    phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize]
                        as *mut ::core::ffi::c_void,
                );
                phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize] = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
            }
            phpdbg_set_color(PHPDBG_COLOR_PROMPT, color);
        }
        PHPDBG_COLOR_ERROR => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"setting error color to %s (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*color).name,
                &raw const (*color).code as *const ::core::ffi::c_char,
            );
            phpdbg_set_color(PHPDBG_COLOR_ERROR, color);
        }
        PHPDBG_COLOR_NOTICE => {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"setting notice color to %s (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*color).name,
                &raw const (*color).code as *const ::core::ffi::c_char,
            );
            phpdbg_set_color(PHPDBG_COLOR_NOTICE, color);
        }
        _ => {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Failed to find the requested element (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*param).str_0,
            );
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_colors(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Colors %s\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_COLOURED)
            {
                b"on\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            6 => {
                if php_zend_type_core::value_is_nonzero((*param).num) {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_IS_COLOURED) as uint64_t;
                } else {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & !PHPDBG_IS_COLOURED) as uint64_t;
                }
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"set colors used incorrectly: set colors <on|off>\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_quiet(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Quietness %s\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_QUIET) {
                b"on\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            6 => {
                if php_zend_type_core::value_is_nonzero((*param).num) {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_IS_QUIET) as uint64_t;
                } else {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & !PHPDBG_IS_QUIET) as uint64_t;
                }
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unsupported parameter type (%s) for command\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_get_param_type(param),
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_stepping(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Stepping %s\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_STEP_OPCODE)
            {
                b"opcode\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"line\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            5 => {
                if (*param).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize)
                    && memcmp(
                        (*param).str_0 as *const ::core::ffi::c_void,
                        b"opcode\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t,
                    ) == 0
                {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_STEP_OPCODE) as uint64_t;
                } else if (*param).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize)
                    && memcmp(
                        (*param).str_0 as *const ::core::ffi::c_void,
                        b"line\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
                    ) == 0
                {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & !PHPDBG_STEP_OPCODE) as uint64_t;
                } else {
                    phpdbg_print(
                        P_ERROR as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"usage set stepping [<opcode|line>]\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unsupported parameter type (%s) for command\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_get_param_type(param),
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set_refcount(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Showing refcounts %s\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_QUIET) {
                b"on\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            6 => {
                if php_zend_type_core::value_is_nonzero((*param).num) {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_SHOW_REFCOUNTS) as uint64_t;
                } else {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & !PHPDBG_SHOW_REFCOUNTS)
                        as uint64_t;
                }
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unsupported parameter type (%s) for command\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_get_param_type(param),
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn run_static_initializers() {
    phpdbg_set_commands = [
        _phpdbg_command_t {
            name: b"prompt\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set prompt [<string>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'p' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_prompt
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: false,
        },
        _phpdbg_command_t {
            name: b"pagination\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set pagination [<on|off>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'P' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_pagination
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|b\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"color\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set color  <element> <color>\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'c' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_color
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"ss\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"colors\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set colors [<on|off>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'C' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_colors
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|b\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"break\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set break id [<on|off>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'b' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_break
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"l|b\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"breaks\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set breaks [<on|off>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'B' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_breaks
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|b\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"quiet\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set quiet [<on|off>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'q' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_quiet
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|b\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"stepping\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set stepping [<line|op>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 's' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_stepping
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"refcount\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set refcount [<on|off>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'r' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_refcount
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|b\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: b"lines\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"usage: set lines [<number>]\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'l' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set_lines
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|l\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: true,
        },
        _phpdbg_command_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_len: 0 as size_t,
            tip: ::core::ptr::null::<::core::ffi::c_char>(),
            tip_len: 0 as size_t,
            alias: '\0' as i32 as ::core::ffi::c_char,
            handler: None,
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: false,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
