// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _MagickWand = php_zend_layout::Magickwand;
pub type _PixelWand = php_zend_layout::Pixelwand;
pub type _PixelIterator = php_zend_layout::Pixeliterator;
extern "C" {
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn PixelSetIteratorRow(_: *mut PixelIterator, _: ssize_t) -> MagickBooleanType;
    fn PixelSyncIterator(_: *mut PixelIterator) -> MagickBooleanType;
    fn NewPixelIterator(_: *mut MagickWand) -> *mut PixelIterator;
    fn DestroyPixelIterator(_: *mut PixelIterator) -> *mut PixelIterator;
    fn NewPixelRegionIterator(
        _: *mut MagickWand,
        _: ssize_t,
        _: ssize_t,
        _: size_t,
        _: size_t,
    ) -> *mut PixelIterator;
    fn PixelGetCurrentIteratorRow(
        _: *mut PixelIterator,
        _: *mut size_t,
    ) -> *mut *mut PixelWand;
    fn PixelGetNextIteratorRow(
        _: *mut PixelIterator,
        _: *mut size_t,
    ) -> *mut *mut PixelWand;
    fn PixelGetPreviousIteratorRow(
        _: *mut PixelIterator,
        _: *mut size_t,
    ) -> *mut *mut PixelWand;
    fn PixelGetIteratorRow(_: *mut PixelIterator) -> ssize_t;
    fn PixelSetFirstIteratorRow(_: *mut PixelIterator);
    fn PixelSetLastIteratorRow(_: *mut PixelIterator);
    fn ClearPixelIterator(_: *mut PixelIterator);
    fn PixelResetIterator(_: *mut PixelIterator);
    static mut php_imagick_sc_entry: *mut zend_class_entry;
    static mut php_imagickpixel_sc_entry: *mut zend_class_entry;
    static mut php_imagickpixeliterator_sc_entry: *mut zend_class_entry;
    fn php_imagick_replace_pixelwand(
        obj: *mut php_imagickpixel_object,
        new_wand: *mut PixelWand,
    );
    fn php_imagick_ensure_not_empty(magick_wand: *mut MagickWand) -> zend_bool;
    fn php_imagick_convert_imagickpixeliterator_exception(
        pixel_iterator: *mut PixelIterator,
        default_message: *const ::core::ffi::c_char,
    );
    fn php_imagick_throw_exception(
        type_0: php_imagick_class_type_t,
        description: *const ::core::ffi::c_char,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type ssize_t = isize;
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
pub type zend_bool = bool;
pub type MagickWand = _MagickWand;
pub type MagickBooleanType = ::core::ffi::c_uint;
pub const MagickTrue: MagickBooleanType = 1;
pub const MagickFalse: MagickBooleanType = 0;
pub type PixelWand = _PixelWand;
pub type PixelIterator = _PixelIterator;
pub type _php_imagick_object = php_zend_layout::PhpImagickObject<MagickWand, zend_object>;
pub type php_imagick_object = _php_imagick_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickpixeliterator_object {
    pub pixel_iterator: *mut PixelIterator,
    pub initialized: zend_bool,
    pub zo: zend_object,
}
pub type php_imagickpixeliterator_object = _php_imagickpixeliterator_object;
pub type _php_imagickpixel_object = php_zend_layout::PhpImagickpixelObject<PixelWand, zend_object>;
pub type php_imagickpixel_object = _php_imagickpixel_object;
pub type _php_imagick_class_type_t = ::core::ffi::c_uint;
pub const IMAGICKKERNEL_CLASS: _php_imagick_class_type_t = 4;
pub const IMAGICKPIXEL_CLASS: _php_imagick_class_type_t = 3;
pub const IMAGICKPIXELITERATOR_CLASS: _php_imagick_class_type_t = 2;
pub const IMAGICKDRAW_CLASS: _php_imagick_class_type_t = 1;
pub const IMAGICK_CLASS: _php_imagick_class_type_t = 0;
pub type php_imagick_class_type_t = _php_imagick_class_type_t;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
#[inline]
unsafe extern "C" fn php_imagick_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagick_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut php_imagick_object;
}
#[inline]
unsafe extern "C" fn php_imagickpixel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickpixel_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut php_imagickpixel_object;
}
#[inline]
unsafe extern "C" fn php_imagickpixeliterator_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickpixeliterator_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize))
        as *mut php_imagickpixeliterator_object;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_pixel_iterator_new(
    mut pixel_it: *mut PixelIterator,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    object_init_ex(return_value, php_imagickpixeliterator_sc_entry);
    internpix = php_imagickpixeliterator_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    (*internpix).pixel_iterator = pixel_it;
    (*internpix).initialized = true;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    (*internpix).pixel_iterator = NewPixelIterator((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent((*internpix).pixel_iterator.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*internpix).initialized = true;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelResetIterator((*internpix).pixel_iterator);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_resetIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelResetIterator((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_syncIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelSyncIterator((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_setIteratorFirstRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelSetFirstIteratorRow((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_setIteratorLastRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelSetLastIteratorRow((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getPixelIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelIterator((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_imagick_pixel_iterator_new(pixel_it, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_newPixelIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_error(
        E_DEPRECATED,
        b"%s::%s is deprecated. %s::%s should be used instead\0" as *const u8
            as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"newPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"getPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
    );
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelIterator((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero((*internpix).initialized as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present((*internpix).pixel_iterator.is_null())
    {
        DestroyPixelIterator((*internpix).pixel_iterator);
    }
    (*internpix).pixel_iterator = pixel_it;
    (*internpix).initialized = true;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getPixelRegionIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_long = 0;
    let mut y: ::core::ffi::c_long = 0;
    let mut columns: ::core::ffi::c_long = 0;
    let mut rows: ::core::ffi::c_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ollll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
        &raw mut x,
        &raw mut y,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelRegionIterator(
        (*intern).magick_wand,
        x as ssize_t,
        y as ssize_t,
        columns as size_t,
        rows as size_t,
    );
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_imagick_pixel_iterator_new(pixel_it, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_newPixelRegionIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_long = 0;
    let mut y: ::core::ffi::c_long = 0;
    let mut columns: ::core::ffi::c_long = 0;
    let mut rows: ::core::ffi::c_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ollll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
        &raw mut x,
        &raw mut y,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_error(
        E_DEPRECATED,
        b"%s::%s is deprecated. %s::%s should be used instead\0" as *const u8
            as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"newPixelRegionIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"getPixelRegionIterator\0" as *const u8 as *const ::core::ffi::c_char,
    );
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelRegionIterator(
        (*intern).magick_wand,
        x as ssize_t,
        y as ssize_t,
        columns as size_t,
        rows as size_t,
    );
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero((*internpix).initialized as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present((*internpix).pixel_iterator.is_null())
    {
        DestroyPixelIterator((*internpix).pixel_iterator);
    }
    (*internpix).pixel_iterator = pixel_it;
    (*internpix).initialized = true;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = PixelGetIteratorRow((*internpix).pixel_iterator)
        as ::core::ffi::c_long as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_setIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut row: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut row,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = PixelSetIteratorRow((*internpix).pixel_iterator, row as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickpixeliterator_exception(
            (*internpix).pixel_iterator,
            b"Unable to set iterator row\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn s_pixelwands_to_zval(
    mut wand_array: *mut *mut PixelWand,
    mut num_wands: ::core::ffi::c_ulong,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut obj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_ulong = 0;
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
    i = 0 as ::core::ffi::c_ulong;
    while i < num_wands {
        object_init_ex(&raw mut obj, php_imagickpixel_sc_entry);
        internp = php_imagickpixel_fetch_object(obj.value.obj as *mut zend_object);
        (*internp).initialized_via_iterator = true;
        php_imagick_replace_pixelwand(internp, *wand_array.offset(i as isize));
        add_next_index_zval(return_value, &raw mut obj);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getPreviousIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut wand_array: *mut *mut PixelWand = ::core::ptr::null_mut::<*mut PixelWand>();
    let mut num_wands: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    wand_array = PixelGetPreviousIteratorRow(
        (*internpix).pixel_iterator,
        &raw mut num_wands,
    );
    if php_zend_type_core::ptr_is_absent(wand_array.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    s_pixelwands_to_zval(wand_array, num_wands as ::core::ffi::c_ulong, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getCurrentIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut wand_array: *mut *mut PixelWand = ::core::ptr::null_mut::<*mut PixelWand>();
    let mut num_wands: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    wand_array = PixelGetCurrentIteratorRow(
        (*internpix).pixel_iterator,
        &raw mut num_wands,
    );
    if php_zend_type_core::ptr_is_absent(wand_array.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    s_pixelwands_to_zval(wand_array, num_wands as ::core::ffi::c_ulong, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut num_wands: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelGetNextIteratorRow((*internpix).pixel_iterator, &raw mut num_wands);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getNextIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut wand_array: *mut *mut PixelWand = ::core::ptr::null_mut::<*mut PixelWand>();
    let mut num_wands: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    wand_array = PixelGetNextIteratorRow(
        (*internpix).pixel_iterator,
        &raw mut num_wands,
    );
    if php_zend_type_core::ptr_is_absent(wand_array.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    s_pixelwands_to_zval(wand_array, num_wands as ::core::ffi::c_ulong, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_clear(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ClearPixelIterator((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_valid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internpix = php_imagickpixeliterator_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if PixelSetIteratorRow(
        (*internpix).pixel_iterator,
        PixelGetIteratorRow((*internpix).pixel_iterator),
    ) as u64 != 0
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
