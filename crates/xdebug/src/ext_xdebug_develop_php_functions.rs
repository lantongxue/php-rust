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
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_get_parameters_array_ex(
        param_count: uint32_t,
        argument_array: *mut zval,
    ) -> zend_result;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_wrong_param_count();
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_rebuild_symbol_table() -> *mut zend_array;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn zend_memory_peak_usage(real_usage: bool) -> size_t;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    static mut executor_globals: zend_executor_globals;
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    static mut core_globals: _php_core_globals;
    fn xdebug_llist_alloc(dtor: xdebug_llist_dtor) -> *mut xdebug_llist;
    fn xdebug_llist_destroy(l: *mut xdebug_llist, user: *mut ::core::ffi::c_void);
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_get_stack_frame(nr: ::core::ffi::c_int) -> *mut function_stack_entry;
    fn xdebug_lib_set_active_data(execute_data: *mut zend_execute_data);
    fn xdebug_lib_set_active_symbol_table(symbol_table: *mut HashTable);
    fn xdebug_llist_string_dtor(
        dummy: *mut ::core::ffi::c_void,
        elem: *mut ::core::ffi::c_void,
    );
    fn xdebug_get_nanotime() -> uint64_t;
    fn xdebug_is_output_tty() -> ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_get_printable_stack(
        html: ::core::ffi::c_int,
        error_type: ::core::ffi::c_int,
        buffer: *const ::core::ffi::c_char,
        error_filename: *const ::core::ffi::c_char,
        error_lineno: ::core::ffi::c_int,
        include_decription: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_get_php_symbol(retval: *mut zval, name: *mut xdebug_str);
    fn xdebug_get_zval_value_html(
        name: *mut ::core::ffi::c_char,
        val: *mut zval,
        debug_zval: ::core::ffi::c_int,
        options: *mut xdebug_var_export_options,
    ) -> *mut xdebug_str;
    fn xdebug_get_zval_value_line(
        val: *mut zval,
        debug_zval: ::core::ffi::c_int,
        options: *mut xdebug_var_export_options,
    ) -> *mut xdebug_str;
    fn xdebug_get_zval_value_text_ansi(
        val: *mut zval,
        mode: ::core::ffi::c_int,
        debug_zval: ::core::ffi::c_int,
        options: *mut xdebug_var_export_options,
    ) -> *mut xdebug_str;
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
pub type __sigset_t = php_zend_layout::Sigset;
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
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
pub type zend_strtod_state = _zend_strtod_state;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
pub type _php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub type arg_separators = _arg_separators;
pub type _arg_separators = php_zend_layout::ArgSeparators<zend_string>;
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
pub type xdebug_var_export_options = php_zend_layout::XdebugVarExportOptions<xdebug_var_runtime_page>;
pub type xdebug_var_runtime_page = php_zend_layout::XdebugVarRuntimePage;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_CALL_HAS_SYMBOL_TABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::TypeFlags::new((*zval_ptr).u1.v.type_flags).is_nonzero()
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_var_dump(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut val: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    argc = (*execute_data).This.u2.num_args as ::core::ffi::c_int;
    args = _safe_emalloc(
        argc as size_t,
        ::core::mem::size_of::<zval>() as size_t,
        0 as size_t,
    ) as *mut zval;
    if (*execute_data).This.u2.num_args == 0 as uint32_t
        || zend_get_parameters_array_ex(argc as uint32_t, args) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
    {
        _efree(args as *mut ::core::ffi::c_void);
        zend_wrong_param_count();
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        if core_globals.html_errors {
            val = xdebug_get_zval_value_html(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                args.offset(i as isize) as *mut zval,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<xdebug_var_export_options>(),
            );
            php_output_write((*val).d, (*val).l);
            xdebug_str_free(val);
        } else if xdebug_globals.settings.develop.cli_color == 1 as zend_long
            && xdebug_is_output_tty() != 0
            || xdebug_globals.settings.develop.cli_color == 2 as zend_long
        {
            val = xdebug_get_zval_value_text_ansi(
                args.offset(i as isize) as *mut zval,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<xdebug_var_export_options>(),
            );
            php_output_write((*val).d, (*val).l);
            xdebug_str_free(val);
        } else {
            val = xdebug_get_zval_value_text_ansi(
                args.offset(i as isize) as *mut zval,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<xdebug_var_export_options>(),
            );
            php_output_write((*val).d, (*val).l);
            xdebug_str_free(val);
        }
        i += 1;
    }
    _efree(args as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_debug_zval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut val: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    argc = (*execute_data).This.u2.num_args as ::core::ffi::c_int;
    args = _safe_emalloc(
        argc as size_t,
        ::core::mem::size_of::<zval>() as size_t,
        0 as size_t,
    ) as *mut zval;
    if (*execute_data).This.u2.num_args == 0 as uint32_t
        || zend_get_parameters_array_ex(argc as uint32_t, args) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
    {
        _efree(args as *mut ::core::ffi::c_void);
        zend_wrong_param_count();
        return;
    }
    if php_zend_type_core::flags_are_clear((*(*executor_globals.current_execute_data).prev_execute_data).This.u1.type_info, ZEND_CALL_HAS_SYMBOL_TABLE as uint32_t)
    {
        zend_rebuild_symbol_table();
    }
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        if zval_get_type(args.offset(i as isize) as *mut zval) as ::core::ffi::c_int
            == IS_STRING
        {
            let mut debugzval: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut tmp_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            xdebug_lib_set_active_symbol_table(
                (*(*executor_globals.current_execute_data).prev_execute_data)
                    .symbol_table as *mut HashTable,
            );
            xdebug_lib_set_active_data(
                (*executor_globals.current_execute_data).prev_execute_data,
            );
            tmp_name = xdebug_str_create(
                &raw mut (*(*args.offset(i as isize)).value.str_0).val
                    as *mut ::core::ffi::c_char,
                (*(*args.offset(i as isize)).value.str_0).len,
            );
            xdebug_get_php_symbol(&raw mut debugzval, tmp_name);
            xdebug_str_free(tmp_name);
            let mut _pz: *mut zval = &raw mut debugzval;
            if php_zend_type_core::TypeFlags::new((*_pz).u1.v.type_flags).is_nonzero() {
                zval_delref_p(_pz as *mut zval);
            }
            php_printf(
                b"%s: \0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*args.offset(i as isize)).value.str_0).val
                    as *mut ::core::ffi::c_char,
            );
            if zval_get_type(&raw mut debugzval) as ::core::ffi::c_int != IS_UNDEF {
                if core_globals.html_errors {
                    val = xdebug_get_zval_value_html(
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        &raw mut debugzval,
                        1 as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<xdebug_var_export_options>(),
                    );
                    php_output_write((*val).d, (*val).l);
                } else if xdebug_globals.settings.develop.cli_color == 1 as zend_long
                    && xdebug_is_output_tty() != 0
                    || xdebug_globals.settings.develop.cli_color == 2 as zend_long
                {
                    val = xdebug_get_zval_value_text_ansi(
                        &raw mut debugzval,
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<xdebug_var_export_options>(),
                    );
                    php_output_write((*val).d, (*val).l);
                } else {
                    val = xdebug_get_zval_value_line(
                        &raw mut debugzval,
                        1 as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<xdebug_var_export_options>(),
                    );
                    php_output_write((*val).d, (*val).l);
                }
                xdebug_str_free(val);
                php_output_write(
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as size_t,
                );
            } else {
                php_output_write(
                    b"no such symbol\n\0" as *const u8 as *const ::core::ffi::c_char,
                    15 as size_t,
                );
            }
            let mut _pz_0: *mut zval = &raw mut debugzval;
            if php_zend_type_core::TypeFlags::new((*_pz_0).u1.v.type_flags).is_nonzero()
            {
                zval_addref_p(_pz_0 as *mut zval);
            }
            zval_ptr_dtor_nogc(&raw mut debugzval);
        }
        i += 1;
    }
    _efree(args as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_debug_zval_stdout(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    argc = (*execute_data).This.u2.num_args as ::core::ffi::c_int;
    args = _safe_emalloc(
        argc as size_t,
        ::core::mem::size_of::<zval>() as size_t,
        0 as size_t,
    ) as *mut zval;
    if (*execute_data).This.u2.num_args == 0 as uint32_t
        || zend_get_parameters_array_ex(argc as uint32_t, args) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
    {
        _efree(args as *mut ::core::ffi::c_void);
        zend_wrong_param_count();
        return;
    }
    if php_zend_type_core::flags_are_clear((*(*executor_globals.current_execute_data).prev_execute_data).This.u1.type_info, ZEND_CALL_HAS_SYMBOL_TABLE as uint32_t)
    {
        zend_rebuild_symbol_table();
    }
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        if zval_get_type(args.offset(i as isize) as *mut zval) as ::core::ffi::c_int
            == IS_STRING
        {
            let mut debugzval: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut tmp_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            let mut val: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            xdebug_lib_set_active_symbol_table(
                (*(*executor_globals.current_execute_data).prev_execute_data)
                    .symbol_table as *mut HashTable,
            );
            xdebug_lib_set_active_data(
                (*executor_globals.current_execute_data).prev_execute_data,
            );
            tmp_name = xdebug_str_create(
                &raw mut (*(*args.offset(i as isize)).value.str_0).val
                    as *mut ::core::ffi::c_char,
                (*(*args.offset(i as isize)).value.str_0).len,
            );
            xdebug_get_php_symbol(&raw mut debugzval, tmp_name);
            xdebug_str_free(tmp_name);
            let mut _pz: *mut zval = &raw mut debugzval;
            if php_zend_type_core::TypeFlags::new((*_pz).u1.v.type_flags).is_nonzero() {
                zval_delref_p(_pz as *mut zval);
            }
            printf(
                b"%s: \0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*args.offset(i as isize)).value.str_0).val
                    as *mut ::core::ffi::c_char,
            );
            if zval_get_type(&raw mut debugzval) as ::core::ffi::c_int != IS_UNDEF {
                val = xdebug_get_zval_value_line(
                    &raw mut debugzval,
                    1 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<xdebug_var_export_options>(),
                );
                printf(
                    b"%s(%zd)\0" as *const u8 as *const ::core::ffi::c_char,
                    (*val).d,
                    (*val).l,
                );
                xdebug_str_free(val);
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            } else {
                printf(
                    b"no such symbol\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            let mut _pz_0: *mut zval = &raw mut debugzval;
            if php_zend_type_core::TypeFlags::new((*_pz_0).u1.v.type_flags).is_nonzero()
            {
                zval_addref_p(_pz_0 as *mut zval);
            }
            zval_ptr_dtor_nogc(&raw mut debugzval);
        }
        i += 1;
    }
    _efree(args as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_error_collection(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if xdebug_globals.globals.library.do_collect_errors as ::core::ffi::c_int
        == 1 as ::core::ffi::c_int
    {
        zend_error(
            E_NOTICE,
            b"Error collection was already started\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    xdebug_globals.globals.library.do_collect_errors = true;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_error_collection(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if xdebug_globals.globals.library.do_collect_errors as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        zend_error(
            E_NOTICE,
            b"Error collection was not started\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    xdebug_globals.globals.library.do_collect_errors = false;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_memory_usage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_memory_usage(false) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_peak_memory_usage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_memory_peak_usage(false)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_time_index(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to 'develop'\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        let mut __z: *mut zval = return_value;
        (*__z).value.dval = 0.0f64;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.dval = xdebug_get_nanotime()
        .wrapping_sub(xdebug_globals.globals.base.start_nanotime)
        as ::core::ffi::c_double
        / 1000000000 as ::core::ffi::c_int as ::core::ffi::c_double;
    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_print_function_stack(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut message_len: size_t = 0;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut options: zend_long = 0 as zend_long;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|sl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut message,
        &raw mut message_len,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fse = xdebug_get_stack_frame(0 as ::core::ffi::c_int);
    if !message.is_null() {
        tmp = xdebug_get_printable_stack(
            core_globals.html_errors as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            message,
            &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
            (*fse).lineno,
            (php_zend_type_core::flags_are_clear(options, XDEBUG_STACK_NO_DESC as zend_long)) as ::core::ffi::c_int,
        );
    } else {
        tmp = xdebug_get_printable_stack(
            core_globals.html_errors as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            b"user triggered\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
            (*fse).lineno,
            (php_zend_type_core::flags_are_clear(options, XDEBUG_STACK_NO_DESC as zend_long)) as ::core::ffi::c_int,
        );
    }
    php_printf(b"%s\0" as *const u8 as *const ::core::ffi::c_char, tmp);
    free(tmp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_class(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut depth: zend_long = 2 as zend_long;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut depth,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fse = xdebug_get_stack_frame(depth as ::core::ffi::c_int);
    if fse.is_null() {
        return;
    }
    if (*fse).function.object_class.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = (*fse).function.object_class;
    (*__z).value.str_0 = __s as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s).gc);
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_function(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut depth: zend_long = 2 as zend_long;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut depth,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fse = xdebug_get_stack_frame(depth as ::core::ffi::c_int);
    if fse.is_null() {
        return;
    }
    if (*fse).function.function.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = (*fse).function.function;
    (*__z).value.str_0 = __s as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s).gc);
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_line(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut depth: zend_long = 2 as zend_long;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut depth,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fse = xdebug_get_stack_frame(depth as ::core::ffi::c_int);
    if fse.is_null() {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*fse).lineno as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut depth: zend_long = 2 as zend_long;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut depth,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fse = xdebug_get_stack_frame(depth as ::core::ffi::c_int);
    if fse.is_null() {
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = (*fse).filename;
    (*__z).value.str_0 = __s as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s).gc);
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_collected_errors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut clear: zend_bool = false;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Function must be enabled in php.ini by setting 'xdebug.mode' to '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut clear,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __arr: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    le = (*xdebug_globals.globals.develop.collected_errors).head;
    while !le.is_null() {
        string = (*le).ptr as *mut ::core::ffi::c_char;
        add_next_index_string(return_value, string);
        le = (*le).next as *mut xdebug_llist_element;
    }
    if !clear {
        return;
    }
    xdebug_llist_destroy(xdebug_globals.globals.develop.collected_errors, NULL);
    xdebug_globals.globals.develop.collected_errors = xdebug_llist_alloc(
        Some(
            xdebug_llist_string_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
}
pub const XDEBUG_STACK_NO_DESC: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
