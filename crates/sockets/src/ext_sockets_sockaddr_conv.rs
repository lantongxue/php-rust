pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __h_errno_location() -> *mut ::core::ffi::c_int;
    fn getaddrinfo(
        __name: *const ::core::ffi::c_char,
        __service: *const ::core::ffi::c_char,
        __req: *const addrinfo,
        __pai: *mut *mut addrinfo,
    ) -> ::core::ffi::c_int;
    fn freeaddrinfo(__ai: *mut addrinfo);
    static mut sockets_globals: zend_sockets_globals;
    fn sockets_strerror(error: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn inet_pton(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn php_string_to_if_index(
        val: *const ::core::ffi::c_char,
        out: *mut ::core::ffi::c_uint,
    ) -> zend_result;
    fn php_network_gethostbyname(name: *const ::core::ffi::c_char) -> *mut hostent;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __socklen_t = ::core::ffi::c_uint;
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
pub type socklen_t = __socklen_t;
pub type sa_family_t = ::core::ffi::c_ushort;
pub type sockaddr = php_zend_layout::Sockaddr<sa_family_t>;
pub type sockaddr_storage = php_zend_layout::SockaddrStorage<sa_family_t>;
pub type sockaddr_in6 = php_zend_layout::SockaddrIn6<sa_family_t, in_port_t, in6_addr>;
pub type in6_addr = php_zend_layout::In6Addr<C2RustUnnamed_15>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V7;
pub type in_port_t = uint16_t;
pub type sockaddr_in = php_zend_layout::SockaddrIn<sa_family_t, in_port_t, in_addr>;
pub type in_addr = php_zend_layout::InAddr<in_addr_t>;
pub type in_addr_t = uint32_t;
pub type hostent = php_zend_layout::Hostent;
pub type addrinfo = php_zend_layout::Addrinfo<socklen_t, sockaddr>;
pub type php_sockaddr_storage = sockaddr_storage;
pub type PHP_SOCKET = ::core::ffi::c_int;
pub type php_socket = php_zend_layout::PhpSocket<zval, PHP_SOCKET, zend_object>;
pub type _zend_sockets_globals = php_zend_layout::ZendSocketsGlobals;
pub type zend_sockets_globals = _zend_sockets_globals;
pub const IS_LONG: ::core::ffi::c_int = 4;
#[inline(always)]
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0 as uint8_t;
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
) -> uint8_t {
    return is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<bool>(),
    );
}
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const AI_V4MAPPED: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const AI_ADDRCONFIG: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_set_inet6_addr(
    mut sin6: *mut sockaddr_in6,
    mut string: *mut zend_string,
    mut php_sock: *mut php_socket,
) -> ::core::ffi::c_int {
    let mut tmp: in6_addr = in6_addr {
        __in6_u: C2RustUnnamed_15 {
            __u6_addr8: [0; 16],
        },
    };
    let mut hints: addrinfo = addrinfo {
        ai_flags: 0,
        ai_family: 0,
        ai_socktype: 0,
        ai_protocol: 0,
        ai_addrlen: 0,
        ai_addr: ::core::ptr::null_mut::<sockaddr>(),
        ai_canonname: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ai_next: ::core::ptr::null_mut::<addrinfo>(),
    };
    let mut addrinfo: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut scope: *mut ::core::ffi::c_char = strchr(
        &raw mut (*string).val as *mut ::core::ffi::c_char,
        '%' as i32,
    );
    if inet_pton(
        AF_INET6,
        &raw mut (*string).val as *mut ::core::ffi::c_char,
        &raw mut tmp as *mut ::core::ffi::c_void,
    ) != 0
    {
        memcpy(
            &raw mut (*sin6).sin6_addr.__in6_u.__u6_addr8 as *mut ::core::ffi::c_void,
            &raw mut tmp.__in6_u.__u6_addr8 as *const ::core::ffi::c_void,
            ::core::mem::size_of::<in6_addr>() as size_t,
        );
    } else {
        memset(
            &raw mut hints as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<addrinfo>() as size_t,
        );
        hints.ai_family = AF_INET6;
        hints.ai_flags = AI_V4MAPPED | AI_ADDRCONFIG;
        getaddrinfo(
            &raw mut (*string).val as *mut ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            &raw mut hints,
            &raw mut addrinfo,
        );
        if php_zend_type_core::ptr_is_absent(addrinfo.is_null()) {
            let mut _err: ::core::ffi::c_int = -(10000 as ::core::ffi::c_int)
                - *__h_errno_location();
            (*php_sock).error = _err;
            sockets_globals.last_error = _err;
            if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Host lookup failed\0" as *const u8 as *const ::core::ffi::c_char,
                    _err,
                    sockets_strerror(_err),
                );
            }
            return 0 as ::core::ffi::c_int;
        }
        if (*addrinfo).ai_family != PF_INET6
            || (*addrinfo).ai_addrlen as usize
                != ::core::mem::size_of::<sockaddr_in6>() as usize
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Host lookup failed: Non AF_INET6 domain returned on AF_INET6 socket\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            freeaddrinfo(addrinfo);
            return 0 as ::core::ffi::c_int;
        }
        memcpy(
            &raw mut (*sin6).sin6_addr.__in6_u.__u6_addr8 as *mut ::core::ffi::c_void,
            &raw mut (*((*addrinfo).ai_addr as *mut sockaddr_in6))
                .sin6_addr
                .__in6_u
                .__u6_addr8 as *mut uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<in6_addr>() as size_t,
        );
        freeaddrinfo(addrinfo);
    }
    if php_zend_type_core::ptr_is_present(scope.is_null()) {
        let mut lval: zend_long = 0 as zend_long;
        let mut dval: ::core::ffi::c_double = 0 as ::core::ffi::c_int
            as ::core::ffi::c_double;
        let mut scope_id: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        scope = scope.offset(1);
        if IS_LONG
            == is_numeric_string(
                scope,
                strlen(scope),
                &raw mut lval,
                &raw mut dval,
                false,
            ) as ::core::ffi::c_int
        {
            if php_zend_type_core::value_is_positive(lval) && lval as zend_ulong <= UINT_MAX as zend_ulong {
                scope_id = lval as ::core::ffi::c_uint;
            }
        } else {
            php_string_to_if_index(scope, &raw mut scope_id);
        }
        (*sin6).sin6_scope_id = scope_id as uint32_t;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_set_inet_addr(
    mut sin: *mut sockaddr_in,
    mut string: *mut zend_string,
    mut php_sock: *mut php_socket,
) -> ::core::ffi::c_int {
    let mut tmp: in_addr = in_addr { s_addr: 0 };
    let mut host_entry: *mut hostent = ::core::ptr::null_mut::<hostent>();
    if inet_pton(
        AF_INET,
        &raw mut (*string).val as *mut ::core::ffi::c_char,
        &raw mut tmp as *mut ::core::ffi::c_void,
    ) != 0
    {
        (*sin).sin_addr.s_addr = tmp.s_addr;
    } else {
        if (*string).len > MAXFQDNLEN as size_t
            || {
                host_entry = php_network_gethostbyname(
                    &raw mut (*string).val as *mut ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_absent(host_entry.is_null())
            }
        {
            let mut _err: ::core::ffi::c_int = -(10000 as ::core::ffi::c_int)
                - *__h_errno_location();
            (*php_sock).error = _err;
            sockets_globals.last_error = _err;
            if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Host lookup failed\0" as *const u8 as *const ::core::ffi::c_char,
                    _err,
                    sockets_strerror(_err),
                );
            }
            return 0 as ::core::ffi::c_int;
        }
        if (*host_entry).h_addrtype != AF_INET {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Host lookup failed: Non AF_INET domain returned on AF_INET socket\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
        }
        memcpy(
            &raw mut (*sin).sin_addr.s_addr as *mut ::core::ffi::c_void,
            *(*host_entry).h_addr_list.offset(0 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_void,
            (*host_entry).h_length as size_t,
        );
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_set_inet46_addr(
    mut ss: *mut php_sockaddr_storage,
    mut ss_len: *mut socklen_t,
    mut string: *mut zend_string,
    mut php_sock: *mut php_socket,
) -> ::core::ffi::c_int {
    if (*php_sock).type_0 == AF_INET {
        let mut t: sockaddr_in = sockaddr_in {
            sin_family: 0 as sa_family_t,
            sin_port: 0,
            sin_addr: in_addr { s_addr: 0 },
            sin_zero: [0; 8],
        };
        if php_set_inet_addr(&raw mut t, string, php_sock) != 0 {
            memcpy(
                ss as *mut ::core::ffi::c_void,
                &raw mut t as *const ::core::ffi::c_void,
                ::core::mem::size_of::<sockaddr_in>() as size_t,
            );
            (*ss).ss_family = AF_INET as sa_family_t;
            *ss_len = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
            return 1 as ::core::ffi::c_int;
        }
    } else if (*php_sock).type_0 == AF_INET6 {
        let mut t_0: sockaddr_in6 = sockaddr_in6 {
            sin6_family: 0 as sa_family_t,
            sin6_port: 0,
            sin6_flowinfo: 0,
            sin6_addr: in6_addr {
                __in6_u: C2RustUnnamed_15 {
                    __u6_addr8: [0; 16],
                },
            },
            sin6_scope_id: 0,
        };
        if php_set_inet6_addr(&raw mut t_0, string, php_sock) != 0 {
            memcpy(
                ss as *mut ::core::ffi::c_void,
                &raw mut t_0 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<sockaddr_in6>() as size_t,
            );
            (*ss).ss_family = AF_INET6 as sa_family_t;
            *ss_len = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
            return 1 as ::core::ffi::c_int;
        }
    } else {
        zend_value_error(
            b"IP address used in the context of an unexpected type of socket\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const MAXFQDNLEN: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
