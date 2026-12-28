pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn convert_to_long(op: *mut zval);
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    fn ioctl(
        __fd: ::core::ffi::c_int,
        __request: ::core::ffi::c_ulong,
        ...
    ) -> ::core::ffi::c_int;
    fn if_nametoindex(__ifname: *const ::core::ffi::c_char) -> ::core::ffi::c_uint;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    static mut sockets_globals: zend_sockets_globals;
    fn sockets_strerror(error: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn php_set_inet46_addr(
        ss: *mut php_sockaddr_storage,
        ss_len: *mut socklen_t,
        string: *mut zend_string,
        php_sock: *mut php_socket,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __caddr_t = *mut ::core::ffi::c_char;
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
pub type in_port_t = uint16_t;
pub type sockaddr_in = php_zend_layout::SockaddrIn<sa_family_t, in_port_t, in_addr>;
pub type in_addr = php_zend_layout::InAddr<in_addr_t>;
pub type in_addr_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct group_req {
    pub gr_interface: uint32_t,
    pub gr_group: sockaddr_storage,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct group_source_req {
    pub gsr_interface: uint32_t,
    pub gsr_group: sockaddr_storage,
    pub gsr_source: sockaddr_storage,
}
pub type php_sockaddr_storage = sockaddr_storage;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifmap {
    pub mem_start: ::core::ffi::c_ulong,
    pub mem_end: ::core::ffi::c_ulong,
    pub base_addr: ::core::ffi::c_ushort,
    pub irq: ::core::ffi::c_uchar,
    pub dma: ::core::ffi::c_uchar,
    pub port: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifreq {
    pub ifr_ifrn: C2RustUnnamed_16,
    pub ifr_ifru: C2RustUnnamed_15,
}
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V37<sockaddr, ifmap, __caddr_t>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V44;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifconf {
    pub ifc_len: ::core::ffi::c_int,
    pub ifc_ifcu: C2RustUnnamed_17,
}
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V42<__caddr_t, ifreq>;
pub type PHP_SOCKET = ::core::ffi::c_int;
pub type php_socket = php_zend_layout::PhpSocket<zval, PHP_SOCKET, zend_object>;
pub type _zend_sockets_globals = php_zend_layout::ZendSocketsGlobals;
pub type zend_sockets_globals = _zend_sockets_globals;
pub type source_op = ::core::ffi::c_uint;
pub const UNBLOCK_SOURCE: source_op = 3;
pub const BLOCK_SOURCE: source_op = 2;
pub const LEAVE_SOURCE: source_op = 1;
pub const JOIN_SOURCE: source_op = 0;
pub const SIOCGIFNAME: ::core::ffi::c_int = 0x8910 as ::core::ffi::c_int;
pub const SIOCGIFCONF: ::core::ffi::c_int = 0x8912 as ::core::ffi::c_int;
pub const SIOCGIFADDR: ::core::ffi::c_int = 0x8915 as ::core::ffi::c_int;
pub const SIOCGIFINDEX: ::core::ffi::c_int = 0x8933 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        zend_string_release_ex(tmp as *mut zend_string, false);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
    {
        let mut ret: *mut zend_string = (*op).value.str_0 as *mut zend_string;
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return ret;
    } else {
        *tmp = zval_try_get_string_func(op);
        return *tmp;
    };
}
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const INADDR_ANY: in_addr_t = 0 as ::core::ffi::c_int as in_addr_t;
pub const MCAST_JOIN_GROUP: ::core::ffi::c_int = 42;
pub const MCAST_BLOCK_SOURCE: ::core::ffi::c_int = 43;
pub const MCAST_UNBLOCK_SOURCE: ::core::ffi::c_int = 44;
pub const MCAST_LEAVE_GROUP: ::core::ffi::c_int = 45;
pub const MCAST_JOIN_SOURCE_GROUP: ::core::ffi::c_int = 46;
pub const MCAST_LEAVE_SOURCE_GROUP: ::core::ffi::c_int = 47;
pub const IP_MULTICAST_IF: ::core::ffi::c_int = 32;
pub const IP_MULTICAST_TTL: ::core::ffi::c_int = 33;
pub const IP_MULTICAST_LOOP: ::core::ffi::c_int = 34;
pub const IPV6_MULTICAST_IF: ::core::ffi::c_int = 17;
pub const IPV6_MULTICAST_HOPS: ::core::ffi::c_int = 18;
pub const IPV6_MULTICAST_LOOP: ::core::ffi::c_int = 19;
#[no_mangle]
pub unsafe extern "C" fn php_string_to_if_index(
    mut val: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut ind: ::core::ffi::c_uint = 0;
    ind = if_nametoindex(val);
    if ind == 0 as ::core::ffi::c_uint {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No interface with name \"%s\" could be found\0" as *const u8
                as *const ::core::ffi::c_char,
            val,
        );
        return FAILURE;
    } else {
        *out = ind;
        return SUCCESS;
    };
}
unsafe extern "C" fn php_get_if_index_from_zval(
    mut val: *mut zval,
    mut out: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut ret: ::core::ffi::c_int = 0;
    if zval_get_type(val) as ::core::ffi::c_int == IS_LONG {
        if php_zend_type_core::value_is_negative((*val).value.lval)
            || (*val).value.lval as zend_ulong > UINT_MAX as zend_ulong
        {
            zend_value_error(
                b"Index must be between 0 and %u\0" as *const u8
                    as *const ::core::ffi::c_char,
                UINT_MAX,
            );
            return FAILURE;
        }
        *out = (*val).value.lval as ::core::ffi::c_uint;
        ret = SUCCESS as ::core::ffi::c_int;
    } else {
        let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut str: *mut zend_string = zval_try_get_tmp_string(
            val as *mut zval,
            &raw mut tmp_str,
        );
        if php_zend_type_core::ptr_is_absent(str.is_null()) {
            return FAILURE;
        }
        ret = php_string_to_if_index(
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            out,
        ) as ::core::ffi::c_int;
        zend_tmp_string_release(tmp_str);
    }
    return ret as zend_result;
}
unsafe extern "C" fn php_get_if_index_from_array(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut sock: *mut php_socket,
    mut if_index: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    val = zend_hash_str_find(ht, key, strlen(key)) as *mut zval;
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        *if_index = 0 as ::core::ffi::c_uint;
        return SUCCESS;
    }
    return php_get_if_index_from_zval(val, if_index);
}
unsafe extern "C" fn php_get_address_from_array(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut sock: *mut php_socket,
    mut ss: *mut php_sockaddr_storage,
    mut ss_len: *mut socklen_t,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    val = zend_hash_str_find(ht, key, strlen(key)) as *mut zval;
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        zend_value_error(
            b"No key \"%s\" passed in optval\0" as *const u8
                as *const ::core::ffi::c_char,
            key,
        );
        return FAILURE;
    }
    str = zval_try_get_tmp_string(val as *mut zval, &raw mut tmp_str);
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return FAILURE;
    }
    if php_set_inet46_addr(ss, ss_len, str, sock) == 0 {
        zend_tmp_string_release(tmp_str);
        return FAILURE;
    }
    zend_tmp_string_release(tmp_str);
    return SUCCESS;
}
unsafe extern "C" fn php_mcast_option_name(
    mut optname: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    match optname {
        PHP_MCAST_JOIN_GROUP => {
            return b"MCAST_JOIN_GROUP\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_LEAVE_GROUP => {
            return b"MCAST_LEAVE_GROUP\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_BLOCK_SOURCE => {
            return b"MCAST_BLOCK_SOURCE\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_UNBLOCK_SOURCE => {
            return b"MCAST_UNBLOCK_SOURCE\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_JOIN_SOURCE_GROUP => {
            return b"MCAST_JOIN_SOURCE_GROUP\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        PHP_MCAST_LEAVE_SOURCE_GROUP => {
            return b"MCAST_LEAVE_SOURCE_GROUP\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn php_do_mcast_opt(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut arg4: *mut zval,
) -> zend_result {
    let mut current_block: u64;
    let mut opt_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut if_index: ::core::ffi::c_uint = 0;
    let mut retval: ::core::ffi::c_int = 0;
    let mut mcast_req_fun: Option<
        unsafe extern "C" fn(
            *mut php_socket,
            ::core::ffi::c_int,
            *mut sockaddr,
            socklen_t,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    > = None;
    let mut mcast_sreq_fun: Option<
        unsafe extern "C" fn(
            *mut php_socket,
            ::core::ffi::c_int,
            *mut sockaddr,
            socklen_t,
            *mut sockaddr,
            socklen_t,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    > = None;
    match optname {
        PHP_MCAST_JOIN_GROUP => {
            mcast_req_fun = Some(
                php_mcast_join
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 15427931788582360902;
        }
        PHP_MCAST_LEAVE_GROUP => {
            mcast_req_fun = Some(
                php_mcast_leave
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 15427931788582360902;
        }
        PHP_MCAST_BLOCK_SOURCE => {
            mcast_sreq_fun = Some(
                php_mcast_block_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        PHP_MCAST_UNBLOCK_SOURCE => {
            mcast_sreq_fun = Some(
                php_mcast_unblock_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        PHP_MCAST_JOIN_SOURCE_GROUP => {
            mcast_sreq_fun = Some(
                php_mcast_join_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        PHP_MCAST_LEAVE_SOURCE_GROUP => {
            mcast_sreq_fun = Some(
                php_mcast_leave_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        _ => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unexpected option in php_do_mcast_opt (level %d, option %d). This is a bug.\0"
                    as *const u8 as *const ::core::ffi::c_char,
                level,
                optname,
            );
            return FAILURE;
        }
    }
    match current_block {
        15427931788582360902 => {
            let mut group: php_sockaddr_storage = sockaddr_storage {
                ss_family: 0 as sa_family_t,
                __ss_padding: [0; 118],
                __ss_align: 0,
            };
            let mut glen: socklen_t = 0;
            if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                if (zval_get_type(arg4) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
                {
                    zend_argument_type_error(
                        4 as uint32_t,
                        b"must be of type array when argument #3 ($option) is %s, %s given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        php_mcast_option_name(optname),
                        zend_zval_value_name(arg4),
                    );
                    return FAILURE;
                } else {
                    opt_ht = (*(*(*arg4).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*arg4).value.obj as *mut zend_object);
                }
            } else {
                opt_ht = (*arg4).value.arr as *mut HashTable;
            }
            if php_get_address_from_array(
                opt_ht,
                b"group\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut group,
                &raw mut glen,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            if php_get_if_index_from_array(
                opt_ht,
                b"interface\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut if_index,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            retval = mcast_req_fun
                .expect(
                    "non-null function pointer",
                )(php_sock, level, &raw mut group as *mut sockaddr, glen, if_index);
        }
        _ => {
            let mut group_0: php_sockaddr_storage = sockaddr_storage {
                ss_family: 0 as sa_family_t,
                __ss_padding: [0; 118],
                __ss_align: 0,
            };
            let mut source: php_sockaddr_storage = sockaddr_storage {
                ss_family: 0 as sa_family_t,
                __ss_padding: [0; 118],
                __ss_align: 0,
            };
            let mut glen_0: socklen_t = 0;
            let mut slen: socklen_t = 0;
            if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                if (zval_get_type(arg4) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
                {
                    zend_argument_type_error(
                        4 as uint32_t,
                        b"must be of type array when argument #3 ($option) is %s, %s given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        php_mcast_option_name(optname),
                        zend_zval_value_name(arg4),
                    );
                    return FAILURE;
                } else {
                    opt_ht = (*(*(*arg4).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*arg4).value.obj as *mut zend_object);
                }
            } else {
                opt_ht = (*arg4).value.arr as *mut HashTable;
            }
            if php_get_address_from_array(
                opt_ht,
                b"group\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut group_0,
                &raw mut glen_0,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            if php_get_address_from_array(
                opt_ht,
                b"source\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut source,
                &raw mut slen,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            if php_get_if_index_from_array(
                opt_ht,
                b"interface\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut if_index,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            retval = mcast_sreq_fun
                .expect(
                    "non-null function pointer",
                )(
                php_sock,
                level,
                &raw mut group_0 as *mut sockaddr,
                glen_0,
                &raw mut source as *mut sockaddr,
                slen,
                if_index,
            );
        }
    }
    if retval != 0 as ::core::ffi::c_int {
        if retval != -(2 as ::core::ffi::c_int) {
            let mut _err: ::core::ffi::c_int = *__errno_location();
            (*php_sock).error = _err;
            sockets_globals.last_error = _err;
            if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Unable to set socket option\0" as *const u8
                        as *const ::core::ffi::c_char,
                    _err,
                    sockets_strerror(_err),
                );
            }
        }
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_do_setsockopt_ip_mcast(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut arg4: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut if_index: ::core::ffi::c_uint = 0;
    let mut if_addr: in_addr = in_addr { s_addr: 0 };
    let mut opt_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut optlen: socklen_t = 0;
    let mut ipv4_mcast_ttl_lback: ::core::ffi::c_uchar = 0;
    let mut retval: ::core::ffi::c_int = 0;
    match optname {
        PHP_MCAST_JOIN_GROUP
        | PHP_MCAST_LEAVE_GROUP
        | PHP_MCAST_BLOCK_SOURCE
        | PHP_MCAST_UNBLOCK_SOURCE
        | PHP_MCAST_JOIN_SOURCE_GROUP
        | PHP_MCAST_LEAVE_SOURCE_GROUP => {
            if php_do_mcast_opt(php_sock, level, optname, arg4) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int
            } else {
                return SUCCESS as ::core::ffi::c_int
            }
        }
        IP_MULTICAST_IF => {
            if php_get_if_index_from_zval(arg4, &raw mut if_index) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int;
            }
            if php_if_index_to_addr4(if_index, php_sock, &raw mut if_addr)
                as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int;
            }
            opt_ptr = &raw mut if_addr as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<in_addr>() as socklen_t;
            current_block = 8884095853328620665;
        }
        IP_MULTICAST_LOOP => {
            ipv4_mcast_ttl_lback = zend_is_true(arg4) as ::core::ffi::c_uchar;
            current_block = 5982501139675992615;
        }
        IP_MULTICAST_TTL => {
            convert_to_long(arg4 as *mut zval);
            if php_zend_type_core::value_is_negative((*arg4).value.lval)
                || (*arg4).value.lval > 255 as zend_long
            {
                zend_argument_value_error(
                    4 as uint32_t,
                    b"must be between 0 and 255\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            ipv4_mcast_ttl_lback = (*arg4).value.lval as ::core::ffi::c_uchar;
            current_block = 5982501139675992615;
        }
        _ => return 1 as ::core::ffi::c_int,
    }
    match current_block {
        5982501139675992615 => {
            opt_ptr = &raw mut ipv4_mcast_ttl_lback as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<::core::ffi::c_uchar>() as socklen_t;
        }
        _ => {}
    }
    retval = setsockopt(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        level,
        optname,
        opt_ptr,
        optlen,
    );
    if retval != 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to set socket option\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_do_setsockopt_ipv6_mcast(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut arg4: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut if_index: ::core::ffi::c_uint = 0;
    let mut opt_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut optlen: socklen_t = 0;
    let mut ov: ::core::ffi::c_int = 0;
    let mut retval: ::core::ffi::c_int = 0;
    match optname {
        PHP_MCAST_JOIN_GROUP
        | PHP_MCAST_LEAVE_GROUP
        | PHP_MCAST_BLOCK_SOURCE
        | PHP_MCAST_UNBLOCK_SOURCE
        | PHP_MCAST_JOIN_SOURCE_GROUP
        | PHP_MCAST_LEAVE_SOURCE_GROUP => {
            if php_do_mcast_opt(php_sock, level, optname, arg4) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int
            } else {
                return SUCCESS as ::core::ffi::c_int
            }
        }
        IPV6_MULTICAST_IF => {
            if php_get_if_index_from_zval(arg4, &raw mut if_index) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int;
            }
            opt_ptr = &raw mut if_index as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<::core::ffi::c_uint>() as socklen_t;
            current_block = 12950558994478428268;
        }
        IPV6_MULTICAST_LOOP => {
            ov = zend_is_true(arg4) as ::core::ffi::c_int;
            current_block = 3463637828644177818;
        }
        IPV6_MULTICAST_HOPS => {
            convert_to_long(arg4 as *mut zval);
            if (*arg4).value.lval < -(1 as zend_long)
                || (*arg4).value.lval > 255 as zend_long
            {
                zend_argument_value_error(
                    4 as uint32_t,
                    b"must be between -1 and 255\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            ov = (*arg4).value.lval as ::core::ffi::c_int;
            current_block = 3463637828644177818;
        }
        _ => return 1 as ::core::ffi::c_int,
    }
    match current_block {
        3463637828644177818 => {
            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
        }
        _ => {}
    }
    retval = setsockopt(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        level,
        optname,
        opt_ptr,
        optlen,
    );
    if retval != 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to set socket option\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_join(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_join_leave(
        sock,
        level,
        group,
        group_len,
        if_index,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_leave(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_join_leave(
        sock,
        level,
        group,
        group_len,
        if_index,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_join_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        JOIN_SOURCE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_leave_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        LEAVE_SOURCE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_block_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        BLOCK_SOURCE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_unblock_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        UNBLOCK_SOURCE,
    );
}
unsafe extern "C" fn _php_mcast_join_leave(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
    mut join: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut greq: group_req = group_req {
        gr_interface: 0 as uint32_t,
        gr_group: sockaddr_storage {
            ss_family: 0,
            __ss_padding: [0; 118],
            __ss_align: 0,
        },
    };
    memcpy(
        &raw mut greq.gr_group as *mut ::core::ffi::c_void,
        group as *const ::core::ffi::c_void,
        group_len as size_t,
    );
    greq.gr_interface = if_index as uint32_t;
    return setsockopt(
        (*sock).bsd_socket as ::core::ffi::c_int,
        level,
        if php_zend_type_core::value_is_nonzero(join) { MCAST_JOIN_GROUP } else { MCAST_LEAVE_GROUP },
        &raw mut greq as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<group_req>() as socklen_t,
    );
}
unsafe extern "C" fn _php_mcast_source_op(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
    mut sop: source_op,
) -> ::core::ffi::c_int {
    let mut gsreq: group_source_req = group_source_req {
        gsr_interface: 0 as uint32_t,
        gsr_group: sockaddr_storage {
            ss_family: 0,
            __ss_padding: [0; 118],
            __ss_align: 0,
        },
        gsr_source: sockaddr_storage {
            ss_family: 0,
            __ss_padding: [0; 118],
            __ss_align: 0,
        },
    };
    memcpy(
        &raw mut gsreq.gsr_group as *mut ::core::ffi::c_void,
        group as *const ::core::ffi::c_void,
        group_len as size_t,
    );
    memcpy(
        &raw mut gsreq.gsr_source as *mut ::core::ffi::c_void,
        source as *const ::core::ffi::c_void,
        source_len as size_t,
    );
    gsreq.gsr_interface = if_index as uint32_t;
    return setsockopt(
        (*sock).bsd_socket as ::core::ffi::c_int,
        level,
        _php_source_op_to_rfc3678_op(sop),
        &raw mut gsreq as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<group_source_req>() as socklen_t,
    );
}
unsafe extern "C" fn _php_source_op_to_rfc3678_op(
    mut sop: source_op,
) -> ::core::ffi::c_int {
    match sop as ::core::ffi::c_uint {
        0 => return MCAST_JOIN_SOURCE_GROUP,
        1 => return MCAST_LEAVE_SOURCE_GROUP,
        2 => return MCAST_BLOCK_SOURCE,
        3 => return MCAST_UNBLOCK_SOURCE,
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_if_index_to_addr4(
    mut if_index: ::core::ffi::c_uint,
    mut php_sock: *mut php_socket,
    mut out_addr: *mut in_addr,
) -> zend_result {
    let mut if_req: ifreq = ifreq {
        ifr_ifrn: C2RustUnnamed_16 {
            ifrn_name: [0; 16],
        },
        ifr_ifru: C2RustUnnamed_15 {
            ifru_addr: sockaddr {
                sa_family: 0,
                sa_data: [0; 14],
            },
        },
    };
    if if_index == 0 as ::core::ffi::c_uint {
        (*out_addr).s_addr = INADDR_ANY;
        return SUCCESS;
    }
    if_req.ifr_ifru.ifru_ivalue = if_index as ::core::ffi::c_int;
    if ioctl(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        SIOCGIFNAME as ::core::ffi::c_ulong,
        &raw mut if_req,
    ) == -(1 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed obtaining address for interface %u: error %d\0" as *const u8
                as *const ::core::ffi::c_char,
            if_index,
            *__errno_location(),
        );
        return FAILURE;
    }
    if ioctl(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        SIOCGIFADDR as ::core::ffi::c_ulong,
        &raw mut if_req,
    ) == -(1 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed obtaining address for interface %u: error %d\0" as *const u8
                as *const ::core::ffi::c_char,
            if_index,
            *__errno_location(),
        );
        return FAILURE;
    }
    memcpy(
        out_addr as *mut ::core::ffi::c_void,
        &raw mut (*(&raw mut if_req.ifr_ifru.ifru_addr as *mut sockaddr_in)).sin_addr
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<in_addr>() as size_t,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_add4_to_if_index(
    mut addr: *mut in_addr,
    mut php_sock: *mut php_socket,
    mut if_index: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut current_block: u64;
    let mut if_conf: ifconf = ifconf {
        ifc_len: 0 as ::core::ffi::c_int,
        ifc_ifcu: C2RustUnnamed_17 {
            ifcu_buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
    };
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lastsize: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut entry_len: size_t = 0;
    if (*addr).s_addr == INADDR_ANY {
        *if_index = 0 as ::core::ffi::c_uint;
        return SUCCESS;
    }
    loop {
        size = (size as ::core::ffi::c_ulong)
            .wrapping_add(
                (5 as usize).wrapping_mul(::core::mem::size_of::<ifreq>() as usize)
                    as ::core::ffi::c_ulong,
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        buf = _ecalloc(size as size_t, 1 as size_t) as *mut ::core::ffi::c_char;
        if_conf.ifc_len = size;
        if_conf.ifc_ifcu.ifcu_buf = buf as __caddr_t;
        if ioctl(
            (*php_sock).bsd_socket as ::core::ffi::c_int,
            SIOCGIFCONF as ::core::ffi::c_ulong,
            &raw mut if_conf as *mut ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
            && (*__errno_location() != EINVAL || lastsize != 0 as ::core::ffi::c_int)
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed obtaining interfaces list: error %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                *__errno_location(),
            );
            current_block = 12909383462765619861;
            break;
        } else {
            if if_conf.ifc_len == lastsize {
                current_block = 12349973810996921269;
                break;
            }
            lastsize = if_conf.ifc_len;
            _efree(buf as *mut ::core::ffi::c_void);
            buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    match current_block {
        12349973810996921269 => {
            p = if_conf.ifc_ifcu.ifcu_buf as *mut ::core::ffi::c_char;
            loop {
                if !(p < if_conf.ifc_ifcu.ifcu_buf.offset(if_conf.ifc_len as isize)) {
                    current_block = 2719512138335094285;
                    break;
                }
                let mut cur_req: ifreq = ifreq {
                    ifr_ifrn: C2RustUnnamed_16 {
                        ifrn_name: [0; 16],
                    },
                    ifr_ifru: C2RustUnnamed_15 {
                        ifru_addr: sockaddr {
                            sa_family: 0,
                            sa_data: [0; 14],
                        },
                    },
                };
                memcpy(
                    &raw mut cur_req as *mut ::core::ffi::c_void,
                    p as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<ifreq>() as size_t,
                );
                entry_len = (::core::mem::size_of::<sockaddr>() as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                    ) as size_t;
                entry_len = if entry_len > ::core::mem::size_of::<ifreq>() as usize {
                    entry_len
                } else {
                    ::core::mem::size_of::<ifreq>() as size_t
                };
                if (*&raw mut cur_req.ifr_ifru.ifru_addr).sa_family as ::core::ffi::c_int
                    == AF_INET
                    && (*(&raw mut cur_req.ifr_ifru.ifru_addr as *mut sockaddr_in))
                        .sin_addr
                        .s_addr == (*addr).s_addr
                {
                    if ioctl(
                        (*php_sock).bsd_socket as ::core::ffi::c_int,
                        SIOCGIFINDEX as ::core::ffi::c_ulong,
                        &raw mut cur_req as *mut ::core::ffi::c_char,
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Error converting interface name to index: error %d\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *__errno_location(),
                        );
                        current_block = 12909383462765619861;
                        break;
                    } else {
                        *if_index = cur_req.ifr_ifru.ifru_ivalue as ::core::ffi::c_uint;
                        _efree(buf as *mut ::core::ffi::c_void);
                        return SUCCESS;
                    }
                } else {
                    p = p.offset(entry_len as isize);
                }
            }
            match current_block {
                12909383462765619861 => {}
                _ => {
                    let mut addr_str: [::core::ffi::c_char; 17] = [
                        0 as ::core::ffi::c_int as ::core::ffi::c_char,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    ];
                    inet_ntop(
                        AF_INET,
                        addr as *const ::core::ffi::c_void,
                        &raw mut addr_str as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as socklen_t,
                    );
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"The interface with IP address %s was not found\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut addr_str as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
    return FAILURE;
}
pub const PHP_MCAST_JOIN_GROUP: ::core::ffi::c_int = MCAST_JOIN_GROUP;
pub const PHP_MCAST_LEAVE_GROUP: ::core::ffi::c_int = MCAST_LEAVE_GROUP;
pub const PHP_MCAST_BLOCK_SOURCE: ::core::ffi::c_int = MCAST_BLOCK_SOURCE;
pub const PHP_MCAST_UNBLOCK_SOURCE: ::core::ffi::c_int = MCAST_UNBLOCK_SOURCE;
pub const PHP_MCAST_JOIN_SOURCE_GROUP: ::core::ffi::c_int = MCAST_JOIN_SOURCE_GROUP;
pub const PHP_MCAST_LEAVE_SOURCE_GROUP: ::core::ffi::c_int = MCAST_LEAVE_SOURCE_GROUP;
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
