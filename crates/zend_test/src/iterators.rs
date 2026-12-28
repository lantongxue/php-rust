// Round 549: ext/zend_test TU translated mechanically with
// c2rust (see NOTES.md); one of six modules of the standalone
// cdylib crate crates/zend_test. Host Zend/PHP symbols stay
// undefined in the .so and resolve from the loading php binary
// (--export-dynamic, round 519), mirroring a C shared extension.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    fn zend_wrong_parameters_none_error();
    fn zend_iterator_init(iter: *mut zend_object_iterator);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    static mut zend_ce_aggregate: *mut zend_class_entry;
    fn zend_create_internal_iterator_zval(
        return_value: *mut zval,
        obj: *mut zval,
    ) -> zend_result;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
}
pub type zval = php_zend_layout::NominalZval;
pub type _zval_struct = php_zend_layout::NominalZval;
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type uint32_t = __uint32_t;
pub type __uint32_t = u32;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type uint16_t = __uint16_t;
pub type __uint16_t = u16;
pub type uint8_t = __uint8_t;
pub type __uint8_t = u8;
pub type zend_value = php_zend_layout::NominalZendValue;
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = php_zend_layout::NominalFunction;
pub type _zend_function = php_zend_layout::NominalFunction;
pub type zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type _zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type ZEND_RESULT_CODE = zend_result;
pub type zend_result = ::core::ffi::c_int;
pub const FAILURE: zend_result = -1;
pub const SUCCESS: zend_result = 0;
pub type size_t = usize;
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
pub type zend_long = int64_t;
pub type int64_t = __int64_t;
pub type __int64_t = i64;
pub type C2RustUnnamed_4 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_ulong = uint64_t;
pub type uint64_t = __uint64_t;
pub type __uint64_t = u64;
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
pub type C2RustUnnamed_12 = php_zend_layout::NominalClassCreateObject;
pub type zend_object = php_zend_layout::NominalObject;
pub type _zend_object = php_zend_layout::NominalObject;
pub type zend_object_handlers = php_zend_layout::NominalHandlers;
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
pub type zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type _zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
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
pub type uintptr_t = usize;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type _zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type _zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct test_traversable_it {
    pub intern: zend_object_iterator,
    pub current: zval,
}
pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
static mut arginfo_class_ZendTest_Iterators_TraversableTest___construct: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_ZendTest_Iterators_TraversableTest_getIterator: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut class_ZendTest_Iterators_TraversableTest_methods: [zend_function_entry; 3] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
unsafe extern "C" fn register_class_ZendTest_Iterators_TraversableTest(
    mut class_entry_IteratorAggregate: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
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
                arHash: ::core::ptr::null_mut::<uint32_t>(),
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
                arHash: ::core::ptr::null_mut::<uint32_t>(),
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
                arHash: ::core::ptr::null_mut::<uint32_t>(),
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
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
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTest\\Iterators\\TraversableTest\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"ZendTest\\Iterators\\TraversableTest\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_ZendTest_Iterators_TraversableTest_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    zend_class_implements(
        class_entry,
        1 as ::core::ffi::c_int,
        class_entry_IteratorAggregate,
    );
    return class_entry;
}
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
static mut traversable_test_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
unsafe extern "C" fn test_traversable_it_fetch(
    mut iter: *mut zend_object_iterator,
) -> *mut test_traversable_it {
    return iter as *mut test_traversable_it;
}
unsafe extern "C" fn test_traversable_it_dtor(mut iter: *mut zend_object_iterator) {
    php_output_write(
        b"TraversableTest::drop\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    let mut iterator: *mut test_traversable_it = test_traversable_it_fetch(iter);
    zval_ptr_dtor(&raw mut (*iterator).intern.data);
}
unsafe extern "C" fn test_traversable_it_rewind(mut iter: *mut zend_object_iterator) {
    php_output_write(
        b"TraversableTest::rewind\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    let mut iterator: *mut test_traversable_it = test_traversable_it_fetch(iter);
    let mut __z: *mut zval = &raw mut (*iterator).current;
    (*__z).value.lval = 0 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn test_traversable_it_next(mut iter: *mut zend_object_iterator) {
    php_output_write(
        b"TraversableTest::next\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    let mut iterator: *mut test_traversable_it = test_traversable_it_fetch(iter);
    let mut __z: *mut zval = &raw mut (*iterator).current;
    (*__z).value.lval = (*iterator).current.value.lval + 1 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn test_traversable_it_valid(
    mut iter: *mut zend_object_iterator,
) -> zend_result {
    php_output_write(
        b"TraversableTest::valid\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    let mut iterator: *mut test_traversable_it = test_traversable_it_fetch(iter);
    if (*iterator).current.value.lval < 4 as zend_long {
        return SUCCESS;
    }
    return FAILURE;
}
unsafe extern "C" fn test_traversable_it_key(
    mut iter: *mut zend_object_iterator,
    mut return_value: *mut zval,
) {
    php_output_write(
        b"TraversableTest::key\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    let mut iterator: *mut test_traversable_it = test_traversable_it_fetch(iter);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*iterator).current.value.lval;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn test_traversable_it_current(
    mut iter: *mut zend_object_iterator,
) -> *mut zval {
    php_output_write(
        b"TraversableTest::current\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    let mut iterator: *mut test_traversable_it = test_traversable_it_fetch(iter);
    return &raw mut (*iterator).current;
}
static mut test_traversable_it_vtable: zend_object_iterator_funcs = unsafe {
    _zend_object_iterator_funcs {
        dtor: Some(
            test_traversable_it_dtor
                as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        valid: Some(
            test_traversable_it_valid
                as unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result,
        ),
        get_current_data: Some(
            test_traversable_it_current
                as unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
        ),
        get_current_key: Some(
            test_traversable_it_key
                as unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
        ),
        move_forward: Some(
            test_traversable_it_next
                as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        rewind: Some(
            test_traversable_it_rewind
                as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        invalidate_current: None,
        get_gc: None,
    }
};
unsafe extern "C" fn test_traversable_get_iterator(
    mut ce: *mut zend_class_entry,
    mut object: *mut zval,
    mut by_ref: ::core::ffi::c_int,
) -> *mut zend_object_iterator {
    let mut iterator: *mut test_traversable_it = ::core::ptr::null_mut::<
        test_traversable_it,
    >();
    if php_zend_type_core::value_is_nonzero(by_ref) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"An iterator cannot be used with foreach by reference\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_object_iterator>();
    }
    iterator = (if false {
        if ::core::mem::size_of::<test_traversable_it>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<test_traversable_it>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<test_traversable_it>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<test_traversable_it>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<test_traversable_it>() as size_t)
    }) as *mut test_traversable_it;
    zend_iterator_init(iterator as *mut zend_object_iterator);
    let mut __z: *mut zval = &raw mut (*iterator).intern.data;
    let mut __o: *mut zend_object = (*object).value.obj as *mut zend_object;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*iterator).intern.funcs = &raw const test_traversable_it_vtable;
    let mut __z_0: *mut zval = &raw mut (*iterator).current;
    (*__z_0).value.lval = 0 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    return iterator as *mut zend_object_iterator;
}
unsafe extern "C" fn zim_ZendTest_Iterators_TraversableTest___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
}
unsafe extern "C" fn zim_ZendTest_Iterators_TraversableTest_getIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    zend_create_internal_iterator_zval(return_value, &raw mut (*execute_data).This);
}
#[no_mangle]
pub unsafe extern "C" fn zend_test_iterators_init() {
    traversable_test_ce = register_class_ZendTest_Iterators_TraversableTest(
        zend_ce_aggregate,
    );
    (*traversable_test_ce).get_iterator = Some(
        test_traversable_get_iterator
            as unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zval,
                ::core::ffi::c_int,
            ) -> *mut zend_object_iterator,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zval,
                ::core::ffi::c_int,
            ) -> *mut zend_object_iterator,
        >;
}
unsafe extern "C" fn run_static_initializers() {
    class_ZendTest_Iterators_TraversableTest_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTest_Iterators_TraversableTest___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZendTest_Iterators_TraversableTest___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getIterator\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTest_Iterators_TraversableTest_getIterator
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZendTest_Iterators_TraversableTest_getIterator
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_ZendTest_Iterators_TraversableTest_getIterator = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"Iterator\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_ZendTest_Iterators_TraversableTest___construct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
