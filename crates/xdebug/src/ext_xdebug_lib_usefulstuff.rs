pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn getcwd(
        __buf: *mut ::core::ffi::c_char,
        __size: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn flock(
        __fd: ::core::ffi::c_int,
        __operation: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn freopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
        __stream: *mut FILE,
    ) -> *mut FILE;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn lstat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    static mut core_globals: _php_core_globals;
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_str(xs: *mut xdebug_str, str: *const xdebug_str);
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_create_from_char(c: *mut ::core::ffi::c_char) -> *mut xdebug_str;
    fn xdebug_str_copy(orig: *mut xdebug_str) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn virtual_file_ex(
        state: *mut cwd_state,
        path: *const ::core::ffi::c_char,
        verify_path: verify_path_func,
        use_realpath: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xdebug_get_pid() -> zend_ulong;
    fn xdebug_crc32(
        string: *const ::core::ffi::c_char,
        str_len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn xdebug_get_nanotime() -> uint64_t;
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_arg_ctor() -> *mut xdebug_arg;
    fn xdebug_arg_dtor(arg: *mut xdebug_arg);
    fn xdebug_join(
        delim: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        begin: ::core::ffi::c_int,
        end: ::core::ffi::c_int,
    ) -> *mut xdebug_str;
    fn xdebug_explode(
        delim: *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        limit: ::core::ffi::c_int,
    );
    fn php_combined_lcg() -> ::core::ffi::c_double;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
pub type int64_t = __int64_t;
pub type timespec = php_zend_layout::Timespec;
pub type stat = php_zend_layout::Stat;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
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
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = _zend_value;
pub type _zend_value = php_zend_layout::ZendValue<zend_refcounted, zend_string, zend_array, zend_object, zend_resource, zend_reference, zend_ast_ref, zval, zend_class_entry, zend_function>;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_14,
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
pub type C2RustUnnamed_4 = php_zend_layout::ZendArrayData<Bucket, zval>;
pub type Bucket = _Bucket;
pub type _Bucket = php_zend_layout::ZendBucket<zval, zend_string>;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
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
pub type C2RustUnnamed_8 = php_zend_layout::ZendClassInfo<C2RustUnnamed_10, C2RustUnnamed_9>;
pub type C2RustUnnamed_9 = php_zend_layout::ZendClassInfoInternal<_zend_function_entry, _zend_module_entry>;
pub type C2RustUnnamed_10 = php_zend_layout::ZendClassInfoUser<zend_string>;
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
pub type _zend_trait_precedence = php_zend_layout::ZendTraitPrecedence<zend_string>;
pub type zend_trait_method_reference = _zend_trait_method_reference;
pub type _zend_trait_method_reference = php_zend_layout::ZendTraitMethodReference<zend_string>;
pub type zend_trait_alias = _zend_trait_alias;
pub type _zend_trait_alias = php_zend_layout::ZendTraitAlias<zend_string>;
pub type zend_class_name = _zend_class_name;
pub type _zend_class_name = php_zend_layout::ZendClassName<zend_string>;
pub type C2RustUnnamed_11 = php_zend_layout::ZendClassInterfaces<zend_class_entry, zend_class_name>;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
pub type _zend_object_iterator = php_zend_layout::ZendObjectIterator<zend_object, zval, zend_object_iterator_funcs>;
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
pub type _zend_object_iterator_funcs = php_zend_layout::ZendObjectIteratorFuncs<zend_object, zval, HashTable, zend_result>;
pub type C2RustUnnamed_12 = php_zend_layout::ZendClassCreateObject<zend_class_entry, zend_object>;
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
pub type C2RustUnnamed_13 = php_zend_layout::ZendClassParent<zend_class_entry, zend_string>;
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
pub type _zend_op_array = php_zend_layout::ZendOpArray<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info, zend_op, zend_live_range, zend_try_catch_element, zval>;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = _zend_arg_info;
pub type _zend_arg_info = php_zend_layout::ZendArgInfo<zend_string, zend_type>;
pub type C2RustUnnamed_14 = php_zend_layout::ZendFunctionCommon<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info>;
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
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
pub type _php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub type arg_separators = _arg_separators;
pub type _arg_separators = php_zend_layout::ArgSeparators<zend_string>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _cwd_state {
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_length: size_t,
}
pub type cwd_state = _cwd_state;
pub type verify_path_func = Option<
    unsafe extern "C" fn(*const cwd_state) -> ::core::ffi::c_int,
>;
pub type zend_bool = bool;
pub type xdebug_str = php_zend_layout::XdebugStr;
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
pub struct xdebug_arg {
    pub c: ::core::ffi::c_int,
    pub args: *mut *mut ::core::ffi::c_char,
}
pub const LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const NANOS_IN_MICROSEC: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
pub const NANOS_IN_SEC: ::core::ffi::c_int = 1000000000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_is_printable(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < len {
        if *(*__ctype_b_loc())
            .offset(*str.offset(i as isize) as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISprint as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
        {
            return false_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_strrstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut loc: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut pos: size_t = 0 as size_t;
    loop {
        found = strstr(haystack.offset(pos as isize), needle);
        if php_zend_type_core::ptr_is_absent(found.is_null()) {
            break;
        }
        loc = found;
        pos = (found.offset_from(haystack) as ::core::ffi::c_long
            + 1 as ::core::ffi::c_long) as size_t;
    }
    return loc;
}
unsafe extern "C" fn xdebug_htoi(mut s: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut value: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    c = *s.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    if *(*__ctype_b_loc()).offset(c as isize) as ::core::ffi::c_int
        & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        c = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                if false {
                    let mut __c: ::core::ffi::c_int = c;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    __res = tolower(c);
                }
            } else {
                __res = *(*__ctype_tolower_loc()).offset(c as isize)
                    as ::core::ffi::c_int;
            }
            __res
        });
    }
    value = (if c >= '0' as i32 && c <= '9' as i32 {
        c - '0' as i32
    } else {
        c - 'a' as i32 + 10 as ::core::ffi::c_int
    }) * 16 as ::core::ffi::c_int;
    c = *s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    if *(*__ctype_b_loc()).offset(c as isize) as ::core::ffi::c_int
        & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        c = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                if false {
                    let mut __c: ::core::ffi::c_int = c;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    __res = tolower(c);
                }
            } else {
                __res = *(*__ctype_tolower_loc()).offset(c as isize)
                    as ::core::ffi::c_int;
            }
            __res
        });
    }
    value
        += if c >= '0' as i32 && c <= '9' as i32 {
            c - '0' as i32
        } else {
            c - 'a' as i32 + 10 as ::core::ffi::c_int
        };
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_raw_url_decode(
    mut str: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut dest: *mut ::core::ffi::c_char = str;
    let mut data: *mut ::core::ffi::c_char = str;
    loop {
        let fresh3 = len;
        len = len - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh3)) {
            break;
        }
        if *data as ::core::ffi::c_int == '%' as i32 && len >= 2 as ::core::ffi::c_int
            && *(*__ctype_b_loc())
                .offset(
                    *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        as isize,
                ) as ::core::ffi::c_int
                & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        as isize,
                ) as ::core::ffi::c_int
                & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
        {
            *dest = xdebug_htoi(data.offset(1 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_char;
            data = data.offset(2 as ::core::ffi::c_int as isize);
            len -= 2 as ::core::ffi::c_int;
        } else {
            *dest = *data;
        }
        data = data.offset(1);
        dest = dest.offset(1);
    }
    *dest = '\0' as i32 as ::core::ffi::c_char;
    return dest.offset_from(str) as ::core::ffi::c_long as ::core::ffi::c_int;
}
static mut hexchars: [::core::ffi::c_uchar; 17] = unsafe {
    ::core::mem::transmute::<
        [u8; 17],
        [::core::ffi::c_uchar; 17],
    >(*b"0123456789ABCDEF\0")
};
#[no_mangle]
pub unsafe extern "C" fn xdebug_raw_url_encode(
    mut s: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
    mut new_length: *mut ::core::ffi::c_int,
    mut skip_slash: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut str: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    str = malloc((3 as ::core::ffi::c_int * len + 1 as ::core::ffi::c_int) as size_t)
        as *mut ::core::ffi::c_uchar;
    x = 0 as ::core::ffi::c_int;
    y = 0 as ::core::ffi::c_int;
    loop {
        let fresh0 = len;
        len = len - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh0)) {
            break;
        }
        *str.offset(y as isize) = *s.offset(x as isize) as ::core::ffi::c_uchar;
        if (*str.offset(y as isize) as ::core::ffi::c_int) < '0' as i32
            && *str.offset(y as isize) as ::core::ffi::c_int != '-' as i32
            && *str.offset(y as isize) as ::core::ffi::c_int != '.' as i32
            && (*str.offset(y as isize) as ::core::ffi::c_int != '/' as i32
                || php_zend_type_core::value_is_zero(skip_slash))
            || (*str.offset(y as isize) as ::core::ffi::c_int) < 'A' as i32
                && *str.offset(y as isize) as ::core::ffi::c_int > '9' as i32
                && *str.offset(y as isize) as ::core::ffi::c_int != ':' as i32
            || *str.offset(y as isize) as ::core::ffi::c_int > 'Z' as i32
                && (*str.offset(y as isize) as ::core::ffi::c_int) < 'a' as i32
                && *str.offset(y as isize) as ::core::ffi::c_int != '_' as i32
                && (*str.offset(y as isize) as ::core::ffi::c_int != '\\' as i32
                    || php_zend_type_core::value_is_zero(skip_slash))
            || *str.offset(y as isize) as ::core::ffi::c_int > 'z' as i32
        {
            let fresh1 = y;
            y = y + 1;
            *str.offset(fresh1 as isize) = '%' as i32 as ::core::ffi::c_uchar;
            let fresh2 = y;
            y = y + 1;
            *str.offset(fresh2 as isize) = hexchars[(*s.offset(x as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                as usize];
            *str.offset(y as isize) = hexchars[(*s.offset(x as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
                as usize];
        }
        x += 1;
        y += 1;
    }
    *str.offset(y as isize) = '\0' as i32 as ::core::ffi::c_uchar;
    if php_zend_type_core::ptr_is_present(new_length.is_null()) {
        *new_length = y;
    }
    return str as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_from_url(
    mut fileurl: *mut zend_string,
) -> *mut ::core::ffi::c_char {
    let mut dfp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut efp: *const ::core::ffi::c_char = &raw mut (*fileurl).val
        as *mut ::core::ffi::c_char;
    let mut tmp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    dfp = strdup(efp);
    fp = dfp;
    xdebug_raw_url_decode(dfp, strlen(dfp) as ::core::ffi::c_int);
    tmp = strstr(fp, b"file://\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        fp = tmp.offset(7 as ::core::ffi::c_int as isize);
        if *fp.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
            && *fp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '\0' as i32
            && *fp.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == ':' as i32
        {
            fp = fp.offset(1);
        }
        ret = strdup(fp);
    } else {
        ret = strdup(&raw mut (*fileurl).val as *mut ::core::ffi::c_char);
    }
    free(dfp as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn xdebug_path_to_url(
    mut fileurl: *const ::core::ffi::c_char,
    mut fileurl_len: size_t,
) -> *mut ::core::ffi::c_char {
    let mut l: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut new_len: ::core::ffi::c_int = 0;
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut encoded_fileurl: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    encoded_fileurl = xdebug_raw_url_encode(
        fileurl,
        fileurl_len as ::core::ffi::c_int,
        &raw mut new_len,
        1 as ::core::ffi::c_int,
    );
    if !strstr(fileurl, b"://\0" as *const u8 as *const ::core::ffi::c_char).is_null()
        && strstr(fileurl, b"://\0" as *const u8 as *const ::core::ffi::c_char)
            < strstr(fileurl, b"/\0" as *const u8 as *const ::core::ffi::c_char)
    {
        tmp = strdup(fileurl);
    } else if *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '/' as i32
        && *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\\' as i32
        && *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != ':' as i32
    {
        let mut new_state: cwd_state = _cwd_state {
            cwd: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            cwd_length: 0,
        };
        let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
        let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        result = getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t);
        if php_zend_type_core::ptr_is_absent(result.is_null()) {
            cwd[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        }
        new_state.cwd = _estrdup(&raw mut cwd as *mut ::core::ffi::c_char);
        new_state.cwd_length = strlen(&raw mut cwd as *mut ::core::ffi::c_char);
        if virtual_file_ex(&raw mut new_state, fileurl, None, 1 as ::core::ffi::c_int)
            == 0
        {
            let mut s: *mut ::core::ffi::c_char = _estrndup(
                new_state.cwd,
                new_state.cwd_length,
            );
            tmp = xdebug_sprintf(
                b"file://%s\0" as *const u8 as *const ::core::ffi::c_char,
                s,
            );
            _efree(s as *mut ::core::ffi::c_void);
        }
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
    } else if *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
        || *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32
    {
        tmp = xdebug_sprintf(
            b"file:%s\0" as *const u8 as *const ::core::ffi::c_char,
            encoded_fileurl,
        );
    } else if *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
        || *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32
    {
        tmp = xdebug_sprintf(
            b"file://%s\0" as *const u8 as *const ::core::ffi::c_char,
            encoded_fileurl,
        );
    } else if *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == ':' as i32
    {
        tmp = xdebug_sprintf(
            b"file:///%s\0" as *const u8 as *const ::core::ffi::c_char,
            encoded_fileurl,
        );
    } else {
        tmp = strdup(encoded_fileurl);
    }
    l = strlen(tmp) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < l {
        if *tmp.offset(i as isize) as ::core::ffi::c_int == '\\' as i32 {
            *tmp.offset(i as isize) = '/' as i32 as ::core::ffi::c_char;
        }
        i += 1;
    }
    free(encoded_fileurl as *mut ::core::ffi::c_void);
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_zstr_path_to_url(
    mut string: *mut zend_string,
) -> *mut ::core::ffi::c_char {
    return xdebug_path_to_url(
        &raw mut (*string).val as *mut ::core::ffi::c_char,
        (*string).len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xdebug_str_path_to_url(
    mut string: *mut xdebug_str,
) -> *mut ::core::ffi::c_char {
    return xdebug_path_to_url((*string).d, (*string).l);
}
unsafe extern "C" fn xdebug_open_file(
    mut fname: *mut ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut extension: *const ::core::ffi::c_char,
    mut new_fname: *mut *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut fh: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(extension.is_null()) {
        tmp_fname = xdebug_sprintf(
            b"%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            extension,
        );
    } else {
        tmp_fname = strdup(fname);
    }
    fh = fopen(tmp_fname, mode) as *mut FILE;
    if php_zend_type_core::ptr_is_present(fh.is_null()) && php_zend_type_core::ptr_is_present(new_fname.is_null()) {
        *new_fname = tmp_fname;
    } else {
        free(tmp_fname as *mut ::core::ffi::c_void);
    }
    return fh;
}
unsafe extern "C" fn xdebug_open_file_with_random_ext(
    mut fname: *mut ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut extension: *const ::core::ffi::c_char,
    mut new_fname: *mut *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut fh: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(extension.is_null()) {
        tmp_fname = xdebug_sprintf(
            b"%s.%06x.%s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            (1000000 as ::core::ffi::c_int as ::core::ffi::c_double * php_combined_lcg())
                as ::core::ffi::c_long,
            extension,
        );
    } else {
        tmp_fname = xdebug_sprintf(
            b"%s.%06x\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            (1000000 as ::core::ffi::c_int as ::core::ffi::c_double * php_combined_lcg())
                as ::core::ffi::c_long,
            extension,
        );
    }
    fh = fopen(tmp_fname, mode) as *mut FILE;
    if php_zend_type_core::ptr_is_present(fh.is_null()) && php_zend_type_core::ptr_is_present(new_fname.is_null()) {
        *new_fname = tmp_fname;
    } else {
        free(tmp_fname as *mut ::core::ffi::c_void);
    }
    return fh;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_fopen(
    mut fname: *mut ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut extension: *const ::core::ffi::c_char,
    mut new_fname: *mut *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut current_block: u64;
    let mut r: ::core::ffi::c_int = 0;
    let mut fh: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: stat = stat {
        st_dev: 0,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 3],
    };
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'a' as i32
        || *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'r' as i32
    {
        return xdebug_open_file(fname, mode, extension, new_fname);
    }
    filename_len = (filename_len as size_t)
        .wrapping_add(if php_zend_type_core::ptr_is_present(fname.is_null()) { strlen(fname) } else { 0 as size_t })
        as ::core::ffi::c_int as ::core::ffi::c_int;
    filename_len = (filename_len as size_t)
        .wrapping_add(
            (if php_zend_type_core::ptr_is_present(extension.is_null()) { strlen(extension) } else { 0 as size_t })
                .wrapping_add(1 as size_t),
        ) as ::core::ffi::c_int as ::core::ffi::c_int;
    filename_len += 8 as ::core::ffi::c_int;
    if filename_len > NAME_MAX {
        *fname
            .offset(
                (NAME_MAX as size_t)
                    .wrapping_sub(
                        (if php_zend_type_core::ptr_is_present(extension.is_null()) {
                            strlen(extension)
                        } else {
                            0 as size_t
                        }),
                    ) as isize,
            ) = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(extension.is_null()) {
        tmp_fname = xdebug_sprintf(
            b"%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            extension,
        );
    } else {
        tmp_fname = strdup(fname);
    }
    r = lstat(tmp_fname, &raw mut buf);
    if r == -(1 as ::core::ffi::c_int) {
        fh = xdebug_open_file(
            fname,
            b"w\0" as *const u8 as *const ::core::ffi::c_char,
            extension,
            new_fname,
        );
    } else if buf.st_mode & __S_IFMT as __mode_t == 0o120000 as __mode_t {
        fh = xdebug_open_file_with_random_ext(
            fname,
            b"w\0" as *const u8 as *const ::core::ffi::c_char,
            extension,
            new_fname,
        );
    } else {
        fh = xdebug_open_file(
            fname,
            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
            extension,
            new_fname,
        );
        if php_zend_type_core::ptr_is_absent(fh.is_null()) {
            fh = xdebug_open_file_with_random_ext(
                fname,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                extension,
                new_fname,
            );
        } else {
            r = flock(fileno(fh), LOCK_EX | LOCK_NB);
            if r == -(1 as ::core::ffi::c_int) {
                if *__errno_location() == EWOULDBLOCK {
                    fclose(fh);
                    fh = xdebug_open_file_with_random_ext(
                        fname,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        extension,
                        new_fname,
                    );
                    current_block = 3145468230166146157;
                } else {
                    current_block = 10652014663920648156;
                }
            } else {
                current_block = 10652014663920648156;
            }
            match current_block {
                3145468230166146157 => {}
                _ => {
                    fh = freopen(
                        tmp_fname,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        fh,
                    );
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(fh.is_null()) {
        flock(fileno(fh), LOCK_EX | LOCK_NB);
    }
    free(tmp_fname as *mut ::core::ffi::c_void);
    return fh;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_format_output_filename(
    mut filename: *mut *mut ::core::ffi::c_char,
    mut format: *mut ::core::ffi::c_char,
    mut script_name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fname: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
    while *format != 0 {
        if *format as ::core::ffi::c_int != '%' as i32 {
            xdebug_str_addc(&raw mut fname, *format);
        } else {
            format = format.offset(1);
            let mut current_block_49: u64;
            match *format as ::core::ffi::c_int {
                99 => {
                    if !getcwd(
                            &raw mut cwd as *mut ::core::ffi::c_char,
                            (4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                as size_t,
                        )
                        .is_null()
                    {
                        xdebug_str_add_fmt(
                            &raw mut fname,
                            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                            xdebug_crc32(
                                &raw mut cwd as *mut ::core::ffi::c_char,
                                strlen(&raw mut cwd as *mut ::core::ffi::c_char)
                                    as ::core::ffi::c_int,
                            ),
                        );
                    }
                    current_block_49 = 7343950298149844727;
                }
                112 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                        xdebug_get_pid(),
                    );
                    current_block_49 = 7343950298149844727;
                }
                114 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%06x\0" as *const u8 as *const ::core::ffi::c_char,
                        (1000000 as ::core::ffi::c_int as ::core::ffi::c_double
                            * php_combined_lcg()) as ::core::ffi::c_long,
                    );
                    current_block_49 = 7343950298149844727;
                }
                115 => {
                    let mut char_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut script_name_tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    if php_zend_type_core::ptr_is_absent(script_name.is_null()) {
                        current_block_49 = 7343950298149844727;
                    } else {
                        script_name_tmp = strdup(script_name);
                        loop {
                            char_ptr = strpbrk(
                                script_name_tmp,
                                b"/\\: \0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            if php_zend_type_core::ptr_is_absent(char_ptr.is_null()) {
                                break;
                            }
                            *char_ptr.offset(0 as ::core::ffi::c_int as isize) = '_'
                                as i32 as ::core::ffi::c_char;
                        }
                        char_ptr = strrchr(script_name_tmp, '.' as i32);
                        if php_zend_type_core::ptr_is_present(char_ptr.is_null()) {
                            *char_ptr.offset(0 as ::core::ffi::c_int as isize) = '_'
                                as i32 as ::core::ffi::c_char;
                        }
                        xdebug_str_add(
                            &raw mut fname,
                            script_name_tmp,
                            0 as ::core::ffi::c_int,
                        );
                        free(script_name_tmp as *mut ::core::ffi::c_void);
                        current_block_49 = 7343950298149844727;
                    }
                }
                116 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                        xdebug_get_nanotime().wrapping_div(NANOS_IN_SEC as uint64_t),
                    );
                    current_block_49 = 7343950298149844727;
                }
                117 => {
                    let mut nanotime: uint64_t = xdebug_get_nanotime();
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%lu.%06d\0" as *const u8 as *const ::core::ffi::c_char,
                        nanotime.wrapping_div(NANOS_IN_SEC as uint64_t),
                        nanotime
                            .wrapping_rem(NANOS_IN_SEC as uint64_t)
                            .wrapping_div(NANOS_IN_MICROSEC as uint64_t),
                    );
                    current_block_49 = 7343950298149844727;
                }
                72 => {
                    current_block_49 = 3963821311573970952;
                }
                85 | 82 => {
                    current_block_49 = 3963821311573970952;
                }
                83 => {
                    let mut data_0: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut char_ptr_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut strval_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut sess_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    sess_name = zend_ini_string(
                        b"session.name\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t,
                        0 as ::core::ffi::c_int,
                    );
                    if php_zend_type_core::ptr_is_present(sess_name.is_null())
                        && zval_get_type(
                            (&raw mut core_globals.http_globals as *mut zval)
                                .offset(2 as ::core::ffi::c_int as isize) as *mut zval,
                        ) as ::core::ffi::c_int == IS_ARRAY
                        && {
                            data_0 = zend_hash_str_find(
                                core_globals
                                    .http_globals[2 as ::core::ffi::c_int as usize]
                                    .value
                                    .arr,
                                sess_name,
                                strlen(sess_name),
                            ) as *mut zval;
                            php_zend_type_core::ptr_is_present(data_0.is_null())
                        } && (*(*data_0).value.str_0).len < 100 as size_t
                    {
                        strval_0 = _estrdup(
                            &raw mut (*(*data_0).value.str_0).val
                                as *mut ::core::ffi::c_char,
                        );
                        loop {
                            char_ptr_1 = strpbrk(
                                strval_0,
                                b"/\\.?&+ \0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            if php_zend_type_core::ptr_is_absent(char_ptr_1.is_null()) {
                                break;
                            }
                            *char_ptr_1.offset(0 as ::core::ffi::c_int as isize) = '_'
                                as i32 as ::core::ffi::c_char;
                        }
                        xdebug_str_add(
                            &raw mut fname,
                            strval_0,
                            0 as ::core::ffi::c_int,
                        );
                        _efree(strval_0 as *mut ::core::ffi::c_void);
                    }
                    current_block_49 = 7343950298149844727;
                }
                37 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    current_block_49 = 7343950298149844727;
                }
                0 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    format = format.offset(-1);
                    current_block_49 = 7343950298149844727;
                }
                _ => {
                    current_block_49 = 7343950298149844727;
                }
            }
            match current_block_49 {
                3963821311573970952 => {
                    let mut char_ptr_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut strval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
                    if zval_get_type(
                        (&raw mut core_globals.http_globals as *mut zval)
                            .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
                    ) as ::core::ffi::c_int == IS_ARRAY
                    {
                        match *format as ::core::ffi::c_int {
                            72 => {
                                data = zend_hash_str_find(
                                    core_globals
                                        .http_globals[3 as ::core::ffi::c_int as usize]
                                        .value
                                        .arr,
                                    b"HTTP_HOST\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) as *mut zval;
                            }
                            82 => {
                                data = zend_hash_str_find(
                                    core_globals
                                        .http_globals[3 as ::core::ffi::c_int as usize]
                                        .value
                                        .arr,
                                    b"REQUEST_URI\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) as *mut zval;
                            }
                            85 => {
                                data = zend_hash_str_find(
                                    core_globals
                                        .http_globals[3 as ::core::ffi::c_int as usize]
                                        .value
                                        .arr,
                                    b"UNIQUE_ID\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) as *mut zval;
                            }
                            _ => {}
                        }
                        if php_zend_type_core::ptr_is_present(data.is_null()) {
                            strval = _estrdup(
                                &raw mut (*(*data).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                            );
                            loop {
                                char_ptr_0 = strpbrk(
                                    strval,
                                    b"/\\.?&+:*\"<>| \0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                if php_zend_type_core::ptr_is_absent(char_ptr_0.is_null()) {
                                    break;
                                }
                                *char_ptr_0.offset(0 as ::core::ffi::c_int as isize) = '_'
                                    as i32 as ::core::ffi::c_char;
                            }
                            xdebug_str_add(
                                &raw mut fname,
                                strval,
                                0 as ::core::ffi::c_int,
                            );
                            _efree(strval as *mut ::core::ffi::c_void);
                        }
                    }
                }
                _ => {}
            }
        }
        format = format.offset(1);
    }
    *filename = fname.d;
    return fname.l as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_format_file_link(
    mut filename: *mut *mut ::core::ffi::c_char,
    mut error_filename: *const ::core::ffi::c_char,
    mut error_lineno: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fname: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut format: *mut ::core::ffi::c_char = xdebug_globals
        .settings
        .library
        .file_link_format;
    while *format != 0 {
        if *format as ::core::ffi::c_int != '%' as i32 {
            xdebug_str_addc(&raw mut fname, *format);
        } else {
            format = format.offset(1);
            match *format as ::core::ffi::c_int {
                102 => {
                    xdebug_str_add(
                        &raw mut fname,
                        error_filename,
                        0 as ::core::ffi::c_int,
                    );
                }
                108 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                        error_lineno,
                    );
                }
                37 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                }
                0 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    format = format.offset(-1);
                }
                _ => {}
            }
        }
        format = format.offset(1);
    }
    *filename = fname.d;
    return fname.l as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_format_filename(
    mut formatted_name: *mut *mut ::core::ffi::c_char,
    mut default_fmt: *const ::core::ffi::c_char,
    mut filename: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut fname: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut parent: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut ancester: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut full_filename: *const ::core::ffi::c_char = &raw mut (*filename).val
        as *mut ::core::ffi::c_char;
    let mut parts: *mut xdebug_arg = ::core::ptr::null_mut::<xdebug_arg>();
    let mut slash: *mut ::core::ffi::c_char = xdebug_sprintf(
        b"%c\0" as *const u8 as *const ::core::ffi::c_char,
        DEFAULT_SLASH,
    );
    let mut fmt: *mut ::core::ffi::c_char = xdebug_globals
        .settings
        .library
        .filename_format;
    let mut format: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_present(fmt.is_null())
        && php_zend_type_core::value_is_nonzero(*fmt.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
    {
        fmt as *const ::core::ffi::c_char
    } else {
        default_fmt
    };
    parts = xdebug_arg_ctor();
    xdebug_explode(slash, full_filename, parts, -(1 as ::core::ffi::c_int));
    name = *(*parts).args.offset(((*parts).c - 1 as ::core::ffi::c_int) as isize);
    parent = if (*parts).c > 1 as ::core::ffi::c_int {
        xdebug_join(
            slash,
            parts,
            (*parts).c - 2 as ::core::ffi::c_int,
            (*parts).c - 1 as ::core::ffi::c_int,
        )
    } else {
        xdebug_str_create_from_char(name)
    };
    ancester = if (*parts).c > 2 as ::core::ffi::c_int {
        xdebug_join(
            slash,
            parts,
            (*parts).c - 3 as ::core::ffi::c_int,
            (*parts).c - 1 as ::core::ffi::c_int,
        )
    } else {
        xdebug_str_copy(parent)
    };
    while *format != 0 {
        if *format as ::core::ffi::c_int != '%' as i32 {
            xdebug_str_addc(&raw mut fname, *format);
        } else {
            format = format.offset(1);
            match *format as ::core::ffi::c_int {
                110 => {
                    xdebug_str_add(&raw mut fname, name, 0 as ::core::ffi::c_int);
                }
                112 => {
                    xdebug_str_add_str(&raw mut fname, parent);
                }
                97 => {
                    xdebug_str_add_str(&raw mut fname, ancester);
                }
                102 => {
                    xdebug_str_add(
                        &raw mut fname,
                        full_filename,
                        0 as ::core::ffi::c_int,
                    );
                }
                115 => {
                    xdebug_str_addc(
                        &raw mut fname,
                        DEFAULT_SLASH as ::core::ffi::c_char,
                    );
                }
                37 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                }
                0 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    format = format.offset(-1);
                }
                _ => {}
            }
        }
        format = format.offset(1);
    }
    free(slash as *mut ::core::ffi::c_void);
    xdebug_str_free(ancester);
    xdebug_str_free(parent);
    xdebug_arg_dtor(parts);
    *formatted_name = fname.d;
    return fname.l as ::core::ffi::c_int;
}
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const NAME_MAX: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
