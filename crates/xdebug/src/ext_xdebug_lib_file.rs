pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn xdebug_str_add_va_fmt(
        xs: *mut xdebug_str,
        fmt: *const ::core::ffi::c_char,
        argv: ::core::ffi::VaList,
    );
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_fopen(
        fname: *mut ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        extension: *const ::core::ffi::c_char,
        new_fname: *mut *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn gzdopen(fd: ::core::ffi::c_int, mode: *const ::core::ffi::c_char) -> gzFile;
    fn gzwrite(
        file: gzFile,
        buf: voidpc,
        len: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn gzfwrite(buf: voidpc, size: z_size_t, nitems: z_size_t, file: gzFile) -> z_size_t;
    fn gzflush(file: gzFile, flush: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn gzclose(file: gzFile) -> ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
}
pub type __builtin_va_list = [__va_list_tag; 1];
pub type __va_list_tag = php_zend_layout::VaListTag;
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
pub type int64_t = __int64_t;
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
pub type xdebug_path_maps = php_zend_layout::XdebugPathMaps<xdebug_hash>;
pub type xdebug_var_name = php_zend_layout::XdebugVarName<zend_string, zval>;
pub type _xdebug_func = php_zend_layout::XdebugFunc<zend_string>;
pub type xdebug_func = _xdebug_func;
pub type xdebug_profile = php_zend_layout::XdebugProfile<xdebug_llist>;
pub type _function_stack_entry = php_zend_layout::FunctionStackEntry<C2RustUnnamed_15, zend_string, zval, HashTable, zend_execute_data, zend_op_array, xdebug_llist, xdebug_var_name>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V2<zend_string>;
pub type function_stack_entry = _function_stack_entry;
pub type _xdebug_multi_opcode_handler_t = php_zend_layout::XdebugMultiOpcodeHandler<user_opcode_handler_t>;
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
pub type _xdebug_library_globals_t = php_zend_layout::XdebugLibraryGlobals<zval, HashTable, zend_execute_data, FILE, xdebug_hash, xdebug_llist, xdebug_path_maps, function_stack_entry, user_opcode_handler_t>;
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
pub type _xdebug_library_settings_t = php_zend_layout::XdebugLibrarySettings;
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
pub type xdebug_coverage_file = php_zend_layout::XdebugCoverageFile<zend_string, xdebug_hash>;
pub type _xdebug_coverage_globals_t = php_zend_layout::XdebugCoverageGlobals<C2RustUnnamed_16, zend_string, xdebug_hash, xdebug_coverage_file, xdebug_path_info>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16;
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
pub type _xdebug_coverage_settings_t = php_zend_layout::XdebugCoverageSettings;
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
pub type _fd_buf = php_zend_layout::FdBuf;
pub type fd_buf = _fd_buf;
pub type _xdebug_brk_info = php_zend_layout::XdebugBrkInfo<zend_string>;
pub type xdebug_brk_info = _xdebug_brk_info;
pub type _xdebug_con = php_zend_layout::XdebugCon<zend_string, xdebug_hash, xdebug_llist, xdebug_brk_info, zval, function_stack_entry>;
pub type xdebug_debug_list = _xdebug_debug_list;
pub type _xdebug_debug_list = php_zend_layout::XdebugDebugList<zend_string>;
pub type xdebug_remote_handler = _xdebug_remote_handler;
pub type _xdebug_remote_handler = php_zend_layout::XdebugRemoteHandler<zend_string, zval, xdebug_brk_info, function_stack_entry, xdebug_con>;
pub type xdebug_con = _xdebug_con;
pub type _xdebug_debugger_globals_t = php_zend_layout::XdebugDebuggerGlobals<zval, xdebug_hash, xdebug_con>;
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
pub type _xdebug_debugger_settings_t = php_zend_layout::XdebugDebuggerSettings;
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
pub type _xdebug_develop_globals_t = php_zend_layout::XdebugDevelopGlobals<C2RustUnnamed_17, xdebug_hash, xdebug_llist>;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V3<zval, zend_object>;
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
pub type _xdebug_develop_settings_t = php_zend_layout::XdebugDevelopSettings;
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
pub type _xdebug_gc_stats_settings_t = php_zend_layout::XdebugGcStatsSettings;
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
pub type _xdebug_gc_stats_globals_t = php_zend_layout::XdebugGcStatsGlobals<FILE>;
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
pub type z_size_t = size_t;
pub type voidpc = *const ::core::ffi::c_void;
pub type gzFile_s = php_zend_layout::GzFile;
pub type gzFile = *mut gzFile_s;
pub type _xdebug_file = php_zend_layout::XdebugFile<C2RustUnnamed_18>;
pub type C2RustUnnamed_18 = php_zend_layout::C2rustunnamed18V2<FILE, gzFile>;
pub type xdebug_file = _xdebug_file;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19V27<xdebug_base_settings_t, xdebug_coverage_settings_t, xdebug_debugger_settings_t, xdebug_develop_settings_t, xdebug_gc_stats_settings_t, xdebug_library_settings_t, xdebug_profiler_settings_t, xdebug_tracing_settings_t>;
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
pub type _xdebug_tracing_settings_t = php_zend_layout::XdebugTracingSettings;
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
pub type _xdebug_profiler_settings_t = php_zend_layout::XdebugProfilerSettings;
pub type zend_xdebug_globals = _zend_xdebug_globals;
pub type _zend_xdebug_globals = php_zend_layout::ZendXdebugGlobals<C2RustUnnamed_20, C2RustUnnamed_19>;
pub type C2RustUnnamed_20 = php_zend_layout::C2rustunnamed20V22<xdebug_base_globals_t, xdebug_coverage_globals_t, xdebug_debugger_globals_t, xdebug_develop_globals_t, xdebug_gc_stats_globals_t, xdebug_library_globals_t, xdebug_profiler_globals_t, xdebug_tracing_globals_t>;
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
pub type _xdebug_tracing_globals_t = php_zend_layout::XdebugTracingGlobals<xdebug_trace_handler_t>;
pub type xdebug_trace_handler_t = php_zend_layout::XdebugTraceHandler<zend_string, zval, zend_generator, function_stack_entry>;
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21V9<zend_generator>;
pub type C2RustUnnamed_22 = php_zend_layout::C2rustunnamed22V7<HashTable, zend_generator>;
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
pub type _xdebug_profiler_globals_t = php_zend_layout::XdebugProfilerGlobals<xdebug_hash, xdebug_file>;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const Z_FULL_FLUSH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XDEBUG_FILE_TYPE_NULL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_FILE_TYPE_NORMAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_FILE_TYPE_GZ: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_init(mut xf: *mut xdebug_file) {
    (*xf).type_0 = XDEBUG_FILE_TYPE_NULL;
    (*xf).fp.normal = ::core::ptr::null_mut::<FILE>();
    (*xf).fp.gz = ::core::ptr::null_mut::<gzFile_s>();
    (*xf).name = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_ctor() -> *mut xdebug_file {
    let mut tmp: *mut xdebug_file = malloc(
        ::core::mem::size_of::<xdebug_file>() as size_t,
    ) as *mut xdebug_file;
    xdebug_file_init(tmp);
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_deinit(mut xf: *mut xdebug_file) {
    (*xf).type_0 = XDEBUG_FILE_TYPE_NULL;
    (*xf).fp.normal = ::core::ptr::null_mut::<FILE>();
    (*xf).fp.gz = ::core::ptr::null_mut::<gzFile_s>();
    free((*xf).name as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_dtor(mut xf: *mut xdebug_file) {
    xdebug_file_deinit(xf);
    free(xf as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_open(
    mut file: *mut xdebug_file,
    mut filename: *const ::core::ffi::c_char,
    mut extension: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if xdebug_globals.settings.library.use_compression {
        let mut tmp_file: *mut FILE = ::core::ptr::null_mut::<FILE>();
        let mut combined_extension: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if strcmp(mode, b"ab\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        {
            xdebug_log_ex(
                XLOG_CHAN_CONFIG,
                XLOG_WARN,
                b"ZLIB-A\0" as *const u8 as *const ::core::ffi::c_char,
                b"Cannot append to profiling file while file compression is turned on. Falling back to creating an uncompressed file\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            combined_extension = if php_zend_type_core::ptr_is_present(extension.is_null()) {
                xdebug_sprintf(
                    b"%s.gz\0" as *const u8 as *const ::core::ffi::c_char,
                    extension,
                )
            } else {
                strdup(b"gz\0" as *const u8 as *const ::core::ffi::c_char)
            };
            tmp_file = xdebug_fopen(
                filename as *mut ::core::ffi::c_char,
                mode,
                combined_extension,
                &raw mut (*file).name,
            );
            free(combined_extension as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_absent(tmp_file.is_null()) {
                return 0 as ::core::ffi::c_int;
            }
            (*file).type_0 = XDEBUG_FILE_TYPE_GZ;
            (*file).fp.normal = tmp_file;
            (*file).fp.gz = gzdopen(fileno(tmp_file), mode);
            if php_zend_type_core::ptr_is_absent((*file).fp.gz.is_null()) {
                fclose(tmp_file);
                return 0 as ::core::ffi::c_int;
            }
            return 1 as ::core::ffi::c_int;
        }
    }
    (*file).type_0 = XDEBUG_FILE_TYPE_NORMAL;
    (*file).fp.normal = xdebug_fopen(
        filename as *mut ::core::ffi::c_char,
        mode,
        extension,
        &raw mut (*file).name,
    );
    if php_zend_type_core::ptr_is_absent((*file).fp.normal.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_printf(
    mut file: *mut xdebug_file,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut argv: crate::valist::VaListImpl;
    match (*file).type_0 {
        XDEBUG_FILE_TYPE_NORMAL => {
            argv = crate::valist::VaListImpl::from_va_list(args.clone());
            vfprintf((*file).fp.normal, fmt, argv.as_va_list());
        }
        XDEBUG_FILE_TYPE_GZ => {
            let mut formatted_string: xdebug_str = xdebug_str {
                l: 0 as size_t,
                a: 0 as size_t,
                d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                rc: 0 as size_t,
                is_static: true_0 != 0,
            };
            argv = crate::valist::VaListImpl::from_va_list(args.clone());
            xdebug_str_add_va_fmt(&raw mut formatted_string, fmt, argv.as_va_list());
            gzwrite(
                (*file).fp.gz,
                formatted_string.d as voidpc,
                formatted_string.l as ::core::ffi::c_uint,
            );
            xdebug_str_destroy(&raw mut formatted_string);
        }
        _ => {
            xdebug_log_ex(
                XLOG_CHAN_BASE,
                XLOG_CRIT,
                b"FTYPE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unknown file type used with '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*file).name,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_flush(
    mut file: *mut xdebug_file,
) -> ::core::ffi::c_int {
    match (*file).type_0 {
        XDEBUG_FILE_TYPE_NORMAL => return fflush((*file).fp.normal),
        XDEBUG_FILE_TYPE_GZ => return gzflush((*file).fp.gz, Z_FULL_FLUSH),
        _ => {
            xdebug_log_ex(
                XLOG_CHAN_BASE,
                XLOG_CRIT,
                b"FTYPE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unknown file type used with '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*file).name,
            );
            return EOF;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_close(
    mut file: *mut xdebug_file,
) -> ::core::ffi::c_int {
    match (*file).type_0 {
        XDEBUG_FILE_TYPE_NORMAL => return fclose((*file).fp.normal),
        XDEBUG_FILE_TYPE_GZ => {
            let mut gzret: ::core::ffi::c_int = 0;
            gzret = gzclose((*file).fp.gz);
            fclose((*file).fp.normal);
            return gzret;
        }
        _ => {
            xdebug_log_ex(
                XLOG_CHAN_BASE,
                XLOG_CRIT,
                b"FTYPE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unknown file type used with '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*file).name,
            );
            return EOF;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_file_write(
    mut ptr: *const ::core::ffi::c_void,
    mut size: size_t,
    mut nmemb: size_t,
    mut file: *mut xdebug_file,
) -> size_t {
    match (*file).type_0 {
        XDEBUG_FILE_TYPE_NORMAL => {
            return fwrite(ptr, size, nmemb, (*file).fp.normal) as size_t;
        }
        XDEBUG_FILE_TYPE_GZ => {
            return gzfwrite(
                ptr as voidpc,
                size as z_size_t,
                nmemb as z_size_t,
                (*file).fp.gz,
            ) as size_t;
        }
        _ => {
            xdebug_log_ex(
                XLOG_CHAN_BASE,
                XLOG_CRIT,
                b"FTYPE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unknown file type used with '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*file).name,
            );
            return EOF as size_t;
        }
    };
}
pub const XLOG_CRIT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_CHAN_CONFIG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_CHAN_BASE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
