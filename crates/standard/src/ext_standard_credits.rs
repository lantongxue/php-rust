// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

extern "C" {
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn php_print_info_htmlhead();
    fn php_info_print_table_colspan_header(
        num_cols: ::core::ffi::c_int,
        header: *const ::core::ffi::c_char,
    );
    fn php_info_print_table_header(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut sapi_module: sapi_module_struct;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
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
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type int64_t = __int64_t;
pub type timespec = php_zend_layout::Timespec;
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
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type sapi_header_struct = php_zend_layout::SapiHeader;
pub type sapi_headers_struct = php_zend_layout::SapiHeaders<zend_llist>;
pub type _sapi_module_struct = php_zend_layout::SapiModuleStruct<zval, HashTable, zend_stat_t, sapi_header_struct, sapi_header_op_enum, sapi_headers_struct, zend_result, uid_t, gid_t, zend_function_entry>;
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type sapi_module_struct = _sapi_module_struct;
pub const PHP_CREDITS_GROUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PHP_CREDITS_GENERAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const PHP_CREDITS_SAPI: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const PHP_CREDITS_MODULES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const PHP_CREDITS_DOCS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const PHP_CREDITS_FULLPAGE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const PHP_CREDITS_QA: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const PHP_CREDITS_WEB: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_print_credits(mut flag: ::core::ffi::c_int) {
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) && php_zend_type_core::flags_any_set(flag, PHP_CREDITS_FULLPAGE) {
        php_print_info_htmlhead();
    }
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str: *const ::core::ffi::c_char =
            b"<h1>PHP Credits</h1>\n\0" as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str, strlen(__str));
    } else {
        let mut __str_0: *const ::core::ffi::c_char =
            b"PHP Credits\n\0" as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_0, strlen(__str_0));
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_GROUP) {
        php_info_print_table_start();
        php_info_print_table_header(
            1 as ::core::ffi::c_int,
            b"PHP Group\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            1 as ::core::ffi::c_int,
            b"Thies C. Arntzen, Stig Bakken, Shane Caraveo, Andi Gutmans, Rasmus Lerdorf, Sam Ruby, Sascha Schumann, Zeev Suraski, Jim Winstead, Andrei Zmievski\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_GENERAL) {
        php_info_print_table_start();
        if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
            php_info_print_table_header(
                1 as ::core::ffi::c_int,
                b"Language Design &amp; Concept\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            php_info_print_table_header(
                1 as ::core::ffi::c_int,
                b"Language Design & Concept\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        php_info_print_table_row(
            1 as ::core::ffi::c_int,
            b"Andi Gutmans, Rasmus Lerdorf, Zeev Suraski, Marcus Boerger\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"PHP Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_header(
            2 as ::core::ffi::c_int,
            b"Contribution\0" as *const u8 as *const ::core::ffi::c_char,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Zend Scripting Language Engine\0" as *const u8
                as *const ::core::ffi::c_char,
            b"Andi Gutmans, Zeev Suraski, Stanislav Malyshev, Marcus Boerger, Dmitry Stogov, Xinchen Hui, Nikita Popov\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Extension Module API\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans, Zeev Suraski, Andrei Zmievski\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"UNIX Build and Modularization\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Bakken, Sascha Schumann, Jani Taskinen, Peter Kokot\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Windows Support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shane Caraveo, Zeev Suraski, Wez Furlong, Pierre-Alain Joye, Anatol Belski, Kalle Sommer Nielsen\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Server API (SAPI) Abstraction Layer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans, Shane Caraveo, Zeev Suraski\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Streams Abstraction Layer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Sara Golemon\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Data Objects Layer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Marcus Boerger, Sterling Hughes, George Schlossnagle, Ilia Alshanetsky\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Output Handler\0" as *const u8 as *const ::core::ffi::c_char,
            b"Zeev Suraski, Thies C. Arntzen, Marcus Boerger, Michael Wallner\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Consistent 64 bit support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Anthony Ferrara, Anatol Belski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_SAPI) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"SAPI Modules\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_header(
            2 as ::core::ffi::c_int,
            b"Contribution\0" as *const u8 as *const ::core::ffi::c_char,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Apache 2 Handler\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ian Holsman, Justin Erenkrantz (based on Apache 2 Filter code)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"CGI / FastCGI\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Stig Bakken, Shane Caraveo, Dmitry Stogov\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"CLI\0" as *const u8 as *const ::core::ffi::c_char,
            b"Edin Kadribasic, Marcus Boerger, Johannes Schlueter, Moriyoshi Koizumi, Xinchen Hui\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Embed\0" as *const u8 as *const ::core::ffi::c_char,
            b"Edin Kadribasic\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"FastCGI Process Manager\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrei Nigmatulin, dreamcat4, Antony Dovgal, Jerome Loyet\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"litespeed\0" as *const u8 as *const ::core::ffi::c_char,
            b"George Wang\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char,
            b"Felipe Pena, Joe Watkins, Bob Weinand\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_MODULES) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Module Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_header(
            2 as ::core::ffi::c_int,
            b"Module\0" as *const u8 as *const ::core::ffi::c_char,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"BC Math\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Bzip2\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sterling Hughes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Calendar\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shane Caraveo, Colin Viebrock, Hartmut Holzgraefe, Wez Furlong\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"COM and .Net\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"ctype\0" as *const u8 as *const ::core::ffi::c_char,
            b"Hartmut Holzgraefe\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"cURL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sterling Hughes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Date/Time Support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Derick Rethans\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"DB-LIB (MS SQL, Sybase)\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Frank M. Kromann, Adam Baratz\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"DBA\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sascha Schumann, Marcus Boerger\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"DOM\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Stocker, Rob Richards, Marcus Boerger, Nora Dossche\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"enchant\0" as *const u8 as *const ::core::ffi::c_char,
            b"Pierre-Alain Joye, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"EXIF\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Marcus Boerger\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"FFI\0" as *const u8 as *const ::core::ffi::c_char,
            b"Dmitry Stogov\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"fileinfo\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ilia Alshanetsky, Pierre Alain Joye, Scott MacVicar, Derick Rethans, Anatol Belski\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Firebird driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ard Biesheuvel\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"FTP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stefan Esser, Andrew Skalski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"GD imaging\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Stig Bakken, Jim Winstead, Jouni Ahto, Ilia Alshanetsky, Pierre-Alain Joye, Marcus Boerger, Mark Randall\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"GetText\0" as *const u8 as *const ::core::ffi::c_char,
            b"Alex Plotnick\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"GNU GMP support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stanislav Malyshev\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Iconv\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rui Hirokawa, Stig Bakken, Moriyoshi Koizumi\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Input Filter\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Derick Rethans, Pierre-Alain Joye, Ilia Alshanetsky\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Internationalization\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ed Batutis, Vladimir Iordanov, Dmitry Lakhtyuk, Stanislav Malyshev, Vadim Savchuk, Kirti Velankar\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"JSON\0" as *const u8 as *const ::core::ffi::c_char,
            b"Jakub Zelenka, Omar Kilani, Scott MacVicar\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"LDAP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Amitay Isaacs, Eric Warnke, Rasmus Lerdorf, Gerrit Thomson, Stig Venaas\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"LIBXML\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Stocker, Rob Richards, Marcus Boerger, Wez Furlong, Shane Caraveo\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Multibyte String Functions\0" as *const u8 as *const ::core::ffi::c_char,
            b"Tsukada Takuya, Rui Hirokawa\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"MySQL driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"George Schlossnagle, Wez Furlong, Ilia Alshanetsky, Johannes Schlueter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"MySQLi\0" as *const u8 as *const ::core::ffi::c_char,
            b"Zak Greant, Georg Richter, Andrey Hristov, Ulf Wendel\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"MySQLnd\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrey Hristov, Ulf Wendel, Georg Richter, Johannes Schl\xC3\xBCter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"ODBC driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"ODBC\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Bakken, Andreas Karajannis, Frank M. Kromann, Daniel R. Kalowsky\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Opcache\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans, Zeev Suraski, Stanislav Malyshev, Dmitry Stogov, Xinchen Hui\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"OpenSSL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Venaas, Wez Furlong, Sascha Kettler, Scott MacVicar, Eliot Lear\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"pcntl\0" as *const u8 as *const ::core::ffi::c_char,
            b"Jason Greene, Arnaud Le Blanc\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Perl Compatible Regexps\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrei Zmievski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Archive\0" as *const u8 as *const ::core::ffi::c_char,
            b"Gregory Beaver, Marcus Boerger\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Data Objects\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Marcus Boerger, Sterling Hughes, George Schlossnagle, Ilia Alshanetsky\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP hash\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sara Golemon, Rasmus Lerdorf, Stefan Esser, Michael Wallner, Scott MacVicar\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Posix\0" as *const u8 as *const ::core::ffi::c_char,
            b"Kristian Koehntopp\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PostgreSQL driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Edin Kadribasic, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PostgreSQL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Jouni Ahto, Zeev Suraski, Yasuo Ohgaki, Chris Kings-Lynne\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"random\0" as *const u8 as *const ::core::ffi::c_char,
            b"Go Kudo, Tim D\xC3\xBCsterhus, Guilliam Xavier, Christoph M. Becker, Jakub Zelenka, Bob Weinand, M\xC3\xA1t\xC3\xA9 Kocsis, and Original RNG implementators\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Readline\0" as *const u8 as *const ::core::ffi::c_char,
            b"Thies C. Arntzen\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Reflection\0" as *const u8 as *const ::core::ffi::c_char,
            b"Marcus Boerger, Timm Friebe, George Schlossnagle, Andrei Zmievski, Johannes Schlueter\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Sessions\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sascha Schumann, Andrei Zmievski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Shared Memory Operations\0" as *const u8 as *const ::core::ffi::c_char,
            b"Slava Poliakov, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SimpleXML\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sterling Hughes, Marcus Boerger, Rob Richards\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SNMP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Harrie Hazewinkel, Mike Jackson, Steven Lawrance, Johann Hanne, Boris Lytochkin\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SOAP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Brad Lafountain, Shane Caraveo, Dmitry Stogov\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Sockets\0" as *const u8 as *const ::core::ffi::c_char,
            b"Chris Vandomelen, Sterling Hughes, Daniel Beulshausen, Jason Greene\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Sodium\0" as *const u8 as *const ::core::ffi::c_char,
            b"Frank Denis\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SPL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Marcus Boerger, Etienne Kneuss\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SQLite 3.x driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SQLite3\0" as *const u8 as *const ::core::ffi::c_char,
            b"Scott MacVicar, Ilia Alshanetsky, Brad Dewar\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"System V Message based IPC\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"System V Semaphores\0" as *const u8 as *const ::core::ffi::c_char,
            b"Tom May\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"System V Shared Memory\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Cartus\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"tidy\0" as *const u8 as *const ::core::ffi::c_char,
            b"John Coggeshall, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"tokenizer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrei Zmievski, Johannes Schlueter\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"uri\0" as *const u8 as *const ::core::ffi::c_char,
            b"M\xC3\xA1t\xC3\xA9 Kocsis, Tim D\xC3\xBCsterhus, Ignace Nyamagana Butera, Arnaud Le Blanc, Dennis Snell, Nora Dossche, Nicolas Grekas\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XML\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Bakken, Thies C. Arntzen, Sterling Hughes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XMLReader\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rob Richards\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XMLWriter\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rob Richards, Pierre-Alain Joye\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XSL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Stocker, Rob Richards\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Zip\0" as *const u8 as *const ::core::ffi::c_char,
            b"Pierre-Alain Joye, Remi Collet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Zlib\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Stefan Roehrich, Zeev Suraski, Jade Nicoletti, Michael Wallner\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_DOCS) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"PHP Documentation\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
            b"Mehdi Achour, Friedhelm Betz, Antony Dovgal, Nuno Lopes, Hannes Magnusson, Philip Olson, Georg Richter, Damien Seguy, Jakub Vrana, Adam Harvey\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Editor\0" as *const u8 as *const ::core::ffi::c_char,
            b"Peter Cowburn\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"User Note Maintainers\0" as *const u8 as *const ::core::ffi::c_char,
            b"Daniel P. Brown, Thiago Henrique Pojda\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Other Contributors\0" as *const u8 as *const ::core::ffi::c_char,
            b"Previously active authors, editors and other contributors are listed in the manual.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_QA) {
        php_info_print_table_start();
        php_info_print_table_header(
            1 as ::core::ffi::c_int,
            b"PHP Quality Assurance Team\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            1 as ::core::ffi::c_int,
            b"Ilia Alshanetsky, Joerg Behrens, Antony Dovgal, Stefan Esser, Moriyoshi Koizumi, Magnus Maatta, Sebastian Nohn, Derick Rethans, Melvyn Sopacua, Pierre-Alain Joye, Dmitry Stogov, Felipe Pena, David Soria Parra, Stanislav Malyshev, Julien Pauli, Stephen Zarkos, Anatol Belski, Remi Collet, Ferenc Kovacs\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_WEB) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Websites and Infrastructure team\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Websites Team\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Hannes Magnusson, Philip Olson, Lukas Kahwe Smith, Pierre-Alain Joye, Kalle Sommer Nielsen, Peter Cowburn, Adam Harvey, Ferenc Kovacs, Levi Morrison\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Event Maintainers\0" as *const u8 as *const ::core::ffi::c_char,
            b"Damien Seguy, Daniel P. Brown\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Network Infrastructure\0" as *const u8 as *const ::core::ffi::c_char,
            b"Daniel P. Brown\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Windows Infrastructure\0" as *const u8 as *const ::core::ffi::c_char,
            b"Alex Schoenmaker\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) && php_zend_type_core::flags_any_set(flag, PHP_CREDITS_FULLPAGE) {
        let mut __str_1: *const ::core::ffi::c_char =
            b"</div></body></html>\n\0" as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_1, strlen(__str_1));
    }
}
