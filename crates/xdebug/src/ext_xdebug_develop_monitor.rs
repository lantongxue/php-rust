pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn xdebug_llist_alloc(dtor: xdebug_llist_dtor) -> *mut xdebug_llist;
    fn xdebug_llist_insert_next(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_destroy(l: *mut xdebug_llist, user: *mut ::core::ffi::c_void);
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_add_or_update(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_find(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_disable_opcache_optimizer();
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_show_fname(
        t: xdebug_func,
        flags: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_monitored_function_entry {
    pub func_name: *mut ::core::ffi::c_char,
    pub filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
pub type _xdebug_tracing_globals_t = php_zend_layout::XdebugTracingGlobals<xdebug_trace_handler_t>;
pub type xdebug_trace_handler_t = php_zend_layout::XdebugTraceHandler<zend_string, zval, zend_generator, function_stack_entry>;
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
pub type _xdebug_profiler_globals_t = php_zend_layout::XdebugProfilerGlobals<xdebug_hash, xdebug_file>;
pub type xdebug_file = _xdebug_file;
pub type _xdebug_file = php_zend_layout::XdebugFile<C2RustUnnamed_21>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type gzFile = *mut gzFile_s;
pub type gzFile_s = php_zend_layout::GzFile;
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
pub type _xdebug_gc_stats_globals_t = php_zend_layout::XdebugGcStatsGlobals<FILE>;
pub type zend_xdebug_globals = _zend_xdebug_globals;
pub type _zend_xdebug_globals = php_zend_layout::ZendXdebugGlobals<C2RustUnnamed_18, C2RustUnnamed_22>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
pub type _xdebug_tracing_settings_t = php_zend_layout::XdebugTracingSettings;
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
pub type _xdebug_profiler_settings_t = php_zend_layout::XdebugProfilerSettings;
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
pub type _xdebug_gc_stats_settings_t = php_zend_layout::XdebugGcStatsSettings;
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
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
unsafe extern "C" fn init_function_monitor_hash(
    mut internal: *mut xdebug_hash,
    mut functions_to_monitor: *mut HashTable,
) {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = functions_to_monitor;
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
    while _count > 0 as uint32_t {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
        {
            val = _z;
            if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                xdebug_hash_add_or_update(
                    internal,
                    &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*val).value.str_0).len as ::core::ffi::c_uint,
                    0 as ::core::ffi::c_ulong,
                    strdup(
                        &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
                    ) as *const ::core::ffi::c_void,
                );
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
}
unsafe extern "C" fn xdebug_hash_function_monitor_dtor(
    mut function: *mut ::core::ffi::c_char,
) {
    free(function as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn xdebug_monitored_function_init(
    mut func_name: *mut ::core::ffi::c_char,
    mut filename: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
) -> *mut xdebug_monitored_function_entry {
    let mut tmp: *mut xdebug_monitored_function_entry = malloc(
        ::core::mem::size_of::<xdebug_monitored_function_entry>() as size_t,
    ) as *mut xdebug_monitored_function_entry;
    (*tmp).func_name = strdup(func_name);
    (*tmp).filename = zend_string_copy(filename as *mut zend_string) as *mut zend_string;
    (*tmp).lineno = lineno;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_monitored_function_dtor(
    mut dummy: *mut ::core::ffi::c_void,
    mut elem: *mut ::core::ffi::c_void,
) {
    let mut mfe: *mut xdebug_monitored_function_entry = elem
        as *mut xdebug_monitored_function_entry;
    free((*mfe).func_name as *mut ::core::ffi::c_void);
    zend_string_release((*mfe).filename as *mut zend_string);
    free(mfe as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_function_monitor_record(
    mut func_name: *mut ::core::ffi::c_char,
    mut filename: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
) {
    let mut record: *mut xdebug_monitored_function_entry = ::core::ptr::null_mut::<
        xdebug_monitored_function_entry,
    >();
    record = xdebug_monitored_function_init(func_name, filename, lineno);
    xdebug_llist_insert_next(
        xdebug_globals.globals.develop.monitored_functions_found,
        (*xdebug_globals.globals.develop.monitored_functions_found).tail,
        record as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_monitor_handler(mut fse: *mut function_stack_entry) {
    let mut func_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut func_name_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dummy: *mut ::core::ffi::c_void = NULL;
    if !xdebug_globals.globals.develop.do_monitor_functions {
        return;
    }
    func_name = xdebug_show_fname((*fse).function, XDEBUG_SHOW_FNAME_DEFAULT);
    func_name_len = strlen(func_name) as ::core::ffi::c_int;
    if xdebug_hash_extended_find(
        xdebug_globals.globals.develop.functions_to_monitor,
        func_name,
        func_name_len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut dummy as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    ) != 0
    {
        xdebug_function_monitor_record(func_name, (*fse).filename, (*fse).lineno);
    }
    free(func_name as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_function_monitor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut functions_to_monitor: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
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
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"H\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut functions_to_monitor,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if xdebug_globals.globals.develop.do_monitor_functions as ::core::ffi::c_int
        == 1 as ::core::ffi::c_int
    {
        zend_error(
            E_NOTICE,
            b"Function monitoring was already started\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if !xdebug_globals.globals.develop.functions_to_monitor.is_null() {
        xdebug_hash_destroy(xdebug_globals.globals.develop.functions_to_monitor);
    }
    xdebug_globals.globals.develop.functions_to_monitor = xdebug_hash_alloc(
        zend_hash_num_elements(functions_to_monitor).wrapping_add(1 as uint32_t)
            as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_char) -> ()>,
            xdebug_hash_dtor_t,
        >(
            Some(
                xdebug_hash_function_monitor_dtor
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> (),
            ),
        ),
    );
    init_function_monitor_hash(
        xdebug_globals.globals.develop.functions_to_monitor,
        functions_to_monitor,
    );
    xdebug_disable_opcache_optimizer();
    xdebug_globals.globals.develop.do_monitor_functions = true;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_function_monitor(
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
        return;
    }
    if xdebug_globals.globals.develop.do_monitor_functions as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        zend_error(
            E_NOTICE,
            b"Function monitoring was not started\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    xdebug_globals.globals.develop.do_monitor_functions = false;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_monitored_functions(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut clear: zend_bool = false;
    let mut mfe: *mut xdebug_monitored_function_entry = ::core::ptr::null_mut::<
        xdebug_monitored_function_entry,
    >();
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
    let mut __arr_0: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    le = (*xdebug_globals.globals.develop.monitored_functions_found).head;
    while !le.is_null() {
        let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
        mfe = (*le).ptr as *mut xdebug_monitored_function_entry;
        entry = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
            as *mut zval;
        let mut __arr_1: *mut zend_array = if false {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = entry;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_string_ex(
            entry,
            b"function\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            (*mfe).func_name,
        );
        add_assoc_string_ex(
            entry,
            b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut (*(*mfe).filename).val as *mut ::core::ffi::c_char,
        );
        add_assoc_long(
            entry,
            b"lineno\0" as *const u8 as *const ::core::ffi::c_char,
            (*mfe).lineno as zend_long,
        );
        add_next_index_zval(return_value, entry);
        _efree(entry as *mut ::core::ffi::c_void);
        le = (*le).next as *mut xdebug_llist_element;
    }
    if clear {
        xdebug_llist_destroy(
            xdebug_globals.globals.develop.monitored_functions_found,
            NULL,
        );
        xdebug_globals.globals.develop.monitored_functions_found = xdebug_llist_alloc(
            Some(
                xdebug_monitored_function_dtor
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
        );
    }
}
pub const XDEBUG_SHOW_FNAME_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
