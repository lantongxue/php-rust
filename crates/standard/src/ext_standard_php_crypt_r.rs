// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn explicit_bzero(__s: *mut ::core::ffi::c_void, __n: size_t);
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn _crypt_extended_init();
    fn PHP_MD5InitArgs(context: *mut PHP_MD5_CTX, args: *mut HashTable);
    fn PHP_MD5Update(
        ctx: *mut PHP_MD5_CTX,
        data: *const ::core::ffi::c_void,
        size: size_t,
    );
    fn PHP_MD5Final(result: *mut ::core::ffi::c_uchar, ctx: *mut PHP_MD5_CTX);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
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
pub type PHP_MD5_CTX = php_zend_layout::PhpMd5Ctx;
#[no_mangle]
pub unsafe extern "C" fn php_init_crypt_r() {}
#[no_mangle]
pub unsafe extern "C" fn php_shutdown_crypt_r() {}
#[no_mangle]
pub unsafe extern "C" fn _crypt_extended_init_r() {
    static mut initialized: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut current_block_2: u64;
    if php_zend_type_core::value_is_zero(initialized) {
        current_block_2 = 792017965103506125;
    } else {
        current_block_2 = 14155750587950065367;
    }
    match current_block_2 {
        792017965103506125 => {
            initialized = 1 as ::core::ffi::c_int;
            _crypt_extended_init();
        }
        _ => {}
    };
}
pub const MD5_MAGIC: [::core::ffi::c_char; 4] = { const __S: &[u8; 4] = b"$1$\0"; let mut __a = [0 as ::core::ffi::c_char; 4]; let mut __i = 0usize; while __i < 4 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
pub const MD5_MAGIC_LEN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
static mut itoa64: [::core::ffi::c_uchar; 65] = unsafe {
    ::core::mem::transmute::<
        [u8; 65],
        [::core::ffi::c_uchar; 65],
    >(*b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz\0")
};
unsafe extern "C" fn to64(
    mut s: *mut ::core::ffi::c_char,
    mut v: int32_t,
    mut n: ::core::ffi::c_int,
) {
    loop {
        n -= 1;
        if !(n >= 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh0 = s;
        s = s.offset(1);
        *fresh0 = itoa64[(v & 0x3f as int32_t) as usize] as ::core::ffi::c_char;
        v >>= 6 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_md5_crypt_r(
    mut pw: *const ::core::ffi::c_char,
    mut salt: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    static mut passwd: [::core::ffi::c_char; 120] = [0; 120];
    static mut p: *mut ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char;
    let mut sp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ep: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut final_0: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut i: ::core::ffi::c_uint = 0;
    let mut sl: ::core::ffi::c_uint = 0;
    let mut pwl: ::core::ffi::c_uint = 0;
    let mut ctx: PHP_MD5_CTX = PHP_MD5_CTX {
        lo: 0,
        hi: 0,
        a: 0,
        b: 0,
        c: 0,
        d: 0,
        buffer: [0; 64],
        block: [0; 16],
    };
    let mut ctx1: PHP_MD5_CTX = PHP_MD5_CTX {
        lo: 0,
        hi: 0,
        a: 0,
        b: 0,
        c: 0,
        d: 0,
        buffer: [0; 64],
        block: [0; 16],
    };
    let mut l: uint32_t = 0;
    let mut pl: ::core::ffi::c_int = 0;
    pwl = strlen(pw) as ::core::ffi::c_uint;
    sp = salt;
    let mut current_block_2: u64;
    if strncmp(sp, MD5_MAGIC.as_ptr(), MD5_MAGIC_LEN as size_t)
        == 0 as ::core::ffi::c_int
    {
        current_block_2 = 17179679302217393232;
    } else {
        current_block_2 = 820271813250567934;
    }
    match current_block_2 {
        17179679302217393232 => {
            sp = sp.offset(MD5_MAGIC_LEN as isize);
        }
        _ => {}
    }
    ep = sp;
    while *ep as ::core::ffi::c_int != '\0' as i32
        && *ep as ::core::ffi::c_int != '$' as i32
        && ep < sp.offset(8 as ::core::ffi::c_int as isize)
    {
        ep = ep.offset(1);
    }
    sl = ep.offset_from(sp) as ::core::ffi::c_long as ::core::ffi::c_uint;
    PHP_MD5InitArgs(&raw mut ctx, ::core::ptr::null_mut::<HashTable>());
    PHP_MD5Update(
        &raw mut ctx,
        pw as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        pwl as size_t,
    );
    PHP_MD5Update(
        &raw mut ctx,
        MD5_MAGIC.as_ptr() as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        MD5_MAGIC_LEN as size_t,
    );
    PHP_MD5Update(
        &raw mut ctx,
        sp as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        sl as size_t,
    );
    PHP_MD5InitArgs(&raw mut ctx1, ::core::ptr::null_mut::<HashTable>());
    PHP_MD5Update(
        &raw mut ctx1,
        pw as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        pwl as size_t,
    );
    PHP_MD5Update(
        &raw mut ctx1,
        sp as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        sl as size_t,
    );
    PHP_MD5Update(
        &raw mut ctx1,
        pw as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        pwl as size_t,
    );
    PHP_MD5Final(&raw mut final_0 as *mut ::core::ffi::c_uchar, &raw mut ctx1);
    pl = pwl as ::core::ffi::c_int;
    while pl > 0 as ::core::ffi::c_int {
        PHP_MD5Update(
            &raw mut ctx,
            &raw mut final_0 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            (if pl > 16 as ::core::ffi::c_int { 16 as ::core::ffi::c_int } else { pl })
                as ::core::ffi::c_uint as size_t,
        );
        pl -= 16 as ::core::ffi::c_int;
    }
    explicit_bzero(
        &raw mut final_0 as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
    );
    i = pwl;
    while i != 0 as ::core::ffi::c_uint {
        let mut current_block_23: u64;
        if i & 1 as ::core::ffi::c_uint != 0 as ::core::ffi::c_uint {
            current_block_23 = 12124785117276362961;
        } else {
            current_block_23 = 2838571290723028321;
        }
        match current_block_23 {
            2838571290723028321 => {
                PHP_MD5Update(
                    &raw mut ctx,
                    pw as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                    1 as size_t,
                );
            }
            _ => {
                PHP_MD5Update(
                    &raw mut ctx,
                    &raw mut final_0 as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    1 as size_t,
                );
            }
        }
        i >>= 1 as ::core::ffi::c_int;
    }
    memcpy(
        &raw mut passwd as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        MD5_MAGIC.as_ptr() as *const ::core::ffi::c_void,
        MD5_MAGIC_LEN as size_t,
    );
    strlcpy(
        (&raw mut passwd as *mut ::core::ffi::c_char).offset(MD5_MAGIC_LEN as isize),
        sp,
        sl.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
    );
    strcat(
        &raw mut passwd as *mut ::core::ffi::c_char,
        b"$\0" as *const u8 as *const ::core::ffi::c_char,
    );
    PHP_MD5Final(&raw mut final_0 as *mut ::core::ffi::c_uchar, &raw mut ctx);
    i = 0 as ::core::ffi::c_uint;
    while i < 1000 as ::core::ffi::c_uint {
        PHP_MD5InitArgs(&raw mut ctx1, ::core::ptr::null_mut::<HashTable>());
        let mut current_block_33: u64;
        if i & 1 as ::core::ffi::c_uint != 0 as ::core::ffi::c_uint {
            current_block_33 = 14763689060501151050;
        } else {
            current_block_33 = 15925075030174552612;
        }
        match current_block_33 {
            15925075030174552612 => {
                PHP_MD5Update(
                    &raw mut ctx1,
                    &raw mut final_0 as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    16 as size_t,
                );
            }
            _ => {
                PHP_MD5Update(
                    &raw mut ctx1,
                    pw as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                    pwl as size_t,
                );
            }
        }
        let mut current_block_35: u64;
        if i.wrapping_rem(3 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint {
            current_block_35 = 5689316957504528238;
        } else {
            current_block_35 = 8693738493027456495;
        }
        match current_block_35 {
            5689316957504528238 => {
                PHP_MD5Update(
                    &raw mut ctx1,
                    sp as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                    sl as size_t,
                );
            }
            _ => {}
        }
        let mut current_block_37: u64;
        if i.wrapping_rem(7 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint {
            current_block_37 = 17281240262373992796;
        } else {
            current_block_37 = 652864300344834934;
        }
        match current_block_37 {
            17281240262373992796 => {
                PHP_MD5Update(
                    &raw mut ctx1,
                    pw as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                    pwl as size_t,
                );
            }
            _ => {}
        }
        let mut current_block_40: u64;
        if i & 1 as ::core::ffi::c_uint != 0 as ::core::ffi::c_uint {
            current_block_40 = 11913429853522160501;
        } else {
            current_block_40 = 17500079516916021833;
        }
        match current_block_40 {
            17500079516916021833 => {
                PHP_MD5Update(
                    &raw mut ctx1,
                    pw as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
                    pwl as size_t,
                );
            }
            _ => {
                PHP_MD5Update(
                    &raw mut ctx1,
                    &raw mut final_0 as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    16 as size_t,
                );
            }
        }
        PHP_MD5Final(&raw mut final_0 as *mut ::core::ffi::c_uchar, &raw mut ctx1);
        i = i.wrapping_add(1);
    }
    p = (&raw mut passwd as *mut ::core::ffi::c_char)
        .offset(sl as isize)
        .offset(MD5_MAGIC_LEN as isize)
        .offset(1 as ::core::ffi::c_int as isize);
    l = ((final_0[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        << 16 as ::core::ffi::c_int
        | (final_0[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | final_0[12 as ::core::ffi::c_int as usize] as ::core::ffi::c_int) as uint32_t;
    to64(p, l as int32_t, 4 as ::core::ffi::c_int);
    p = p.offset(4 as ::core::ffi::c_int as isize);
    l = ((final_0[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        << 16 as ::core::ffi::c_int
        | (final_0[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | final_0[13 as ::core::ffi::c_int as usize] as ::core::ffi::c_int) as uint32_t;
    to64(p, l as int32_t, 4 as ::core::ffi::c_int);
    p = p.offset(4 as ::core::ffi::c_int as isize);
    l = ((final_0[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        << 16 as ::core::ffi::c_int
        | (final_0[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | final_0[14 as ::core::ffi::c_int as usize] as ::core::ffi::c_int) as uint32_t;
    to64(p, l as int32_t, 4 as ::core::ffi::c_int);
    p = p.offset(4 as ::core::ffi::c_int as isize);
    l = ((final_0[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        << 16 as ::core::ffi::c_int
        | (final_0[9 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | final_0[15 as ::core::ffi::c_int as usize] as ::core::ffi::c_int) as uint32_t;
    to64(p, l as int32_t, 4 as ::core::ffi::c_int);
    p = p.offset(4 as ::core::ffi::c_int as isize);
    l = ((final_0[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
        << 16 as ::core::ffi::c_int
        | (final_0[10 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | final_0[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int) as uint32_t;
    to64(p, l as int32_t, 4 as ::core::ffi::c_int);
    p = p.offset(4 as ::core::ffi::c_int as isize);
    l = final_0[11 as ::core::ffi::c_int as usize] as uint32_t;
    to64(p, l as int32_t, 2 as ::core::ffi::c_int);
    p = p.offset(2 as ::core::ffi::c_int as isize);
    *p = '\0' as i32 as ::core::ffi::c_char;
    explicit_bzero(
        &raw mut final_0 as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
    );
    return &raw mut passwd as *mut ::core::ffi::c_char;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
