pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_rsrc_list_get_rsrc_type(
        res: *mut zend_resource,
    ) -> *const ::core::ffi::c_char;
    static mut core_globals: _php_core_globals;
    fn php_addcslashes_str(
        str: *const ::core::ffi::c_char,
        len: size_t,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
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
    fn xdebug_str_chop(xs: *mut xdebug_str, c: size_t);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_zend_hash_is_recursive(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_begin(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_end(ht: *mut HashTable) -> zend_bool;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t) != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_initialized(mut obj: *const zend_object) -> bool {
    return php_zend_type_core::flags_are_clear((*obj).extra_flags, IS_OBJ_LAZY_UNINITIALIZED as uint32_t);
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
pub const XDEBUG_INT_FMT: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"%lld\0")
};
pub const XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO: ::core::ffi::c_int = 0x1
    as ::core::ffi::c_int;
pub const XDEBUG_VAR_ATTR_TEXT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn xdebug_array_element_export(
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut level: ::core::ffi::c_int,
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
        if php_zend_type_core::ptr_is_absent(hash_key.is_null()) {
            xdebug_str_add_fmt(
                str,
                b"%lld => \0" as *const u8 as *const ::core::ffi::c_char,
                index_key,
            );
        } else {
            let mut tmp_zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            tmp_zstr = php_addcslashes(
                hash_key,
                b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                7 as size_t,
            );
            xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
            xdebug_str_add_zstr(str, tmp_zstr);
            xdebug_str_addl(
                str,
                b"' => \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            zend_string_release(tmp_zstr as *mut zend_string);
        }
        xdebug_var_export_line(
            zv,
            str,
            level + 2 as ::core::ffi::c_int,
            debug_zval,
            options,
        );
        xdebug_str_addl(
            str,
            b", \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        == (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_addl(
            str,
            b"..., \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    let ref mut fresh1 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh1 += 1;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_object_element_export(
    mut object: *mut zval,
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut str: *mut xdebug_str,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
    mut class_name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut zv: *mut *mut zval = &raw mut zv_nptr;
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        >= (*(*options).runtime.offset(level as isize)).start_element_nr
        && (*(*options).runtime.offset(level as isize)).current_element_nr
            < (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
            let mut property_name: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            let mut property_type: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            let mut prop_class_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut modifier: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            property_type = xdebug_get_property_type(object, zv_nptr);
            property_name = xdebug_get_property_info(
                &raw mut (*hash_key).val as *mut ::core::ffi::c_char,
                (*hash_key).len.wrapping_add(1 as size_t) as ::core::ffi::c_int,
                &raw mut modifier,
                &raw mut prop_class_name,
            );
            xdebug_str_add(str, modifier, 0 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_present(property_type.is_null()) {
                xdebug_str_addc(str, ' ' as i32 as ::core::ffi::c_char);
                xdebug_str_add_str(str, property_type);
            }
            xdebug_str_addl(
                str,
                b" $\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            if strcmp(modifier, b"private\0" as *const u8 as *const ::core::ffi::c_char)
                != 0 as ::core::ffi::c_int
                || strcmp(class_name, prop_class_name) == 0 as ::core::ffi::c_int
            {
                xdebug_str_add_str(str, property_name);
                xdebug_str_addl(
                    str,
                    b" = \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else {
                xdebug_str_addc(str, '{' as i32 as ::core::ffi::c_char);
                xdebug_str_add(str, prop_class_name, 0 as ::core::ffi::c_int);
                xdebug_str_addc(str, '}' as i32 as ::core::ffi::c_char);
                xdebug_str_add_str(str, property_name);
                xdebug_str_addl(
                    str,
                    b" = \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            if php_zend_type_core::ptr_is_present(property_type.is_null()) {
                xdebug_str_free(property_type);
            }
            xdebug_str_free(property_name);
            free(prop_class_name as *mut ::core::ffi::c_void);
        } else {
            xdebug_str_add_fmt(
                str,
                b"public $%d = \0" as *const u8 as *const ::core::ffi::c_char,
                index_key,
            );
        }
        xdebug_var_export_line(
            zv,
            str,
            level + 2 as ::core::ffi::c_int,
            debug_zval,
            options,
        );
        xdebug_str_addl(
            str,
            b"; \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        == (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_addl(
            str,
            b"...; \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    let ref mut fresh0 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh0 += 1;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_var_export_line(
    mut struc: *mut *mut zval,
    mut str: *mut xdebug_str,
    mut level: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut num: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmpz: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_type: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(struc.is_null()) || php_zend_type_core::ptr_is_absent((*struc).is_null()) {
        return;
    }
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
            xdebug_str_addl(
                str,
                b"TRUE\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_FALSE => {
            xdebug_str_addl(
                str,
                b"FALSE\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_NULL => {
            xdebug_str_addl(
                str,
                b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_LONG => {
            xdebug_str_add_fmt(str, XDEBUG_INT_FMT.as_ptr(), (**struc).value.lval);
        }
        IS_DOUBLE => {
            xdebug_str_add_fmt(
                str,
                b"%.*H\0" as *const u8 as *const ::core::ffi::c_char,
                core_globals.serialize_precision as ::core::ffi::c_int,
                (**struc).value.dval,
            );
        }
        IS_STRING => {
            if php_zend_type_core::value_is_nonzero((*options).no_decoration) {
                xdebug_str_add_zstr(str, (**struc).value.str_0);
            } else if (*(**struc).value.str_0).len <= (*options).max_data as size_t {
                let mut tmp_zstr: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                tmp_zstr = php_addcslashes(
                    (**struc).value.str_0 as *mut zend_string,
                    b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    7 as size_t,
                );
                xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                xdebug_str_add_zstr(str, tmp_zstr);
                xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                zend_string_release(tmp_zstr as *mut zend_string);
            } else {
                let mut tmp_zstr_0: *mut zend_string = php_addcslashes_str(
                    &raw mut (*(**struc).value.str_0).val as *mut ::core::ffi::c_char,
                    (*options).max_data as size_t,
                    b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    7 as size_t,
                );
                xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                xdebug_str_add_zstr(str, tmp_zstr_0);
                xdebug_str_addl(
                    str,
                    b"'...\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                zend_string_release(tmp_zstr_0 as *mut zend_string);
            }
        }
        IS_ARRAY => {
            myht = (**struc).value.arr as *mut HashTable;
            if !xdebug_zend_hash_is_recursive(myht) {
                if php_zend_type_core::value_is_nonzero(debug_zval) {
                    xdebug_str_addl(
                        str,
                        b"array (\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    xdebug_str_addc(str, '[' as i32 as ::core::ffi::c_char);
                }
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
                            xdebug_array_element_export(
                                val,
                                num,
                                key,
                                level,
                                str,
                                debug_zval,
                                options,
                            );
                        }
                        _count = _count.wrapping_sub(1);
                    }
                    xdebug_zend_hash_apply_protection_end(myht);
                    if php_zend_type_core::value_is_positive((*myht).nNumOfElements) {
                        xdebug_str_chop(str, 2 as size_t);
                    }
                } else {
                    xdebug_str_addl(
                        str,
                        b"...\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
                xdebug_str_addc(
                    str,
                    (if php_zend_type_core::value_is_nonzero(debug_zval) { ')' as i32 } else { ']' as i32 })
                        as ::core::ffi::c_char,
                );
            } else {
                xdebug_str_addl(
                    str,
                    b"...\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
        IS_OBJECT => {
            let mut ce: *mut zend_class_entry = (*(**struc).value.obj).ce
                as *mut zend_class_entry;
            if (*ce).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_CLASS
                && php_zend_type_core::value_is_nonzero(zend_object_is_lazy((**struc).value.obj) as ::core::ffi::c_int)
                && !zend_lazy_object_initialized((**struc).value.obj)
            {
                xdebug_str_addl(
                    str,
                    b"class \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_add(
                    str,
                    &raw mut (*(*(*(**struc).value.obj).ce).name).val
                        as *mut ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_addl(
                    str,
                    b" { *uninitialized ghost* }\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                let mut case_name_zval: *mut zval = zend_enum_fetch_case_name(
                    (**struc).value.obj as *mut zend_object,
                );
                xdebug_str_add_fmt(
                    str,
                    b"enum %s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*case_name_zval).value.str_0).val
                        as *mut ::core::ffi::c_char,
                );
                if (*ce).enum_backing_type != IS_UNDEF as uint32_t {
                    let mut value: *mut zval = zend_enum_fetch_case_value(
                        (**struc).value.obj as *mut zend_object,
                    );
                    if (*ce).enum_backing_type == IS_LONG as uint32_t {
                        xdebug_str_add_fmt(
                            str,
                            b"(%lld)\0" as *const u8 as *const ::core::ffi::c_char,
                            (*value).value.lval,
                        );
                    }
                    if (*ce).enum_backing_type == IS_STRING as uint32_t {
                        let mut tmp_zstr_1: *mut zend_string = php_addcslashes(
                            (*value).value.str_0 as *mut zend_string,
                            b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            7 as size_t,
                        );
                        xdebug_str_addl(
                            str,
                            b"('\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        xdebug_str_add_zstr(str, tmp_zstr_1);
                        xdebug_str_addl(
                            str,
                            b"')\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        zend_string_release(tmp_zstr_1 as *mut zend_string);
                    }
                }
            } else {
                myht = xdebug_objdebug_pp(struc, XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO);
                if php_zend_type_core::ptr_is_absent(myht.is_null()) || !xdebug_zend_hash_is_recursive(myht) {
                    xdebug_str_addl(
                        str,
                        b"class \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_add(
                        str,
                        &raw mut (*(*(*(**struc).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_addl(
                        str,
                        b" { \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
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
                                xdebug_object_element_export(
                                    *struc,
                                    val,
                                    num,
                                    key,
                                    level,
                                    str,
                                    debug_zval,
                                    options,
                                    &raw mut (*(*(*(**struc).value.obj).ce).name).val
                                        as *mut ::core::ffi::c_char,
                                );
                            }
                            _count_0 = _count_0.wrapping_sub(1);
                        }
                        xdebug_zend_hash_apply_protection_end(myht);
                    } else {
                        xdebug_str_addl(
                            str,
                            b"...\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                    }
                    if (*str).l > 2 as size_t
                        && (*(*str).d.offset((*str).l.wrapping_sub(2 as size_t) as isize)
                            as ::core::ffi::c_int == ',' as i32
                            || *(*str)
                                .d
                                .offset((*str).l.wrapping_sub(2 as size_t) as isize)
                                as ::core::ffi::c_int == ';' as i32)
                        && *(*str).d.offset((*str).l.wrapping_sub(1 as size_t) as isize)
                            as ::core::ffi::c_int == ' ' as i32
                    {
                        xdebug_str_chop(str, 2 as size_t);
                    }
                    xdebug_str_addl(
                        str,
                        b" }\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    xdebug_str_addl(
                        str,
                        b"...\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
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
                b"resource(%ld) of type (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(**struc).value.res).handle,
                if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                    type_name as *const ::core::ffi::c_char
                } else {
                    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_UNDEF => {
            xdebug_str_addl(
                str,
                b"*uninitialized*\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        _ => {
            xdebug_str_addl(
                str,
                b"NFC\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_value_line(
    mut val: *mut zval,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_str {
    let mut str: *mut xdebug_str = xdebug_str_new();
    let mut default_options: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(options.is_null()) {
        options = xdebug_var_export_options_from_ini();
        default_options = 1 as ::core::ffi::c_int;
    }
    xdebug_var_export_line(
        &raw mut val,
        str,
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
unsafe extern "C" fn xdebug_var_synopsis(
    mut struc: *mut *mut zval,
    mut str: *mut xdebug_str,
    mut level: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmpz: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent(struc.is_null()) || php_zend_type_core::ptr_is_absent((*struc).is_null()) {
        return;
    }
    if php_zend_type_core::value_is_nonzero(debug_zval) {
        xdebug_add_variable_attributes(str, *struc, php_zend_type_core::value_is_nonzero(XDEBUG_VAR_ATTR_TEXT));
    }
    if zval_get_type(*struc) as ::core::ffi::c_int == IS_REFERENCE {
        tmpz = &raw mut (*(**struc).value.ref_0).val as *mut zval;
        struc = &raw mut tmpz;
    }
    match zval_get_type(*struc) as ::core::ffi::c_int {
        IS_TRUE => {
            xdebug_str_addl(
                str,
                b"true\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_FALSE => {
            xdebug_str_addl(
                str,
                b"false\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_NULL => {
            xdebug_str_addl(
                str,
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_LONG => {
            xdebug_str_addl(
                str,
                b"long\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_DOUBLE => {
            xdebug_str_addl(
                str,
                b"double\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_STRING => {
            xdebug_str_add_fmt(
                str,
                b"string(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                (*(**struc).value.str_0).len,
            );
        }
        IS_ARRAY => {
            myht = (**struc).value.arr as *mut HashTable;
            xdebug_str_add_fmt(
                str,
                b"array(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                (*myht).nNumOfElements,
            );
        }
        IS_OBJECT => {
            xdebug_str_addl(
                str,
                b"class \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            xdebug_str_add(
                str,
                &raw mut (*(*(*(**struc).value.obj).ce).name).val
                    as *mut ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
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
                b"resource(%ld) of type (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(**struc).value.res).handle,
                if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                    type_name as *const ::core::ffi::c_char
                } else {
                    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_UNDEF => {
            xdebug_str_addl(
                str,
                b"*uninitialized*\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        _ => {
            xdebug_str_addl(
                str,
                b"NFC\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_synopsis_line(
    mut val: *mut zval,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_str {
    let mut str: *mut xdebug_str = xdebug_str_new();
    let mut default_options: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(options.is_null()) {
        options = xdebug_var_export_options_from_ini();
        default_options = 1 as ::core::ffi::c_int;
    }
    xdebug_var_synopsis(&raw mut val, str, 1 as ::core::ffi::c_int, debug_zval, options);
    if php_zend_type_core::value_is_nonzero(default_options) {
        free((*options).runtime as *mut ::core::ffi::c_void);
        free(options as *mut ::core::ffi::c_void);
    }
    return str;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
