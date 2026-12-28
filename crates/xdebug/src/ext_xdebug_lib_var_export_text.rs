pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_rsrc_list_get_rsrc_type(
        res: *mut zend_resource,
    ) -> *const ::core::ffi::c_char;
    static mut core_globals: _php_core_globals;
    fn php_addcslashes(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn php_str_to_str(
        haystack: *const ::core::ffi::c_char,
        length: size_t,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    ) -> *mut zend_string;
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
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_zend_hash_is_recursive(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_begin(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_end(ht: *mut HashTable) -> zend_bool;
    fn xdebug_format_filename(
        formatted_name: *mut *mut ::core::ffi::c_char,
        default_format: *const ::core::ffi::c_char,
        filename: *mut zend_string,
    ) -> ::core::ffi::c_int;
    fn xdebug_var_export_options_from_ini() -> *mut xdebug_var_export_options;
    fn xdebug_get_property_type(object: *mut zval, val: *mut zval) -> *mut xdebug_str;
    fn xdebug_get_property_info(
        mangled_property: *mut ::core::ffi::c_char,
        mangled_len: ::core::ffi::c_int,
        modifier: *mut *const ::core::ffi::c_char,
        class_name: *mut *mut ::core::ffi::c_char,
    ) -> *mut xdebug_str;
    fn xdebug_objdebug_pp(
        zval_pp: *mut *mut zval,
        flags: ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn xdebug_add_variable_attributes(
        str: *mut xdebug_str,
        struc: *mut zval,
        fancy: zend_bool,
    );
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
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type _php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub type arg_separators = _arg_separators;
pub type _arg_separators = php_zend_layout::ArgSeparators<zend_string>;
pub type zend_bool = bool;
pub type xdebug_str = php_zend_layout::XdebugStr;
pub type xdebug_var_runtime_page = php_zend_layout::XdebugVarRuntimePage;
pub type xdebug_var_export_options = php_zend_layout::XdebugVarExportOptions<xdebug_var_runtime_page>;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if false {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if false { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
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
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_name(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_value(
    mut zobj: *mut zend_object,
) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
}
pub const XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO: ::core::ffi::c_int = 0x1
    as ::core::ffi::c_int;
pub const XDEBUG_VAR_ATTR_TEXT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn xdebug_array_element_export_text_ansi(
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut mode: ::core::ffi::c_int,
    mut str: *mut xdebug_str,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut zv: *mut *mut zval = &raw mut zv_nptr;
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        >= (*(*options).runtime.offset(level as isize)).start_element_nr
        && (*(*options).runtime.offset(level as isize)).current_element_nr
            < (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_add_fmt(
            str,
            b"%*s\0" as *const u8 as *const ::core::ffi::c_char,
            level * 2 as ::core::ffi::c_int,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(hash_key.is_null()) {
            xdebug_str_add_fmt(
                str,
                b"[%lld] %s=>%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                index_key,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        } else {
            let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut tmp2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            tmp = php_str_to_str(
                &raw mut (*hash_key).val as *mut ::core::ffi::c_char,
                (*hash_key).len,
                b"'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                1 as size_t,
                b"\\'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                2 as size_t,
            );
            tmp2 = php_str_to_str(
                &raw mut (*tmp).val as *mut ::core::ffi::c_char,
                (*tmp).len,
                b"\0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                1 as size_t,
                b"\\0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                2 as size_t,
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                zend_string_release(tmp as *mut zend_string);
            }
            xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
            if php_zend_type_core::ptr_is_present(tmp2.is_null()) {
                xdebug_str_add_zstr(str, tmp2);
                zend_string_release(tmp2 as *mut zend_string);
            }
            xdebug_str_addl(
                str,
                b"' =>\n\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_var_export_text_ansi(
            zv,
            str,
            mode,
            level + 1 as ::core::ffi::c_int,
            debug_zval,
            options,
        );
    }
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        == (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_add_fmt(
            str,
            b"\n%*s(more elements)...\n\0" as *const u8 as *const ::core::ffi::c_char,
            level * 2 as ::core::ffi::c_int,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let ref mut fresh1 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh1 += 1;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_object_element_export_text_ansi(
    mut object: *mut zval,
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut mode: ::core::ffi::c_int,
    mut str: *mut xdebug_str,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut zv: *mut *mut zval = &raw mut zv_nptr;
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        >= (*(*options).runtime.offset(level as isize)).start_element_nr
        && (*(*options).runtime.offset(level as isize)).current_element_nr
            < (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_add_fmt(
            str,
            b"%*s\0" as *const u8 as *const ::core::ffi::c_char,
            level * 2 as ::core::ffi::c_int,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
            let mut class_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut property_name: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            let mut modifier: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut property_type: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            property_type = xdebug_get_property_type(object, zv_nptr);
            property_name = xdebug_get_property_info(
                &raw mut (*hash_key).val as *mut ::core::ffi::c_char,
                (*hash_key).len.wrapping_add(1 as size_t) as ::core::ffi::c_int,
                &raw mut modifier,
                &raw mut class_name,
            );
            xdebug_str_add_fmt(
                str,
                b"%s%s%s%s%s%s%s $\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                modifier,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(property_type.is_null()) {
                    b" \0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(property_type.is_null()) {
                    (*property_type).d as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_str_add_str(str, property_name);
            xdebug_str_add_fmt(
                str,
                b" %s=>%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            if php_zend_type_core::ptr_is_present(property_type.is_null()) {
                xdebug_str_free(property_type);
            }
            xdebug_str_free(property_name);
            free(class_name as *mut ::core::ffi::c_void);
        } else {
            xdebug_str_add_fmt(
                str,
                b"%s%spublic%s%s ${%lld} %s=>%s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                index_key,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        xdebug_var_export_text_ansi(
            zv,
            str,
            mode,
            level + 1 as ::core::ffi::c_int,
            debug_zval,
            options,
        );
    }
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        == (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_add_fmt(
            str,
            b"\n%*s(more elements)...\n\0" as *const u8 as *const ::core::ffi::c_char,
            level * 2 as ::core::ffi::c_int,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let ref mut fresh0 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh0 += 1;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_var_export_text_ansi(
    mut struc: *mut *mut zval,
    mut str: *mut xdebug_str,
    mut mode: ::core::ffi::c_int,
    mut level: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmp_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_len: ::core::ffi::c_int = 0;
    let mut num: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmpz: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_type: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(struc.is_null()) || php_zend_type_core::ptr_is_absent((*struc).is_null()) {
        return;
    }
    xdebug_str_add_fmt(
        str,
        b"%*s\0" as *const u8 as *const ::core::ffi::c_char,
        level * 2 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(debug_zval) {
        xdebug_add_variable_attributes(str, *struc, php_zend_type_core::value_is_nonzero(XDEBUG_VAR_ATTR_TEXT));
    }
    if z_type == IS_INDIRECT {
        tmpz = (**struc).value.zv as *mut zval;
        struc = &raw mut tmpz;
        z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    }
    if z_type == IS_REFERENCE {
        tmpz = &raw mut (*(**struc).value.ref_0).val as *mut zval;
        struc = &raw mut tmpz;
        z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    }
    match z_type {
        IS_TRUE => {
            xdebug_str_add_fmt(
                str,
                b"%sbool%s(%s%s%s)\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[35m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                b"true\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_FALSE => {
            xdebug_str_add_fmt(
                str,
                b"%sbool%s(%s%s%s)\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[35m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                b"false\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_NULL => {
            xdebug_str_add_fmt(
                str,
                b"%s%sNULL%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[34m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_LONG => {
            xdebug_str_add_fmt(
                str,
                b"%sint%s(%s%lld%s)\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                (**struc).value.lval,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_DOUBLE => {
            xdebug_str_add_fmt(
                str,
                b"%sdouble%s(%s%.*H%s)\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[33m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                core_globals.serialize_precision as ::core::ffi::c_int,
                (**struc).value.dval,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_STRING => {
            let mut pattern: *const ::core::ffi::c_char = if mode
                == 1 as ::core::ffi::c_int
            {
                b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0\0" as *const u8 as *const ::core::ffi::c_char
            };
            let mut pattern_len: size_t = (if mode == 1 as ::core::ffi::c_int {
                7 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as size_t;
            let mut i_string: *mut zend_string = zend_string_init(
                &raw mut (*(**struc).value.str_0).val as *mut ::core::ffi::c_char,
                (*(**struc).value.str_0).len,
                false,
            ) as *mut zend_string;
            let mut tmp_zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            tmp_zstr = php_addcslashes(
                i_string,
                pattern as *mut ::core::ffi::c_char,
                pattern_len,
            );
            tmp_str = _estrndup(
                &raw mut (*tmp_zstr).val as *mut ::core::ffi::c_char,
                (*tmp_zstr).len,
            );
            tmp_len = (*tmp_zstr).len as ::core::ffi::c_int;
            zend_string_release(tmp_zstr as *mut zend_string);
            zend_string_release(i_string as *mut zend_string);
            if php_zend_type_core::value_is_nonzero((*options).no_decoration) {
                xdebug_str_addl(str, tmp_str, tmp_len, 0 as ::core::ffi::c_int);
            } else if (*(**struc).value.str_0).len <= (*options).max_data as size_t {
                xdebug_str_add_fmt(
                    str,
                    b"%sstring%s(%s%ld%s) \"%s%s%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*(**struc).value.str_0).len,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[31m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    tmp_str,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            } else {
                xdebug_str_add_fmt(
                    str,
                    b"%sstring%s(%s%ld%s) \"%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*(**struc).value.str_0).len,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[31m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                xdebug_str_addl(
                    str,
                    tmp_str,
                    (*options).max_data,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_add_fmt(
                    str,
                    b"%s\"...\0" as *const u8 as *const ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            _efree(tmp_str as *mut ::core::ffi::c_void);
        }
        IS_ARRAY => {
            myht = (**struc).value.arr as *mut HashTable;
            if !xdebug_zend_hash_is_recursive(myht) {
                xdebug_str_add_fmt(
                    str,
                    b"%sarray%s(%s%d%s) {\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*myht).nNumOfElements,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                if level <= (*options).max_depth {
                    (*(*options).runtime.offset(level as isize)).current_element_nr = 0
                        as ::core::ffi::c_int;
                    (*(*options).runtime.offset(level as isize)).start_element_nr = 0
                        as ::core::ffi::c_int;
                    (*(*options).runtime.offset(level as isize)).end_element_nr = (*options)
                        .max_children;
                    xdebug_zend_hash_apply_protection_begin(myht);
                    let mut __ht: *const HashTable = myht;
                    let mut __h: zend_ulong = 0;
                    let mut __key: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    let mut _idx: uint32_t = 0 as uint32_t;
                    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                        as *mut ::core::ffi::c_char)
                        .offset((_idx as size_t).wrapping_mul(_size) as isize)
                        as *mut zval;
                    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
                    while php_zend_type_core::value_is_positive(_count) {
                        let mut _z: *mut zval = __z;
                        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t)
                        {
                            __z = __z.offset(1);
                            __h = _idx as zend_ulong;
                            _idx = _idx.wrapping_add(1);
                        } else {
                            let mut _p: *mut Bucket = __z as *mut Bucket;
                            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize))
                                .val as *mut zval;
                            __h = (*_p).h;
                            __key = (*_p).key as *mut zend_string;
                            if true
                                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z = (*_z).value.zv as *mut zval;
                            }
                        }
                        if !((zval_get_type(_z) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            num = __h;
                            key = __key;
                            val = _z;
                            xdebug_array_element_export_text_ansi(
                                val,
                                num,
                                key,
                                level,
                                mode,
                                str,
                                debug_zval,
                                options,
                            );
                        }
                        _count = _count.wrapping_sub(1);
                    }
                    xdebug_zend_hash_apply_protection_end(myht);
                } else if php_zend_type_core::value_is_positive((*myht).nNumOfElements) {
                    xdebug_str_add_fmt(
                        str,
                        b"%*s...\n\0" as *const u8 as *const ::core::ffi::c_char,
                        level * 2 as ::core::ffi::c_int,
                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                xdebug_str_add_fmt(
                    str,
                    b"%*s}\0" as *const u8 as *const ::core::ffi::c_char,
                    level * 2 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                xdebug_str_add_fmt(
                    str,
                    b"&%sarray%s\0" as *const u8 as *const ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
        }
        IS_OBJECT => {
            let mut ce: *mut zend_class_entry = (*(**struc).value.obj).ce
                as *mut zend_class_entry;
            if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                let mut case_name_zval: *mut zval = zend_enum_fetch_case_name(
                    (**struc).value.obj as *mut zend_object,
                );
                xdebug_str_add_fmt(
                    str,
                    b"%senum%s %s%s%s::%s%s%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[31m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[31m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(*case_name_zval).value.str_0).val
                        as *mut ::core::ffi::c_char,
                    if mode == 1 as ::core::ffi::c_int {
                        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                if (*ce).enum_backing_type != IS_UNDEF as uint32_t {
                    let mut value: *mut zval = zend_enum_fetch_case_value(
                        (**struc).value.obj as *mut zend_object,
                    );
                    if (*ce).enum_backing_type == IS_LONG as uint32_t {
                        xdebug_str_add_fmt(
                            str,
                            b" : %s%s%s(%s%d%s)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            b"int\0" as *const u8 as *const ::core::ffi::c_char,
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            (*value).value.lval,
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                    if (*ce).enum_backing_type == IS_STRING as uint32_t {
                        xdebug_str_add_fmt(
                            str,
                            b" : %s%s%s(%s\"%s\"%s)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            b"string\0" as *const u8 as *const ::core::ffi::c_char,
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[31m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            &raw mut (*(*value).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            if mode == 1 as ::core::ffi::c_int {
                                b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                }
                xdebug_str_addc(str, ';' as i32 as ::core::ffi::c_char);
            } else {
                myht = xdebug_objdebug_pp(struc, XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO);
                if php_zend_type_core::ptr_is_absent(myht.is_null()) || !xdebug_zend_hash_is_recursive(myht) {
                    xdebug_str_add_fmt(
                        str,
                        b"%sclass%s %s%s%s#%d (%s%d%s) {\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        if mode == 1 as ::core::ffi::c_int {
                            b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if mode == 1 as ::core::ffi::c_int {
                            b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if mode == 1 as ::core::ffi::c_int {
                            b"\x1B[31m\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        &raw mut (*(*(*(**struc).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        if mode == 1 as ::core::ffi::c_int {
                            b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        (*(**struc).value.obj).handle,
                        if mode == 1 as ::core::ffi::c_int {
                            b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(myht.is_null()) {
                            (*myht).nNumOfElements
                        } else {
                            0 as uint32_t
                        },
                        if mode == 1 as ::core::ffi::c_int {
                            b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                    if php_zend_type_core::ptr_is_present(myht.is_null()) && level <= (*options).max_depth {
                        (*(*options).runtime.offset(level as isize))
                            .current_element_nr = 0 as ::core::ffi::c_int;
                        (*(*options).runtime.offset(level as isize)).start_element_nr = 0
                            as ::core::ffi::c_int;
                        (*(*options).runtime.offset(level as isize)).end_element_nr = (*options)
                            .max_children;
                        xdebug_zend_hash_apply_protection_begin(myht);
                        let mut __ht_0: *const HashTable = myht;
                        let mut __h_0: zend_ulong = 0;
                        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<
                            zend_string,
                        >();
                        let mut _idx_0: uint32_t = 0 as uint32_t;
                        let mut _size_0: size_t = (::core::mem::size_of::<zval>()
                            as size_t)
                            .wrapping_add(
                                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                    as size_t)
                                    .wrapping_mul(
                                        (::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                                    ),
                            );
                        let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                            as *mut ::core::ffi::c_char)
                            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
                            as *mut zval;
                        let mut _count_0: uint32_t = (*__ht_0)
                            .nNumUsed
                            .wrapping_sub(_idx_0);
                        while php_zend_type_core::value_is_positive(_count_0) {
                            let mut _z_0: *mut zval = __z_0;
                            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t)
                            {
                                __z_0 = __z_0.offset(1);
                                __h_0 = _idx_0 as zend_ulong;
                                _idx_0 = _idx_0.wrapping_add(1);
                            } else {
                                let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
                                __z_0 = &raw mut (*_p_0
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .val as *mut zval;
                                __h_0 = (*_p_0).h;
                                __key_0 = (*_p_0).key as *mut zend_string;
                                if false
                                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                                {
                                    _z_0 = (*_z_0).value.zv as *mut zval;
                                }
                            }
                            if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                num = __h_0;
                                key = __key_0;
                                val = _z_0;
                                xdebug_object_element_export_text_ansi(
                                    *struc,
                                    val,
                                    num,
                                    key,
                                    level,
                                    mode,
                                    str,
                                    debug_zval,
                                    options,
                                );
                            }
                            _count_0 = _count_0.wrapping_sub(1);
                        }
                        xdebug_zend_hash_apply_protection_end(myht);
                    } else if php_zend_type_core::ptr_is_present(myht.is_null()) && php_zend_type_core::value_is_positive((*myht).nNumOfElements) {
                        xdebug_str_add_fmt(
                            str,
                            b"%*s...\n\0" as *const u8 as *const ::core::ffi::c_char,
                            level * 2 as ::core::ffi::c_int,
                            b"\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    xdebug_str_add_fmt(
                        str,
                        b"%*s}\0" as *const u8 as *const ::core::ffi::c_char,
                        level * 2 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    xdebug_str_add_fmt(
                        str,
                        b"%*s...\n\0" as *const u8 as *const ::core::ffi::c_char,
                        level * 2 as ::core::ffi::c_int,
                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    zend_array_release(myht as *mut zend_array);
                }
            }
        }
        IS_RESOURCE => {
            let mut type_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            type_name = zend_rsrc_list_get_rsrc_type((**struc).value.res)
                as *mut ::core::ffi::c_char;
            xdebug_str_add_fmt(
                str,
                b"%sresource%s(%s%ld%s) of type (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[36m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                (*(**struc).value.res).handle,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                    type_name as *const ::core::ffi::c_char
                } else {
                    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_UNDEF => {
            xdebug_str_add_fmt(
                str,
                b"%s*uninitialized*%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[34m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        _ => {
            xdebug_str_add_fmt(
                str,
                b"%sNFC%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[34m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
    }
    xdebug_str_addc(str, '\n' as i32 as ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_value_text_ansi(
    mut val: *mut zval,
    mut mode: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_str {
    let mut str: *mut xdebug_str = xdebug_str_new();
    let mut default_options: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(options.is_null()) {
        options = xdebug_var_export_options_from_ini();
        default_options = 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero((*options).show_location) && php_zend_type_core::value_is_zero(debug_zval) {
        let mut formatted_filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        xdebug_format_filename(
            &raw mut formatted_filename,
            b"%f\0" as *const u8 as *const ::core::ffi::c_char,
            zend_get_executed_filename_ex(),
        );
        xdebug_str_add_fmt(
            str,
            b"%s%s%s:%s%d%s:\n\0" as *const u8 as *const ::core::ffi::c_char,
            if mode == 1 as ::core::ffi::c_int {
                b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            formatted_filename,
            if mode == 1 as ::core::ffi::c_int {
                b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            if mode == 1 as ::core::ffi::c_int {
                b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            zend_get_executed_lineno(),
            if mode == 1 as ::core::ffi::c_int {
                b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        free(formatted_filename as *mut ::core::ffi::c_void);
    }
    xdebug_var_export_text_ansi(
        &raw mut val,
        str,
        mode,
        1 as ::core::ffi::c_int,
        debug_zval,
        options,
    );
    if php_zend_type_core::value_is_nonzero(default_options) {
        free((*options).runtime as *mut ::core::ffi::c_void);
        free(options as *mut ::core::ffi::c_void);
    }
    return str;
}
unsafe extern "C" fn xdebug_var_synopsis_text_ansi(
    mut struc: *mut *mut zval,
    mut str: *mut xdebug_str,
    mut mode: ::core::ffi::c_int,
    mut level: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmpz: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_type: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(struc.is_null()) || php_zend_type_core::ptr_is_absent((*struc).is_null()) {
        return;
    }
    z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(debug_zval) {
        xdebug_add_variable_attributes(str, *struc, php_zend_type_core::value_is_nonzero(XDEBUG_VAR_ATTR_TEXT));
    }
    if z_type == IS_REFERENCE {
        tmpz = &raw mut (*(**struc).value.ref_0).val as *mut zval;
        struc = &raw mut tmpz;
        z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    }
    match z_type {
        IS_TRUE => {
            xdebug_str_add_fmt(
                str,
                b"%strue%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_FALSE => {
            xdebug_str_add_fmt(
                str,
                b"%sfalse%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_NULL => {
            xdebug_str_add_fmt(
                str,
                b"%snull%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_LONG => {
            xdebug_str_add_fmt(
                str,
                b"%sint%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_DOUBLE => {
            xdebug_str_add_fmt(
                str,
                b"%sdouble%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_STRING => {
            xdebug_str_add_fmt(
                str,
                b"%sstring%s(%s%d%s)\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                (*(**struc).value.str_0).len,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_ARRAY => {
            myht = (**struc).value.arr as *mut HashTable;
            xdebug_str_add_fmt(
                str,
                b"array(%s%d%s)\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                (*myht).nNumOfElements,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_OBJECT => {
            xdebug_str_add_fmt(
                str,
                b"class %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*(**struc).value.obj).ce).name).val
                    as *mut ::core::ffi::c_char,
            );
        }
        IS_RESOURCE => {
            let mut type_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            type_name = zend_rsrc_list_get_rsrc_type((**struc).value.res)
                as *mut ::core::ffi::c_char;
            xdebug_str_add_fmt(
                str,
                b"resource(%s%ld%s) of type (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[32m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                (*(**struc).value.res).handle,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                    type_name as *const ::core::ffi::c_char
                } else {
                    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_UNDEF => {
            xdebug_str_add_fmt(
                str,
                b"%s*uninitialized*%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[34m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        _ => {
            xdebug_str_add_fmt(
                str,
                b"%sNFC%s\0" as *const u8 as *const ::core::ffi::c_char,
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[34m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if mode == 1 as ::core::ffi::c_int {
                    b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_synopsis_text_ansi(
    mut val: *mut zval,
    mut mode: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_str {
    let mut str: *mut xdebug_str = xdebug_str_new();
    let mut default_options: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(options.is_null()) {
        options = xdebug_var_export_options_from_ini();
        default_options = 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero((*options).show_location) && php_zend_type_core::value_is_zero(debug_zval) {
        xdebug_str_add_fmt(
            str,
            b"%s%s: %d%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            if mode == 1 as ::core::ffi::c_int {
                b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            zend_get_executed_filename(),
            zend_get_executed_lineno(),
            if mode == 1 as ::core::ffi::c_int {
                b"\x1B[22m\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    xdebug_var_synopsis_text_ansi(
        &raw mut val,
        str,
        mode,
        1 as ::core::ffi::c_int,
        debug_zval,
        options,
    );
    if php_zend_type_core::value_is_nonzero(default_options) {
        free((*options).runtime as *mut ::core::ffi::c_void);
        free(options as *mut ::core::ffi::c_void);
    }
    return str;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
