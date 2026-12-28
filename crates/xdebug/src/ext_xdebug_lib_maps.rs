pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn virtual_getcwd_ex(length: *mut size_t) -> *mut ::core::ffi::c_char;
    fn xdebug_hash_apply(
        h: *mut xdebug_hash,
        user: *mut ::core::ffi::c_void,
        cb: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut xdebug_hash_element,
            ) -> (),
        >,
    );
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn remote_to_local(
        maps: *mut xdebug_path_maps,
        remote_path: *const ::core::ffi::c_char,
        remote_line: size_t,
        local_path: *mut *mut xdebug_str,
        local_line: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn local_to_remote(
        maps: *mut xdebug_path_maps,
        local_path: *const ::core::ffi::c_char,
        local_line: size_t,
        remote_path: *mut *mut xdebug_str,
        remote_line: *mut size_t,
    ) -> ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
    fn php_glob(
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
        >,
        _: *mut php_glob_t,
    ) -> ::core::ffi::c_int;
    fn php_globfree(_: *mut php_glob_t);
    fn xdebug_path_maps_parse_file(
        maps: *mut xdebug_path_maps,
        cwd: *const ::core::ffi::c_char,
        filename: *const ::core::ffi::c_char,
        error_code: *mut ::core::ffi::c_int,
        error_line: *mut ::core::ffi::c_int,
        error_message: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn xdebug_arg_ctor() -> *mut xdebug_arg;
    fn xdebug_arg_dtor(arg: *mut xdebug_arg);
    fn xdebug_join(
        delim: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        begin: ::core::ffi::c_int,
        end: ::core::ffi::c_int,
    ) -> *mut xdebug_str;
    fn xdebug_explode(
        delim: *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        limit: ::core::ffi::c_int,
    );
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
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
pub type off64_t = __off64_t;
pub type int64_t = __int64_t;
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
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
pub type dirent = php_zend_layout::Dirent<__ino_t, __off_t>;
pub type zend_bool = bool;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
pub type _xdebug_llist_element = php_zend_layout::XdebugLlistElement;
pub type xdebug_llist_element = _xdebug_llist_element;
pub type _xdebug_llist = php_zend_layout::XdebugLlist<xdebug_llist_element>;
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type _xdebug_hash = php_zend_layout::XdebugHash<xdebug_llist>;
pub type xdebug_hash = _xdebug_hash;
pub type _xdebug_hash_key = php_zend_layout::XdebugHashKey<C2RustUnnamed_15>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V15<C2RustUnnamed_16>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V13;
pub type xdebug_hash_key = _xdebug_hash_key;
pub type _xdebug_hash_element = php_zend_layout::XdebugHashElement<xdebug_hash_key>;
pub type xdebug_hash_element = _xdebug_hash_element;
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _xdebug_vector = php_zend_layout::XdebugVector;
pub type xdebug_vector = _xdebug_vector;
pub type _xdebug_nanotime_context = php_zend_layout::XdebugNanotimeContext;
pub type xdebug_nanotime_context = _xdebug_nanotime_context;
pub type _xdebug_base_globals_t = php_zend_layout::XdebugBaseGlobals<zend_string, xdebug_hash, xdebug_llist>;
pub type xdebug_base_globals_t = _xdebug_base_globals_t;
pub type _xdebug_base_settings_t = php_zend_layout::XdebugBaseSettings;
pub type xdebug_base_settings_t = _xdebug_base_settings_t;
pub type _xdebug_set = php_zend_layout::XdebugSet;
pub type xdebug_set = _xdebug_set;
pub type xdebug_str = php_zend_layout::XdebugStr;
pub type _xdebug_path = php_zend_layout::XdebugPath;
pub type xdebug_path = _xdebug_path;
pub type _xdebug_path_info = php_zend_layout::XdebugPathInfo<xdebug_hash, xdebug_path>;
pub type xdebug_path_info = _xdebug_path_info;
pub type xdebug_path_mapping = php_zend_layout::XdebugPathMapping<C2RustUnnamed_17>;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V48;
pub type xdebug_path_maps = php_zend_layout::XdebugPathMaps<xdebug_hash>;
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
pub type _xdebug_library_globals_t = php_zend_layout::XdebugLibraryGlobals<zval, HashTable, zend_execute_data, FILE, xdebug_hash, xdebug_llist, xdebug_path_maps, function_stack_entry, user_opcode_handler_t>;
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
pub type _xdebug_multi_opcode_handler_t = php_zend_layout::XdebugMultiOpcodeHandler<user_opcode_handler_t>;
pub type function_stack_entry = _function_stack_entry;
pub type _function_stack_entry = php_zend_layout::FunctionStackEntry<C2RustUnnamed_18, zend_string, zval, HashTable, zend_execute_data, zend_op_array, xdebug_llist, xdebug_var_name>;
pub type C2RustUnnamed_18 = php_zend_layout::C2rustunnamed18V35<zend_string>;
pub type xdebug_profile = php_zend_layout::XdebugProfile<xdebug_llist>;
pub type xdebug_var_name = php_zend_layout::XdebugVarName<zend_string, zval>;
pub type xdebug_func = _xdebug_func;
pub type _xdebug_func = php_zend_layout::XdebugFunc<zend_string>;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19V7<xdebug_base_globals_t, xdebug_coverage_globals_t, xdebug_debugger_globals_t, xdebug_develop_globals_t, xdebug_gc_stats_globals_t, xdebug_library_globals_t, xdebug_profiler_globals_t, xdebug_tracing_globals_t>;
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
pub type _xdebug_tracing_globals_t = php_zend_layout::XdebugTracingGlobals<xdebug_trace_handler_t>;
pub type xdebug_trace_handler_t = php_zend_layout::XdebugTraceHandler<zend_string, zval, zend_generator, function_stack_entry>;
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
pub type C2RustUnnamed_20 = php_zend_layout::C2rustunnamed20V3<zend_generator>;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21V3<HashTable, zend_generator>;
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
pub type _xdebug_profiler_globals_t = php_zend_layout::XdebugProfilerGlobals<xdebug_hash, xdebug_file>;
pub type xdebug_file = _xdebug_file;
pub type _xdebug_file = php_zend_layout::XdebugFile<C2RustUnnamed_22>;
pub type C2RustUnnamed_22 = php_zend_layout::C2rustunnamed22V6<FILE, gzFile>;
pub type gzFile = *mut gzFile_s;
pub type gzFile_s = php_zend_layout::GzFile;
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
pub type _xdebug_gc_stats_globals_t = php_zend_layout::XdebugGcStatsGlobals<FILE>;
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
pub type _xdebug_develop_globals_t = php_zend_layout::XdebugDevelopGlobals<C2RustUnnamed_23, xdebug_hash, xdebug_llist>;
pub type C2RustUnnamed_23 = php_zend_layout::C2rustunnamed23V5<zval, zend_object>;
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
pub type _xdebug_debugger_globals_t = php_zend_layout::XdebugDebuggerGlobals<zval, xdebug_hash, xdebug_con>;
pub type xdebug_con = _xdebug_con;
pub type _xdebug_con = php_zend_layout::XdebugCon<zend_string, xdebug_hash, xdebug_llist, xdebug_brk_info, zval, function_stack_entry>;
pub type xdebug_brk_info = _xdebug_brk_info;
pub type _xdebug_brk_info = php_zend_layout::XdebugBrkInfo<zend_string>;
pub type xdebug_debug_list = _xdebug_debug_list;
pub type _xdebug_debug_list = php_zend_layout::XdebugDebugList<zend_string>;
pub type fd_buf = _fd_buf;
pub type _fd_buf = php_zend_layout::FdBuf;
pub type xdebug_remote_handler = _xdebug_remote_handler;
pub type _xdebug_remote_handler = php_zend_layout::XdebugRemoteHandler<zend_string, zval, xdebug_brk_info, function_stack_entry, xdebug_con>;
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
pub type _xdebug_coverage_globals_t = php_zend_layout::XdebugCoverageGlobals<C2RustUnnamed_24, zend_string, xdebug_hash, xdebug_coverage_file, xdebug_path_info>;
pub type C2RustUnnamed_24 = php_zend_layout::C2rustunnamed24V13;
pub type xdebug_coverage_file = php_zend_layout::XdebugCoverageFile<zend_string, xdebug_hash>;
pub type zend_xdebug_globals = _zend_xdebug_globals;
pub type _zend_xdebug_globals = php_zend_layout::ZendXdebugGlobals<C2RustUnnamed_19, C2RustUnnamed_25>;
pub type C2RustUnnamed_25 = php_zend_layout::C2rustunnamed25V12<xdebug_base_settings_t, xdebug_coverage_settings_t, xdebug_debugger_settings_t, xdebug_develop_settings_t, xdebug_gc_stats_settings_t, xdebug_library_settings_t, xdebug_profiler_settings_t, xdebug_tracing_settings_t>;
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
pub type _xdebug_tracing_settings_t = php_zend_layout::XdebugTracingSettings;
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
pub type _xdebug_profiler_settings_t = php_zend_layout::XdebugProfilerSettings;
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
pub type _xdebug_library_settings_t = php_zend_layout::XdebugLibrarySettings;
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
pub type _xdebug_gc_stats_settings_t = php_zend_layout::XdebugGcStatsSettings;
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
pub type _xdebug_develop_settings_t = php_zend_layout::XdebugDevelopSettings;
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
pub type _xdebug_debugger_settings_t = php_zend_layout::XdebugDebuggerSettings;
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
pub type _xdebug_coverage_settings_t = php_zend_layout::XdebugCoverageSettings;
pub type xdebug_arg = php_zend_layout::XdebugArg;
pub type php_glob_t = php_zend_layout::PhpGlob<zend_stat_t, dirent>;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const XDEBUG_PATH_MAP_TYPE_DIRECTORY: ::core::ffi::c_int = 1;
pub const XDEBUG_PATH_MAP_TYPE_FILE: ::core::ffi::c_int = 2;
pub const XDEBUG_PATH_MAP_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_FLAGS_SKIP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_FLAGS_MASK: ::core::ffi::c_int = 0xf0 as ::core::ffi::c_int;
unsafe extern "C" fn scan_directory_exists(mut dir: *const ::core::ffi::c_char) -> bool {
    let mut dir_info: stat = stat {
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
    };
    let mut map_dir: *mut ::core::ffi::c_char = xdebug_sprintf(
        b"%s%c.xdebug\0" as *const u8 as *const ::core::ffi::c_char,
        dir,
        DEFAULT_SLASH,
    );
    if stat(map_dir, &raw mut dir_info) == -(1 as ::core::ffi::c_int) {
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_DEBUG,
            b"NODIR\0" as *const u8 as *const ::core::ffi::c_char,
            b"The map directory '%s' does not exist\0" as *const u8
                as *const ::core::ffi::c_char,
            map_dir,
        );
        return false_0 != 0;
    }
    if !(dir_info.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t) {
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_WARN,
            b"NOTADIR\0" as *const u8 as *const ::core::ffi::c_char,
            b"The map directory '%s' is not a directory\0" as *const u8
                as *const ::core::ffi::c_char,
            map_dir,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn scan_directory(mut dir: *const ::core::ffi::c_char) {
    let mut scan_dir: *mut ::core::ffi::c_char = xdebug_sprintf(
        b"%s%c.xdebug%c*.map\0" as *const u8 as *const ::core::ffi::c_char,
        dir,
        DEFAULT_SLASH,
        DEFAULT_SLASH,
    );
    let mut globbuf: php_glob_t = php_glob_t {
        gl_pathc: 0,
        gl_matchc: 0,
        gl_offs: 0,
        gl_flags: 0,
        gl_pathv: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        gl_statv: ::core::ptr::null_mut::<*mut zend_stat_t>(),
        gl_errfunc: None,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut glob_result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: size_t = 0;
    xdebug_log_ex(
        XLOG_CHAN_PATHMAP,
        XLOG_INFO,
        b"SCAN\0" as *const u8 as *const ::core::ffi::c_char,
        b"Scanning for map files with pattern '%s'\0" as *const u8
            as *const ::core::ffi::c_char,
        scan_dir,
    );
    glob_result = php_glob(scan_dir, 0 as ::core::ffi::c_int, None, &raw mut globbuf);
    match glob_result {
        0 => {}
        PHP_GLOB_NOMATCH => {
            xdebug_log_ex(
                XLOG_CHAN_PATHMAP,
                XLOG_DEBUG,
                b"NOMATCH\0" as *const u8 as *const ::core::ffi::c_char,
                b"No map files found with pattern '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                scan_dir,
            );
            free(scan_dir as *mut ::core::ffi::c_void);
            return;
        }
        _ => {
            xdebug_log_ex(
                XLOG_CHAN_PATHMAP,
                XLOG_WARN,
                b"ERR-SCAN\0" as *const u8 as *const ::core::ffi::c_char,
                b"Scanning for map files with pattern '%s' failed\0" as *const u8
                    as *const ::core::ffi::c_char,
                scan_dir,
            );
            free(scan_dir as *mut ::core::ffi::c_void);
            return;
        }
    }
    i = 0 as size_t;
    while i < globbuf.gl_pathc {
        let mut error_code: ::core::ffi::c_int = 0;
        let mut error_line: ::core::ffi::c_int = 0;
        let mut error_message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_INFO,
            b"SCAN-READ\0" as *const u8 as *const ::core::ffi::c_char,
            b"Reading mapping file '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            *globbuf.gl_pathv.offset(i as isize),
        );
        if !xdebug_path_maps_parse_file(
            xdebug_globals.globals.library.path_mapping_information,
            dir,
            *globbuf.gl_pathv.offset(i as isize),
            &raw mut error_code,
            &raw mut error_line,
            &raw mut error_message,
        ) {
            xdebug_log_ex(
                XLOG_CHAN_PATHMAP,
                XLOG_WARN,
                b"ERR-FILE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Parse error in path mapping file '%s' on line %d: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                *globbuf.gl_pathv.offset(i as isize),
                error_line,
                error_message,
            );
        }
        i = i.wrapping_add(1);
    }
    php_globfree(&raw mut globbuf);
    free(scan_dir as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn dump_rule_info(
    mut ret: *mut ::core::ffi::c_void,
    mut e: *mut xdebug_hash_element,
) {
    let mut rule: *mut xdebug_path_mapping = (*e).ptr as *mut xdebug_path_mapping;
    if (*rule).type_0 & XDEBUG_PATH_MAP_FLAGS_MASK == XDEBUG_PATH_MAP_FLAGS_SKIP {
        match (*rule).type_0 & XDEBUG_PATH_MAP_TYPE_MASK {
            XDEBUG_PATH_MAP_TYPE_DIRECTORY => {
                xdebug_log_ex(
                    XLOG_CHAN_PATHMAP,
                    XLOG_DEBUG,
                    b"RULE\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Skip directory '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*rule).remote_path).d,
                );
            }
            XDEBUG_PATH_MAP_TYPE_FILE => {
                xdebug_log_ex(
                    XLOG_CHAN_PATHMAP,
                    XLOG_DEBUG,
                    b"RULE\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Skip file '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*rule).remote_path).d,
                );
            }
            _ => {}
        }
    } else {
        match (*rule).type_0 & XDEBUG_PATH_MAP_TYPE_MASK {
            XDEBUG_PATH_MAP_TYPE_DIRECTORY => {
                xdebug_log_ex(
                    XLOG_CHAN_PATHMAP,
                    XLOG_DEBUG,
                    b"RULE\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Map directory '%s' to '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*rule).remote_path).d,
                    (*(*rule).m.local_path).d,
                );
            }
            XDEBUG_PATH_MAP_TYPE_FILE => {
                xdebug_log_ex(
                    XLOG_CHAN_PATHMAP,
                    XLOG_DEBUG,
                    b"RULE\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Map file '%s' to '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*rule).remote_path).d,
                    (*(*rule).m.local_path).d,
                );
            }
            _ => {}
        }
    };
}
unsafe extern "C" fn dump_mapping_rules(mut map_info: *mut xdebug_path_maps) {
    xdebug_hash_apply(
        (*map_info).remote_to_local_map,
        NULL,
        Some(
            dump_rule_info
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                ) -> (),
        ),
    );
    xdebug_hash_apply(
        (*map_info).local_to_remote_map,
        NULL,
        Some(
            dump_rule_info
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                ) -> (),
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_maps_scan(
    mut script_source: *const ::core::ffi::c_char,
) {
    let mut parts: *mut xdebug_arg = ::core::ptr::null_mut::<xdebug_arg>();
    let mut slash: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut current_dir: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut parent_dir: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut grand_dir: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    if strcmp(
        script_source,
        b"Standard input code\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut length: size_t = 0;
        let mut current_directory: *mut ::core::ffi::c_char = virtual_getcwd_ex(
            &raw mut length,
        );
        if scan_directory_exists(current_directory) {
            scan_directory(current_directory);
        }
        _efree(current_directory as *mut ::core::ffi::c_void);
        return;
    }
    slash = xdebug_sprintf(
        b"%c\0" as *const u8 as *const ::core::ffi::c_char,
        DEFAULT_SLASH,
    );
    parts = xdebug_arg_ctor();
    xdebug_explode(slash, script_source, parts, -(1 as ::core::ffi::c_int));
    current_dir = if (*parts).c >= 2 as ::core::ffi::c_int {
        xdebug_join(
            slash,
            parts,
            0 as ::core::ffi::c_int,
            (*parts).c - 2 as ::core::ffi::c_int,
        )
    } else {
        ::core::ptr::null_mut::<xdebug_str>()
    };
    parent_dir = if (*parts).c >= 3 as ::core::ffi::c_int {
        xdebug_join(
            slash,
            parts,
            0 as ::core::ffi::c_int,
            (*parts).c - 3 as ::core::ffi::c_int,
        )
    } else {
        ::core::ptr::null_mut::<xdebug_str>()
    };
    grand_dir = if (*parts).c >= 4 as ::core::ffi::c_int {
        xdebug_join(
            slash,
            parts,
            0 as ::core::ffi::c_int,
            (*parts).c - 4 as ::core::ffi::c_int,
        )
    } else {
        ::core::ptr::null_mut::<xdebug_str>()
    };
    if php_zend_type_core::ptr_is_present(grand_dir.is_null()) {
        scan_directory((*grand_dir).d);
        xdebug_str_free(grand_dir);
    }
    if php_zend_type_core::ptr_is_present(parent_dir.is_null()) {
        scan_directory((*parent_dir).d);
        xdebug_str_free(parent_dir);
    }
    if php_zend_type_core::ptr_is_present(current_dir.is_null()) {
        scan_directory((*current_dir).d);
        xdebug_str_free(current_dir);
    }
    free(slash as *mut ::core::ffi::c_void);
    xdebug_arg_dtor(parts);
    xdebug_log_ex(
        XLOG_CHAN_PATHMAP,
        XLOG_DEBUG,
        b"RULES\0" as *const u8 as *const ::core::ffi::c_char,
        b"Found %zd path mapping rules\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*xdebug_globals.globals.library.path_mapping_information).remote_to_local_map)
            .size,
    );
    dump_mapping_rules(xdebug_globals.globals.library.path_mapping_information);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_maps_local_to_remote(
    mut local_path: *const ::core::ffi::c_char,
    mut local_line: size_t,
    mut remote_path: *mut *mut xdebug_str,
    mut remote_line: *mut size_t,
) -> ::core::ffi::c_int {
    return local_to_remote(
        xdebug_globals.globals.library.path_mapping_information,
        local_path,
        local_line,
        remote_path,
        remote_line,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_maps_remote_to_local(
    mut remote_path: *const ::core::ffi::c_char,
    mut remote_line: size_t,
    mut local_path: *mut *mut xdebug_str,
    mut local_line: *mut size_t,
) -> ::core::ffi::c_int {
    return remote_to_local(
        xdebug_globals.globals.library.path_mapping_information,
        remote_path,
        remote_line,
        local_path,
        local_line,
    );
}
pub const PHP_GLOB_NOMATCH: ::core::ffi::c_int = -3;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_INFO: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const XLOG_DEBUG: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const XLOG_CHAN_PATHMAP: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
