pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn xdebug_llist_insert_next(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_empty(l: *mut xdebug_llist, user: *mut ::core::ffi::c_void);
    static mut xdebug_global_mode: ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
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
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
pub type int64_t = __int64_t;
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
pub type _zend_constant = php_zend_layout::ZendConstant<zval, zend_string, HashTable>;
pub type zend_constant = _zend_constant;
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
pub type gzFile_s = php_zend_layout::GzFile;
pub type gzFile = *mut gzFile_s;
pub type _xdebug_file = php_zend_layout::XdebugFile<C2RustUnnamed_18>;
pub type C2RustUnnamed_18 = php_zend_layout::C2rustunnamed18V2<FILE, gzFile>;
pub type xdebug_file = _xdebug_file;
pub type _xdebug_profiler_globals_t = php_zend_layout::XdebugProfilerGlobals<xdebug_hash, xdebug_file>;
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
pub type _xdebug_profiler_settings_t = php_zend_layout::XdebugProfilerSettings;
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19<zend_generator>;
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
pub type C2RustUnnamed_20 = php_zend_layout::C2rustunnamed20<HashTable, zend_generator>;
pub type xdebug_trace_handler_t = php_zend_layout::XdebugTraceHandler<zend_string, zval, zend_generator, function_stack_entry>;
pub type _xdebug_tracing_globals_t = php_zend_layout::XdebugTracingGlobals<xdebug_trace_handler_t>;
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
pub type _xdebug_tracing_settings_t = php_zend_layout::XdebugTracingSettings;
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
pub type _zend_xdebug_globals = php_zend_layout::ZendXdebugGlobals<C2RustUnnamed_22, C2RustUnnamed_21>;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21V2<xdebug_base_settings_t, xdebug_coverage_settings_t, xdebug_debugger_settings_t, xdebug_develop_settings_t, xdebug_gc_stats_settings_t, xdebug_library_settings_t, xdebug_profiler_settings_t, xdebug_tracing_settings_t>;
pub type C2RustUnnamed_22 = php_zend_layout::C2rustunnamed22V3<xdebug_base_globals_t, xdebug_coverage_globals_t, xdebug_debugger_globals_t, xdebug_develop_globals_t, xdebug_gc_stats_globals_t, xdebug_library_globals_t, xdebug_profiler_globals_t, xdebug_tracing_globals_t>;
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(v.is_null()) || index >= (*v).count {
        return NULL;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
pub const XFUNC_INCLUDES: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_is_stack_frame_filtered(
    mut filter_type: ::core::ffi::c_int,
    mut fse: *mut function_stack_entry,
) -> ::core::ffi::c_int {
    match filter_type {
        XDEBUG_FILTER_CODE_COVERAGE => {
            return (*fse).filtered_code_coverage as ::core::ffi::c_int;
        }
        XDEBUG_FILTER_STACK => return (*fse).filtered_stack as ::core::ffi::c_int,
        XDEBUG_FILTER_TRACING => return (*fse).filtered_tracing as ::core::ffi::c_int,
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_is_top_stack_frame_filtered(
    mut filter_type: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    fse = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    return xdebug_is_stack_frame_filtered(filter_type, fse);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_filter_register_constants(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    zend_register_long_constant(
        b"XDEBUG_FILTER_CODE_COVERAGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x100 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_FILTER_STACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x200 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_FILTER_TRACING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x300 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_FILTER_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_PATH_INCLUDE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x1 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_PATH_EXCLUDE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_NAMESPACE_INCLUDE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x11 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_NAMESPACE_EXCLUDE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x12 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
unsafe extern "C" fn xdebug_filter_match_path_include(
    mut fse: *mut function_stack_entry,
    mut filtered_flag: *mut ::core::ffi::c_uchar,
    mut filter: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*fse).filename.is_null())
        && strncasecmp(
            filter,
            &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
            strlen(filter),
        ) == 0 as ::core::ffi::c_int
    {
        *filtered_flag = 0 as ::core::ffi::c_uchar;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_filter_match_path_exclude(
    mut fse: *mut function_stack_entry,
    mut filtered_flag: *mut ::core::ffi::c_uchar,
    mut filter: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*fse).filename.is_null())
        && strncasecmp(
            filter,
            &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
            strlen(filter),
        ) == 0 as ::core::ffi::c_int
    {
        *filtered_flag = 1 as ::core::ffi::c_uchar;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_filter_match_namespace_include(
    mut fse: *mut function_stack_entry,
    mut filtered_flag: *mut ::core::ffi::c_uchar,
    mut filter: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent((*fse).function.object_class.is_null())
        && *filter.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        *filtered_flag = 0 as ::core::ffi::c_uchar;
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*fse).function.object_class.is_null())
        && *filter.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
        && strncasecmp(
            filter,
            &raw mut (*(*fse).function.object_class).val as *mut ::core::ffi::c_char,
            strlen(filter),
        ) == 0 as ::core::ffi::c_int
    {
        *filtered_flag = 0 as ::core::ffi::c_uchar;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_filter_match_namespace_exclude(
    mut fse: *mut function_stack_entry,
    mut filtered_flag: *mut ::core::ffi::c_uchar,
    mut filter: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent((*fse).function.object_class.is_null())
        && *filter.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        *filtered_flag = 1 as ::core::ffi::c_uchar;
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*fse).function.object_class.is_null())
        && *filter.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
        && strncasecmp(
            filter,
            &raw mut (*(*fse).function.object_class).val as *mut ::core::ffi::c_char,
            strlen(filter),
        ) == 0 as ::core::ffi::c_int
    {
        *filtered_flag = 1 as ::core::ffi::c_uchar;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_filter_run_internal(
    mut fse: *mut function_stack_entry,
    mut group: ::core::ffi::c_int,
    mut filtered_flag: *mut ::core::ffi::c_uchar,
    mut type_0: ::core::ffi::c_int,
    mut filters: *mut xdebug_llist,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut k: ::core::ffi::c_uint = 0;
    let mut tmp_fse: function_stack_entry = _function_stack_entry {
        function: _xdebug_func {
            object_class: ::core::ptr::null_mut::<zend_string>(),
            scope_class: ::core::ptr::null_mut::<zend_string>(),
            function: ::core::ptr::null_mut::<zend_string>(),
            include_filename: ::core::ptr::null_mut::<zend_string>(),
            type_0: 0,
            internal: 0,
        },
        function_nr: 0,
        user_defined_level: [0; 2],
        varc: 0,
        var: ::core::ptr::null_mut::<xdebug_var_name>(),
        return_value: ::core::ptr::null_mut::<zval>(),
        declared_vars: ::core::ptr::null_mut::<xdebug_llist>(),
        symbol_table: ::core::ptr::null_mut::<HashTable>(),
        execute_data: ::core::ptr::null_mut::<zend_execute_data>(),
        is_variadic: 0,
        is_trampoline: 0,
        arg_done: 0,
        has_line_breakpoints: false,
        filtered_code_coverage: 0,
        filtered_stack: 0,
        filtered_tracing: 0,
        code_coverage_init: false,
        code_coverage_function_name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        code_coverage_filename: ::core::ptr::null_mut::<zend_string>(),
        lineno: 0,
        filename: ::core::ptr::null_mut::<zend_string>(),
        memory: 0,
        prev_memory: 0,
        nanotime: 0,
        function_call_traced: false,
        profile: xdebug_profile {
            nanotime: 0,
            nanotime_mark: 0,
            memory: 0,
            mem_mark: 0,
            call_list: ::core::ptr::null_mut::<xdebug_llist>(),
        },
        profiler: C2RustUnnamed_15 {
            lineno: 0,
            filename: ::core::ptr::null_mut::<zend_string>(),
            function: ::core::ptr::null_mut::<zend_string>(),
        },
        op_array: ::core::ptr::null_mut::<zend_op_array>(),
        soap_error_cb: None,
    };
    let mut filter_to_run: Option<
        unsafe extern "C" fn(
            *mut function_stack_entry,
            *mut ::core::ffi::c_uchar,
            *mut ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    > = None;
    le = (*filters).head;
    match type_0 {
        XDEBUG_PATH_INCLUDE => {
            *filtered_flag = 1 as ::core::ffi::c_uchar;
            if group == XDEBUG_FILTER_CODE_COVERAGE
                && php_zend_type_core::flags_any_set((*fse).function.type_0, XFUNC_INCLUDES)
            {
                tmp_fse.filename = (*fse).function.include_filename;
                fse = &raw mut tmp_fse;
            }
            filter_to_run = Some(
                xdebug_filter_match_path_include
                    as unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
                >;
        }
        XDEBUG_PATH_EXCLUDE => {
            *filtered_flag = 0 as ::core::ffi::c_uchar;
            if group == XDEBUG_FILTER_CODE_COVERAGE
                && php_zend_type_core::flags_any_set((*fse).function.type_0, XFUNC_INCLUDES)
            {
                tmp_fse.filename = (*fse).function.include_filename;
                fse = &raw mut tmp_fse;
            }
            filter_to_run = Some(
                xdebug_filter_match_path_exclude
                    as unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
                >;
        }
        XDEBUG_NAMESPACE_INCLUDE => {
            *filtered_flag = 1 as ::core::ffi::c_uchar;
            filter_to_run = Some(
                xdebug_filter_match_namespace_include
                    as unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
                >;
        }
        XDEBUG_NAMESPACE_EXCLUDE => {
            *filtered_flag = 0 as ::core::ffi::c_uchar;
            filter_to_run = Some(
                xdebug_filter_match_namespace_exclude
                    as unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut function_stack_entry,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_char,
                    ) -> ::core::ffi::c_int,
                >;
        }
        _ => return,
    }
    k = 0 as ::core::ffi::c_uint;
    while (k as size_t) < (*filters).size {
        let mut filter: *mut ::core::ffi::c_char = (*le).ptr as *mut ::core::ffi::c_char;
        if filter_to_run.expect("non-null function pointer")(fse, filtered_flag, filter)
            != 0
        {
            break;
        }
        k = k.wrapping_add(1);
        le = (*le).next as *mut xdebug_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_filter_run(mut fse: *mut function_stack_entry) {
    (*fse).filtered_stack = 0 as ::core::ffi::c_uchar;
    (*fse).filtered_tracing = 0 as ::core::ffi::c_uchar;
    if xdebug_globals.globals.base.filter_type_stack != XDEBUG_FILTER_NONE as zend_long {
        xdebug_filter_run_internal(
            fse,
            XDEBUG_FILTER_STACK,
            &raw mut (*fse).filtered_stack,
            xdebug_globals.globals.base.filter_type_stack as ::core::ffi::c_int,
            xdebug_globals.globals.base.filters_stack,
        );
    }
    if xdebug_globals.globals.base.filter_type_tracing != XDEBUG_FILTER_NONE as zend_long
    {
        xdebug_filter_run_internal(
            fse,
            XDEBUG_FILTER_TRACING,
            &raw mut (*fse).filtered_tracing,
            xdebug_globals.globals.base.filter_type_tracing as ::core::ffi::c_int,
            xdebug_globals.globals.base.filters_tracing,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_set_filter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filter_group: zend_long = 0;
    let mut filter_type: zend_long = 0;
    let mut filter_list: *mut *mut xdebug_llist = ::core::ptr::null_mut::<
        *mut xdebug_llist,
    >();
    let mut filters: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut item: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lla\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filter_group,
        &raw mut filter_type,
        &raw mut filters,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    match filter_group {
        256 => {
            if if xdebug_global_mode
                & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } == 0
            {
                xdebug_log_ex(
                    XLOG_CHAN_BASE,
                    XLOG_WARN,
                    b"COV-FILTER\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Can not set a filter for code coverage, because Xdebug mode does not include 'coverage'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            filter_list = &raw mut xdebug_globals.globals.base.filters_code_coverage;
            xdebug_globals.globals.base.filter_type_code_coverage = XDEBUG_FILTER_NONE
                as zend_long;
            if filter_type == XDEBUG_NAMESPACE_INCLUDE as zend_long
                || filter_type == XDEBUG_NAMESPACE_EXCLUDE as zend_long
            {
                zend_error(
                    E_WARNING,
                    b"The code coverage filter (XDEBUG_FILTER_CODE_COVERAGE) only supports the XDEBUG_PATH_INCLUDE, XDEBUG_PATH_EXCLUDE, and XDEBUG_FILTER_NONE filter types\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
        }
        512 => {
            if if xdebug_global_mode
                & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } == 0
            {
                xdebug_log_ex(
                    XLOG_CHAN_BASE,
                    XLOG_WARN,
                    b"DEV-FILTER\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Can not set a stack filter, because Xdebug mode does not include 'develop'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            filter_list = &raw mut xdebug_globals.globals.base.filters_stack;
            xdebug_globals.globals.base.filter_type_stack = XDEBUG_FILTER_NONE
                as zend_long;
        }
        768 => {
            if if xdebug_global_mode
                & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } == 0
            {
                xdebug_log_ex(
                    XLOG_CHAN_BASE,
                    XLOG_WARN,
                    b"TRACE-FILTER\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Can not set a filter for tracing, because Xdebug mode does not include 'trace'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            filter_list = &raw mut xdebug_globals.globals.base.filters_tracing;
            xdebug_globals.globals.base.filter_type_tracing = XDEBUG_FILTER_NONE
                as zend_long;
        }
        _ => {
            zend_error(
                E_WARNING,
                b"Filter group needs to be one of XDEBUG_FILTER_CODE_COVERAGE, XDEBUG_FILTER_STACK, or XDEBUG_FILTER_TRACING\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if filter_type == XDEBUG_PATH_INCLUDE as zend_long
        || filter_type == XDEBUG_PATH_EXCLUDE as zend_long
        || filter_type == XDEBUG_NAMESPACE_INCLUDE as zend_long
        || filter_type == XDEBUG_NAMESPACE_EXCLUDE as zend_long
        || filter_type == XDEBUG_FILTER_NONE as zend_long
    {
        match filter_group {
            256 => {
                xdebug_globals.globals.base.filter_type_code_coverage = filter_type;
            }
            512 => {
                xdebug_globals.globals.base.filter_type_stack = filter_type;
            }
            768 => {
                xdebug_globals.globals.base.filter_type_tracing = filter_type;
            }
            _ => {}
        }
    } else {
        zend_error(
            E_WARNING,
            b"Filter type needs to be one of XDEBUG_PATH_INCLUDE, XDEBUG_PATH_EXCLUDE, XDEBUG_NAMESPACE_INCLUDE, XDEBUG_NAMESPACE_EXCLUDE, or XDEBUG_FILTER_NONE\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    xdebug_llist_empty(*filter_list, NULL_0);
    if filter_type == XDEBUG_FILTER_NONE as zend_long {
        return;
    }
    let mut __ht: *const HashTable = (*filters).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
        {
            item = _z;
            let mut str: *mut zend_string = zval_get_string(item as *mut zval);
            let mut filter: *mut ::core::ffi::c_char = &raw mut (*str).val
                as *mut ::core::ffi::c_char;
            xdebug_llist_insert_next(
                *filter_list,
                (**filter_list).tail,
                strdup(
                    if *filter.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '\\' as i32
                    {
                        filter.offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char
                    } else {
                        filter
                    },
                ) as *const ::core::ffi::c_void,
            );
            zend_string_release(str as *mut zend_string);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
}
pub const XDEBUG_FILTER_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_FILTER_CODE_COVERAGE: ::core::ffi::c_int = 256;
pub const XDEBUG_FILTER_STACK: ::core::ffi::c_int = 512;
pub const XDEBUG_FILTER_TRACING: ::core::ffi::c_int = 768;
pub const XDEBUG_PATH_INCLUDE: ::core::ffi::c_int = 1;
pub const XDEBUG_PATH_EXCLUDE: ::core::ffi::c_int = 2;
pub const XDEBUG_NAMESPACE_INCLUDE: ::core::ffi::c_int = 17;
pub const XDEBUG_NAMESPACE_EXCLUDE: ::core::ffi::c_int = 18;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_CHAN_BASE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
