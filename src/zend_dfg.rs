// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;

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
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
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
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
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
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_type = php_zend_layout::ZendType;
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
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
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
pub type zend_bitset = *mut zend_ulong;
pub type _zend_basic_block = php_zend_layout::ZendBasicBlock;
pub type zend_basic_block = _zend_basic_block;
pub type _zend_cfg = php_zend_layout::ZendCfg<zend_basic_block>;
pub type zend_cfg = _zend_cfg;
pub type _zend_dfg = php_zend_layout::ZendDfg<zend_bitset>;
pub type zend_dfg = _zend_dfg;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_BIND_REF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_ARRAY_ELEMENT_REF: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29;
pub const ZEND_ASSIGN_REF: ::core::ffi::c_int = 30;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31;
pub const ZEND_ASSIGN_OBJ_REF: ::core::ffi::c_int = 32;
pub const ZEND_ASSIGN_STATIC_PROP_REF: ::core::ffi::c_int = 33;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37;
pub const ZEND_SEND_VAR_NO_REF_EX: ::core::ffi::c_int = 50;
pub const ZEND_CAST: ::core::ffi::c_int = 51;
pub const ZEND_RECV: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66;
pub const ZEND_SEND_REF: ::core::ffi::c_int = 67;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72;
pub const ZEND_UNSET_DIM: ::core::ffi::c_int = 75;
pub const ZEND_UNSET_OBJ: ::core::ffi::c_int = 76;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78;
pub const ZEND_FETCH_DIM_W: ::core::ffi::c_int = 84;
pub const ZEND_FETCH_DIM_RW: ::core::ffi::c_int = 87;
pub const ZEND_FETCH_DIM_FUNC_ARG: ::core::ffi::c_int = 93;
pub const ZEND_FETCH_DIM_UNSET: ::core::ffi::c_int = 96;
pub const ZEND_SEND_VAR_NO_REF: ::core::ffi::c_int = 106;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_MAKE_REF: ::core::ffi::c_int = 140;
pub const ZEND_ADD_ARRAY_UNPACK: ::core::ffi::c_int = 147;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_UNSET_CV: ::core::ffi::c_int = 153;
pub const ZEND_FETCH_LIST_W: ::core::ffi::c_int = 155;
pub const ZEND_YIELD: ::core::ffi::c_int = 160;
pub const ZEND_SEND_UNPACK: ::core::ffi::c_int = 165;
pub const ZEND_BIND_GLOBAL: ::core::ffi::c_int = 168;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_BIND_LEXICAL: ::core::ffi::c_int = 182;
pub const ZEND_BIND_STATIC: ::core::ffi::c_int = 183;
pub const ZEND_SEND_FUNC_ARG: ::core::ffi::c_int = 185;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207;
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_SSA_RC_INFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_SSA_USE_CV_RESULTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn _zend_dfg_add_use_def_op(
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut build_flags: uint32_t,
    mut use_0: zend_bitset,
    mut def: zend_bitset,
) {
    let mut current_block: u64;
    let mut var_num: uint32_t = 0;
    let mut next: *const zend_op = ::core::ptr::null::<zend_op>();
    if (*opline).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        var_num = ((*opline).op1.var as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
        if !zend_bitset_in(def, var_num) {
            zend_bitset_incl(use_0, var_num);
        }
    }
    if (*opline).op2_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 as ::core::ffi::c_int
        && (*opline).opcode as ::core::ffi::c_int != ZEND_FE_FETCH_R
        && (*opline).opcode as ::core::ffi::c_int != ZEND_FE_FETCH_RW
        || (*opline).op2_type as ::core::ffi::c_int == IS_CV
    {
        var_num = ((*opline).op2.var as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
        if !zend_bitset_in(def, var_num) {
            zend_bitset_incl(use_0, var_num);
        }
    }
    if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_USE_CV_RESULTS as uint32_t)
        && (*opline).result_type as ::core::ffi::c_int == IS_CV
        && (*opline).opcode as ::core::ffi::c_int != ZEND_RECV
    {
        var_num = ((*opline).result.var as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
        if !zend_bitset_in(def, var_num) {
            zend_bitset_incl(use_0, var_num);
        }
    }
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_ASSIGN => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op2_type as ::core::ffi::c_int == IS_CV
            {
                zend_bitset_incl(
                    def,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_REF => {
            if (*opline).op2_type as ::core::ffi::c_int == IS_CV {
                zend_bitset_incl(
                    def,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_DIM | ZEND_ASSIGN_OBJ => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                    && (*next).op1_type as ::core::ffi::c_int == IS_CV
                {
                    zend_bitset_incl(def, var_num);
                }
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_OBJ_REF => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if (*next).op1_type as ::core::ffi::c_int == IS_CV {
                    zend_bitset_incl(def, var_num);
                }
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_STATIC_PROP => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                    && (*next).op1_type as ::core::ffi::c_int == IS_CV
                {
                    zend_bitset_incl(def, var_num);
                }
            }
            current_block = 6665878751423064961;
        }
        ZEND_ASSIGN_STATIC_PROP_REF => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if (*next).op1_type as ::core::ffi::c_int == IS_CV {
                    zend_bitset_incl(def, var_num);
                }
            }
            current_block = 6665878751423064961;
        }
        ZEND_ASSIGN_STATIC_PROP_OP | ZEND_FRAMELESS_ICALL_3 => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
            }
            current_block = 6665878751423064961;
        }
        ZEND_ASSIGN_DIM_OP | ZEND_ASSIGN_OBJ_OP => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_OP
        | ZEND_PRE_INC
        | ZEND_PRE_DEC
        | ZEND_POST_INC
        | ZEND_POST_DEC
        | ZEND_BIND_GLOBAL
        | ZEND_BIND_STATIC
        | ZEND_BIND_INIT_STATIC_OR_JMP
        | ZEND_SEND_VAR_NO_REF
        | ZEND_SEND_VAR_NO_REF_EX
        | ZEND_SEND_VAR_EX
        | ZEND_SEND_FUNC_ARG
        | ZEND_SEND_REF
        | ZEND_SEND_UNPACK
        | ZEND_FE_RESET_RW
        | ZEND_MAKE_REF
        | ZEND_PRE_INC_OBJ
        | ZEND_PRE_DEC_OBJ
        | ZEND_POST_INC_OBJ
        | ZEND_POST_DEC_OBJ
        | ZEND_UNSET_DIM
        | ZEND_UNSET_OBJ
        | ZEND_FETCH_DIM_W
        | ZEND_FETCH_DIM_RW
        | ZEND_FETCH_DIM_FUNC_ARG
        | ZEND_FETCH_DIM_UNSET
        | ZEND_FETCH_LIST_W => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_SEND_VAR | ZEND_CAST | ZEND_QM_ASSIGN | ZEND_JMP_SET | ZEND_COALESCE
        | ZEND_FE_RESET_R => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ADD_ARRAY_UNPACK => {
            var_num = ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
            if !zend_bitset_in(def, var_num) {
                zend_bitset_incl(use_0, var_num);
            }
            current_block = 6665878751423064961;
        }
        ZEND_ADD_ARRAY_ELEMENT => {
            var_num = ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
            if !zend_bitset_in(def, var_num) {
                zend_bitset_incl(use_0, var_num);
            }
            current_block = 15518150445997938703;
        }
        ZEND_INIT_ARRAY => {
            current_block = 15518150445997938703;
        }
        ZEND_YIELD => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                && (crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t)
                    || crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t))
            {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_UNSET_CV => {
            current_block = 4349660428026027609;
        }
        ZEND_VERIFY_RETURN_TYPE => {
            if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR | IS_CV) != 0 {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
            zend_bitset_incl(
                def,
                ((*opline).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
            current_block = 6665878751423064961;
        }
        ZEND_BIND_LEXICAL => {
            if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_BIND_REF as uint32_t)
                || crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
            {
                zend_bitset_incl(
                    def,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            current_block = 6665878751423064961;
        }
        _ => {
            current_block = 6665878751423064961;
        }
    }
    match current_block {
        15518150445997938703 => {
            if (crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                || crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_ARRAY_ELEMENT_REF as uint32_t))
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        _ => {}
    }
    match current_block {
        4349660428026027609 => {
            zend_bitset_incl(
                def,
                ((*opline).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
        }
        _ => {}
    }
    if (*opline).result_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        zend_bitset_incl(
            def,
            ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dfg_add_use_def_op(
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut build_flags: uint32_t,
    mut use_0: zend_bitset,
    mut def: zend_bitset,
) {
    _zend_dfg_add_use_def_op(op_array, opline, build_flags, use_0, def);
}
#[no_mangle]
pub unsafe extern "C" fn zend_build_dfg(
    mut op_array: *const zend_op_array,
    mut cfg: *const zend_cfg,
    mut dfg: *mut zend_dfg,
    mut build_flags: uint32_t,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut set_size: ::core::ffi::c_int = 0;
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut blocks_count: ::core::ffi::c_int = (*cfg).blocks_count;
    let mut tmp: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut def: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut use_0: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut in_0: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut out: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut k: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    set_size = (*dfg).size as ::core::ffi::c_int;
    tmp = (*dfg).tmp;
    def = (*dfg).def;
    use_0 = (*dfg).use_0;
    in_0 = (*dfg).in_0;
    out = (*dfg).out;
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
        let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
        let mut b_use: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
        let mut b_def: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
        if !(crate::zend_type_core::flags_are_clear((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t)) {
            opline = (*op_array)
                .opcodes
                .offset((*blocks.offset(j as isize)).start as isize);
            end = opline.offset((*blocks.offset(j as isize)).len as isize);
            b_use = use_0.offset((j * set_size) as isize);
            b_def = def.offset((j * set_size) as isize);
            while opline < end {
                if (*opline).opcode as ::core::ffi::c_int != ZEND_OP_DATA {
                    _zend_dfg_add_use_def_op(op_array, opline, build_flags, b_use, b_def);
                }
                opline = opline.offset(1);
            }
        }
        j += 1;
    }
    let mut worklist_len: uint32_t = zend_bitset_len(blocks_count as uint32_t);
    let mut worklist: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut use_heap: bool = false;
    use_heap = ((worklist_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize);
    worklist = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if false {
            if (worklist_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (worklist_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            } else {
                _emalloc_huge(
                    (worklist_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            }
        } else {
            _emalloc(
                (worklist_len as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (worklist_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as zend_bitset;
    memset(
        worklist as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (worklist_len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        zend_bitset_incl(worklist, j as uint32_t);
        j += 1;
    }
    while !zend_bitset_empty(worklist, worklist_len) {
        j = zend_bitset_last(worklist, worklist_len);
        zend_bitset_excl(worklist, j as uint32_t);
        if crate::zend_type_core::flags_are_clear((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t) {
            continue;
        }
        if (*blocks.offset(j as isize)).successors_count != 0 as ::core::ffi::c_int {
            zend_bitset_copy(
                out.offset((j * set_size) as isize),
                in_0.offset(
                    (*(*blocks.offset(j as isize))
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize)
                        * set_size) as isize,
                ),
                set_size as uint32_t,
            );
            k = 1 as ::core::ffi::c_int;
            while k < (*blocks.offset(j as isize)).successors_count {
                zend_bitset_union(
                    out.offset((j * set_size) as isize),
                    in_0.offset(
                        (*(*blocks.offset(j as isize)).successors.offset(k as isize) * set_size)
                            as isize,
                    ),
                    set_size as uint32_t,
                );
                k += 1;
            }
        } else {
            zend_bitset_clear(out.offset((j * set_size) as isize), set_size as uint32_t);
        }
        zend_bitset_union_with_difference(
            tmp,
            use_0.offset((j * set_size) as isize),
            out.offset((j * set_size) as isize),
            def.offset((j * set_size) as isize),
            set_size as uint32_t,
        );
        if !zend_bitset_equal(
            in_0.offset((j * set_size) as isize),
            tmp,
            set_size as uint32_t,
        ) {
            zend_bitset_copy(
                in_0.offset((j * set_size) as isize),
                tmp,
                set_size as uint32_t,
            );
            let mut predecessors: *mut ::core::ffi::c_int = (*cfg)
                .predecessors
                .offset((*blocks.offset(j as isize)).predecessor_offset as isize)
                as *mut ::core::ffi::c_int;
            k = 0 as ::core::ffi::c_int;
            while k < (*blocks.offset(j as isize)).predecessors_count {
                zend_bitset_incl(worklist, *predecessors.offset(k as isize) as uint32_t);
                k += 1;
            }
        }
    }
    if use_heap {
        _efree(worklist as *mut ::core::ffi::c_void);
    }
}
pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;
#[inline]
unsafe extern "C" fn zend_bitset_len(mut n: uint32_t) -> uint32_t {
    return (n as usize)
        .wrapping_add(
            (::core::mem::size_of::<zend_long>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(1 as usize),
        )
        .wrapping_div((::core::mem::size_of::<zend_long>() as usize).wrapping_mul(8 as usize))
        as uint32_t;
}
#[inline]
unsafe extern "C" fn zend_bitset_in(mut set: zend_bitset, mut n: uint32_t) -> bool {
    return *set.offset(
        (n as usize)
            .wrapping_div((::core::mem::size_of::<zend_ulong>() as usize).wrapping_mul(8 as usize))
            as isize,
    ) >> (n as usize
        & (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(8 as usize)
            .wrapping_sub(1 as usize))
        & 1 as zend_ulong
        != 0;
}
#[inline]
unsafe extern "C" fn zend_bitset_incl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh0 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh0 = (*fresh0 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_excl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh1 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh1 = (*fresh1 as ::core::ffi::c_ulong
        & !((1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong)))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_clear(mut set: zend_bitset, mut len: uint32_t) {
    memset(
        set as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
#[inline]
unsafe extern "C" fn zend_bitset_empty(mut set: zend_bitset, mut len: uint32_t) -> bool {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        if *set.offset(i as isize) != 0 {
            return false;
        }
        i = i.wrapping_add(1);
    }
    return true;
}
#[inline]
unsafe extern "C" fn zend_bitset_equal(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) -> bool {
    return memcmp(
        set1 as *const ::core::ffi::c_void,
        set2 as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    ) == 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn zend_bitset_copy(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    memcpy(
        set1 as *mut ::core::ffi::c_void,
        set2 as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
#[inline]
unsafe extern "C" fn zend_bitset_union(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) |= *set2.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn zend_bitset_union_with_difference(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut set3: zend_bitset,
    mut set4: zend_bitset,
    mut len: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) =
            *set2.offset(i as isize) | *set3.offset(i as isize) & !*set4.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn zend_bitset_last(
    mut set: zend_bitset,
    mut len: uint32_t,
) -> ::core::ffi::c_int {
    let mut i: uint32_t = len;
    while crate::zend_type_core::value_is_positive(i) {
        i = i.wrapping_sub(1);
        if *set.offset(i as isize) != 0 {
            let mut j: ::core::ffi::c_int = (ZEND_BITSET_ELM_SIZE as usize)
                .wrapping_mul(8 as usize)
                .wrapping_mul(i as usize)
                .wrapping_sub(1 as usize)
                as ::core::ffi::c_int;
            let mut x: zend_ulong = *set.offset(i as isize);
            while crate::zend_type_core::value_is_nonzero(x) {
                x = x >> 1 as ::core::ffi::c_ulong;
                j += 1;
            }
            return j;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
