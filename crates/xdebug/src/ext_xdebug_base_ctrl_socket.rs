pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
#[repr(C)]
pub struct sockaddr_x25 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ns {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_iso {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ipx {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_inarp {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_eon {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_dl {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ax25 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_at {
    _private: [u8; 0],
}
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    static mut stdout: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn select(
        __nfds: ::core::ffi::c_int,
        __readfds: *mut fd_set,
        __writefds: *mut fd_set,
        __exceptfds: *mut fd_set,
        __timeout: *mut timeval,
    ) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn getpid() -> __pid_t;
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bind(
        __fd: ::core::ffi::c_int,
        __addr: __CONST_SOCKADDR_ARG,
        __len: socklen_t,
    ) -> ::core::ffi::c_int;
    fn listen(__fd: ::core::ffi::c_int, __n: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn accept(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __addr_len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_get_pid() -> zend_ulong;
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_get_nanotime() -> uint64_t;
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_cmd_arg_dtor(arg: *mut xdebug_dbgp_arg);
    fn xdebug_cmd_parse(
        line: *const ::core::ffi::c_char,
        cmd: *mut *mut ::core::ffi::c_char,
        ret_args: *mut *mut xdebug_dbgp_arg,
    ) -> ::core::ffi::c_int;
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn xdebug_xml_node_init_ex(
        tag: *const ::core::ffi::c_char,
        free_tag: ::core::ffi::c_int,
    ) -> *mut xdebug_xml_node;
    fn xdebug_xml_add_attribute_exl(
        xml: *mut xdebug_xml_node,
        attribute: *const ::core::ffi::c_char,
        attribute_len: size_t,
        value: *const ::core::ffi::c_char,
        value_len: size_t,
        free_name: ::core::ffi::c_int,
        free_value: ::core::ffi::c_int,
    );
    fn xdebug_xml_add_child(xml: *mut xdebug_xml_node, child: *mut xdebug_xml_node);
    fn xdebug_xml_add_text(xml: *mut xdebug_xml_node, text: *mut ::core::ffi::c_char);
    fn xdebug_xml_return_node(node: *mut xdebug_xml_node, output: *mut xdebug_str);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type off64_t = __off64_t;
pub type ssize_t = __ssize_t;
pub type int64_t = __int64_t;
pub type timeval = php_zend_layout::Timeval;
pub type __fd_mask = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fd_set {
    pub fds_bits: [__fd_mask; 16],
}
pub type socklen_t = __socklen_t;
pub type __socket_type = ::core::ffi::c_uint;
pub const SOCK_NONBLOCK: __socket_type = 2048;
pub const SOCK_CLOEXEC: __socket_type = 524288;
pub const SOCK_PACKET: __socket_type = 10;
pub const SOCK_DCCP: __socket_type = 6;
pub const SOCK_SEQPACKET: __socket_type = 5;
pub const SOCK_RDM: __socket_type = 4;
pub const SOCK_RAW: __socket_type = 3;
pub const SOCK_DGRAM: __socket_type = 2;
pub const SOCK_STREAM: __socket_type = 1;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union __SOCKADDR_ARG {
    pub __sockaddr__: *mut sockaddr,
    pub __sockaddr_at__: *mut sockaddr_at,
    pub __sockaddr_ax25__: *mut sockaddr_ax25,
    pub __sockaddr_dl__: *mut sockaddr_dl,
    pub __sockaddr_eon__: *mut sockaddr_eon,
    pub __sockaddr_in__: *mut sockaddr_in,
    pub __sockaddr_in6__: *mut sockaddr_in6,
    pub __sockaddr_inarp__: *mut sockaddr_inarp,
    pub __sockaddr_ipx__: *mut sockaddr_ipx,
    pub __sockaddr_iso__: *mut sockaddr_iso,
    pub __sockaddr_ns__: *mut sockaddr_ns,
    pub __sockaddr_un__: *mut sockaddr_un,
    pub __sockaddr_x25__: *mut sockaddr_x25,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_un {
    pub sun_family: sa_family_t,
    pub sun_path: [::core::ffi::c_char; 108],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in6 {
    pub sin6_family: sa_family_t,
    pub sin6_port: in_port_t,
    pub sin6_flowinfo: uint32_t,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: uint32_t,
}
pub type uint32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __in6_u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub __u6_addr8: [uint8_t; 16],
    pub __u6_addr16: [uint16_t; 8],
    pub __u6_addr32: [uint32_t; 4],
}
pub type uint16_t = __uint16_t;
pub type uint8_t = __uint8_t;
pub type in_port_t = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: in_port_t,
    pub sin_addr: in_addr,
    pub sin_zero: [::core::ffi::c_uchar; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in_addr {
    pub s_addr: in_addr_t,
}
pub type in_addr_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union __CONST_SOCKADDR_ARG {
    pub __sockaddr__: *const sockaddr,
    pub __sockaddr_at__: *const sockaddr_at,
    pub __sockaddr_ax25__: *const sockaddr_ax25,
    pub __sockaddr_dl__: *const sockaddr_dl,
    pub __sockaddr_eon__: *const sockaddr_eon,
    pub __sockaddr_in__: *const sockaddr_in,
    pub __sockaddr_in6__: *const sockaddr_in6,
    pub __sockaddr_inarp__: *const sockaddr_inarp,
    pub __sockaddr_ipx__: *const sockaddr_ipx,
    pub __sockaddr_iso__: *const sockaddr_iso,
    pub __sockaddr_ns__: *const sockaddr_ns,
    pub __sockaddr_un__: *const sockaddr_un,
    pub __sockaddr_x25__: *const sockaddr_x25,
}
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_handlers {
    pub offset: ::core::ffi::c_int,
    pub free_obj: zend_object_free_obj_t,
    pub dtor_obj: zend_object_dtor_obj_t,
    pub clone_obj: zend_object_clone_obj_t,
    pub clone_obj_with: zend_object_clone_obj_with_t,
    pub read_property: zend_object_read_property_t,
    pub write_property: zend_object_write_property_t,
    pub read_dimension: zend_object_read_dimension_t,
    pub write_dimension: zend_object_write_dimension_t,
    pub get_property_ptr_ptr: zend_object_get_property_ptr_ptr_t,
    pub has_property: zend_object_has_property_t,
    pub unset_property: zend_object_unset_property_t,
    pub has_dimension: zend_object_has_dimension_t,
    pub unset_dimension: zend_object_unset_dimension_t,
    pub get_properties: zend_object_get_properties_t,
    pub get_method: zend_object_get_method_t,
    pub get_constructor: zend_object_get_constructor_t,
    pub get_class_name: zend_object_get_class_name_t,
    pub cast_object: zend_object_cast_t,
    pub count_elements: zend_object_count_elements_t,
    pub get_debug_info: zend_object_get_debug_info_t,
    pub get_closure: zend_object_get_closure_t,
    pub get_gc: zend_object_get_gc_t,
    pub do_operation: zend_object_do_operation_t,
    pub compare: zend_object_compare_t,
    pub get_properties_for: zend_object_get_properties_for_t,
}
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = _zend_object;
pub type _zend_object = php_zend_layout::ZendObject<zend_class_entry, zend_object_handlers, HashTable, zval>;
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_1,
    pub u2: C2RustUnnamed_0,
}
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_3 = php_zend_layout::ZvalU1Extra;
pub type zend_value = _zend_value;
pub type _zend_value = php_zend_layout::ZendValue<zend_refcounted, zend_string, zend_array, zend_object, zend_resource, zend_reference, zend_ast_ref, zval, zend_class_entry, zend_function>;
pub type C2RustUnnamed_4 = php_zend_layout::ZendValueWw;
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_15,
    pub op_array: zend_op_array,
    pub internal_function: zend_internal_function,
}
pub type zend_internal_function = _zend_internal_function;
pub type _zend_internal_function = php_zend_layout::ZendInternalFunction<zend_string, zend_class_entry, zend_function, zend_internal_arg_info, HashTable, zend_property_info, zif_handler, _zend_module_entry, zend_frameless_function_info>;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::ZendModuleEntry<_zend_ini_entry, _zend_module_dep, _zend_function_entry, zend_result>;
pub type zend_module_entry = _zend_module_entry;
pub type _zend_function_entry = php_zend_layout::ZendFunctionEntry<zif_handler, _zend_internal_arg_info, zend_frameless_function_info>;
pub type _zend_internal_arg_info = php_zend_layout::ZendInternalArgInfo<zend_type>;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_execute_data = _zend_execute_data;
pub type _zend_execute_data = php_zend_layout::ZendExecuteData<zend_op, zval, zend_function, zend_array>;
pub type zend_array = _zend_array;
pub type _zend_array = php_zend_layout::ZendArray<Bucket, zval>;
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
pub type C2RustUnnamed_5 = php_zend_layout::ZendArrayData<Bucket, zval>;
pub type Bucket = _Bucket;
pub type _Bucket = php_zend_layout::ZendBucket<zval, zend_string>;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_6 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_8 = php_zend_layout::ZendArrayUV;
pub type zend_op = _zend_op;
pub type _zend_op = php_zend_layout::ZendOp<zend_vm_opcode_handler_t, znode_op>;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
pub type _zend_property_info = php_zend_layout::ZendPropertyInfo<zend_string, HashTable, zend_class_entry, zend_type, zend_function>;
pub type zend_class_entry = _zend_class_entry;
pub type _zend_class_entry = php_zend_layout::ZendClassEntry<zend_string, zval, HashTable, zend_class_mutable_data, zend_error_info, zend_type, zend_function, zend_object_handlers, zend_class_iterator_funcs, zend_class_arrayaccess_funcs, zend_result, zend_serialize_data, zend_unserialize_data, zend_class_name, zend_trait_alias, zend_trait_precedence, _zend_function_entry, _zend_module_entry>;
pub type C2RustUnnamed_9 = php_zend_layout::ZendClassInfo<C2RustUnnamed_11, C2RustUnnamed_10>;
pub type C2RustUnnamed_10 = php_zend_layout::ZendClassInfoInternal<_zend_function_entry, _zend_module_entry>;
pub type C2RustUnnamed_11 = php_zend_layout::ZendClassInfoUser<zend_string>;
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
pub type _zend_trait_precedence = php_zend_layout::ZendTraitPrecedence<zend_string>;
pub type zend_trait_method_reference = _zend_trait_method_reference;
pub type _zend_trait_method_reference = php_zend_layout::ZendTraitMethodReference<zend_string>;
pub type zend_trait_alias = _zend_trait_alias;
pub type _zend_trait_alias = php_zend_layout::ZendTraitAlias<zend_string>;
pub type zend_class_name = _zend_class_name;
pub type _zend_class_name = php_zend_layout::ZendClassName<zend_string>;
pub type C2RustUnnamed_12 = php_zend_layout::ZendClassInterfaces<zend_class_entry, zend_class_name>;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
pub type _zend_object_iterator = php_zend_layout::ZendObjectIterator<zend_object, zval, zend_object_iterator_funcs>;
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
pub type _zend_object_iterator_funcs = php_zend_layout::ZendObjectIteratorFuncs<zend_object, zval, HashTable, zend_result>;
pub type C2RustUnnamed_13 = php_zend_layout::ZendClassCreateObject<zend_class_entry, zend_object>;
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::ZendClassArrayAccessFuncs<zend_function>;
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
pub type _zend_class_iterator_funcs = php_zend_layout::ZendClassIteratorFuncs<zend_function>;
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
pub type _zend_inheritance_cache_entry = php_zend_layout::ZendInheritanceCacheEntry<zend_class_entry, zend_string, zend_error_info>;
pub type zend_error_info = _zend_error_info;
pub type _zend_error_info = php_zend_layout::ZendErrorInfo<zend_string>;
pub type zend_class_dependency = _zend_class_dependency;
pub type _zend_class_dependency = php_zend_layout::ZendClassDependency<zend_string, zend_class_entry>;
pub type zend_class_mutable_data = _zend_class_mutable_data;
pub type _zend_class_mutable_data = php_zend_layout::ZendClassMutableData<zval, HashTable>;
pub type C2RustUnnamed_14 = php_zend_layout::ZendClassParent<zend_class_entry, zend_string>;
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
pub type _zend_op_array = php_zend_layout::ZendOpArray<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info, zend_op, zend_live_range, zend_try_catch_element, zval>;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = _zend_arg_info;
pub type _zend_arg_info = php_zend_layout::ZendArgInfo<zend_string, zend_type>;
pub type C2RustUnnamed_15 = php_zend_layout::ZendFunctionCommon<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info>;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = _zend_reference;
pub type _zend_reference = php_zend_layout::ZendReference<zval, zend_property_info_source_list>;
pub type zend_property_info_source_list = php_zend_layout::ZendPropertyInfoSourceList<_zend_property_info>;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
pub type zend_object_get_gc_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zval,
        *mut ::core::ffi::c_int,
    ) -> *mut HashTable,
>;
pub type zend_object_get_closure_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zend_class_entry,
        *mut *mut zend_function,
        *mut *mut zend_object,
        bool,
    ) -> zend_result,
>;
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type zend_object_has_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_get_property_ptr_ptr_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_write_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_read_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_clone_obj_with_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *const zend_class_entry,
        *const HashTable,
    ) -> *mut zend_object,
>;
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
pub type zend_bool = bool;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
pub type _xdebug_llist_element = php_zend_layout::XdebugLlistElement;
pub type xdebug_llist_element = _xdebug_llist_element;
pub type _xdebug_llist = php_zend_layout::XdebugLlist<xdebug_llist_element>;
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type _xdebug_hash = php_zend_layout::XdebugHash<xdebug_llist>;
pub type xdebug_hash = _xdebug_hash;
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _xdebug_vector = php_zend_layout::XdebugVector;
pub type xdebug_vector = _xdebug_vector;
pub type _xdebug_nanotime_context = php_zend_layout::XdebugNanotimeContext;
pub type xdebug_nanotime_context = _xdebug_nanotime_context;
pub type _xdebug_base_globals_t = php_zend_layout::XdebugBaseGlobals<zend_string, xdebug_hash, xdebug_llist>;
pub type xdebug_base_globals_t = _xdebug_base_globals_t;
pub type _xdebug_base_settings_t = php_zend_layout::XdebugBaseSettings;
pub type xdebug_base_settings_t = _xdebug_base_settings_t;
pub type _xdebug_set = php_zend_layout::XdebugSet;
pub type xdebug_set = _xdebug_set;
pub type xdebug_str = php_zend_layout::XdebugStr;
pub type _xdebug_path = php_zend_layout::XdebugPath;
pub type xdebug_path = _xdebug_path;
pub type _xdebug_path_info = php_zend_layout::XdebugPathInfo<xdebug_hash, xdebug_path>;
pub type xdebug_path_info = _xdebug_path_info;
pub type xdebug_path_maps = php_zend_layout::XdebugPathMaps<xdebug_hash>;
pub type xdebug_var_name = php_zend_layout::XdebugVarName<zend_string, zval>;
pub type _xdebug_func = php_zend_layout::XdebugFunc<zend_string>;
pub type xdebug_func = _xdebug_func;
pub type xdebug_profile = php_zend_layout::XdebugProfile<xdebug_llist>;
pub type _function_stack_entry = php_zend_layout::FunctionStackEntry<C2RustUnnamed_16, zend_string, zval, HashTable, zend_execute_data, zend_op_array, xdebug_llist, xdebug_var_name>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;
pub type _xdebug_multi_opcode_handler_t = php_zend_layout::XdebugMultiOpcodeHandler<user_opcode_handler_t>;
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
pub type _xdebug_library_globals_t = php_zend_layout::XdebugLibraryGlobals<zval, HashTable, zend_execute_data, FILE, xdebug_hash, xdebug_llist, xdebug_path_maps, function_stack_entry, user_opcode_handler_t>;
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
pub type _xdebug_library_settings_t = php_zend_layout::XdebugLibrarySettings;
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
pub type xdebug_coverage_file = php_zend_layout::XdebugCoverageFile<zend_string, xdebug_hash>;
pub type _xdebug_coverage_globals_t = php_zend_layout::XdebugCoverageGlobals<C2RustUnnamed_17, zend_string, xdebug_hash, xdebug_coverage_file, xdebug_path_info>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub size: ::core::ffi::c_uint,
    pub last_branch_nr: *mut ::core::ffi::c_int,
}
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
pub type _xdebug_coverage_settings_t = php_zend_layout::XdebugCoverageSettings;
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
pub type _fd_buf = php_zend_layout::FdBuf;
pub type fd_buf = _fd_buf;
pub type _xdebug_brk_info = php_zend_layout::XdebugBrkInfo<zend_string>;
pub type xdebug_brk_info = _xdebug_brk_info;
pub type _xdebug_con = php_zend_layout::XdebugCon<zend_string, xdebug_hash, xdebug_llist, xdebug_brk_info, zval, function_stack_entry>;
pub type xdebug_debug_list = _xdebug_debug_list;
pub type _xdebug_debug_list = php_zend_layout::XdebugDebugList<zend_string>;
pub type xdebug_remote_handler = _xdebug_remote_handler;
pub type _xdebug_remote_handler = php_zend_layout::XdebugRemoteHandler<zend_string, zval, xdebug_brk_info, function_stack_entry, xdebug_con>;
pub type xdebug_con = _xdebug_con;
pub type _xdebug_debugger_globals_t = php_zend_layout::XdebugDebuggerGlobals<zval, xdebug_hash, xdebug_con>;
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
pub type _xdebug_debugger_settings_t = php_zend_layout::XdebugDebuggerSettings;
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
pub type _xdebug_develop_globals_t = php_zend_layout::XdebugDevelopGlobals<C2RustUnnamed_18, xdebug_hash, xdebug_llist>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
pub type _xdebug_develop_settings_t = php_zend_layout::XdebugDevelopSettings;
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
pub type _xdebug_gc_stats_settings_t = php_zend_layout::XdebugGcStatsSettings;
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
pub type _xdebug_gc_stats_globals_t = php_zend_layout::XdebugGcStatsGlobals<FILE>;
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
pub type gzFile_s = php_zend_layout::GzFile;
pub type gzFile = *mut gzFile_s;
pub type _xdebug_file = php_zend_layout::XdebugFile<C2RustUnnamed_19>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type xdebug_file = _xdebug_file;
pub type _xdebug_profiler_globals_t = php_zend_layout::XdebugProfilerGlobals<xdebug_hash, xdebug_file>;
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
pub type _xdebug_profiler_settings_t = php_zend_layout::XdebugProfilerSettings;
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
pub type _zend_generator_node = php_zend_layout::ZendGeneratorNode<HashTable, zend_generator>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
pub type zend_generator = _zend_generator;
pub type _zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type xdebug_trace_handler_t = php_zend_layout::XdebugTraceHandler<zend_string, zval, zend_generator, function_stack_entry>;
pub type _xdebug_tracing_globals_t = php_zend_layout::XdebugTracingGlobals<xdebug_trace_handler_t>;
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
pub type _xdebug_tracing_settings_t = php_zend_layout::XdebugTracingSettings;
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
pub type _zend_xdebug_globals = php_zend_layout::ZendXdebugGlobals<C2RustUnnamed_23, C2RustUnnamed_22>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_dbgp_arg {
    pub value: [*mut xdebug_str; 27],
}
pub type xdebug_xml_node = _xdebug_xml_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_node {
    pub tag: *mut ::core::ffi::c_char,
    pub text: *mut _xdebug_xml_text_node,
    pub attribute: *mut _xdebug_xml_attribute,
    pub child: *mut _xdebug_xml_node,
    pub next: *mut _xdebug_xml_node,
    pub free_tag: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_attribute {
    pub name: *mut ::core::ffi::c_char,
    pub name_len: ::core::ffi::c_int,
    pub value: *mut xdebug_str,
    pub next: *mut _xdebug_xml_attribute,
    pub free_name: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_text_node {
    pub text: *mut ::core::ffi::c_char,
    pub free_value: ::core::ffi::c_int,
    pub encode: ::core::ffi::c_int,
    pub text_len: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_ctrl_cmd {
    pub name: *const ::core::ffi::c_char,
    pub handler: Option<
        unsafe extern "C" fn(*mut *mut xdebug_xml_node, *mut xdebug_dbgp_arg) -> (),
    >,
    pub flags: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_error_entry {
    pub code: ::core::ffi::c_int,
    pub message: *const ::core::ffi::c_char,
}
pub const __NFDBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int
    * ::core::mem::size_of::<__fd_mask>() as ::core::ffi::c_int;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(v.is_null()) || index >= (*v).count {
        return NULL;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
pub const XDEBUG_CONTROL_SOCKET_OFF: ::core::ffi::c_int = 1;
pub const XDEBUG_CONTROL_SOCKET_DEFAULT: ::core::ffi::c_int = 2;
pub const XDEBUG_CONTROL_SOCKET_TIME: ::core::ffi::c_int = 3;
pub const NANOS_IN_SEC: ::core::ffi::c_int = 1000000000 as ::core::ffi::c_int;
pub const XDEBUG_NAME: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Xdebug\0")
};
static mut xdebug_error_codes: [xdebug_error_entry; 24] = [
    xdebug_error_entry {
        code: 0 as ::core::ffi::c_int,
        message: b"no error\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 1 as ::core::ffi::c_int,
        message: b"parse error in command\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 2 as ::core::ffi::c_int,
        message: b"duplicate arguments in command\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 3 as ::core::ffi::c_int,
        message: b"invalid or missing options\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 4 as ::core::ffi::c_int,
        message: b"unimplemented command\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 5 as ::core::ffi::c_int,
        message: b"command is not available\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 400 as ::core::ffi::c_int,
        message: b"step debugger is not enabled\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 401 as ::core::ffi::c_int,
        message: b"step debugger did not activate\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: -(1 as ::core::ffi::c_int),
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    xdebug_error_entry {
        code: 0,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
unsafe extern "C" fn error_message_from_code(
    mut code: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut error_entry: *mut xdebug_error_entry = (&raw mut xdebug_error_codes
        as *mut xdebug_error_entry)
        .offset(0 as ::core::ffi::c_int as isize) as *mut xdebug_error_entry;
    while php_zend_type_core::ptr_is_present((*error_entry).message.is_null()) {
        if code == (*error_entry).code {
            return (*error_entry).message;
        }
        error_entry = error_entry.offset(1);
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
static mut ctrl_commands: [xdebug_ctrl_cmd; 3] = unsafe {
    [
        xdebug_ctrl_cmd {
            name: b"ps\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_ctrl_handle_ps
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            flags: 0,
        },
        xdebug_ctrl_cmd {
            name: b"pause\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_ctrl_handle_pause
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            flags: 0,
        },
        xdebug_ctrl_cmd {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            flags: 0,
        },
    ]
};
unsafe extern "C" fn lookup_cmd(
    mut cmd: *mut ::core::ffi::c_char,
) -> *mut xdebug_ctrl_cmd {
    let mut ptr: *mut xdebug_ctrl_cmd = &raw mut ctrl_commands as *mut xdebug_ctrl_cmd;
    while php_zend_type_core::ptr_is_present((*ptr).name.is_null()) {
        if strcmp((*ptr).name, cmd) == 0 as ::core::ffi::c_int {
            return ptr;
        }
        ptr = ptr.offset(1);
    }
    return ::core::ptr::null_mut::<xdebug_ctrl_cmd>();
}
unsafe extern "C" fn make_message(mut message: *mut xdebug_xml_node) -> *mut xdebug_str {
    let mut xml_message: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut ret: *mut xdebug_str = xdebug_str_new();
    xdebug_xml_return_node(message, &raw mut xml_message);
    xdebug_str_addl(
        ret,
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_str_add(ret, xml_message.d, 0 as ::core::ffi::c_int);
    xdebug_str_addc(ret, '\0' as i32 as ::core::ffi::c_char);
    xdebug_str_destroy(&raw mut xml_message);
    return ret;
}
unsafe extern "C" fn handle_command(
    mut fd: ::core::ffi::c_int,
    mut line: *const ::core::ffi::c_char,
) {
    let mut cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut args: *mut xdebug_dbgp_arg = ::core::ptr::null_mut::<xdebug_dbgp_arg>();
    let mut res: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut command: *mut xdebug_ctrl_cmd = ::core::ptr::null_mut::<xdebug_ctrl_cmd>();
    let mut message: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut retval: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    res = xdebug_cmd_parse(line, &raw mut cmd, &raw mut args);
    retval = xdebug_xml_node_init_ex(
        b"ctrl-response\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"xmlns:xdebug-ctrl\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"https://xdebug.org/ctrl/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if res != XDEBUG_ERROR_OK {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_0,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message_0);
        xdebug_xml_add_child(retval, error);
    } else {
        command = lookup_cmd(cmd);
        if php_zend_type_core::ptr_is_absent(command.is_null()) {
            let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                5 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_0,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_1,
                strdup(error_message_from_code(5 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_0, message_1);
            xdebug_xml_add_child(retval, error_0);
        } else {
            (*command)
                .handler
                .expect("non-null function pointer")(&raw mut retval, args);
        }
    }
    message = make_message(retval);
    write(fd, (*message).d as *const ::core::ffi::c_void, (*message).l);
    free(cmd as *mut ::core::ffi::c_void);
    xdebug_cmd_arg_dtor(args);
}
unsafe extern "C" fn xdebug_ctrl_handle_ps(
    mut retval: *mut *mut xdebug_xml_node,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut engine: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut file: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut pid: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut time: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut memory: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut pid_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut time_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut memory_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fse: *mut function_stack_entry = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        0 as size_t,
    ) as *mut function_stack_entry;
    let mut time_elapsed: ::core::ffi::c_double = xdebug_get_nanotime()
        .wrapping_sub(xdebug_globals.globals.base.start_nanotime)
        as ::core::ffi::c_double / NANOS_IN_SEC as ::core::ffi::c_double;
    response = xdebug_xml_node_init_ex(
        b"ps\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"success\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    engine = xdebug_xml_node_init_ex(
        b"engine\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"version\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"3.5.4-dev\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        engine,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text(engine, strdup(XDEBUG_NAME.as_ptr()));
    xdebug_xml_add_child(response, engine);
    file = xdebug_xml_node_init_ex(
        b"fileuri\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text(
        file,
        &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
    );
    xdebug_xml_add_child(response, file);
    pid = xdebug_xml_node_init_ex(
        b"pid\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    pid_str = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_get_pid(),
    );
    xdebug_xml_add_text(pid, pid_str);
    xdebug_xml_add_child(response, pid);
    time = xdebug_xml_node_init_ex(
        b"time\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    time_str = xdebug_sprintf(
        b"%f\0" as *const u8 as *const ::core::ffi::c_char,
        time_elapsed,
    );
    xdebug_xml_add_text(time, time_str);
    xdebug_xml_add_child(response, time);
    memory = xdebug_xml_node_init_ex(
        b"memory\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    memory_str = xdebug_sprintf(
        b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
        zend_memory_usage(false).wrapping_div(1024 as size_t),
    );
    xdebug_xml_add_text(memory, memory_str);
    xdebug_xml_add_child(response, memory);
    xdebug_xml_add_child(*retval, response);
}
unsafe extern "C" fn xdebug_ctrl_handle_pause(
    mut retval: *mut *mut xdebug_xml_node,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut pid: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut action: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut pid_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    response = xdebug_xml_node_init_ex(
        b"pause\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"success\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    pid = xdebug_xml_node_init_ex(
        b"pid\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    pid_str = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_get_pid(),
    );
    xdebug_xml_add_text(pid, pid_str);
    xdebug_xml_add_child(response, pid);
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        let mut error: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
        error = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            400 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(400 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        xdebug_xml_add_child(*retval, response);
        return;
    }
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        action = xdebug_xml_node_init_ex(
            b"action\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            action,
            strdup(
                b"IDE Connection Signalled\0" as *const u8 as *const ::core::ffi::c_char,
            ),
        );
        xdebug_globals.globals.debugger.context.do_connect_to_client = 1
            as ::core::ffi::c_int;
    } else {
        action = xdebug_xml_node_init_ex(
            b"action\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            action,
            strdup(b"Breakpoint Signalled\0" as *const u8 as *const ::core::ffi::c_char),
        );
        xdebug_globals.globals.debugger.context.do_break = 1 as ::core::ffi::c_int;
    }
    xdebug_xml_add_child(response, action);
    xdebug_xml_add_child(*retval, response);
}
unsafe extern "C" fn xdebug_control_socket_handle() {
    let mut buffer: [::core::ffi::c_char; 256] = [0; 256];
    let mut bytes_read: ::core::ffi::c_int = 0;
    let mut rc: ::core::ffi::c_int = 0;
    let mut timeout: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut master_set: fd_set = fd_set { fds_bits: [0; 16] };
    let mut working_set: fd_set = fd_set { fds_bits: [0; 16] };
    xdebug_globals.globals.base.control_socket_last_trigger = xdebug_get_nanotime()
        as zend_long;
    let mut __i: ::core::ffi::c_uint = 0;
    let mut __arr: *mut fd_set = &raw mut master_set;
    __i = 0 as ::core::ffi::c_uint;
    while (__i as usize)
        < (::core::mem::size_of::<fd_set>() as usize)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
    {
        (*__arr).fds_bits[__i as usize] = 0 as __fd_mask;
        __i = __i.wrapping_add(1);
    }
    master_set
        .fds_bits[(xdebug_globals.globals.base.control_socket_fd / __NFDBITS) as usize]
        |= ((1 as ::core::ffi::c_ulong)
            << xdebug_globals.globals.base.control_socket_fd % __NFDBITS) as __fd_mask;
    timeout.tv_sec = 0 as __time_t;
    timeout.tv_usec = 0 as __suseconds_t;
    memcpy(
        &raw mut working_set as *mut ::core::ffi::c_void,
        &raw mut master_set as *const ::core::ffi::c_void,
        ::core::mem::size_of::<fd_set>() as size_t,
    );
    rc = select(
        xdebug_globals.globals.base.control_socket_fd + 1 as ::core::ffi::c_int,
        &raw mut working_set,
        ::core::ptr::null_mut::<fd_set>(),
        ::core::ptr::null_mut::<fd_set>(),
        &raw mut timeout,
    );
    if rc < 0 as ::core::ffi::c_int {
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_WARN,
            b"CTRL-HANDLE\0" as *const u8 as *const ::core::ffi::c_char,
            b"Select failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        return;
    }
    if rc == 0 as ::core::ffi::c_int {
        return;
    }
    if working_set
        .fds_bits[(xdebug_globals.globals.base.control_socket_fd / __NFDBITS) as usize]
        & ((1 as ::core::ffi::c_ulong)
            << xdebug_globals.globals.base.control_socket_fd % __NFDBITS) as __fd_mask
        != 0 as __fd_mask
    {
        let mut new_sd: ::core::ffi::c_int = accept(
            xdebug_globals.globals.base.control_socket_fd,
            __SOCKADDR_ARG {
                __sockaddr__: ::core::ptr::null_mut::<::core::ffi::c_void>()
                    as *mut sockaddr,
            },
            ::core::ptr::null_mut::<socklen_t>(),
        );
        if new_sd < 0 as ::core::ffi::c_int {
            if *__errno_location() != EWOULDBLOCK {
                fprintf(
                    stdout,
                    b"  accept() failed: %d: %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *__errno_location(),
                    strerror(*__errno_location()),
                );
            }
            return;
        }
        memset(
            &raw mut buffer as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
        );
        bytes_read = read(
            new_sd,
            &raw mut buffer as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int;
        if bytes_read == -(1 as ::core::ffi::c_int) {
            xdebug_log_ex(
                XLOG_CHAN_CONFIG,
                XLOG_WARN,
                b"CTRL-HANDLE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Can't receive from socket: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
            );
        } else {
            xdebug_log_ex(
                XLOG_CHAN_CONFIG,
                XLOG_INFO,
                b"CTRL-HANDLE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Received: '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buffer as *mut ::core::ffi::c_char,
            );
            handle_command(new_sd, &raw mut buffer as *mut ::core::ffi::c_char);
        }
        close(new_sd);
    }
}
unsafe extern "C" fn is_control_socket_active() -> bool {
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.base.control_socket_path.is_null()) {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_control_socket_dispatch() {
    if !is_control_socket_active() {
        return;
    }
    match xdebug_globals.settings.base.control_socket_granularity {
        XDEBUG_CONTROL_SOCKET_OFF => return,
        XDEBUG_CONTROL_SOCKET_DEFAULT | XDEBUG_CONTROL_SOCKET_TIME => {
            if xdebug_get_nanotime()
                < (xdebug_globals.globals.base.control_socket_last_trigger
                    + xdebug_globals.settings.base.control_socket_threshold_ms
                        * 1000000 as zend_long) as uint64_t
            {
                return;
            }
        }
        _ => {}
    }
    xdebug_control_socket_handle();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_control_socket_setup() {
    let mut servaddr: *mut sockaddr_un = ::core::ptr::null_mut::<sockaddr_un>();
    let mut addr_len: socklen_t = 0 as socklen_t;
    xdebug_globals.globals.base.control_socket_fd = -(1 as ::core::ffi::c_int);
    xdebug_globals.globals.base.control_socket_path = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    xdebug_globals.globals.base.control_socket_last_trigger = xdebug_get_nanotime()
        as zend_long;
    xdebug_globals.globals.base.control_socket_fd = socket(
        AF_UNIX,
        SOCK_STREAM as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if 0 as ::core::ffi::c_int > xdebug_globals.globals.base.control_socket_fd {
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_WARN,
            b"CTRL-SOCKET\0" as *const u8 as *const ::core::ffi::c_char,
            b"Can't create control socket\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    xdebug_globals.globals.base.control_socket_path = xdebug_sprintf(
        b"xdebug-ctrl.%lu\0" as *const u8 as *const ::core::ffi::c_char,
        getpid(),
    );
    servaddr = malloc(::core::mem::size_of::<sockaddr_un>() as size_t)
        as *mut sockaddr_un;
    if php_zend_type_core::ptr_is_absent(servaddr.is_null()) {
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_WARN,
            b"CTRL-ALLOC\0" as *const u8 as *const ::core::ffi::c_char,
            b"Can't allocate memory\0" as *const u8 as *const ::core::ffi::c_char,
        );
        free(
            xdebug_globals.globals.base.control_socket_path as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.base.control_socket_path = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        close(xdebug_globals.globals.base.control_socket_fd);
        return;
    }
    (*servaddr).sun_family = AF_UNIX as sa_family_t;
    ap_php_snprintf(
        (&raw mut (*servaddr).sun_path as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        strlen(xdebug_globals.globals.base.control_socket_path)
            .wrapping_add(1 as size_t),
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_globals.globals.base.control_socket_path,
    );
    addr_len = (2 as size_t)
        .wrapping_add(strlen(xdebug_globals.globals.base.control_socket_path))
        .wrapping_add(1 as size_t) as socklen_t;
    (*servaddr).sun_path[0 as ::core::ffi::c_int as usize] = '\0' as i32
        as ::core::ffi::c_char;
    if 0 as ::core::ffi::c_int
        != bind(
            xdebug_globals.globals.base.control_socket_fd,
            __CONST_SOCKADDR_ARG {
                __sockaddr__: servaddr as *mut sockaddr,
            },
            addr_len,
        )
    {
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_WARN,
            b"CTRL-BIND\0" as *const u8 as *const ::core::ffi::c_char,
            b"Can't bind control socket\0" as *const u8 as *const ::core::ffi::c_char,
        );
        free(servaddr as *mut ::core::ffi::c_void);
        free(
            xdebug_globals.globals.base.control_socket_path as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.base.control_socket_path = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        close(xdebug_globals.globals.base.control_socket_fd);
        return;
    }
    if listen(xdebug_globals.globals.base.control_socket_fd, 32 as ::core::ffi::c_int)
        < 0 as ::core::ffi::c_int
    {
        xdebug_log_ex(
            XLOG_CHAN_CONFIG,
            XLOG_WARN,
            b"CTRL-LISTEN\0" as *const u8 as *const ::core::ffi::c_char,
            b"Listen failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        free(servaddr as *mut ::core::ffi::c_void);
        free(
            xdebug_globals.globals.base.control_socket_path as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.base.control_socket_path = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        close(xdebug_globals.globals.base.control_socket_fd);
        return;
    }
    xdebug_log_ex(
        XLOG_CHAN_CONFIG,
        XLOG_INFO,
        b"CTRL-OK\0" as *const u8 as *const ::core::ffi::c_char,
        b"Control socket set up successfully: '@%s'\0" as *const u8
            as *const ::core::ffi::c_char,
        xdebug_globals.globals.base.control_socket_path,
    );
    free(servaddr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_control_socket_teardown() {
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.control_socket_path.is_null()) {
        close(xdebug_globals.globals.base.control_socket_fd);
        free(
            xdebug_globals.globals.base.control_socket_path as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.base.control_socket_path = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
}
pub const XDEBUG_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_INFO: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const XLOG_CHAN_CONFIG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
