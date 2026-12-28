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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_optimizer_migrate_jump(
        op_array: *mut zend_op_array,
        new_opline: *mut zend_op,
        opline: *mut zend_op,
    );
    fn zend_optimizer_shift_jump(
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        shiftlist: *mut uint32_t,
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
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_JMP: ::core::ffi::c_int = 42 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_nop_removal(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut new_count: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut shift: uint32_t = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut shiftlist: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut use_heap: bool = false;
    use_heap = ((::core::mem::size_of::<uint32_t>() as usize)
        .wrapping_mul((*op_array).last as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize);
    shiftlist = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if false {
            if (::core::mem::size_of::<uint32_t>() as usize).wrapping_mul((*op_array).last as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_mul((*op_array).last as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_mul((*op_array).last as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_mul((*op_array).last as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<uint32_t>() as usize).wrapping_mul((*op_array).last as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut uint32_t;
    shift = 0 as uint32_t;
    new_count = shift;
    i = new_count;
    end = (*op_array).opcodes.offset((*op_array).last as isize) as *mut zend_op;
    opline = (*op_array).opcodes as *mut zend_op;
    while opline < end {
        if (*opline).opcode as ::core::ffi::c_int == ZEND_JMP
            && (opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                as *mut zend_op
                > (*op_array).opcodes.offset(i as isize)
        {
            let mut target: *mut zend_op = ((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                as *mut zend_op)
                .offset(-(1 as ::core::ffi::c_int as isize));
            while (*target).opcode as ::core::ffi::c_int == ZEND_NOP {
                target = target.offset(-1);
            }
            if target == opline {
                (*opline).opcode = ZEND_NOP as uint8_t;
            }
        }
        let fresh0 = i;
        i = i.wrapping_add(1);
        *shiftlist.offset(fresh0 as isize) = shift;
        if (*opline).opcode as ::core::ffi::c_int == ZEND_NOP {
            shift = shift.wrapping_add(1);
        } else {
            if crate::zend_type_core::value_is_nonzero(shift) {
                let mut new_opline: *mut zend_op = (*op_array).opcodes.offset(new_count as isize);
                *new_opline = *opline;
                zend_optimizer_migrate_jump(
                    op_array,
                    new_opline as *mut zend_op,
                    opline as *mut zend_op,
                );
            }
            new_count = new_count.wrapping_add(1);
        }
        opline = opline.offset(1);
    }
    if crate::zend_type_core::value_is_nonzero(shift) {
        (*op_array).last = new_count;
        end = (*op_array).opcodes.offset((*op_array).last as isize) as *mut zend_op;
        opline = (*op_array).opcodes as *mut zend_op;
        while opline < end {
            zend_optimizer_shift_jump(op_array, opline as *mut zend_op, shiftlist);
            opline = opline.offset(1);
        }
        j = 0 as ::core::ffi::c_int;
        while j < (*op_array).last_try_catch {
            let ref mut fresh1 = (*(*op_array).try_catch_array.offset(j as isize)).try_op;
            *fresh1 = (*fresh1).wrapping_sub(
                *shiftlist
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).try_op as isize),
            );
            let ref mut fresh2 = (*(*op_array).try_catch_array.offset(j as isize)).catch_op;
            *fresh2 = (*fresh2).wrapping_sub(
                *shiftlist
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).catch_op as isize),
            );
            if (*(*op_array).try_catch_array.offset(j as isize)).finally_op != 0 {
                let ref mut fresh3 = (*(*op_array).try_catch_array.offset(j as isize)).finally_op;
                *fresh3 =
                    (*fresh3).wrapping_sub(*shiftlist.offset(
                        (*(*op_array).try_catch_array.offset(j as isize)).finally_op as isize,
                    ));
                let ref mut fresh4 = (*(*op_array).try_catch_array.offset(j as isize)).finally_end;
                *fresh4 = (*fresh4).wrapping_sub(*shiftlist.offset(
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_end as isize,
                ));
            }
            j += 1;
        }
    }
    if use_heap {
        _efree(shiftlist as *mut ::core::ffi::c_void);
    }
}
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
