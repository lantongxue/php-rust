// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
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
pub type zend_object_get_properties_for_t =
    Option<unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array>;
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
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable>;
pub type zend_object_count_elements_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result>;
pub type zend_object_cast_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result>;
pub type zend_object_get_class_name_t =
    Option<unsafe extern "C" fn(*const zend_object) -> *mut zend_string>;
pub type zend_object_get_constructor_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_function>;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
static mut zend_iterator_class_entry: zend_class_entry = _zend_class_entry {
    type_0: 0,
    name: ::core::ptr::null::<zend_string>() as *mut zend_string,
    c2rust_unnamed: C2RustUnnamed_13 {
        parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
    },
    refcount: 0,
    ce_flags: 0,
    default_properties_count: 0,
    default_static_members_count: 0,
    default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
    default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
    static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
    function_table: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    properties_info: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    constants_table: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
        as *mut zend_class_mutable_data,
    inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
        as *mut zend_inheritance_cache_entry,
    properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
        as *mut *mut _zend_property_info,
    constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
    destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
    clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
    default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
    iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
        as *mut zend_class_iterator_funcs,
    arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
        as *mut zend_class_arrayaccess_funcs,
    c2rust_unnamed_0: C2RustUnnamed_12 {
        create_object: None,
    },
    get_iterator: None,
    get_static_method: None,
    serialize: None,
    unserialize: None,
    num_interfaces: 0,
    num_traits: 0,
    num_hooked_props: 0,
    num_hooked_prop_variance_checks: 0,
    c2rust_unnamed_1: C2RustUnnamed_11 {
        interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
    },
    trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
    trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
    trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
        as *mut *mut zend_trait_precedence,
    attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
    enum_backing_type: 0,
    backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
    doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
    info: C2RustUnnamed_8 {
        user: C2RustUnnamed_10 {
            filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
            line_start: 0,
            line_end: 0,
        },
    },
};
static mut iterator_object_handlers: zend_object_handlers = unsafe {
    _zend_object_handlers {
        offset: 0 as ::core::ffi::c_int,
        free_obj: Some(iter_wrapper_free as unsafe extern "C" fn(*mut zend_object) -> ()),
        dtor_obj: Some(iter_wrapper_dtor as unsafe extern "C" fn(*mut zend_object) -> ()),
        clone_obj: None,
        clone_obj_with: None,
        read_property: None,
        write_property: None,
        read_dimension: None,
        write_dimension: None,
        get_property_ptr_ptr: None,
        has_property: None,
        unset_property: None,
        has_dimension: None,
        unset_dimension: None,
        get_properties: None,
        get_method: None,
        get_constructor: None,
        get_class_name: None,
        cast_object: None,
        count_elements: None,
        get_debug_info: None,
        get_closure: None,
        get_gc: Some(
            iter_wrapper_get_gc
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut *mut zval,
                    *mut ::core::ffi::c_int,
                ) -> *mut HashTable,
        ),
        do_operation: None,
        compare: None,
        get_properties_for: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn zend_register_iterator_wrapper() {
    memset(
        &raw mut zend_iterator_class_entry as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    zend_iterator_class_entry.name = zend_string_init_interned.expect("non-null function pointer")(
        b"__iterator_wrapper\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"__iterator_wrapper\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    zend_iterator_class_entry.default_object_handlers = &raw const std_object_handlers;
    zend_iterator_class_entry.info.internal.builtin_functions =
        ::core::ptr::null::<_zend_function_entry>();
    zend_iterator_class_entry.default_object_handlers = &raw const iterator_object_handlers;
}
unsafe extern "C" fn iter_wrapper_free(mut object: *mut zend_object) {
    let mut iter: *mut zend_object_iterator = object as *mut zend_object_iterator;
    (*(*iter).funcs).dtor.expect("non-null function pointer")(iter as *mut zend_object_iterator);
}
unsafe extern "C" fn iter_wrapper_dtor(mut object: *mut zend_object) {}
unsafe extern "C" fn iter_wrapper_get_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut iter: *mut zend_object_iterator = object as *mut zend_object_iterator;
    if (*(*iter).funcs).get_gc.is_some() {
        return (*(*iter).funcs).get_gc.expect("non-null function pointer")(
            iter as *mut zend_object_iterator,
            table as *mut *mut zval,
            n,
        );
    }
    *table = ::core::ptr::null_mut::<zval>();
    *n = 0 as ::core::ffi::c_int;
    return ::core::ptr::null_mut::<HashTable>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_iterator_init(mut iter: *mut zend_object_iterator) {
    zend_object_std_init(&raw mut (*iter).std, &raw mut zend_iterator_class_entry);
}
#[no_mangle]
pub unsafe extern "C" fn zend_iterator_dtor(mut iter: *mut zend_object_iterator) {
    if zend_gc_delref(&raw mut (*iter).std.gc) > 0 as uint32_t {
        return;
    }
    zend_objects_store_del(&raw mut (*iter).std);
}
#[no_mangle]
pub unsafe extern "C" fn zend_iterator_unwrap(
    mut array_ptr: *mut zval,
) -> *mut zend_object_iterator {
    if (*(*array_ptr).value.obj).handlers == &raw const iterator_object_handlers {
        return (*array_ptr).value.obj as *mut zend_object_iterator;
    }
    return ::core::ptr::null_mut::<zend_object_iterator>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
