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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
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
pub type zend_arena = _zend_arena;
pub type _zend_arena = php_zend_layout::ZendArena;
pub type _zend_script = php_zend_layout::ZendScript<zend_string, HashTable, zend_op_array>;
pub type zend_script = _zend_script;
pub type _zend_optimizer_ctx = php_zend_layout::ZendOptimizerCtx<HashTable, zend_arena, zend_script>;
pub type zend_optimizer_ctx = _zend_optimizer_ctx;
pub type zend_bitset = *mut zend_ulong;
pub const ZEND_ACC_HAS_FINALLY_BLOCK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ROPE_INIT: ::core::ffi::c_int = 54 as ::core::ffi::c_int;
pub const ZEND_ROPE_END: ::core::ffi::c_int = 56 as ::core::ffi::c_int;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111 as ::core::ffi::c_int;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
pub const ZEND_FE_FREE: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const ZEND_DISCARD_EXCEPTION: ::core::ffi::c_int = 159 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161 as ::core::ffi::c_int;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zend_arena_alloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut arena: *mut zend_arena = *arena_ptr;
    let mut ptr: *mut ::core::ffi::c_char = (*arena).ptr;
    size = size
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK;
    if (size <= (*arena).end.offset_from(ptr) as ::core::ffi::c_long as size_t)
    {
        (*arena).ptr = ptr.offset(size as isize);
    } else {
        let mut arena_size: size_t =
            if (size.wrapping_add(
                (::core::mem::size_of::<zend_arena>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            ) > (*arena).end.offset_from(arena as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                size.wrapping_add(
                    (::core::mem::size_of::<zend_arena>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t)
                        & ZEND_MM_ALIGNMENT_MASK,
                )
            } else {
                (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                    as size_t
            };
        let mut new_arena: *mut zend_arena = (if false {
            if arena_size <= 8 as size_t {
                _emalloc_8()
            } else if arena_size <= 16 as size_t {
                _emalloc_16()
            } else if arena_size <= 24 as size_t {
                _emalloc_24()
            } else if arena_size <= 32 as size_t {
                _emalloc_32()
            } else if arena_size <= 40 as size_t {
                _emalloc_40()
            } else if arena_size <= 48 as size_t {
                _emalloc_48()
            } else if arena_size <= 56 as size_t {
                _emalloc_56()
            } else if arena_size <= 64 as size_t {
                _emalloc_64()
            } else if arena_size <= 80 as size_t {
                _emalloc_80()
            } else if arena_size <= 96 as size_t {
                _emalloc_96()
            } else if arena_size <= 112 as size_t {
                _emalloc_112()
            } else if arena_size <= 128 as size_t {
                _emalloc_128()
            } else if arena_size <= 160 as size_t {
                _emalloc_160()
            } else if arena_size <= 192 as size_t {
                _emalloc_192()
            } else if arena_size <= 224 as size_t {
                _emalloc_224()
            } else if arena_size <= 256 as size_t {
                _emalloc_256()
            } else if arena_size <= 320 as size_t {
                _emalloc_320()
            } else if arena_size <= 384 as size_t {
                _emalloc_384()
            } else if arena_size <= 448 as size_t {
                _emalloc_448()
            } else if arena_size <= 512 as size_t {
                _emalloc_512()
            } else if arena_size <= 640 as size_t {
                _emalloc_640()
            } else if arena_size <= 768 as size_t {
                _emalloc_768()
            } else if arena_size <= 896 as size_t {
                _emalloc_896()
            } else if arena_size <= 1024 as size_t {
                _emalloc_1024()
            } else if arena_size <= 1280 as size_t {
                _emalloc_1280()
            } else if arena_size <= 1536 as size_t {
                _emalloc_1536()
            } else if arena_size <= 1792 as size_t {
                _emalloc_1792()
            } else if arena_size <= 2048 as size_t {
                _emalloc_2048()
            } else if arena_size <= 2560 as size_t {
                _emalloc_2560()
            } else if arena_size <= 3072 as size_t {
                _emalloc_3072()
            } else if arena_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(arena_size)
            } else {
                _emalloc_huge(arena_size)
            }
        } else {
            _emalloc(arena_size)
        }) as *mut zend_arena;
        ptr = (new_arena as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
        (*new_arena).ptr = (new_arena as *mut ::core::ffi::c_char)
            .offset(
                ((::core::mem::size_of::<zend_arena>() as usize)
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as usize)
                    & ZEND_MM_ALIGNMENT_MASK) as isize,
            )
            .offset(size as isize);
        (*new_arena).end = (new_arena as *mut ::core::ffi::c_char).offset(arena_size as isize);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    return ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_checkpoint(mut arena: *mut zend_arena) -> *mut ::core::ffi::c_void {
    return (*arena).ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_release(
    mut arena_ptr: *mut *mut zend_arena,
    mut checkpoint: *mut ::core::ffi::c_void,
) {
    let mut arena: *mut zend_arena = *arena_ptr;
    while (checkpoint as *mut ::core::ffi::c_char > (*arena).end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || (checkpoint as *mut ::core::ffi::c_char <= arena as *mut ::core::ffi::c_char)
    {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        *arena_ptr = arena;
    }
    (*arena).ptr = checkpoint as *mut ::core::ffi::c_char;
}
pub const INVALID_VAR: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
#[no_mangle]
pub unsafe extern "C" fn zend_optimize_temporary_variables(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut T: uint32_t = (*op_array).T;
    let mut offset: ::core::ffi::c_int = (*op_array).last_var;
    let mut bitset_len: uint32_t = 0;
    let mut taken_T: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut start_of_T: *mut *mut zend_op = ::core::ptr::null_mut::<*mut zend_op>();
    let mut map_T: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut currT: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut max: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut checkpoint: *mut ::core::ffi::c_void = zend_arena_checkpoint((*ctx).arena);
    bitset_len = zend_bitset_len(T);
    taken_T = zend_arena_alloc(
        &raw mut (*ctx).arena,
        (bitset_len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    ) as zend_bitset;
    start_of_T = zend_arena_alloc(
        &raw mut (*ctx).arena,
        (T as size_t).wrapping_mul(::core::mem::size_of::<*mut zend_op>() as size_t),
    ) as *mut *mut zend_op;
    map_T = zend_arena_alloc(
        &raw mut (*ctx).arena,
        (T as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
    ) as *mut ::core::ffi::c_int;
    memset(
        map_T as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        (T as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
    );
    end = (*op_array).opcodes as *mut zend_op;
    opline = (*op_array)
        .opcodes
        .offset((*op_array).last.wrapping_sub(1 as uint32_t) as isize) as *mut zend_op
        as *mut zend_op;
    while opline >= end {
        if (*opline).result_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            let ref mut fresh0 = *start_of_T.offset(
                (((*opline).result.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t)
                    .wrapping_sub(offset as uint32_t) as isize,
            );
            *fresh0 = opline;
        }
        opline = opline.offset(-1);
    }
    zend_bitset_clear(taken_T, bitset_len);
    end = (*op_array).opcodes as *mut zend_op;
    opline = (*op_array)
        .opcodes
        .offset((*op_array).last.wrapping_sub(1 as uint32_t) as isize) as *mut zend_op
        as *mut zend_op;
    while opline >= end {
        if (*opline).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            currT = (((*opline).op1.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t)
                .wrapping_sub(offset as uint32_t) as ::core::ffi::c_int;
            if (*opline).opcode as ::core::ffi::c_int == ZEND_ROPE_END {
                let mut num: ::core::ffi::c_int =
                    ((*opline).extended_value.wrapping_add(1 as uint32_t) as usize)
                        .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
                        .wrapping_add(
                            (::core::mem::size_of::<zval>() as usize).wrapping_sub(1 as usize),
                        )
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as ::core::ffi::c_int;
                let mut var: ::core::ffi::c_int = 0;
                var = max;
                while var >= 0 as ::core::ffi::c_int && !zend_bitset_in(taken_T, var as uint32_t) {
                    var -= 1;
                }
                max = if max > var + num { max } else { var + num };
                var = var + 1 as ::core::ffi::c_int;
                *map_T.offset(currT as isize) = var;
                zend_bitset_incl(taken_T, var as uint32_t);
                (*opline).op1.var = ((var + offset + ZEND_CALL_FRAME_SLOT) as usize)
                    .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                    as uint32_t;
                while num > 1 as ::core::ffi::c_int {
                    num -= 1;
                    zend_bitset_incl(taken_T, (var + num) as uint32_t);
                }
            } else {
                if *map_T.offset(currT as isize) as uint32_t == INVALID_VAR {
                    let mut use_new_var: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_FINALLY_BLOCK as uint32_t)
                        && ((*opline).opcode as ::core::ffi::c_int == ZEND_RETURN
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_GENERATOR_RETURN
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_RETURN_BY_REF
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_FREE
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FREE)
                    {
                        let mut curr: *mut zend_op = opline;
                        loop {
                            curr = curr.offset(-1);
                            if !(curr >= end) {
                                break;
                            }
                            if (*curr).opcode as ::core::ffi::c_int == ZEND_FAST_CALL {
                                use_new_var = 1 as ::core::ffi::c_int;
                                break;
                            } else if (*curr).opcode as ::core::ffi::c_int != ZEND_FREE
                                && (*curr).opcode as ::core::ffi::c_int != ZEND_FE_FREE
                                && (*curr).opcode as ::core::ffi::c_int != ZEND_VERIFY_RETURN_TYPE
                                && (*curr).opcode as ::core::ffi::c_int != ZEND_DISCARD_EXCEPTION
                            {
                                break;
                            }
                        }
                    }
                    if crate::zend_type_core::value_is_nonzero(use_new_var) {
                        max += 1;
                        i = max;
                        zend_bitset_incl(taken_T, i as uint32_t);
                    } else {
                        i = 0 as ::core::ffi::c_int;
                        while (i as uint32_t) < T {
                            if !zend_bitset_in(taken_T, i as uint32_t) {
                                break;
                            }
                            i += 1;
                        }
                        zend_bitset_incl(taken_T, i as uint32_t);
                        if i > max {
                            max = i;
                        }
                    }
                    *map_T.offset(currT as isize) = i;
                }
                (*opline).op1.var = ((*map_T.offset(currT as isize) + offset + ZEND_CALL_FRAME_SLOT)
                    as usize)
                    .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                    as uint32_t;
            }
        }
        if (*opline).op2_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            currT = (((*opline).op2.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t)
                .wrapping_sub(offset as uint32_t) as ::core::ffi::c_int;
            if *map_T.offset(currT as isize) as uint32_t == INVALID_VAR {
                i = 0 as ::core::ffi::c_int;
                while (i as uint32_t) < T {
                    if !zend_bitset_in(taken_T, i as uint32_t) {
                        break;
                    }
                    i += 1;
                }
                zend_bitset_incl(taken_T, i as uint32_t);
                if i > max {
                    max = i;
                }
                *map_T.offset(currT as isize) = i;
            }
            (*opline).op2.var = ((*map_T.offset(currT as isize) + offset + ZEND_CALL_FRAME_SLOT)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
        }
        if (*opline).result_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            currT = (((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t)
                .wrapping_sub(offset as uint32_t) as ::core::ffi::c_int;
            if *map_T.offset(currT as isize) as uint32_t == INVALID_VAR {
                i = 0 as ::core::ffi::c_int;
                while (i as uint32_t) < T {
                    if !zend_bitset_in(taken_T, i as uint32_t) {
                        break;
                    }
                    i += 1;
                }
                zend_bitset_incl(taken_T, i as uint32_t);
                if i > max {
                    max = i;
                }
                *map_T.offset(currT as isize) = i;
            }
            (*opline).result.var = ((*map_T.offset(currT as isize) + offset + ZEND_CALL_FRAME_SLOT)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
            if *start_of_T.offset(currT as isize) == opline {
                if (*opline).opcode as ::core::ffi::c_int != ZEND_FAST_CALL {
                    zend_bitset_excl(taken_T, *map_T.offset(currT as isize) as uint32_t);
                }
                if (*opline).opcode as ::core::ffi::c_int == ZEND_ROPE_INIT {
                    let mut num_0: uint32_t = ((*opline).extended_value as usize)
                        .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
                        .wrapping_add(
                            (::core::mem::size_of::<zval>() as usize).wrapping_sub(1 as usize),
                        )
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as uint32_t;
                    while num_0 > 1 as uint32_t {
                        num_0 = num_0.wrapping_sub(1);
                        zend_bitset_excl(
                            taken_T,
                            (*map_T.offset(currT as isize) as uint32_t).wrapping_add(num_0),
                        );
                    }
                }
            }
        }
        opline = opline.offset(-1);
    }
    zend_arena_release(&raw mut (*ctx).arena, checkpoint);
    (*op_array).T = (max
        + 1 as ::core::ffi::c_int
        + (zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int))
            as ::core::ffi::c_int) as uint32_t;
}
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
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
    let ref mut fresh2 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh2 = (*fresh2 as ::core::ffi::c_ulong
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
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
