pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type event_base = php_zend_layout::EventBase;
pub type evdns_base = php_zend_layout::EvdnsBase;
extern "C" {
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_objects_store_del(object: *mut zend_object);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn event_base_free(_: *mut event_base);
    fn evdns_base_new(
        event_base: *mut event_base,
        initialize_nameservers: ::core::ffi::c_int,
    ) -> *mut evdns_base;
    fn evdns_base_count_nameservers(base: *mut evdns_base) -> ::core::ffi::c_int;
    fn evdns_base_nameserver_ip_add(
        base: *mut evdns_base,
        ip_as_string: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn evdns_base_set_option(
        base: *mut evdns_base,
        option: *const ::core::ffi::c_char,
        val: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn evdns_base_resolv_conf_parse(
        base: *mut evdns_base,
        flags: ::core::ffi::c_int,
        filename: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn evdns_base_load_hosts(
        base: *mut evdns_base,
        hosts_fname: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn evdns_base_search_clear(base: *mut evdns_base);
    fn evdns_base_search_add(base: *mut evdns_base, domain: *const ::core::ffi::c_char);
    fn evdns_base_search_ndots_set(base: *mut evdns_base, ndots: ::core::ffi::c_int);
    fn php_event_get_exception() -> *mut zend_class_entry;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut php_event_base_ce: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type zend_bool = bool;
pub type _php_event_base_t = php_zend_layout::PhpEventBase<HashTable, event_base, zend_object>;
pub type php_event_base_t = _php_event_base_t;
pub type _php_event_dns_base_t = php_zend_layout::PhpEventDnsBase<HashTable, evdns_base, zend_object>;
pub type php_event_dns_base_t = _php_event_dns_base_t;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_OBJ_FREE_CALLED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        && (ce.is_null()
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int))
    {
        *dest = arg;
    } else if check_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if check_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const DNS_OPTION_SEARCH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DNS_OPTION_NAMESERVERS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DNS_OPTION_MISC: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const DNS_OPTION_HOSTSFILE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const DNS_OPTIONS_ALL: ::core::ffi::c_int = DNS_OPTION_SEARCH
    | DNS_OPTION_NAMESERVERS | DNS_OPTION_MISC | DNS_OPTION_HOSTSFILE
    | 0 as ::core::ffi::c_int;
pub const EVDNS_BASE_INITIALIZE_NAMESERVERS: ::core::ffi::c_int = 1
    as ::core::ffi::c_int;
pub const EVDNS_BASE_DISABLE_WHEN_INACTIVE: ::core::ffi::c_int = 0x8000
    as ::core::ffi::c_int;
pub const EVDNS_BASE_NAMESERVERS_NO_DEFAULT: ::core::ffi::c_int = 0x10000
    as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn php_event_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_base_t {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut php_event_base_t
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_dns_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_dns_base_t {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_dns_base_t
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_release_base(mut base_obj: *mut zend_object) {
    let mut b: *mut php_event_base_t = php_event_base_fetch_object(base_obj);
    (*b).bound_events = (*b).bound_events.wrapping_sub(1);
    if (*b).bound_events == 0 && !(*b).deferred.is_null()
        && php_zend_type_core::flags_any_set(zval_gc_flags((*base_obj).gc.u.type_info), IS_OBJ_FREE_CALLED as uint32_t)
    {
        event_base_free((*b).deferred);
        (*b).deferred = ::core::ptr::null_mut::<event_base>();
    }
    zend_object_release(base_obj);
}
#[inline(always)]
unsafe extern "C" fn php_event_bind_base_obj(
    mut slot: *mut *mut zend_object,
    mut zbase: *mut zval,
) {
    let mut old: *mut zend_object = *slot;
    *slot = (*zbase).value.obj as *mut zend_object;
    zend_gc_addref(&raw mut (**slot).gc);
    let ref mut fresh0 = (*php_event_base_fetch_object(*slot)).bound_events;
    *fresh0 = (*fresh0).wrapping_add(1);
    if !old.is_null() {
        php_event_release_base(old);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut base: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zinitialize: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_71 = 10809827304263610514;
            } else {
                current_block_71 = 5601891728916014340;
            }
        } else {
            current_block_71 = 5601891728916014340;
        }
        match current_block_71 {
            10809827304263610514 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut zbase,
                    php_event_base_ce,
                    0 as ::core::ffi::c_int != 0,
                )
                {
                    if !php_event_base_ce.is_null() {
                        _error = &raw mut (*(*php_event_base_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_71 = 10809827304263610514;
                        } else {
                            current_block_71 = 17747245473264231573;
                        }
                    } else {
                        current_block_71 = 17747245473264231573;
                    }
                    match current_block_71 {
                        10809827304263610514 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut zinitialize,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    base = if !zbase.is_null() {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    dnsb = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null()
    {
        php_event_dns_base_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    if zval_get_type(zinitialize) as ::core::ffi::c_int == IS_FALSE {
        flags = 0 as ::core::ffi::c_int;
    } else if zval_get_type(zinitialize) as ::core::ffi::c_int == IS_TRUE {
        flags = EVDNS_BASE_INITIALIZE_NAMESERVERS;
    } else if zval_get_type(zinitialize) as ::core::ffi::c_int == IS_LONG {
        let mut lflags: ::core::ffi::c_long = (*zinitialize).value.lval
            as ::core::ffi::c_long;
        if lflags > INT_MAX as ::core::ffi::c_long
            || lflags < INT_MIN as ::core::ffi::c_long
        {
            zend_throw_exception_ex(
                php_event_get_exception(),
                0 as zend_long,
                b"The value of initialization flags is out of range\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        flags = lflags as ::core::ffi::c_int;
        if flags
            & !(EVDNS_BASE_DISABLE_WHEN_INACTIVE | EVDNS_BASE_NAMESERVERS_NO_DEFAULT
                | EVDNS_BASE_INITIALIZE_NAMESERVERS) != 0
        {
            zend_throw_exception_ex(
                php_event_get_exception(),
                0 as zend_long,
                b"Invalid initialization flags\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    } else {
        zend_argument_type_error(
            2 as uint32_t,
            b"must be of type int|bool, %s given\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_zval_type_name(zinitialize),
        );
        return;
    }
    if !dnsb.is_null() {
        (*dnsb).dns_base = evdns_base_new((*base).base, flags);
        if !(*dnsb).dns_base.is_null() {
            php_event_bind_base_obj(&raw mut (*dnsb).base_obj, zbase);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_parseResolvConf(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut flags: zend_long = 0;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flags,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if flags
        & !(DNS_OPTION_NAMESERVERS | DNS_OPTION_SEARCH | DNS_OPTION_MISC
            | DNS_OPTIONS_ALL) as zend_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid flags\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    ret = evdns_base_resolv_conf_parse(
        (*dnsb).dns_base,
        flags as ::core::ffi::c_int,
        filename,
    );
    if ret != 0 {
        let mut err: [::core::ffi::c_char; 40] = [0; 40];
        match ret {
            1 => {
                strlcpy(
                    &raw mut err as *mut ::core::ffi::c_char,
                    b"Failed to open file\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                );
            }
            2 => {
                strlcpy(
                    &raw mut err as *mut ::core::ffi::c_char,
                    b"Failed to stat file\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                );
            }
            3 => {
                strlcpy(
                    &raw mut err as *mut ::core::ffi::c_char,
                    b"File too large\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                );
            }
            4 => {
                strlcpy(
                    &raw mut err as *mut ::core::ffi::c_char,
                    b"Out of memory\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                );
            }
            5 => {
                strlcpy(
                    &raw mut err as *mut ::core::ffi::c_char,
                    b"Short read from file\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                );
            }
            6 => {
                strlcpy(
                    &raw mut err as *mut ::core::ffi::c_char,
                    b"No nameservers listed in the file\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                );
            }
            _ => {}
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut err as *mut ::core::ffi::c_char,
        );
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_addNameserverIp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut ip: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ip_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ip,
        &raw mut ip_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    if evdns_base_nameserver_ip_add((*dnsb).dns_base, ip) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_loadHosts(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut hosts: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut hosts_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut hosts,
        &raw mut hosts_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    if evdns_base_load_hosts((*dnsb).dns_base, hosts) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_clearSearch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    evdns_base_search_clear((*dnsb).dns_base);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_addSearch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut domain: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut domain_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut domain,
        &raw mut domain_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    evdns_base_search_add((*dnsb).dns_base, domain);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_setSearchNdots(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut ndots: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ndots,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    evdns_base_search_ndots_set((*dnsb).dns_base, ndots as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_setOption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut option: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut option_len: size_t = 0;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut option,
        &raw mut option_len,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    if evdns_base_set_option((*dnsb).dns_base, option, value) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventDnsBase_countNameservers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dnsb = if !zdns_base.is_null() {
        php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = evdns_base_count_nameservers((*dnsb).dns_base) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
