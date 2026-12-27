pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn php_addcslashes(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_str(xs: *mut xdebug_str, str: *const xdebug_str);
    fn xdebug_str_add_zstr(xs: *mut xdebug_str, str: *const zend_string);
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_file_dtor(xf: *mut xdebug_file);
    fn xdebug_file_flush(file: *mut xdebug_file) -> ::core::ffi::c_int;
    fn xdebug_file_printf(
        file: *mut xdebug_file,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn xdebug_file_close(file: *mut xdebug_file) -> ::core::ffi::c_int;
    fn xdebug_get_nanotime() -> uint64_t;
    fn xdebug_nanotime_to_chars(
        nanotime: uint64_t,
        precision: ::core::ffi::c_uchar,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_trace_open_file(
        fname: *mut ::core::ffi::c_char,
        script_filename: *mut zend_string,
        options: ::core::ffi::c_long,
    ) -> *mut xdebug_file;
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_show_fname(
        t: xdebug_func,
        flags: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_get_zval_value_line(
        val: *mut zval,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_handlers {
    pub offset: ::core::ffi::c_int,
    pub free_obj: zend_object_free_obj_t,
    pub dtor_obj: zend_object_dtor_obj_t,
    pub clone_obj: zend_object_clone_obj_t,
    pub clone_obj_with: zend_object_clone_obj_with_t,
    pub read_property: zend_object_read_property_t,
    pub write_property: zend_object_write_property_t,
    pub read_dimension: zend_object_read_dimension_t,
    pub write_dimension: zend_object_write_dimension_t,
    pub get_property_ptr_ptr: zend_object_get_property_ptr_ptr_t,
    pub has_property: zend_object_has_property_t,
    pub unset_property: zend_object_unset_property_t,
    pub has_dimension: zend_object_has_dimension_t,
    pub unset_dimension: zend_object_unset_dimension_t,
    pub get_properties: zend_object_get_properties_t,
    pub get_method: zend_object_get_method_t,
    pub get_constructor: zend_object_get_constructor_t,
    pub get_class_name: zend_object_get_class_name_t,
    pub cast_object: zend_object_cast_t,
    pub count_elements: zend_object_count_elements_t,
    pub get_debug_info: zend_object_get_debug_info_t,
    pub get_closure: zend_object_get_closure_t,
    pub get_gc: zend_object_get_gc_t,
    pub do_operation: zend_object_do_operation_t,
    pub compare: zend_object_compare_t,
    pub get_properties_for: zend_object_get_properties_for_t,
}
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = _zend_object;
pub type _zend_object = php_zend_layout::ZendObject<zend_class_entry, zend_object_handlers, HashTable, zval>;
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = _zend_value;
pub type _zend_value = php_zend_layout::ZendValue<zend_refcounted, zend_string, zend_array, zend_object, zend_resource, zend_reference, zend_ast_ref, zval, zend_class_entry, zend_function>;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_14,
    pub op_array: zend_op_array,
    pub internal_function: zend_internal_function,
}
pub type zend_internal_function = _zend_internal_function;
pub type _zend_internal_function = php_zend_layout::ZendInternalFunction<zend_string, zend_class_entry, zend_function, zend_internal_arg_info, HashTable, zend_property_info, zif_handler, _zend_module_entry, zend_frameless_function_info>;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::ZendModuleEntry<_zend_ini_entry, _zend_module_dep, _zend_function_entry, zend_result>;
pub type zend_module_entry = _zend_module_entry;
pub type _zend_function_entry = php_zend_layout::ZendFunctionEntry<zif_handler, _zend_internal_arg_info, zend_frameless_function_info>;
pub type _zend_internal_arg_info = php_zend_layout::ZendInternalArgInfo<zend_type>;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_execute_data = _zend_execute_data;
pub type _zend_execute_data = php_zend_layout::ZendExecuteData<zend_op, zval, zend_function, zend_array>;
pub type zend_array = _zend_array;
pub type _zend_array = php_zend_layout::ZendArray<Bucket, zval>;
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
pub type C2RustUnnamed_4 = php_zend_layout::ZendArrayData<Bucket, zval>;
pub type Bucket = _Bucket;
pub type _Bucket = php_zend_layout::ZendBucket<zval, zend_string>;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = _zend_op;
pub type _zend_op = php_zend_layout::ZendOp<zend_vm_opcode_handler_t, znode_op>;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
pub type _zend_property_info = php_zend_layout::ZendPropertyInfo<zend_string, HashTable, zend_class_entry, zend_type, zend_function>;
pub type zend_class_entry = _zend_class_entry;
pub type _zend_class_entry = php_zend_layout::ZendClassEntry<zend_string, zval, HashTable, zend_class_mutable_data, zend_error_info, zend_type, zend_function, zend_object_handlers, zend_class_iterator_funcs, zend_class_arrayaccess_funcs, zend_result, zend_serialize_data, zend_unserialize_data, zend_class_name, zend_trait_alias, zend_trait_precedence, _zend_function_entry, _zend_module_entry>;
pub type C2RustUnnamed_8 = php_zend_layout::ZendClassInfo<C2RustUnnamed_10, C2RustUnnamed_9>;
pub type C2RustUnnamed_9 = php_zend_layout::ZendClassInfoInternal<_zend_function_entry, _zend_module_entry>;
pub type C2RustUnnamed_10 = php_zend_layout::ZendClassInfoUser<zend_string>;
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
pub type _zend_trait_precedence = php_zend_layout::ZendTraitPrecedence<zend_string>;
pub type zend_trait_method_reference = _zend_trait_method_reference;
pub type _zend_trait_method_reference = php_zend_layout::ZendTraitMethodReference<zend_string>;
pub type zend_trait_alias = _zend_trait_alias;
pub type _zend_trait_alias = php_zend_layout::ZendTraitAlias<zend_string>;
pub type zend_class_name = _zend_class_name;
pub type _zend_class_name = php_zend_layout::ZendClassName<zend_string>;
pub type C2RustUnnamed_11 = php_zend_layout::ZendClassInterfaces<zend_class_entry, zend_class_name>;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
pub type _zend_object_iterator = php_zend_layout::ZendObjectIterator<zend_object, zval, zend_object_iterator_funcs>;
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
pub type _zend_object_iterator_funcs = php_zend_layout::ZendObjectIteratorFuncs<zend_object, zval, HashTable, zend_result>;
pub type C2RustUnnamed_12 = php_zend_layout::ZendClassCreateObject<zend_class_entry, zend_object>;
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::ZendClassArrayAccessFuncs<zend_function>;
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
pub type _zend_class_iterator_funcs = php_zend_layout::ZendClassIteratorFuncs<zend_function>;
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
pub type _zend_inheritance_cache_entry = php_zend_layout::ZendInheritanceCacheEntry<zend_class_entry, zend_string, zend_error_info>;
pub type zend_error_info = _zend_error_info;
pub type _zend_error_info = php_zend_layout::ZendErrorInfo<zend_string>;
pub type zend_class_dependency = _zend_class_dependency;
pub type _zend_class_dependency = php_zend_layout::ZendClassDependency<zend_string, zend_class_entry>;
pub type zend_class_mutable_data = _zend_class_mutable_data;
pub type _zend_class_mutable_data = php_zend_layout::ZendClassMutableData<zval, HashTable>;
pub type C2RustUnnamed_13 = php_zend_layout::ZendClassParent<zend_class_entry, zend_string>;
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
pub type _zend_op_array = php_zend_layout::ZendOpArray<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info, zend_op, zend_live_range, zend_try_catch_element, zval>;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = _zend_arg_info;
pub type _zend_arg_info = php_zend_layout::ZendArgInfo<zend_string, zend_type>;
pub type C2RustUnnamed_14 = php_zend_layout::ZendFunctionCommon<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info>;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = _zend_reference;
pub type _zend_reference = php_zend_layout::ZendReference<zval, zend_property_info_source_list>;
pub type zend_property_info_source_list = php_zend_layout::ZendPropertyInfoSourceList<_zend_property_info>;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
pub type zend_object_get_gc_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zval,
        *mut ::core::ffi::c_int,
    ) -> *mut HashTable,
>;
pub type zend_object_get_closure_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zend_class_entry,
        *mut *mut zend_function,
        *mut *mut zend_object,
        bool,
    ) -> zend_result,
>;
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type zend_object_has_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_get_property_ptr_ptr_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_write_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_read_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_clone_obj_with_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *const zend_class_entry,
        *const HashTable,
    ) -> *mut zend_object,
>;
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;

pub type _xdebug_multi_opcode_handler_t = php_zend_layout::XdebugMultiOpcodeHandler<user_opcode_handler_t>;
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
pub type _xdebug_library_globals_t = php_zend_layout::XdebugLibraryGlobals<zval, HashTable, zend_execute_data, FILE, xdebug_hash, xdebug_llist, xdebug_path_maps, function_stack_entry, user_opcode_handler_t>;
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
pub type _xdebug_library_settings_t = php_zend_layout::XdebugLibrarySettings;
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
pub type xdebug_coverage_file = php_zend_layout::XdebugCoverageFile<zend_string, xdebug_hash>;
pub type _xdebug_coverage_globals_t = php_zend_layout::XdebugCoverageGlobals<C2RustUnnamed_16, zend_string, xdebug_hash, xdebug_coverage_file, xdebug_path_info>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub size: ::core::ffi::c_uint,
    pub last_branch_nr: *mut ::core::ffi::c_int,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type xdebug_file = _xdebug_file;
pub type _xdebug_profiler_globals_t = php_zend_layout::XdebugProfilerGlobals<xdebug_hash, xdebug_file>;
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
pub type _xdebug_profiler_settings_t = php_zend_layout::XdebugProfilerSettings;
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type xdebug_trace_handler_t = php_zend_layout::XdebugTraceHandler<zend_string, zval, zend_generator, function_stack_entry>;
pub type _xdebug_tracing_globals_t = php_zend_layout::XdebugTracingGlobals<xdebug_trace_handler_t>;
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
pub type _xdebug_tracing_settings_t = php_zend_layout::XdebugTracingSettings;
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
pub type _zend_xdebug_globals = php_zend_layout::ZendXdebugGlobals<C2RustUnnamed_22, C2RustUnnamed_21>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_trace_textual_context {
    pub trace_file: *mut xdebug_file,
}
pub type xdebug_trace_textual_context = _xdebug_trace_textual_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_export_options {
    pub max_children: ::core::ffi::c_int,
    pub max_data: ::core::ffi::c_int,
    pub max_depth: ::core::ffi::c_int,
    pub show_hidden: ::core::ffi::c_int,
    pub extended_properties: ::core::ffi::c_int,
    pub encode_as_extended_property: ::core::ffi::c_int,
    pub show_location: ::core::ffi::c_int,
    pub runtime: *mut xdebug_var_runtime_page,
    pub no_decoration: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_runtime_page {
    pub page: ::core::ffi::c_int,
    pub current_element_nr: ::core::ffi::c_int,
    pub start_element_nr: ::core::ffi::c_int,
    pub end_element_nr: ::core::ffi::c_int,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
pub const XFUNC_EVAL: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
static mut ZEND_GENERATOR_CURRENTLY_RUNNING: uint8_t = 0x1 as uint8_t;
pub const NANOS_IN_SEC: ::core::ffi::c_int = 1000000000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_init(
    mut fname: *mut ::core::ffi::c_char,
    mut script_filename: *mut zend_string,
    mut options: ::core::ffi::c_long,
) -> *mut ::core::ffi::c_void {
    let mut tmp_textual_context: *mut xdebug_trace_textual_context = ::core::ptr::null_mut::<
        xdebug_trace_textual_context,
    >();
    tmp_textual_context = malloc(
        ::core::mem::size_of::<xdebug_trace_textual_context>() as size_t,
    ) as *mut xdebug_trace_textual_context;
    (*tmp_textual_context).trace_file = xdebug_trace_open_file(
        fname,
        script_filename,
        options,
    );
    if (*tmp_textual_context).trace_file.is_null() {
        free(tmp_textual_context as *mut ::core::ffi::c_void);
        return NULL;
    }
    return tmp_textual_context as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_deinit(
    mut ctxt: *mut ::core::ffi::c_void,
) {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    xdebug_file_close((*context).trace_file);
    xdebug_file_dtor((*context).trace_file);
    (*context).trace_file = ::core::ptr::null_mut::<xdebug_file>();
    free(context as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_write_header(
    mut ctxt: *mut ::core::ffi::c_void,
) {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    let mut str_time: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    str_time = xdebug_nanotime_to_chars(
        xdebug_get_nanotime(),
        6 as ::core::ffi::c_uchar,
    );
    xdebug_file_printf(
        (*context).trace_file,
        b"TRACE START [%s]\n\0" as *const u8 as *const ::core::ffi::c_char,
        str_time,
    );
    free(str_time as *mut ::core::ffi::c_void);
    xdebug_file_flush((*context).trace_file);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_write_footer(
    mut ctxt: *mut ::core::ffi::c_void,
) {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    let mut str_time: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut nanotime: uint64_t = 0;
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    nanotime = xdebug_get_nanotime();
    tmp = xdebug_sprintf(
        b"%10.4F \0" as *const u8 as *const ::core::ffi::c_char,
        nanotime.wrapping_sub(xdebug_globals.globals.base.start_nanotime)
            as ::core::ffi::c_double / NANOS_IN_SEC as ::core::ffi::c_double,
    );
    xdebug_file_printf(
        (*context).trace_file,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        tmp,
    );
    free(tmp as *mut ::core::ffi::c_void);
    xdebug_file_printf(
        (*context).trace_file,
        b"%10zu\0" as *const u8 as *const ::core::ffi::c_char,
        zend_memory_usage(false),
    );
    xdebug_file_printf(
        (*context).trace_file,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    str_time = xdebug_nanotime_to_chars(nanotime, 6 as ::core::ffi::c_uchar);
    xdebug_file_printf(
        (*context).trace_file,
        b"TRACE END   [%s]\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        str_time,
    );
    free(str_time as *mut ::core::ffi::c_void);
    xdebug_file_flush((*context).trace_file);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_get_filename(
    mut ctxt: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_char {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    return (*(*context).trace_file).name;
}
unsafe extern "C" fn add_single_value(mut str: *mut xdebug_str, mut zv: *mut zval) {
    let mut tmp_value: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    tmp_value = xdebug_get_zval_value_line(
        zv,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<xdebug_var_export_options>(),
    );
    if !tmp_value.is_null() {
        xdebug_str_add_str(str, tmp_value);
        xdebug_str_free(tmp_value);
    } else {
        xdebug_str_addl(
            str,
            b"???\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    };
}
unsafe extern "C" fn add_arguments(
    mut line_entry: *mut xdebug_str,
    mut fse: *mut function_stack_entry,
) {
    let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut c: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut variadic_opened: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut variadic_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sent_variables: ::core::ffi::c_int = (*fse).varc as ::core::ffi::c_int;
    if sent_variables > 0 as ::core::ffi::c_int
        && (*(*fse).var.offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
            .is_variadic != 0
        && zval_get_type(
            &raw mut (*(*fse)
                .var
                .offset((sent_variables - 1 as ::core::ffi::c_int) as isize))
                .data,
        ) as ::core::ffi::c_int == IS_UNDEF
    {
        sent_variables -= 1;
    }
    let mut current_block_32: u64;
    j = 0 as ::core::ffi::c_uint;
    while j < sent_variables as ::core::ffi::c_uint {
        if c != 0 {
            xdebug_str_addl(
                line_entry,
                b", \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        } else {
            c = 1 as ::core::ffi::c_int;
        }
        if (*(*fse).var.offset(j as isize)).is_variadic != 0 {
            xdebug_str_addl(
                line_entry,
                b"...\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            variadic_opened = 1 as ::core::ffi::c_int;
            c = 0 as ::core::ffi::c_int;
        }
        if !(*(*fse).var.offset(j as isize)).name.is_null() {
            xdebug_str_addc(line_entry, '$' as i32 as ::core::ffi::c_char);
            xdebug_str_add_zstr(line_entry, (*(*fse).var.offset(j as isize)).name);
            if variadic_opened != 0 && (*(*fse).var.offset(j as isize)).is_variadic == 0
            {
                xdebug_str_addl(
                    line_entry,
                    b" => \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else {
                xdebug_str_addl(
                    line_entry,
                    b" = \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
        if (*(*fse).var.offset(j as isize)).is_variadic != 0 {
            xdebug_str_addl(
                line_entry,
                b"variadic(\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            if zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                as ::core::ffi::c_int == IS_UNDEF
            {
                current_block_32 = 820271813250567934;
            } else {
                c = 1 as ::core::ffi::c_int;
                current_block_32 = 17478428563724192186;
            }
        } else {
            current_block_32 = 17478428563724192186;
        }
        match current_block_32 {
            17478428563724192186 => {
                if variadic_opened != 0
                    && ((*(*fse).var.offset(j as isize)).name.is_null()
                        || (*(*fse).var.offset(j as isize)).is_variadic != 0)
                {
                    let fresh0 = variadic_count;
                    variadic_count = variadic_count + 1;
                    xdebug_str_add_fmt(
                        line_entry,
                        b"%d => \0" as *const u8 as *const ::core::ffi::c_char,
                        fresh0,
                    );
                }
                if !(zval_get_type(&raw mut (*(*fse).var.offset(j as isize)).data)
                    as ::core::ffi::c_int == IS_UNDEF)
                {
                    add_single_value(
                        line_entry,
                        &raw mut (*(*fse).var.offset(j as isize)).data,
                    );
                } else {
                    xdebug_str_addl(
                        line_entry,
                        b"???\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
            }
            _ => {}
        }
        j = j.wrapping_add(1);
    }
    if variadic_opened != 0 {
        xdebug_str_addc(line_entry, ')' as i32 as ::core::ffi::c_char);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_function_entry(
    mut ctxt: *mut ::core::ffi::c_void,
    mut fse: *mut function_stack_entry,
) {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut tmp_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    tmp_name = xdebug_show_fname((*fse).function, XDEBUG_SHOW_FNAME_DEFAULT);
    xdebug_str_add_fmt(
        &raw mut str,
        b"%10.4F \0" as *const u8 as *const ::core::ffi::c_char,
        (*fse).nanotime.wrapping_sub(xdebug_globals.globals.base.start_nanotime)
            as ::core::ffi::c_double / NANOS_IN_SEC as ::core::ffi::c_double,
    );
    xdebug_str_add_fmt(
        &raw mut str,
        b"%10lu \0" as *const u8 as *const ::core::ffi::c_char,
        (*fse).memory,
    );
    j = 0 as ::core::ffi::c_uint;
    while j < (*fse).level() as ::core::ffi::c_uint {
        xdebug_str_addl(
            &raw mut str,
            b"  \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        j = j.wrapping_add(1);
    }
    xdebug_str_add_fmt(
        &raw mut str,
        b"-> %s(\0" as *const u8 as *const ::core::ffi::c_char,
        tmp_name,
    );
    free(tmp_name as *mut ::core::ffi::c_void);
    if xdebug_globals.settings.tracing.collect_params {
        add_arguments(&raw mut str, fse);
    }
    if !(*fse).function.include_filename.is_null() {
        if (*fse).function.type_0 == XFUNC_EVAL {
            let mut escaped: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            escaped = php_addcslashes(
                (*fse).function.include_filename,
                b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                6 as size_t,
            );
            xdebug_str_addc(&raw mut str, '\'' as i32 as ::core::ffi::c_char);
            xdebug_str_add_zstr(&raw mut str, escaped);
            xdebug_str_addc(&raw mut str, '\'' as i32 as ::core::ffi::c_char);
            zend_string_release(escaped as *mut zend_string);
        } else {
            xdebug_str_add_zstr(&raw mut str, (*fse).function.include_filename);
        }
    }
    xdebug_str_add_fmt(
        &raw mut str,
        b") %s:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
        (*fse).lineno,
    );
    xdebug_file_printf(
        (*context).trace_file,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        str.d,
    );
    xdebug_file_flush((*context).trace_file);
    free(str.d as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn xdebug_return_trace_stack_common(
    mut str: *mut xdebug_str,
    mut fse: *mut function_stack_entry,
) {
    let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    xdebug_str_add_fmt(
        str,
        b"%10.4F \0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_get_nanotime().wrapping_sub(xdebug_globals.globals.base.start_nanotime)
            as ::core::ffi::c_double / NANOS_IN_SEC as ::core::ffi::c_double,
    );
    xdebug_str_add_fmt(
        str,
        b"%10lu \0" as *const u8 as *const ::core::ffi::c_char,
        zend_memory_usage(false),
    );
    j = 0 as ::core::ffi::c_uint;
    while j < (*fse).level() as ::core::ffi::c_uint {
        xdebug_str_addl(
            str,
            b"  \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        j = j.wrapping_add(1);
    }
    xdebug_str_addl(
        str,
        b" >=> \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_function_return_value(
    mut ctxt: *mut ::core::ffi::c_void,
    mut fse: *mut function_stack_entry,
    mut return_value: *mut zval,
) {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    let mut str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut tmp_value: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    xdebug_return_trace_stack_common(&raw mut str, fse);
    tmp_value = xdebug_get_zval_value_line(
        return_value,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<xdebug_var_export_options>(),
    );
    if !tmp_value.is_null() {
        xdebug_str_add_str(&raw mut str, tmp_value);
        xdebug_str_free(tmp_value);
    }
    xdebug_str_addc(&raw mut str, '\n' as i32 as ::core::ffi::c_char);
    xdebug_file_printf(
        (*context).trace_file,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        str.d,
    );
    xdebug_file_flush((*context).trace_file);
    xdebug_str_destroy(&raw mut str);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_generator_return_value(
    mut ctxt: *mut ::core::ffi::c_void,
    mut fse: *mut function_stack_entry,
    mut generator: *mut zend_generator,
) {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    let mut str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut tmp_value: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    if php_zend_type_core::flags_are_clear((*generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
    {
        return;
    }
    if (*generator).execute_data.is_null() {
        return;
    }
    tmp_value = xdebug_get_zval_value_line(
        &raw mut (*generator).key,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<xdebug_var_export_options>(),
    );
    if tmp_value.is_null() {
        return;
    }
    xdebug_return_trace_stack_common(&raw mut str, fse);
    xdebug_str_addc(&raw mut str, '(' as i32 as ::core::ffi::c_char);
    xdebug_str_add_str(&raw mut str, tmp_value);
    xdebug_str_addl(
        &raw mut str,
        b" => \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_str_free(tmp_value);
    tmp_value = xdebug_get_zval_value_line(
        &raw mut (*generator).value,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<xdebug_var_export_options>(),
    );
    if !tmp_value.is_null() {
        xdebug_str_add_str(&raw mut str, tmp_value);
        xdebug_str_free(tmp_value);
    }
    xdebug_str_addl(
        &raw mut str,
        b")\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_file_printf(
        (*context).trace_file,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        str.d,
    );
    xdebug_file_flush((*context).trace_file);
    xdebug_str_destroy(&raw mut str);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_textual_assignment(
    mut ctxt: *mut ::core::ffi::c_void,
    mut fse: *mut function_stack_entry,
    mut full_varname: *mut ::core::ffi::c_char,
    mut retval: *mut zval,
    mut right_full_varname: *mut ::core::ffi::c_char,
    mut op: *const ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
    mut lineno: ::core::ffi::c_int,
) {
    let mut context: *mut xdebug_trace_textual_context = ctxt
        as *mut xdebug_trace_textual_context;
    let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut tmp_value: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    xdebug_str_addl(
        &raw mut str,
        b"                    \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    j = 0 as ::core::ffi::c_uint;
    while j <= (*fse).level() as ::core::ffi::c_uint {
        xdebug_str_addl(
            &raw mut str,
            b"  \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        j = j.wrapping_add(1);
    }
    xdebug_str_addl(
        &raw mut str,
        b"   => \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_str_add(&raw mut str, full_varname, 0 as ::core::ffi::c_int);
    if *op.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '\0' as i32
    {
        xdebug_str_addc(&raw mut str, ' ' as i32 as ::core::ffi::c_char);
        xdebug_str_add(&raw mut str, op, 0 as ::core::ffi::c_int);
        xdebug_str_addc(&raw mut str, ' ' as i32 as ::core::ffi::c_char);
        if !right_full_varname.is_null() {
            xdebug_str_add(&raw mut str, right_full_varname, 0 as ::core::ffi::c_int);
        } else {
            tmp_value = xdebug_get_zval_value_line(
                retval,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<xdebug_var_export_options>(),
            );
            if !tmp_value.is_null() {
                xdebug_str_add_str(&raw mut str, tmp_value);
                xdebug_str_free(tmp_value);
            } else {
                xdebug_str_addl(
                    &raw mut str,
                    b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
    }
    xdebug_str_add_fmt(
        &raw mut str,
        b" %s:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
        lineno,
    );
    xdebug_file_printf(
        (*context).trace_file,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        str.d,
    );
    xdebug_file_flush((*context).trace_file);
    free(str.d as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub static mut xdebug_trace_handler_textual: xdebug_trace_handler_t = unsafe {
    xdebug_trace_handler_t {
        init: Some(
            xdebug_trace_textual_init
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_char,
                    *mut zend_string,
                    ::core::ffi::c_long,
                ) -> *mut ::core::ffi::c_void,
        ),
        deinit: Some(
            xdebug_trace_textual_deinit
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        write_header: Some(
            xdebug_trace_textual_write_header
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        write_footer: Some(
            xdebug_trace_textual_write_footer
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        get_filename: Some(
            xdebug_trace_textual_get_filename
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                ) -> *mut ::core::ffi::c_char,
        ),
        function_entry: Some(
            xdebug_trace_textual_function_entry
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut function_stack_entry,
                ) -> (),
        ),
        function_exit: None,
        return_value: Some(
            xdebug_trace_textual_function_return_value
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut function_stack_entry,
                    *mut zval,
                ) -> (),
        ),
        generator_return_value: Some(
            xdebug_trace_textual_generator_return_value
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut function_stack_entry,
                    *mut zend_generator,
                ) -> (),
        ),
        assignment: Some(
            xdebug_trace_textual_assignment
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut function_stack_entry,
                    *mut ::core::ffi::c_char,
                    *mut zval,
                    *mut ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};
pub const XDEBUG_SHOW_FNAME_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
