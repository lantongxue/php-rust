// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getpid() -> __pid_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(
        p: *mut ::core::ffi::c_void,
        len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn kill(__pid: __pid_t, __sig: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sigemptyset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn sigaction(
        __sig: ::core::ffi::c_int,
        __act: *const sigaction,
        __oact: *mut sigaction,
    ) -> ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    static mut apcu_globals: zend_apcu_globals;
    static mut apc_user_cache: *mut _apc_cache_t;
    fn apc_sma_detach(sma: *mut apc_sma_t);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __uid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type pid_t = __pid_t;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
pub type sigset_t = __sigset_t;
pub type __pthread_rwlock_arch_t = php_zend_layout::PthreadRwlockArch;
pub type pthread_rwlock_t = php_zend_layout::PthreadRwlock<__pthread_rwlock_arch_t>;
pub type __sigval_t = sigval;
pub type sigval = php_zend_layout::Sigval;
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
pub type siginfo_t = php_zend_layout::Siginfo<C2RustUnnamed_15>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V11<C2RustUnnamed_24, C2RustUnnamed_23, C2RustUnnamed_22, C2RustUnnamed_21, C2RustUnnamed_18, C2RustUnnamed_17, C2RustUnnamed_16>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V9;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V5;
pub type C2RustUnnamed_18 = php_zend_layout::C2rustunnamed18V3<C2RustUnnamed_19>;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19V3<C2RustUnnamed_20, __uint32_t>;
pub type C2RustUnnamed_20 = php_zend_layout::C2rustunnamed20V4;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21V4<__pid_t, __uid_t, __clock_t>;
pub type C2RustUnnamed_22 = php_zend_layout::C2rustunnamed22V4<__pid_t, __uid_t, __sigval_t>;
pub type C2RustUnnamed_23 = php_zend_layout::C2rustunnamed23V2<__sigval_t>;
pub type C2RustUnnamed_24 = php_zend_layout::C2rustunnamed24V2<__pid_t, __uid_t>;
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
pub type sigaction = php_zend_layout::Sigaction<C2RustUnnamed_25, __sigset_t>;
pub type C2RustUnnamed_25 = php_zend_layout::C2rustunnamed25V3<__sighandler_t, siginfo_t>;
pub type zend_bool = bool;
pub type apc_serialize_t = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const zval,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type apc_unserialize_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut ::core::ffi::c_uchar,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type apc_serializer_t = php_zend_layout::ApcSerializer<apc_serialize_t, apc_unserialize_t>;
pub type _zend_apcu_globals = php_zend_layout::ZendApcuGlobals<time_t>;
pub type zend_apcu_globals = _zend_apcu_globals;
pub type _apc_cache_t = php_zend_layout::ApcCache<apc_cache_header_t, uintptr_t, apc_sma_t, apc_serializer_t>;
pub type apc_sma_t = _apc_sma_t;
pub type _apc_sma_t = php_zend_layout::ApcSma<apc_sma_expunge_f>;
pub type apc_sma_expunge_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> zend_bool,
>;
pub type apc_cache_header_t = _apc_cache_header_t;
pub type _apc_cache_header_t = php_zend_layout::ApcCacheHeader<apc_lock_t, time_t, apc_cache_slam_key_t, uintptr_t>;
pub type apc_cache_slam_key_t = php_zend_layout::ApcCacheSlamKey<time_t, pid_t>;
pub type apc_lock_t = pthread_rwlock_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct apc_signal_entry_t {
    pub signo: ::core::ffi::c_int,
    pub siginfo: ::core::ffi::c_int,
    pub handler: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct apc_signal_info_t {
    pub installed: ::core::ffi::c_int,
    pub prev: *mut *mut apc_signal_entry_t,
}
pub type apc_cache_t = _apc_cache_t;
pub const SA_SIGINFO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SA_RESETHAND: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const SA_ONESHOT: ::core::ffi::c_uint = SA_RESETHAND;
static mut apc_signal_info: apc_signal_info_t = apc_signal_info_t {
    installed: 0 as ::core::ffi::c_int,
    prev: ::core::ptr::null::<*mut apc_signal_entry_t>() as *mut *mut apc_signal_entry_t,
};
unsafe extern "C" fn apc_core_unmap(
    mut signo: ::core::ffi::c_int,
    mut siginfo: *mut siginfo_t,
    mut context: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_present(apc_user_cache.is_null()) {
        apc_sma_detach((*apc_user_cache).sma);
    }
    apc_rehandle_signal(signo, siginfo, context);
    kill(getpid(), signo);
}
unsafe extern "C" fn apc_rehandle_signal(
    mut signo: ::core::ffi::c_int,
    mut siginfo: *mut siginfo_t,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut p_sig: apc_signal_entry_t = apc_signal_entry_t {
        signo: 0 as ::core::ffi::c_int,
        siginfo: 0,
        handler: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    i = 0 as ::core::ffi::c_int;
    while i < apc_signal_info.installed && p_sig.signo != signo {
        p_sig = **apc_signal_info.prev.offset(i as isize);
        if p_sig.signo == signo {
            if php_zend_type_core::value_is_nonzero(p_sig.siginfo) {
                Some(
                        ::core::mem::transmute::<
                            *mut ::core::ffi::c_void,
                            Option<
                                unsafe extern "C" fn(
                                    ::core::ffi::c_int,
                                    *mut siginfo_t,
                                    *mut ::core::ffi::c_void,
                                ) -> (),
                            >,
                        >(p_sig.handler)
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(signo, siginfo, context);
            } else {
                Some(
                        ::core::mem::transmute::<
                            *mut ::core::ffi::c_void,
                            Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
                        >(p_sig.handler)
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(signo);
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn apc_register_signal(
    mut signo: ::core::ffi::c_int,
    mut handler: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
) -> ::core::ffi::c_int {
    let mut sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_25 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    let mut p_sig: apc_signal_entry_t = apc_signal_entry_t {
        signo: 0 as ::core::ffi::c_int,
        siginfo: 0,
        handler: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if sigaction(signo, ::core::ptr::null::<sigaction>(), &raw mut sa)
        == 0 as ::core::ffi::c_int
    {
        if ::core::mem::transmute::<
            __sighandler_t,
            *mut ::core::ffi::c_void,
        >(sa.__sigaction_handler.sa_handler)
            == ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut siginfo_t,
                        *mut ::core::ffi::c_void,
                    ) -> (),
                >,
                *mut ::core::ffi::c_void,
            >(handler)
        {
            return SUCCESS as ::core::ffi::c_int;
        }
        if sa.__sigaction_handler.sa_handler
            != ::core::mem::transmute::<
                isize,
                __sighandler_t,
            >(-(1 as ::core::ffi::c_int) as isize)
            && sa.__sigaction_handler.sa_handler.is_some()
            && sa.__sigaction_handler.sa_handler
                != ::core::mem::transmute::<
                    isize,
                    __sighandler_t,
                >(1 as ::core::ffi::c_int as isize)
        {
            p_sig.signo = signo;
            p_sig.siginfo = (sa.sa_flags & SA_SIGINFO == SA_SIGINFO)
                as ::core::ffi::c_int;
            p_sig.handler = ::core::mem::transmute::<
                __sighandler_t,
                *mut ::core::ffi::c_void,
            >(sa.__sigaction_handler.sa_handler);
            apc_signal_info.prev = (if true {
                __zend_realloc(
                    apc_signal_info.prev as *mut ::core::ffi::c_void,
                    ((apc_signal_info.installed + 1 as ::core::ffi::c_int) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut apc_signal_entry_t>() as size_t,
                        ),
                )
            } else {
                _erealloc(
                    apc_signal_info.prev as *mut ::core::ffi::c_void,
                    ((apc_signal_info.installed + 1 as ::core::ffi::c_int) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut apc_signal_entry_t>() as size_t,
                        ),
                )
            }) as *mut *mut apc_signal_entry_t;
            let ref mut fresh0 = *apc_signal_info
                .prev
                .offset(apc_signal_info.installed as isize);
            *fresh0 = (if true {
                __zend_malloc(::core::mem::size_of::<apc_signal_entry_t>() as size_t)
            } else if false {
                if ::core::mem::size_of::<apc_signal_entry_t>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<apc_signal_entry_t>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<apc_signal_entry_t>() as size_t,
                    )
                } else {
                    _emalloc_huge(::core::mem::size_of::<apc_signal_entry_t>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<apc_signal_entry_t>() as size_t)
            }) as *mut apc_signal_entry_t;
            let fresh1 = apc_signal_info.installed;
            apc_signal_info.installed = apc_signal_info.installed + 1;
            **apc_signal_info.prev.offset(fresh1 as isize) = p_sig;
        } else {
            sigemptyset(&raw mut sa.sa_mask);
            sa.sa_flags = 0 as ::core::ffi::c_int;
            sa.sa_flags |= SA_SIGINFO;
            sa.sa_flags = SA_ONESHOT as ::core::ffi::c_int;
        }
        sa.__sigaction_handler.sa_handler = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            __sighandler_t,
        >(
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut siginfo_t,
                        *mut ::core::ffi::c_void,
                    ) -> (),
                >,
                *mut ::core::ffi::c_void,
            >(handler),
        );
        if sigaction(signo, &raw mut sa, ::core::ptr::null_mut::<sigaction>())
            < 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Error installing apc signal handler for %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                signo,
            );
        }
        return SUCCESS as ::core::ffi::c_int;
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn apc_set_signals() {
    if apc_signal_info.installed == 0 as ::core::ffi::c_int {
        if apcu_globals.coredump_unmap {
            apc_register_signal(
                SIGSEGV,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGABRT,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGFPE,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGILL,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGBUS,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGIOT,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGQUIT,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGSYS,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGTRAP,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGXCPU,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
            apc_register_signal(
                SIGXFSZ,
                Some(
                    apc_core_unmap
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut siginfo_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn apc_shutdown_signals() {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if apc_signal_info.installed > 0 as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
        while i < apc_signal_info.installed {
            free(*apc_signal_info.prev.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
        free(apc_signal_info.prev as *mut ::core::ffi::c_void);
        apc_signal_info.installed = 0 as ::core::ffi::c_int;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const SIGBUS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const SIGSYS: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const SIGXFSZ: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const SIGXCPU: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const SIGIOT: ::core::ffi::c_int = SIGABRT;
pub const SIG_DFL: __sighandler_t = None;
pub const SIGILL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SIGABRT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SIGFPE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const SIGSEGV: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const SIGQUIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SIGTRAP: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
