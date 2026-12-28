extern "C" {


    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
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
pub type zend_object_get_properties_for_t = php_zend_layout::ZendObjectGetPropertiesForT<zend_object, zend_array>;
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
pub type zend_object_compare_t = php_zend_layout::ZendObjectCompareT<zval>;
pub type zend_object_do_operation_t = php_zend_layout::ZendObjectDoOperationT<zval>;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t = php_zend_layout::ZendObjectGetDebugInfoT<zend_object, HashTable>;
pub type zend_object_count_elements_t = php_zend_layout::ZendObjectCountElementsT<zend_object>;
pub type zend_object_cast_t = php_zend_layout::ZendObjectCastT<zend_object, zval>;
pub type zend_object_get_class_name_t = php_zend_layout::ZendObjectGetClassNameT<zend_object, zend_string>;
pub type zend_object_get_constructor_t = php_zend_layout::ZendObjectGetConstructorT<zend_object, zend_function>;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t = php_zend_layout::ZendObjectGetPropertiesT<zend_object, HashTable>;
pub type zend_object_unset_dimension_t = php_zend_layout::ZendObjectUnsetDimensionT<zend_object, zval>;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t = php_zend_layout::ZendObjectWriteDimensionT<zend_object, zval>;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t = php_zend_layout::ZendObjectCloneObjT<zend_object>;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_sqlstate_info {
    pub state: [::core::ffi::c_char; 5],
    pub desc: *const ::core::ffi::c_char,
}
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
use php_zend_helpers::zend_hash_str_add_ptr;

use php_zend_helpers::zend_hash_str_find_ptr;

static mut err_hash: HashTable = _zend_array {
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
};
static mut err_initializer: [pdo_sqlstate_info; 266] = unsafe {
    [
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"00000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"No error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Warning\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Cursor operation conflict\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Disconnect error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"NULL value eliminated in set function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"String data, right truncated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01006"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Privilege not revoked\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01007"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Privilege not granted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01008"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Implicit zero bit padding\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0100C"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Dynamic result sets returned\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Deprecated feature\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01S00"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid connection string attribute\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01S01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Error in row\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01S02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Option value changed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01S06"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Attempt to fetch before the result set returned the first rowset\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01S07"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Fractional truncation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01S08"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Error saving File DSN\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"01S09"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid keyword\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"02000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"No data\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"02001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"No additional dynamic result sets returned\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"03000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Sql statement not yet complete\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"07002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"COUNT field incorrect\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"07005"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Prepared statement not a cursor-specification\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"07006"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Restricted data type attribute violation\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"07009"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid descriptor index\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"07S01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid use of default parameter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Connection exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Client unable to establish connection\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Connection name in use\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Connection does not exist\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Server rejected the connection\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08006"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Connection failure\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08007"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Connection failure during transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"08S01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Communication link failure\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"09000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Triggered action exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0A000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Feature not supported\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0B000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid transaction initiation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0F000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Locator exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0F001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid locator specification\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0L000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid grantor\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0LP01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid grant operation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"0P000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid role specification\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"21000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Cardinality violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"21S01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Insert value list does not match column list\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"21S02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Degree of derived table does not match column list\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Data exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"String data, right truncated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Indicator variable required but not supplied\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Numeric value out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Null value not allowed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22005"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Error in assignment\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22007"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid datetime format\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22008"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Datetime field overflow\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22009"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid time zone displacement value\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2200B"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Escape character conflict\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2200C"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid use of escape character\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2200D"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid escape octet\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2200F"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Zero length character string\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2200G"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Most specific type mismatch\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22010"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid indicator parameter value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22011"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Substring error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22012"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22015"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Interval field overflow\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22018"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid character value for cast specification\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22019"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid escape character\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2201B"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid regular expression\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2201E"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid argument for logarithm\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2201F"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid argument for power function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2201G"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid argument for width bucket function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22020"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid limit value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22021"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Character not in repertoire\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22022"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Indicator overflow\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22023"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid parameter value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22024"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Unterminated c string\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22025"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid escape sequence\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22026"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"String data, length mismatch\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22027"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Trim error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2202E"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Array subscript error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Floating point exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22P02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid text representation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22P03"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid binary representation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22P04"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Bad copy file format\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"22P05"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Untranslatable character\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"23000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Integrity constraint violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"23001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Restrict violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"23502"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Not null violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"23503"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Foreign key violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"23505"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Unique violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"23514"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Check violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"24000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid cursor state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid transaction state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Active sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Branch transaction already active\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Inappropriate access mode for branch transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Inappropriate isolation level for branch transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25005"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"No active sql transaction for branch transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25006"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Read only sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25007"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Schema and data statement mixing not supported\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25008"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Held cursor requires same isolation level\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"No active sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25P02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"In failed sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25S01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Transaction state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25S02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Transaction is still active\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"25S03"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Transaction is rolled back\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"26000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid sql statement name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"27000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Triggered data change violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"28000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid authorization specification\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2B000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Dependent privilege descriptors still exist\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2BP01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Dependent objects still exist\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2D000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid transaction termination\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2F000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Sql routine exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2F002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Modifying sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2F003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Prohibited sql statement attempted\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2F004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Reading sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"2F005"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Function executed no return statement\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"34000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid cursor name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"38000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"External routine exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"38001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Containing sql not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"38002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Modifying sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"38003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Prohibited sql statement attempted\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"38004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Reading sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"39000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"External routine invocation exception\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"39001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid sqlstate returned\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"39004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Null value not allowed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"39P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Trigger protocol violated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"39P02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Srf protocol violated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"3B000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Savepoint exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"3B001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid savepoint specification\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"3C000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate cursor name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"3D000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid catalog name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"3F000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid schema name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"40000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Transaction rollback\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"40001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Serialization failure\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"40002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Transaction integrity constraint violation\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"40003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Statement completion unknown\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"40P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Deadlock detected\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Syntax error or access violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42501"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Insufficient privilege\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42601"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Syntax error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42602"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42611"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid column definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42622"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Name too long\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42701"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate column\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42702"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Ambiguous column\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42703"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Undefined column\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42704"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Undefined object\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42710"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate object\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42712"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate alias\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42723"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate function\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42725"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Ambiguous function\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42803"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Grouping error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42804"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Datatype mismatch\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42809"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Wrong object type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42830"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid foreign key\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42846"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Cannot coerce\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42883"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Undefined function\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42939"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Reserved name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Undefined table\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Undefined parameter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P03"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate cursor\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P04"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate database\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P05"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate prepared statement\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P06"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate schema\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P07"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate table\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P08"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Ambiguous parameter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P09"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Ambiguous alias\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P10"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid column reference\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P11"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid cursor definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P12"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid database definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P13"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid function definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P14"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid prepared statement definition\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P15"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid schema definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P16"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid table definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P17"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid object definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42P18"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Indeterminate datatype\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42S01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Base table or view already exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42S02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Base table or view not found\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42S11"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Index already exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42S12"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Index not found\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42S21"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Column already exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"42S22"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Column not found\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"44000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"WITH CHECK OPTION violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"53000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Insufficient resources\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"53100"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Disk full\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"53200"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Out of memory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"53300"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Too many connections\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"54000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Program limit exceeded\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"54001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Statement too complex\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"54011"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Too many columns\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"54023"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Too many arguments\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"55000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Object not in prerequisite state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"55006"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Object in use\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"55P02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Cant change runtime param\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"55P03"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Lock not available\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"57000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Operator intervention\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"57014"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Query canceled\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"57P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Admin shutdown\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"57P02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Crash shutdown\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"57P03"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Cannot connect now\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"58030"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Io error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"58P01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Undefined file\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"58P02"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Duplicate file\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"F0000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Config file error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"F0001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Lock file exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"General error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Memory allocation error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid application buffer type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid SQL data type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY007"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Associated statement is not prepared\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY008"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Operation canceled\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY009"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid use of null pointer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY010"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Function sequence error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY011"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Attribute cannot be set now\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY012"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid transaction operation code\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY013"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Memory management error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY014"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Limit on the number of handles exceeded\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY015"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"No cursor name available\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY016"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Cannot modify an implementation row descriptor\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY017"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid use of an automatically allocated descriptor handle\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY018"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Server declined cancel request\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY019"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Non-character and non-binary data sent in pieces\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY020"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Attempt to concatenate a null value\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY021"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Inconsistent descriptor information\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY024"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid attribute value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY090"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid string or buffer length\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY091"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid descriptor field identifier\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY092"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid attribute/option identifier\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY093"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid parameter number\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY095"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Function type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY096"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid information type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY097"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Column type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY098"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Scope type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY099"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Nullable type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY100"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Uniqueness option type out of range\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY101"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Accuracy option type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY103"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid retrieval code\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY104"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid precision or scale value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY105"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid parameter type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY106"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Fetch type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY107"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Row value out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY109"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid cursor position\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY110"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid driver completion\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HY111"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid bookmark value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HYC00"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Optional feature not implemented\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HYT00"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Timeout expired\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"HYT01"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Connection timeout expired\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Driver does not support this function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Data source name not found and no default driver specified\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM003"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Specified driver could not be loaded\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM004"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Driver's SQLAllocHandle on SQL_HANDLE_ENV failed\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM005"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Driver's SQLAllocHandle on SQL_HANDLE_DBC failed\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM006"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Driver's SQLSetConnectAttr failed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM007"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"No data source or driver specified; dialog prohibited\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM008"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Dialog failed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM009"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Unable to load translation DLL\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM010"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Data source name too long\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM011"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Driver name too long\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM012"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"DRIVER keyword syntax error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM013"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Trace file error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM014"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Invalid name of File DSN\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"IM015"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Corrupt file data source\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"P0000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Plpgsql error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"P0001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Raise exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"XX000"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Internal error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"XX001"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Data corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: { const __S: &[u8; 5] = b"XX002"; let mut __a = [0 as ::core::ffi::c_char; 5]; let mut __i = 0usize; while __i < 5 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a },
            desc: b"Index corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlstate_fini_error_table() {
    zend_hash_destroy(&raw mut err_hash);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlstate_init_error_table() {
    let mut i: size_t = 0;
    let mut info: *const pdo_sqlstate_info = ::core::ptr::null::<pdo_sqlstate_info>();
    _zend_hash_init(
        &raw mut err_hash,
        (::core::mem::size_of::<[pdo_sqlstate_info; 266]>() as usize)
            .wrapping_div(::core::mem::size_of::<pdo_sqlstate_info>() as usize) as uint32_t,
        None,
        true,
    );
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[pdo_sqlstate_info; 266]>() as usize)
            .wrapping_div(::core::mem::size_of::<pdo_sqlstate_info>() as usize)
    {
        info = (&raw const err_initializer as *const pdo_sqlstate_info).offset(i as isize)
            as *const pdo_sqlstate_info;
        zend_hash_str_add_ptr(
            &raw mut err_hash,
            &raw const (*info).state as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
            info as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlstate_state_to_description(
    mut state: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut info: *const pdo_sqlstate_info = ::core::ptr::null::<pdo_sqlstate_info>();
    info = zend_hash_str_find_ptr(
        &raw mut err_hash,
        state,
        ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
    ) as *const pdo_sqlstate_info;
    if php_zend_type_core::ptr_is_present(info.is_null()) {
        return (*info).desc;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
