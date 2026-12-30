// Round 549: ext/zend_test TU translated mechanically with
// c2rust (see NOTES.md); one of six modules of the standalone
// cdylib crate crates/zend_test. Host Zend/PHP symbols stay
// undefined in the .so and resolve from the loading php binary
// (--export-dynamic, round 519), mirroring a C shared extension.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
use php_zend_helpers::core_api2::{OnUpdateBool, OnUpdateLong, OnUpdateStr, OnUpdateStrNotEmpty, _call_user_function_impl, _php_stream_free, _php_stream_read, get_active_function_or_method_name, php_file_le_pstream, php_file_le_stream, zend_call_function, zend_fetch_resource2_ex, zend_ini_boolean_displayer_cb, zend_ini_long, zend_ini_parse_bool, zend_ini_parse_quantity, zend_ini_parse_uquantity, zend_lookup_class, zend_objects_new, zend_register_class_alias_ex, zend_register_ini_entries_ex, zend_register_internal_class_with_flags, zend_register_internal_interface, zend_register_resource, zend_strndup, zend_unregister_ini_entries_ex, zend_update_property_ex};
use php_c2rust_opcache::ext_opcache_zend_accelerator_api::opcache_preloading;
use php_zend_helpers::core_api::{_zend_bailout, _zend_hash_init, _zend_new_array, _zend_new_array_0, add_next_index_long, object_init_ex, object_properties_init, php_error_docref, php_info_print_table_row, zend_argument_type_error, zend_argument_value_error, zend_array_dup, zend_binary_strcasecmp, zend_class_implements, zend_error, zend_error_noreturn, zend_hash_add, zend_hash_destroy, zend_hash_extend, zend_hash_str_add, zend_hash_str_update, zend_parse_parameters, zend_register_long_constant, zend_register_string_constant, zend_strpprintf, zend_throw_error, zend_throw_exception, zend_wrong_parameter_error, zend_wrong_parameters_count_error, zend_wrong_parameters_none_error, zend_zval_type_name, zend_zval_value_name, zval_ptr_dtor};
use php_zend_helpers::alloc::{_efree, _efree_1024, _efree_112, _efree_128, _efree_1280, _efree_1536, _efree_16, _efree_160, _efree_1792, _efree_192, _efree_2048, _efree_224, _efree_24, _efree_256, _efree_2560, _efree_3072, _efree_32, _efree_320, _efree_384, _efree_40, _efree_448, _efree_48, _efree_512, _efree_56, _efree_64, _efree_640, _efree_768, _efree_8, _efree_80, _efree_896, _efree_96, _efree_huge, _efree_large, _emalloc, _emalloc_1024, _emalloc_112, _emalloc_128, _emalloc_1280, _emalloc_1536, _emalloc_16, _emalloc_160, _emalloc_1792, _emalloc_192, _emalloc_2048, _emalloc_224, _emalloc_24, _emalloc_256, _emalloc_2560, _emalloc_3072, _emalloc_32, _emalloc_320, _emalloc_384, _emalloc_40, _emalloc_448, _emalloc_48, _emalloc_512, _emalloc_56, _emalloc_64, _emalloc_640, _emalloc_768, _emalloc_8, _emalloc_80, _emalloc_896, _emalloc_96, _emalloc_huge, _emalloc_large, _erealloc};
use php_zend_helpers::sys::{fprintf};
use php_zend_helpers::sys::{__sigsetjmp, fread};
use php_c2rust_main::main_php_ini::display_ini_entries;
use php_c2rust_standard::ext_standard_info::php_info_print_table_end;
use php_c2rust_standard::ext_standard_info::php_info_print_table_start;
use php_c2rust_uri::ext_uri_php_uri::php_uri_struct_free;
use php_zend_helpers::sys::{__xmlDoValidityCheckingDefaultValue, __xmlLoadExtDtdDefaultValue, dlsym, xmlKeepBlanksDefault, xmlLineNumbersDefault, xmlPedanticParserDefault, xmlSubstituteEntitiesDefault};
use php_zend_helpers::sys::{free, malloc, memcpy, memset, raise, strlen};
use php_c2rust_uri::ext_uri_php_uri::php_uri_parse;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_scheme;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_username;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_password;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_host;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_port;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_path;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_query;
use php_c2rust_uri::ext_uri_php_uri::php_uri_get_fragment;
use php_c2rust_uri::ext_uri_php_uri::php_uri_free;
use php_c2rust_main::main_main::php_log_err_with_severity;
use php_c2rust_main::main_printf::php_printf;
use php_c2rust_main::main_rfc1867::destroy_uploaded_files_hash;
use php_c2rust_main::main_streams_cast::_php_stream_cast;
use crate::fiber::zend_test_fiber_init;
use crate::iterators::zend_test_iterators_init;
use crate::object_handlers::zend_test_object_handlers_init;
use crate::observer::zend_test_observer_init;
use crate::observer::zend_test_observer_shutdown;
use crate::observer::zend_test_observer_ginit;
use crate::observer::zend_test_observer_gshutdown;
use crate::zend_mm_custom_handlers::zend_test_mm_custom_handlers_rshutdown;
use crate::zend_mm_custom_handlers::zend_test_mm_custom_handlers_rinit;
use crate::zend_mm_custom_handlers::zend_test_mm_custom_handlers_minit;
pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _zend_mm_heap = php_zend_layout::ZendMmHeap;
pub type _zend_fiber_stack = php_zend_layout::ZendFiberStack;
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;
pub type _zend_encoding = php_zend_layout::ZendEncoding;
extern "C" {
    fn php_uri_parse_to_struct(
        uri_parser: *const php_uri_parser,
        uri_str: *const ::core::ffi::c_char,
        uri_str_len: size_t,
        read_mode: php_uri_component_read_mode,
        silent: bool,
    ) -> *mut php_uri;
    fn php_uri_get_parser(uri_parser_name: *mut zend_string) -> *const php_uri_parser;
    static mut stderr: *mut FILE;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_static_method(
        ce: *mut zend_class_entry,
        function_name_strval: *mut zend_string,
        key: *const zval,
    ) -> *mut zend_function;
    fn zend_std_get_method(
        obj_ptr: *mut *mut zend_object,
        method_name: *mut zend_string,
        key: *const zval,
    ) -> *mut zend_function;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    static mut zend_interrupt_function: php_zend_layout::OptRustFn1<*mut zend_execute_data, ()>;
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn compile_string(
        source_string: *mut zend_string,
        filename: *const ::core::ffi::c_char,
        position: zend_compile_position,
    ) -> *mut zend_op_array;
    fn zend_compile_string_to_ast(
        code: *mut zend_string,
        ast_arena: *mut *mut _zend_arena,
        filename: *mut zend_string,
    ) -> *mut zend_ast;
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_is_auto_global_str(name: *const ::core::ffi::c_char, len: size_t) -> bool;
    fn zend_type_to_string(type_0: zend_type) -> *mut zend_string;
    fn zend_ast_export(
        prefix: *const ::core::ffi::c_char,
        ast: *mut zend_ast,
        suffix: *const ::core::ffi::c_char,
    ) -> *mut zend_string;
    fn zend_ast_destroy(ast: *mut zend_ast);
    fn zend_register_functions(
        scope: *mut zend_class_entry,
        functions: *const zend_function_entry,
        function_table: *mut HashTable,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        property: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_property_info;
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_class_constant;
    fn zend_declare_class_constant_ex(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
    ) -> *mut zend_class_constant;
    fn object_init_with_constructor(
        arg: *mut zval,
        class_type: *mut zend_class_entry,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn zend_call_method_if_exists(
        object: *mut zend_object,
        method_name: *mut zend_string,
        retval: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
    ) -> zend_result;
    fn zend_set_local_var(
        name: *mut zend_string,
        value: *mut zval,
        force: bool,
    ) -> zend_result;
    fn zend_parse_arg_class(
        arg: *mut zval,
        pce: *mut *mut zend_class_entry,
        num: uint32_t,
        check_null: bool,
    ) -> bool;
    fn zend_parse_arg_number_or_str_slow(
        arg: *mut zval,
        dest: *mut *mut zval,
        arg_num: uint32_t,
    ) -> bool;
    fn _zend_mem_block_size(ptr: *mut ::core::ffi::c_void) -> size_t;
    fn is_zend_ptr(ptr: *const ::core::ffi::c_void) -> bool;
    fn zend_mm_startup() -> *mut zend_mm_heap;
    fn zend_mm_shutdown(heap: *mut zend_mm_heap, full_shutdown: bool, silent: bool);
    fn _zend_mm_alloc(heap: *mut zend_mm_heap, size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_mm_free(heap: *mut zend_mm_heap, p: *mut ::core::ffi::c_void);
    fn _zend_mm_realloc(
        heap: *mut zend_mm_heap,
        p: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_mm_set_heap(new_heap: *mut zend_mm_heap) -> *mut zend_mm_heap;
    fn zend_mm_get_heap() -> *mut zend_mm_heap;
    fn zend_mm_gc(heap: *mut zend_mm_heap) -> size_t;
    fn zend_mm_set_custom_handlers(
        heap: *mut zend_mm_heap,
        _malloc: php_zend_layout::OptRustFn1<size_t, *mut ::core::ffi::c_void>,
        _free: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
        _realloc: php_zend_layout::OptRustFn2<*mut ::core::ffi::c_void, size_t, *mut ::core::ffi::c_void>,
    );
    fn zend_alloc_ce_cache(type_name: *mut zend_string);
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
    fn zend_new_array_singleton() -> *mut HashTable;
    fn zend_new_pair(val1: *const zval, val2: *const zval) -> *mut HashTable;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    static mut zend_execute_ex: php_zend_layout::OptRustFn1<*mut zend_execute_data, ()>;
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn zend_get_called_scope(ex: *mut zend_execute_data) -> *mut zend_class_entry;
    fn get_function_or_method_name(func: *const zend_function) -> *mut zend_string;
    fn zend_call_stack_get(stack: *mut zend_call_stack) -> bool;
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_mark_internal_attribute(
        ce: *mut zend_class_entry,
    ) -> *mut zend_internal_attribute;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    static mut core_globals: _php_core_globals;
    fn zend_register_internal_enum(
        name: *const ::core::ffi::c_char,
        type_0: uint8_t,
        functions: *const zend_function_entry,
    ) -> *mut zend_class_entry;
    fn zend_enum_add_case_cstr(
        ce: *mut zend_class_entry,
        name: *const ::core::ffi::c_char,
        value: *mut zval,
    );
    fn zend_enum_get_case_cstr(
        ce: *mut zend_class_entry,
        name: *const ::core::ffi::c_char,
    ) -> *mut zend_object;
    static mut zend_ce_traversable: *mut zend_class_entry;
    static mut zend_ce_iterator: *mut zend_class_entry;
    static mut zend_ce_countable: *mut zend_class_entry;
    fn zend_call_method(
        object: *mut zend_object,
        obj_ce: *mut zend_class_entry,
        fn_proxy: *mut *mut zend_function,
        function_name: *const ::core::ffi::c_char,
        function_name_len: size_t,
        retval: *mut zval,
        param_count: uint32_t,
        arg1: *mut zval,
        arg2: *mut zval,
    ) -> *mut zval;
    fn zend_weakrefs_hash_add(
        ht: *mut HashTable,
        key: *mut zend_object,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_weakrefs_hash_del(ht: *mut HashTable, key: *mut zend_object) -> zend_result;
    fn zend_weakrefs_hash_clean(ht: *mut HashTable);
    fn zend_optimizer_register_pass(pass: zend_optimizer_pass_t) -> ::core::ffi::c_int;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_handle_post(arg: *mut ::core::ffi::c_void);
    fn sapi_read_post_data();
    fn zend_add_system_entropy(
        module_name: *const ::core::ffi::c_char,
        hook_name: *const ::core::ffi::c_char,
        data: *const ::core::ffi::c_void,
        size: size_t,
    ) -> zend_result;
}
pub type __builtin_va_list = [__va_list_tag; 1];
pub type __va_list_tag = php_zend_layout::VaListTag;
pub type size_t = usize;
pub type __int8_t = i8;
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type off_t = __off_t;
pub type off64_t = __off64_t;
pub type ssize_t = isize;
pub type int8_t = __int8_t;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
pub type timespec = php_zend_layout::Timespec;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type va_list = __gnuc_va_list;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
pub type zend_atomic_bool_s = php_zend_layout::ZendAtomicBool;
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type _zend_ast = php_zend_layout::ZendAst;
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type zend_type_list = php_zend_layout::ZendTypeList<zend_type>;
pub type HashPosition = uint32_t;
pub type _HashTableIterator = php_zend_layout::HashTableIterator<HashTable>;
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
pub type _zend_oom_info = php_zend_layout::ZendOomInfo<zend_string>;
pub type zend_oom_info = _zend_oom_info;
pub type zend_mm_heap = _zend_mm_heap;
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = php_zend_layout::LlistDtorFuncT;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_zend_test_globals = _zend_zend_test_globals;
pub type _zend_zend_test_globals = php_zend_layout::ZendZendTestGlobals<zend_string, HashTable, zend_array, zend_mm_heap, zend_test_fiber>;
pub type zend_test_fiber = _zend_test_fiber;
pub type _zend_test_fiber = php_zend_layout::ZendTestFiber<zval, zend_object, zend_fiber_context, zend_fcall_info, zend_fcall_info_cache>;
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type _zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_fcall_info = _zend_fcall_info;
pub type _zend_fcall_info = php_zend_layout::ZendFcallInfo<zval, zend_object, HashTable>;
pub type zend_fiber_context = _zend_fiber_context;
pub type _zend_fiber_context = php_zend_layout::NominalZendFiberContext<zend_fiber_stack, zval, zend_execute_data>;
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = php_zend_layout::ZendFiberClean<zend_fiber_context>;
pub type zend_fiber_coroutine = php_zend_layout::ZendFiberCoroutine<zend_fiber_transfer>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
pub type _zend_fiber_transfer = php_zend_layout::ZendFiberTransfer<zval, zend_fiber_context>;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type zend_string_init_interned_func_t = php_zend_layout::ZendStringInitInternedFuncT<zend_string>;
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
pub type zend_strtod_state = _zend_strtod_state;
pub type _zend_declarables = php_zend_layout::ZendDeclarables;
pub type zend_declarables = _zend_declarables;
pub type _zend_file_context = php_zend_layout::ZendFileContext<zend_string, HashTable>;
pub type zend_file_context = _zend_file_context;
pub type _zend_brk_cont_element = php_zend_layout::ZendBrkContElement;
pub type zend_brk_cont_element = _zend_brk_cont_element;
pub type _zend_oparray_context = php_zend_layout::ZendOparrayContext<zend_op_array, HashTable, zend_string>;
pub type zend_oparray_context = _zend_oparray_context;
pub type _zend_class_constant = php_zend_layout::ZendClassConstant<zval, zend_string, HashTable, zend_class_entry, zend_type>;
pub type zend_class_constant = _zend_class_constant;
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type __jmp_buf_tag = php_zend_layout::JmpBufTag;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type _zend_compiler_globals = php_zend_layout::ZendCompilerGlobals<zend_class_entry, zend_string, zend_op_array, HashTable, _zend_ini_parser_param>;
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
pub type _zend_arena = php_zend_layout::ZendArena;
pub type zend_encoding = _zend_encoding;
pub type _zend_ini_parser_param = php_zend_layout::ZendIniParserParam<zval>;
pub type zend_ini_parser_cb_t = php_zend_layout::ZendIniParserCbT<zval>;
pub type _zend_executor_globals = php_zend_layout::ZendExecutorGlobals<zval, zend_array, HashTable, _zend_execute_data, zend_class_entry, zend_object, zend_op, _zend_module_entry, zend_ini_entry, zend_string, zend_error_info, zend_fiber_context, zend_fiber, zend_function, zend_strtod_bigint>;
pub type zend_call_stack = _zend_call_stack;
pub type _zend_call_stack = php_zend_layout::ZendCallStack;
pub type zend_fiber = _zend_fiber;
pub type _zend_fiber = php_zend_layout::ZendFiberFull<zval, zend_execute_data, zend_object, zend_fiber_context, zend_fcall_info, zend_fcall_info_cache, zend_vm_stack>;
pub type zend_vm_stack = *mut _zend_vm_stack;
pub type _zend_vm_stack = php_zend_layout::ZendVmStack<zval>;
pub type zend_objects_store = _zend_objects_store;
pub type _zend_objects_store = php_zend_layout::ZendObjectsStore<zend_object>;
pub type zend_executor_globals = _zend_executor_globals;
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
pub type rsrc_dtor_func_t = php_zend_layout::RsrcDtorFuncT<zend_resource>;
pub type _zend_constant = php_zend_layout::ZendConstant<zval, zend_string, HashTable>;
pub type zend_constant = _zend_constant;
pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
pub type php_stream_wrapper = _php_stream_wrapper;
pub type _php_stream_wrapper = php_zend_layout::PhpStreamWrapper<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
pub type _php_stream_wrapper_ops = php_zend_layout::PhpStreamWrapperOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_context = _php_stream_context;
pub type _php_stream_context = php_zend_layout::PhpStreamContext<zval, zend_resource, ssize_t>;
pub type php_stream_notifier = _php_stream_notifier;
pub type _php_stream_notifier = php_zend_layout::PhpStreamNotifier<zval, zend_resource, ssize_t>;
pub type php_stream_notification_func = php_zend_layout::PhpStreamNotificationFunc<php_stream_context>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
pub type _php_stream_statbuf = php_zend_layout::PhpStreamStatbuf;
pub type php_stream_filter_chain = _php_stream_filter_chain;
pub type _php_stream_filter_chain = php_zend_layout::PhpStreamFilterChain<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_filter = _php_stream_filter;
pub type _php_stream_filter = php_zend_layout::PhpStreamFilter<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
pub type _php_stream_bucket_brigade = php_zend_layout::PhpStreamBucketBrigade;
pub type php_stream_bucket = _php_stream_bucket;
pub type _php_stream_bucket = php_zend_layout::PhpStreamBucket;
pub type php_stream_filter_ops = _php_stream_filter_ops;
pub type _php_stream_filter_ops = php_zend_layout::PhpStreamFilterOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
pub type _php_stream_ops = php_zend_layout::PhpStreamOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_uri_parser = php_zend_layout::PhpUriParser<C2RustUnnamed_15, zend_string, zval, php_uri_recomposition_mode>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V9<php_uri_property_handler>;
pub type php_uri_property_handler = php_zend_layout::PhpUriPropertyHandler<php_uri_property_handler_read, php_uri_property_handler_write>;
pub type php_uri_property_handler_write = php_zend_layout::PhpUriPropertyHandlerWrite<zval>;
pub type php_uri_property_handler_read = php_zend_layout::PhpUriPropertyHandlerRead<php_uri_component_read_mode, zval>;
pub type php_uri_component_read_mode = ::core::ffi::c_uint;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_UNICODE: php_uri_component_read_mode = 2;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII: php_uri_component_read_mode = 1;
pub const PHP_URI_COMPONENT_READ_MODE_RAW: php_uri_component_read_mode = 0;
pub type php_uri_recomposition_mode = ::core::ffi::c_uint;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_UNICODE: php_uri_recomposition_mode = 3;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_ASCII: php_uri_recomposition_mode = 2;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_UNICODE: php_uri_recomposition_mode = 1;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_ASCII: php_uri_recomposition_mode = 0;
pub type _php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub type arg_separators = _arg_separators;
pub type _arg_separators = php_zend_layout::ArgSeparators<zend_string>;
pub type zend_script = _zend_script;
pub type _zend_script = php_zend_layout::ZendScript<zend_string, HashTable, zend_op_array>;
pub type zend_optimizer_pass_t = php_zend_layout::ZendOptimizerPassT<zend_script>;
pub type zend_attribute = _zend_attribute;
pub type _zend_attribute = php_zend_layout::ZendAttribute<zend_string, zend_attribute_arg>;
pub type zend_attribute_arg = php_zend_layout::ZendAttributeArg<zend_string, zval>;
pub type zend_internal_attribute = _zend_internal_attribute;
pub type _zend_internal_attribute = php_zend_layout::ZendInternalAttribute<zend_string, zend_class_entry, zend_attribute>;
pub type sapi_globals_struct = _sapi_globals_struct;
pub type _sapi_globals_struct = php_zend_layout::SapiGlobals<sapi_request_info, sapi_headers_struct, zend_stat_t, HashTable, zval, zend_fcall_info_cache, sapi_request_parse_body_context>;
pub type sapi_request_parse_body_context = php_zend_layout::SapiRequestParseBodyContext<C2RustUnnamed_16>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V6;
pub type sapi_headers_struct = php_zend_layout::SapiHeaders<zend_llist>;
pub type sapi_request_info = php_zend_layout::SapiRequestInfo<_php_stream, sapi_post_entry>;
pub type sapi_post_entry = _sapi_post_entry;
pub type _sapi_post_entry = php_zend_layout::SapiPostEntry;
pub type sapi_module_struct = _sapi_module_struct;
pub type _sapi_module_struct = php_zend_layout::SapiModuleStruct<zval, HashTable, zend_stat_t, sapi_header_struct, sapi_header_op_enum, sapi_headers_struct, zend_result, uid_t, gid_t, zend_function_entry>;
pub type sapi_header_struct = php_zend_layout::SapiHeader;
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type php_uri_internal = php_zend_layout::PhpUriInternal<php_uri_parser>;
pub type php_uri = php_zend_layout::PhpUri<zend_string>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bug79096 {
    pub a: uint64_t,
    pub b: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bug80847_01 {
    pub b: uint64_t,
    pub c: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bug80847_02 {
    pub a: bug80847_01,
}
pub type bug_gh16013_enum = ::core::ffi::c_uint;
pub const BUG_GH16013_B: bug_gh16013_enum = 2;
pub const BUG_GH16013_A: bug_gh16013_enum = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bug_gh16013_int_struct {
    pub field: ::core::ffi::c_int,
}
use php_zend_helpers::atoll;

pub const UINTPTR_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const RTLD_NEXT: *mut ::core::ffi::c_void = -(1 as ::core::ffi::c_long)
    as *mut ::core::ffi::c_void;
use php_zend_helpers::zend_atomic_bool_store_ex;

pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const _ZEND_TYPE_INTERSECTION_BIT: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 19 as ::core::ffi::c_int;
pub const _ZEND_TYPE_UNION_BIT: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_int;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
use php_zend_helpers::zval_get_type;

pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
use php_zend_helpers::zval_gc_flags;

pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
use php_zend_helpers::zend_gc_refcount;

use php_zend_helpers::zend_gc_set_refcount;

use php_zend_helpers::zend_gc_addref;

use php_zend_helpers::zend_gc_try_delref;

use php_zend_helpers::zend_gc_delref;

use php_zend_helpers::zval_addref_p;

use php_zend_helpers::zval_delref_p;

pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_HANDLER: ::core::ffi::c_int = ZEND_ACC_CALL_VIA_TRAMPOLINE;
pub const ZEND_CALL_DYNAMIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 25 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_TEMPORARY: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe fn zend_register_class_alias(
    mut name: *const ::core::ffi::c_char,
    mut ce: *mut zend_class_entry,
) -> zend_result {
    return zend_register_class_alias_ex(
        name,
        strlen(name),
        ce,
        true,
    );
}
use php_zend_helpers::add_assoc_str;

pub const empty_fcall_info: zend_fcall_info = _zend_fcall_info {
    size: 0 as size_t,
    function_name: _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    },
    retval: ::core::ptr::null_mut::<zval>(),
    params: ::core::ptr::null_mut::<zval>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    param_count: 0,
    named_params: ::core::ptr::null_mut::<HashTable>(),
};
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe fn zend_forbid_dynamic_call() -> zend_result {
    let mut ex: *mut zend_execute_data = executor_globals.current_execute_data
        as *mut zend_execute_data;
    if php_zend_type_core::flags_any_set((*ex).This.u1.type_info, ZEND_CALL_DYNAMIC as uint32_t) {
        let mut function_or_method_name: *mut zend_string = get_active_function_or_method_name();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot call %.*s() dynamically\0" as *const u8
                as *const ::core::ffi::c_char,
            (*function_or_method_name).len as ::core::ffi::c_int,
            &raw mut (*function_or_method_name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(function_or_method_name as *mut zend_string);
        return FAILURE;
    }
    return SUCCESS;
}
use php_zend_helpers::zend_str_has_nul_byte;

pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_STRING: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_STRING_OR_NULL: ::core::ffi::c_int = 6
    as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12
    as ::core::ffi::c_int;
use php_zend_helpers::zend_parse_arg_long_ex;

use php_zend_helpers::zend_parse_arg_long;

#[inline(always)]
unsafe fn zend_parse_arg_number_or_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int
        || zval_get_type(arg) as ::core::ffi::c_int == 5 as ::core::ffi::c_int
        || zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return zend_parse_arg_number_or_str_slow(arg, dest, arg_num)
    }
    return true_0 != 0;
}
use php_zend_helpers::zend_parse_arg_str_ex;

use php_zend_helpers::zend_parse_arg_str;

use php_zend_helpers::zend_parse_arg_string;

use php_zend_helpers::zend_parse_arg_path_str;

use php_zend_helpers::zend_parse_arg_iterable;

use php_zend_helpers::zend_parse_arg_array;

use php_zend_helpers::zend_parse_arg_array_ht;

use php_zend_helpers::zend_parse_arg_obj;

use php_zend_helpers::zend_parse_arg_resource;

use php_zend_helpers::zend_parse_arg_func;

use php_zend_helpers::zend_parse_arg_zval_deref;

use php_zend_helpers::zend_parse_arg_obj_or_str;

use php_zend_helpers::zend_string_addref;

use php_zend_helpers::zend_string_falloc;

use php_zend_helpers::zend_string_alloc;

use php_zend_helpers::zend_string_init;

use php_zend_helpers::zend_string_copy;

use php_zend_helpers::zend_string_release;

use php_zend_helpers::zval_ptr_dtor_nogc;

pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
use php_zend_helpers::zend_hash_str_find_ptr;

use php_zend_helpers::instanceof_function;

use php_zend_helpers::zend_arena_destroy;

use php_zend_helpers::zend_call_stack_overflowed;

#[inline]
fn zend_call_stack_limit(
    mut base: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut reserved_size: size_t,
) -> *mut ::core::ffi::c_void {
    if (size > base as size_t) {
        return ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    base = (base as *mut int8_t).wrapping_offset(-(size as isize)) as *mut ::core::ffi::c_void;
    if ((18446744073709551615 as uintptr_t).wrapping_sub(base as uintptr_t)
        < reserved_size as uintptr_t)
    {
        return UINTPTR_MAX as *mut ::core::ffi::c_void;
    }
    return (base as *mut int8_t).wrapping_offset(reserved_size as isize)
        as *mut ::core::ffi::c_void;
}
pub const PHP_USER_CONSTANT: ::core::ffi::c_int = 0x7fffff as ::core::ffi::c_int;
pub const LOG_DEBUG: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub static mut zend_test_globals: zend_zend_test_globals = _zend_zend_test_globals {
    observer_enabled: 0,
    observer_show_output: 0,
    observer_observe_all: 0,
    observer_observe_includes: 0,
    observer_observe_functions: 0,
    observer_observe_declaring: 0,
    observer_observe_function_names: ::core::ptr::null::<zend_array>()
        as *mut zend_array,
    observer_show_return_type: 0,
    observer_show_return_value: 0,
    observer_show_init_backtrace: 0,
    observer_show_opcode: 0,
    observer_show_opcode_in_user_handler: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    observer_set_vm_interrupt_on_begin: 0,
    observer_set_vm_interrupt_on_begin_without_callback: 0,
    observer_set_vm_interrupt_on_end: 0,
    observer_throw_on_vm_interrupt: false,
    observer_nesting_depth: 0,
    observer_fiber_init: 0,
    observer_fiber_switch: 0,
    observer_fiber_destroy: 0,
    observer_execute_internal: 0,
    observer_reserve_op_array_handle: 0,
    global_weakmap: ::core::ptr::null::<HashTable>() as *mut HashTable,
    replace_zend_execute_ex: 0,
    register_passes: 0,
    rearm_vm_interrupt: false,
    print_stderr_mshutdown: false,
    warn_on_startup: false,
    limit_copy_file_range: 0,
    observe_opline_in_zendmm: 0,
    zend_orig_heap: ::core::ptr::null::<zend_mm_heap>() as *mut zend_mm_heap,
    zend_test_heap: ::core::ptr::null::<zend_mm_heap>() as *mut zend_mm_heap,
    active_fiber: ::core::ptr::null::<zend_test_fiber>() as *mut zend_test_fiber,
    quantity_value: 0,
    str_test: ::core::ptr::null::<zend_string>() as *mut zend_string,
    not_empty_str_test: ::core::ptr::null::<zend_string>() as *mut zend_string,
    zend_mm_custom_handlers_enabled: 0,
    original_heap: ::core::ptr::null::<zend_mm_heap>() as *mut zend_mm_heap,
    custom_malloc: None,
    custom_free: None,
    custom_realloc: None,
    custom_gc: None,
    custom_shutdown: None,
    observed_heap: ::core::ptr::null::<zend_mm_heap>() as *mut zend_mm_heap,
};
static mut zend_test_interface: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_child_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_gen_stub_flag_compatibility_test: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_attribute_test_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_trait: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_attribute: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_repeatable_attribute: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_parameter_attribute: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_property_attribute: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_attribute_with_arguments: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_class_with_method_with_parameter_attribute: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_child_class_with_method_with_parameter_attribute: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_class_with_property_attribute: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_forbid_dynamic_call: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_ns_foo_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_ns_unlikely_compile_error_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_ns_not_unlikely_compile_error_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_ns_bar_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_ns2_foo_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_ns2_ns_foo_class: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_unit_enum: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_string_enum: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_int_enum: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_enum_with_interface: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_magic_call: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zend_test_class_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
static mut le_throwing_resource: ::core::ffi::c_int = 0;
unsafe fn zif_zend_test_func(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = (*(*execute_data).func).common.function_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&mut (*__s).gc);
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    }
    zend_string_release(
        (*(*execute_data).func).common.function_name as *mut zend_string,
    );
    if (*execute_data).func == &raw mut executor_globals.trampoline {
        executor_globals.trampoline.common.attributes = ::core::ptr::null_mut::<
            HashTable,
        >();
        executor_globals.trampoline.common.function_name = ::core::ptr::null_mut::<
            zend_string,
        >();
    } else {
        _efree((*execute_data).func as *mut ::core::ffi::c_void);
    }
    (*execute_data).func = ::core::ptr::null_mut::<zend_function>();
}
unsafe fn zif_zend_trigger_bailout(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    zend_error(E_ERROR, b"Bailout\0" as *const u8 as *const ::core::ffi::c_char);
}
use crate::iterators::zim_ZendTest_Iterators_TraversableTest___construct as zif_zend_test_array_return;
unsafe fn zif_zend_test_nullable_array_return(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
use self::zif_zend_test_array_return as zif_zend_test_void_return;
unsafe extern "C" fn pass1(
    mut script: *mut zend_script,
    mut context: *mut ::core::ffi::c_void,
) {
    php_printf(b"pass1\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn pass2(
    mut script: *mut zend_script,
    mut context: *mut ::core::ffi::c_void,
) {
    php_printf(b"pass2\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe fn zif_zend_test_deprecated(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg1,
    );
}
use self::zif_zend_test_array_return as zif_zend_test_deprecated_attr;
unsafe fn zif_zend_test_nodiscard(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = 1 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
use self::zif_zend_test_nodiscard as zif_zend_test_deprecated_nodiscard;
unsafe fn zif_zend_create_unterminated_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    res = zend_string_alloc((*str).len, false)
        as *mut zend_string;
    memcpy(
        &raw mut (*res).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*str).len,
    );
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = res;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
unsafe fn zif_zend_terminate_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) = '\0'
        as i32 as ::core::ffi::c_char;
}
unsafe fn zif_zend_leak_bytes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut leakbytes: zend_long = 3 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut leakbytes,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if false {
        if leakbytes <= 8 as zend_long {
            _emalloc_8();
        } else {
            if leakbytes <= 16 as zend_long {
                _emalloc_16();
            } else {
                if leakbytes <= 24 as zend_long {
                    _emalloc_24();
                } else {
                    if leakbytes <= 32 as zend_long {
                        _emalloc_32();
                    } else {
                        if leakbytes <= 40 as zend_long {
                            _emalloc_40();
                        } else {
                            if leakbytes <= 48 as zend_long {
                                _emalloc_48();
                            } else {
                                if leakbytes <= 56 as zend_long {
                                    _emalloc_56();
                                } else {
                                    if leakbytes <= 64 as zend_long {
                                        _emalloc_64();
                                    } else {
                                        if leakbytes <= 80 as zend_long {
                                            _emalloc_80();
                                        } else {
                                            if leakbytes <= 96 as zend_long {
                                                _emalloc_96();
                                            } else {
                                                if leakbytes <= 112 as zend_long {
                                                    _emalloc_112();
                                                } else {
                                                    if leakbytes <= 128 as zend_long {
                                                        _emalloc_128();
                                                    } else {
                                                        if leakbytes <= 160 as zend_long {
                                                            _emalloc_160();
                                                        } else {
                                                            if leakbytes <= 192 as zend_long {
                                                                _emalloc_192();
                                                            } else {
                                                                if leakbytes <= 224 as zend_long {
                                                                    _emalloc_224();
                                                                } else {
                                                                    if leakbytes <= 256 as zend_long {
                                                                        _emalloc_256();
                                                                    } else {
                                                                        if leakbytes <= 320 as zend_long {
                                                                            _emalloc_320();
                                                                        } else {
                                                                            if leakbytes <= 384 as zend_long {
                                                                                _emalloc_384();
                                                                            } else {
                                                                                if leakbytes <= 448 as zend_long {
                                                                                    _emalloc_448();
                                                                                } else {
                                                                                    if leakbytes <= 512 as zend_long {
                                                                                        _emalloc_512();
                                                                                    } else {
                                                                                        if leakbytes <= 640 as zend_long {
                                                                                            _emalloc_640();
                                                                                        } else {
                                                                                            if leakbytes <= 768 as zend_long {
                                                                                                _emalloc_768();
                                                                                            } else {
                                                                                                if leakbytes <= 896 as zend_long {
                                                                                                    _emalloc_896();
                                                                                                } else {
                                                                                                    if leakbytes <= 1024 as zend_long {
                                                                                                        _emalloc_1024();
                                                                                                    } else {
                                                                                                        if leakbytes <= 1280 as zend_long {
                                                                                                            _emalloc_1280();
                                                                                                        } else {
                                                                                                            if leakbytes <= 1536 as zend_long {
                                                                                                                _emalloc_1536();
                                                                                                            } else {
                                                                                                                if leakbytes <= 1792 as zend_long {
                                                                                                                    _emalloc_1792();
                                                                                                                } else {
                                                                                                                    if leakbytes <= 2048 as zend_long {
                                                                                                                        _emalloc_2048();
                                                                                                                    } else {
                                                                                                                        if leakbytes <= 2560 as zend_long {
                                                                                                                            _emalloc_2560();
                                                                                                                        } else {
                                                                                                                            if leakbytes <= 3072 as zend_long {
                                                                                                                                _emalloc_3072();
                                                                                                                            } else {
                                                                                                                                if leakbytes as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                                                                                                                                    _emalloc_large(leakbytes as size_t);
                                                                                                                                } else {
                                                                                                                                    _emalloc_huge(leakbytes as size_t);
                                                                                                                                };
                                                                                                                            };
                                                                                                                        };
                                                                                                                    };
                                                                                                                };
                                                                                                            };
                                                                                                        };
                                                                                                    };
                                                                                                };
                                                                                            };
                                                                                        };
                                                                                    };
                                                                                };
                                                                            };
                                                                        };
                                                                    };
                                                                };
                                                            };
                                                        };
                                                    };
                                                };
                                            };
                                        };
                                    };
                                };
                            };
                        };
                    };
                };
            };
        };
    } else {
        _emalloc(leakbytes as size_t);
    };
}
unsafe fn zif_zend_test_erealloc_block_size(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut old_size: zend_long = 0;
    let mut new_size: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_70 = 9437375157805982253;
            } else {
                current_block_70 = 12124785117276362961;
            }
        } else {
            current_block_70 = 12124785117276362961;
        }
        match current_block_70 {
            9437375157805982253 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut old_size,
                    &raw mut _dummy,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_70 = 9437375157805982253;
                        } else {
                            current_block_70 = 11763295167351361500;
                        }
                    } else {
                        current_block_70 = 11763295167351361500;
                    }
                    match current_block_70 {
                        9437375157805982253 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut new_size,
                                &raw mut _dummy,
                                false,
                                _i,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if old_size < 1 as zend_long {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if new_size < 1 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut ptr: *mut ::core::ffi::c_void = _erealloc(
        if false {
            if old_size <= 8 as zend_long {
                _emalloc_8()
            } else if old_size <= 16 as zend_long {
                _emalloc_16()
            } else if old_size <= 24 as zend_long {
                _emalloc_24()
            } else if old_size <= 32 as zend_long {
                _emalloc_32()
            } else if old_size <= 40 as zend_long {
                _emalloc_40()
            } else if old_size <= 48 as zend_long {
                _emalloc_48()
            } else if old_size <= 56 as zend_long {
                _emalloc_56()
            } else if old_size <= 64 as zend_long {
                _emalloc_64()
            } else if old_size <= 80 as zend_long {
                _emalloc_80()
            } else if old_size <= 96 as zend_long {
                _emalloc_96()
            } else if old_size <= 112 as zend_long {
                _emalloc_112()
            } else if old_size <= 128 as zend_long {
                _emalloc_128()
            } else if old_size <= 160 as zend_long {
                _emalloc_160()
            } else if old_size <= 192 as zend_long {
                _emalloc_192()
            } else if old_size <= 224 as zend_long {
                _emalloc_224()
            } else if old_size <= 256 as zend_long {
                _emalloc_256()
            } else if old_size <= 320 as zend_long {
                _emalloc_320()
            } else if old_size <= 384 as zend_long {
                _emalloc_384()
            } else if old_size <= 448 as zend_long {
                _emalloc_448()
            } else if old_size <= 512 as zend_long {
                _emalloc_512()
            } else if old_size <= 640 as zend_long {
                _emalloc_640()
            } else if old_size <= 768 as zend_long {
                _emalloc_768()
            } else if old_size <= 896 as zend_long {
                _emalloc_896()
            } else if old_size <= 1024 as zend_long {
                _emalloc_1024()
            } else if old_size <= 1280 as zend_long {
                _emalloc_1280()
            } else if old_size <= 1536 as zend_long {
                _emalloc_1536()
            } else if old_size <= 1792 as zend_long {
                _emalloc_1792()
            } else if old_size <= 2048 as zend_long {
                _emalloc_2048()
            } else if old_size <= 2560 as zend_long {
                _emalloc_2560()
            } else if old_size <= 3072 as zend_long {
                _emalloc_3072()
            } else if old_size as size_t
                <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                    * 1024 as ::core::ffi::c_int) as size_t)
                    .wrapping_sub(
                        (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                            * 1 as ::core::ffi::c_int) as size_t,
                    )
            {
                _emalloc_large(old_size as size_t)
            } else {
                _emalloc_huge(old_size as size_t)
            }
        } else {
            _emalloc(old_size as size_t)
        },
        new_size as size_t,
    );
    let mut fresh: *mut ::core::ffi::c_void = if false {
        if new_size <= 8 as zend_long {
            _emalloc_8()
        } else if new_size <= 16 as zend_long {
            _emalloc_16()
        } else if new_size <= 24 as zend_long {
            _emalloc_24()
        } else if new_size <= 32 as zend_long {
            _emalloc_32()
        } else if new_size <= 40 as zend_long {
            _emalloc_40()
        } else if new_size <= 48 as zend_long {
            _emalloc_48()
        } else if new_size <= 56 as zend_long {
            _emalloc_56()
        } else if new_size <= 64 as zend_long {
            _emalloc_64()
        } else if new_size <= 80 as zend_long {
            _emalloc_80()
        } else if new_size <= 96 as zend_long {
            _emalloc_96()
        } else if new_size <= 112 as zend_long {
            _emalloc_112()
        } else if new_size <= 128 as zend_long {
            _emalloc_128()
        } else if new_size <= 160 as zend_long {
            _emalloc_160()
        } else if new_size <= 192 as zend_long {
            _emalloc_192()
        } else if new_size <= 224 as zend_long {
            _emalloc_224()
        } else if new_size <= 256 as zend_long {
            _emalloc_256()
        } else if new_size <= 320 as zend_long {
            _emalloc_320()
        } else if new_size <= 384 as zend_long {
            _emalloc_384()
        } else if new_size <= 448 as zend_long {
            _emalloc_448()
        } else if new_size <= 512 as zend_long {
            _emalloc_512()
        } else if new_size <= 640 as zend_long {
            _emalloc_640()
        } else if new_size <= 768 as zend_long {
            _emalloc_768()
        } else if new_size <= 896 as zend_long {
            _emalloc_896()
        } else if new_size <= 1024 as zend_long {
            _emalloc_1024()
        } else if new_size <= 1280 as zend_long {
            _emalloc_1280()
        } else if new_size <= 1536 as zend_long {
            _emalloc_1536()
        } else if new_size <= 1792 as zend_long {
            _emalloc_1792()
        } else if new_size <= 2048 as zend_long {
            _emalloc_2048()
        } else if new_size <= 2560 as zend_long {
            _emalloc_2560()
        } else if new_size <= 3072 as zend_long {
            _emalloc_3072()
        } else if new_size as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(new_size as size_t)
        } else {
            _emalloc_huge(new_size as size_t)
        }
    } else {
        _emalloc(new_size as size_t)
    };
    let mut __arr_1: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_next_index_long(return_value, _zend_mem_block_size(ptr) as zend_long);
    add_next_index_long(return_value, _zend_mem_block_size(fresh) as zend_long);
    _efree(fresh);
    _efree(ptr);
}
unsafe fn zif_zend_test_emalloc(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut size: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut size,
                    &raw mut _dummy,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut ptr: *mut ::core::ffi::c_void = if false {
        if size as size_t <= 8 as size_t {
            _emalloc_8()
        } else if size as size_t <= 16 as size_t {
            _emalloc_16()
        } else if size as size_t <= 24 as size_t {
            _emalloc_24()
        } else if size as size_t <= 32 as size_t {
            _emalloc_32()
        } else if size as size_t <= 40 as size_t {
            _emalloc_40()
        } else if size as size_t <= 48 as size_t {
            _emalloc_48()
        } else if size as size_t <= 56 as size_t {
            _emalloc_56()
        } else if size as size_t <= 64 as size_t {
            _emalloc_64()
        } else if size as size_t <= 80 as size_t {
            _emalloc_80()
        } else if size as size_t <= 96 as size_t {
            _emalloc_96()
        } else if size as size_t <= 112 as size_t {
            _emalloc_112()
        } else if size as size_t <= 128 as size_t {
            _emalloc_128()
        } else if size as size_t <= 160 as size_t {
            _emalloc_160()
        } else if size as size_t <= 192 as size_t {
            _emalloc_192()
        } else if size as size_t <= 224 as size_t {
            _emalloc_224()
        } else if size as size_t <= 256 as size_t {
            _emalloc_256()
        } else if size as size_t <= 320 as size_t {
            _emalloc_320()
        } else if size as size_t <= 384 as size_t {
            _emalloc_384()
        } else if size as size_t <= 448 as size_t {
            _emalloc_448()
        } else if size as size_t <= 512 as size_t {
            _emalloc_512()
        } else if size as size_t <= 640 as size_t {
            _emalloc_640()
        } else if size as size_t <= 768 as size_t {
            _emalloc_768()
        } else if size as size_t <= 896 as size_t {
            _emalloc_896()
        } else if size as size_t <= 1024 as size_t {
            _emalloc_1024()
        } else if size as size_t <= 1280 as size_t {
            _emalloc_1280()
        } else if size as size_t <= 1536 as size_t {
            _emalloc_1536()
        } else if size as size_t <= 1792 as size_t {
            _emalloc_1792()
        } else if size as size_t <= 2048 as size_t {
            _emalloc_2048()
        } else if size as size_t <= 2560 as size_t {
            _emalloc_2560()
        } else if size as size_t <= 3072 as size_t {
            _emalloc_3072()
        } else if size as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size as size_t)
        } else {
            _emalloc_huge(size as size_t)
        }
    } else {
        _emalloc(size as size_t)
    };
    memset(ptr, 0 as ::core::ffi::c_int, size as size_t);
    _efree(ptr);
}
unsafe fn zif_zend_test_callback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fci: zend_fcall_info = empty_fcall_info;
    let mut fci_cache: zend_fcall_info_cache = empty_fcall_info_cache;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_45: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_45 = 16738040538446813684;
            } else {
                current_block_45 = 13797916685926291137;
            }
        } else {
            current_block_45 = 13797916685926291137;
        }
        match current_block_45 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_func(
                    _arg,
                    &raw mut fci,
                    &raw mut fci_cache,
                    false,
                    &raw mut _error,
                    true,
                )
                {
                    if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                        _expected_type = (if false {
                            Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_FUNC as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _error_code = if false {
                            ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CALLBACK
                        };
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut p: *mut ::core::ffi::c_void = malloc(1024 as size_t);
    let mut result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    fci.retval = &raw mut result;
    fci.param_count = 0 as uint32_t;
    fci.params = ::core::ptr::null_mut::<zval>();
    zend_call_function(&raw mut fci, &raw mut fci_cache);
    zval_ptr_dtor(&raw mut result);
    free(p);
}
unsafe fn zif_zend_leak_variable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zv,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !(php_zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_nonzero()) {
        zend_error(
            E_WARNING,
            b"Cannot leak variable that is not refcounted\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    zval_addref_p(zv as *mut zval);
}
unsafe fn zif_zend_delref(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zv,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut _pz: *mut zval = zv;
    if php_zend_type_core::TypeFlags::new((*_pz).u1.v.type_flags).is_nonzero() {
        zval_delref_p(_pz as *mut zval);
    }
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
unsafe fn zif_zend_string_or_object(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 2122094917359643297;
            } else {
                current_block_42 = 13797916685926291137;
            }
        } else {
            current_block_42 = 13797916685926291137;
        }
        match current_block_42 {
            2122094917359643297 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj_or_str(
                    _arg,
                    &raw mut object,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    &raw mut str,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_OBJECT_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s).gc);
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    } else {
        let mut __z_1: *mut zval = return_value;
        let mut __o: *mut zend_object = object;
        zend_gc_addref(&mut (*__o).gc);
        (*__z_1).value.obj = __o as *mut zend_object;
        (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    };
}
unsafe fn zif_zend_string_or_object_or_null(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 2122094917359643297;
            } else {
                current_block_42 = 13797916685926291137;
            }
        } else {
            current_block_42 = 13797916685926291137;
        }
        match current_block_42 {
            2122094917359643297 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj_or_str(
                    _arg,
                    &raw mut object,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    &raw mut str,
                    true,
                    _i,
                )
                {
                    _expected_type = (if true {
                        Z_EXPECTED_OBJECT_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s).gc);
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    } else if php_zend_type_core::ptr_is_present(object.is_null()) {
        let mut __z_1: *mut zval = return_value;
        let mut __o: *mut zend_object = object;
        zend_gc_addref(&mut (*__o).gc);
        (*__z_1).value.obj = __o as *mut zend_object;
        (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
unsafe fn zif_zend_string_or_stdclass(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_44 = 13619784596304402172;
            } else {
                current_block_44 = 13797916685926291137;
            }
        } else {
            current_block_44 = 13797916685926291137;
        }
        match current_block_44 {
            13619784596304402172 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj_or_str(
                    _arg,
                    &raw mut object,
                    zend_standard_class_def as *mut zend_class_entry,
                    &raw mut str,
                    false,
                    _i,
                )
                {
                    if php_zend_type_core::ptr_is_present(zend_standard_class_def.is_null()) {
                        _error = &raw mut (*(*zend_standard_class_def).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if false {
                            ZPP_ERROR_WRONG_CLASS_OR_STRING_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS_OR_STRING
                        };
                    } else {
                        _expected_type = (if false {
                            Z_EXPECTED_OBJECT_OR_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT_OR_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s).gc);
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    } else {
        let mut __z_1: *mut zval = return_value;
        let mut __o: *mut zend_object = object;
        zend_gc_addref(&mut (*__o).gc);
        (*__z_1).value.obj = __o as *mut zend_object;
        (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    };
}
unsafe fn zif_zend_test_compile_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut source_string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut position: zend_long = ZEND_COMPILE_POSITION_AT_OPEN_TAG as ::core::ffi::c_int
        as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_99: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_99 = 15447629348493591490;
            } else {
                current_block_99 = 26972500619410423;
            }
        } else {
            current_block_99 = 26972500619410423;
        }
        match current_block_99 {
            15447629348493591490 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut source_string,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_99 = 15447629348493591490;
                        } else {
                            current_block_99 = 16738040538446813684;
                        }
                    } else {
                        current_block_99 = 16738040538446813684;
                    }
                    match current_block_99 {
                        15447629348493591490 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path_str(
                                _arg,
                                &raw mut filename,
                                false,
                                _i,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_99 = 15447629348493591490;
                                    } else {
                                        current_block_99 = 5793491756164225964;
                                    }
                                } else {
                                    current_block_99 = 5793491756164225964;
                                }
                                match current_block_99 {
                                    15447629348493591490 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut position,
                                            &raw mut _dummy,
                                            false,
                                            _i,
                                        )
                                        {
                                            _expected_type = (if false {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    op_array = compile_string(
        source_string,
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        position as zend_compile_position,
    );
    if php_zend_type_core::ptr_is_present(op_array.is_null()) {
        let mut retval: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        executor_globals.bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            retval.u1.type_info = IS_UNDEF as uint32_t;
            zend_execute(op_array, &raw mut retval);
        } else {
            executor_globals.bailout = __orig_bailout;
            destroy_op_array(op_array);
            if false {
                if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
                    _efree_8(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize
                {
                    _efree_16(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize
                {
                    _efree_24(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize
                {
                    _efree_32(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize
                {
                    _efree_40(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize
                {
                    _efree_48(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize
                {
                    _efree_56(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize
                {
                    _efree_64(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize
                {
                    _efree_80(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize
                {
                    _efree_96(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 112 as usize
                {
                    _efree_112(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 128 as usize
                {
                    _efree_128(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 160 as usize
                {
                    _efree_160(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 192 as usize
                {
                    _efree_192(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 224 as usize
                {
                    _efree_224(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 256 as usize
                {
                    _efree_256(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 320 as usize
                {
                    _efree_320(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 384 as usize
                {
                    _efree_384(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 448 as usize
                {
                    _efree_448(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 512 as usize
                {
                    _efree_512(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 640 as usize
                {
                    _efree_640(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 768 as usize
                {
                    _efree_768(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 896 as usize
                {
                    _efree_896(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 1024 as usize
                {
                    _efree_1024(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 1280 as usize
                {
                    _efree_1280(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 1536 as usize
                {
                    _efree_1536(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 1792 as usize
                {
                    _efree_1792(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 2048 as usize
                {
                    _efree_2048(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 2560 as usize
                {
                    _efree_2560(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= 3072 as usize
                {
                    _efree_3072(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _efree_large(
                        op_array as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_op_array>() as size_t,
                    );
                } else {
                    _efree_huge(
                        op_array as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_op_array>() as size_t,
                    );
                }
            } else {
                _efree(op_array as *mut ::core::ffi::c_void);
            }
            _zend_bailout(
                b"/home/hatch/workspace/php-src/ext/zend_test/test.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                378 as uint32_t,
            );
        }
        executor_globals.bailout = __orig_bailout;
        destroy_op_array(op_array);
        if false {
            if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
                _efree_8(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize {
                _efree_16(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize {
                _efree_24(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize {
                _efree_32(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize {
                _efree_40(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize {
                _efree_48(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize {
                _efree_56(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize {
                _efree_64(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize {
                _efree_80(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize {
                _efree_96(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 112 as usize {
                _efree_112(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 128 as usize {
                _efree_128(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 160 as usize {
                _efree_160(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 192 as usize {
                _efree_192(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 224 as usize {
                _efree_224(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 256 as usize {
                _efree_256(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 320 as usize {
                _efree_320(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 384 as usize {
                _efree_384(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 448 as usize {
                _efree_448(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 512 as usize {
                _efree_512(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 640 as usize {
                _efree_640(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 768 as usize {
                _efree_768(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 896 as usize {
                _efree_896(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1024 as usize {
                _efree_1024(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1280 as usize {
                _efree_1280(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1536 as usize {
                _efree_1536(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1792 as usize {
                _efree_1792(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2048 as usize {
                _efree_2048(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2560 as usize {
                _efree_2560(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 3072 as usize {
                _efree_3072(op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    op_array as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_op_array>() as size_t,
                );
            } else {
                _efree_huge(
                    op_array as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_op_array>() as size_t,
                );
            }
        } else {
            _efree(op_array as *mut ::core::ffi::c_void);
        }
    }
}
unsafe fn zif_zend_string_or_stdclass_or_null(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_44 = 13619784596304402172;
            } else {
                current_block_44 = 13797916685926291137;
            }
        } else {
            current_block_44 = 13797916685926291137;
        }
        match current_block_44 {
            13619784596304402172 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj_or_str(
                    _arg,
                    &raw mut object,
                    zend_standard_class_def as *mut zend_class_entry,
                    &raw mut str,
                    true,
                    _i,
                )
                {
                    if php_zend_type_core::ptr_is_present(zend_standard_class_def.is_null()) {
                        _error = &raw mut (*(*zend_standard_class_def).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if true {
                            ZPP_ERROR_WRONG_CLASS_OR_STRING_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS_OR_STRING
                        };
                    } else {
                        _expected_type = (if true {
                            Z_EXPECTED_OBJECT_OR_STRING_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT_OR_STRING as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s).gc);
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    } else if php_zend_type_core::ptr_is_present(object.is_null()) {
        let mut __z_1: *mut zval = return_value;
        let mut __o: *mut zend_object = object;
        zend_gc_addref(&mut (*__o).gc);
        (*__z_1).value.obj = __o as *mut zend_object;
        (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
unsafe fn zif_zend_number_or_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut input: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_number_or_str(
                    _arg,
                    &raw mut input,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_NUMBER_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_NUMBER_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    match zval_get_type(input) as ::core::ffi::c_int {
        IS_LONG => {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = (*input).value.lval;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        IS_DOUBLE => {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.dval = (*input).value.dval;
            (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
            return;
        }
        IS_STRING => {
            let mut __z_2: *mut zval = return_value;
            let mut __s: *mut zend_string = (*input).value.str_0 as *mut zend_string;
            (*__z_2).value.str_0 = __s as *mut zend_string;
            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&mut (*__s).gc);
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            }
            return;
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe fn zif_zend_number_or_string_or_null(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut input: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_number_or_str(
                    _arg,
                    &raw mut input,
                    true,
                    _i,
                )
                {
                    _expected_type = (if true {
                        Z_EXPECTED_NUMBER_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_NUMBER_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent(input.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    match zval_get_type(input) as ::core::ffi::c_int {
        IS_LONG => {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = (*input).value.lval;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        IS_DOUBLE => {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.dval = (*input).value.dval;
            (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
            return;
        }
        IS_STRING => {
            let mut __z_2: *mut zval = return_value;
            let mut __s: *mut zend_string = (*input).value.str_0 as *mut zend_string;
            (*__z_2).value.str_0 = __s as *mut zend_string;
            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&mut (*__s).gc);
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            }
            return;
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe fn zif_zend_weakmap_attach(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_69: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_69 = 777662472977924419;
            } else {
                current_block_69 = 13797916685926291137;
            }
        } else {
            current_block_69 = 13797916685926291137;
        }
        match current_block_69 {
            777662472977924419 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_69 = 777662472977924419;
                        } else {
                            current_block_69 = 1924505913685386279;
                        }
                    } else {
                        current_block_69 = 1924505913685386279;
                    }
                    match current_block_69 {
                        777662472977924419 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut value,
                                false,
                            );
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !zend_weakrefs_hash_add(zend_test_globals.global_weakmap, obj, value).is_null() {
        let mut _pz: *mut zval = value;
        if php_zend_type_core::TypeFlags::new((*_pz).u1.v.type_flags).is_nonzero() {
            zval_addref_p(_pz as *mut zval);
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
unsafe fn zif_zend_weakmap_remove(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = (if zend_weakrefs_hash_del(
        zend_test_globals.global_weakmap,
        obj,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe fn zif_zend_weakmap_dump(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __arr: *mut zend_array = zend_array_dup(zend_test_globals.global_weakmap)
        as *mut zend_array;
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
}
unsafe fn zif_zend_get_current_func_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut function_name: *mut zend_string = get_function_or_method_name(
        (*(*executor_globals.current_execute_data).prev_execute_data).func,
    );
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = function_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
unsafe fn zif_zend_test_override_libxml_global_state(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    *__xmlLoadExtDtdDefaultValue() = 1 as ::core::ffi::c_int;
    *__xmlDoValidityCheckingDefaultValue() = 1 as ::core::ffi::c_int;
    xmlPedanticParserDefault(1 as ::core::ffi::c_int);
    xmlSubstituteEntitiesDefault(1 as ::core::ffi::c_int);
    xmlLineNumbersDefault(1 as ::core::ffi::c_int);
    xmlKeepBlanksDefault(0 as ::core::ffi::c_int);
}
unsafe fn zif_zend_iterable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg2: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_71 = 17239133558811367971;
            } else {
                current_block_71 = 12124785117276362961;
            }
        } else {
            current_block_71 = 12124785117276362961;
        }
        match current_block_71 {
            17239133558811367971 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_iterable(
                    _arg,
                    &raw mut arg1,
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_ITERABLE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ITERABLE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = true;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_71 = 17239133558811367971;
                        } else {
                            current_block_71 = 6476622998065200121;
                        }
                    } else {
                        current_block_71 = 6476622998065200121;
                    }
                    match current_block_71 {
                        17239133558811367971 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_iterable(
                                _arg,
                                &raw mut arg2,
                                true,
                            )
                            {
                                _expected_type = (if true {
                                    Z_EXPECTED_ITERABLE_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ITERABLE as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
}
unsafe fn zif_zend_iterable_legacy(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg2: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_71 = 17239133558811367971;
            } else {
                current_block_71 = 12124785117276362961;
            }
        } else {
            current_block_71 = 12124785117276362961;
        }
        match current_block_71 {
            17239133558811367971 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_iterable(
                    _arg,
                    &raw mut arg1,
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_ITERABLE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ITERABLE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = true;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_71 = 17239133558811367971;
                        } else {
                            current_block_71 = 6476622998065200121;
                        }
                    } else {
                        current_block_71 = 6476622998065200121;
                    }
                    match current_block_71 {
                        17239133558811367971 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_iterable(
                                _arg,
                                &raw mut arg2,
                                true,
                            )
                            {
                                _expected_type = (if true {
                                    Z_EXPECTED_ITERABLE_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ITERABLE as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = arg1;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&mut (*_gc).gc);
    }
}
static arginfo_zend_iterable_legacy: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 13 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 13 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 13 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 13 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 13 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 13 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 13 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 13 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 13 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static mut ext_function_legacy: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
unsafe fn zif_zend_call_method(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut class_or_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut argc: ::core::ffi::c_int = (*execute_data).This.u2.num_args
        as ::core::ffi::c_int;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_126: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_126 = 7337917895049117968;
            } else {
                current_block_126 = 5601891728916014340;
            }
        } else {
            current_block_126 = 5601891728916014340;
        }
        match current_block_126 {
            7337917895049117968 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg,
                    &raw mut class_or_object,
                    false,
                );
                _i = _i.wrapping_add(1);
                if _optional {
                    if (_i > _num_args)
                    {
                        current_block_126 = 7337917895049117968;
                    } else {
                        current_block_126 = 313581471991351815;
                    }
                } else {
                    current_block_126 = 313581471991351815;
                }
                match current_block_126 {
                    7337917895049117968 => {}
                    _ => {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_str(
                            _arg,
                            &raw mut method_name,
                            false,
                            _i,
                        )
                        {
                            _expected_type = (if false {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        } else {
                            _optional = true;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_126 = 7337917895049117968;
                                } else {
                                    current_block_126 = 11052029508375673978;
                                }
                            } else {
                                current_block_126 = 11052029508375673978;
                            }
                            match current_block_126 {
                                7337917895049117968 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    zend_parse_arg_zval_deref(
                                        _arg,
                                        &raw mut arg1,
                                        false,
                                    );
                                    _i = _i.wrapping_add(1);
                                    if _optional {
                                        if (_i > _num_args) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            current_block_126 = 7337917895049117968;
                                        } else {
                                            current_block_126 = 562309032768341766;
                                        }
                                    } else {
                                        current_block_126 = 562309032768341766;
                                    }
                                    match current_block_126 {
                                        7337917895049117968 => {}
                                        _ => {
                                            _real_arg = _real_arg.offset(1);
                                            _arg = _real_arg;
                                            zend_parse_arg_zval_deref(
                                                _arg,
                                                &raw mut arg2,
                                                false,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if zval_get_type(class_or_object) as ::core::ffi::c_int == IS_OBJECT {
        obj = (*class_or_object).value.obj as *mut zend_object;
        ce = (*obj).ce as *mut zend_class_entry;
    } else if zval_get_type(class_or_object) as ::core::ffi::c_int == IS_STRING {
        ce = zend_lookup_class((*class_or_object).value.str_0 as *mut zend_string);
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
            zend_error_noreturn(
                E_ERROR,
                b"Unknown class '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*class_or_object).value.str_0).val
                    as *mut ::core::ffi::c_char,
            );
        }
    } else {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type object|string, %s given\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_zval_value_name(class_or_object),
        );
        return;
    }
    zend_call_method(
        obj,
        ce,
        ::core::ptr::null_mut::<*mut zend_function>(),
        &raw mut (*method_name).val as *mut ::core::ffi::c_char,
        (*method_name).len,
        return_value,
        (argc - 2 as ::core::ffi::c_int) as uint32_t,
        arg1,
        arg2,
    );
}
unsafe fn zif_zend_object_init_with_constructor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num_args: uint32_t = 0;
    let mut named_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_54: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_54 = 5235537862154438448;
            } else {
                current_block_54 = 12147880666119273379;
            }
        } else {
            current_block_54 = 12147880666119273379;
        }
        match current_block_54 {
            5235537862154438448 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_class(
                    _arg,
                    &raw mut ce,
                    _i,
                    false,
                )
                {
                    _error_code = ZPP_ERROR_FAILURE;
                } else {
                    let mut _num_varargs: uint32_t = _num_args.wrapping_sub(_i);
                    if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                        num_args = _num_varargs;
                    } else {
                        args = ::core::ptr::null_mut::<zval>();
                        num_args = 0 as uint32_t;
                    }
                    if php_zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t)
                    {
                        named_args = (*execute_data).extra_named_params
                            as *mut HashTable;
                    } else {
                        named_args = ::core::ptr::null_mut::<HashTable>();
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut obj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut status: zend_result = object_init_with_constructor(
        &raw mut obj,
        ce,
        num_args,
        args,
        named_args,
    );
    if status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        return;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = &raw mut obj;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
unsafe fn zif_zend_object_init_with_constructor_array(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_69: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_69 = 7385833325316299293;
            } else {
                current_block_69 = 13797916685926291137;
            }
        } else {
            current_block_69 = 13797916685926291137;
        }
        match current_block_69 {
            7385833325316299293 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_class(
                    _arg,
                    &raw mut ce,
                    _i,
                    false,
                )
                {
                    _error_code = ZPP_ERROR_FAILURE;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_69 = 7385833325316299293;
                        } else {
                            current_block_69 = 12497913735442871383;
                        }
                    } else {
                        current_block_69 = 12497913735442871383;
                    }
                    match current_block_69 {
                        7385833325316299293 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht(
                                _arg,
                                &raw mut args,
                                false,
                                false,
                                false,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut obj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut status: zend_result = object_init_with_constructor(
        &raw mut obj,
        ce,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        args,
    );
    if status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        return;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = &raw mut obj;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
unsafe fn zif_zend_call_method_if_exists(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_args: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_81: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_81 = 15587532755333643506;
            } else {
                current_block_81 = 12147880666119273379;
            }
        } else {
            current_block_81 = 12147880666119273379;
        }
        match current_block_81 {
            15587532755333643506 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_81 = 15587532755333643506;
                        } else {
                            current_block_81 = 14220266465818359136;
                        }
                    } else {
                        current_block_81 = 14220266465818359136;
                    }
                    match current_block_81 {
                        15587532755333643506 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut method_name,
                                false,
                                _i,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                let mut _num_varargs: uint32_t = _num_args
                                    .wrapping_sub(_i)
                                    .wrapping_sub(0 as uint32_t);
                                if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                                    num_args = _num_varargs;
                                    _i = _i.wrapping_add(_num_varargs);
                                    _real_arg = _real_arg.offset(_num_varargs as isize);
                                } else {
                                    args = ::core::ptr::null_mut::<zval>();
                                    num_args = 0 as uint32_t;
                                }
                                if ((*execute_data).This.u1.type_info
                                    & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int)
                                        as uint32_t != 0) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut status: zend_result = zend_call_method_if_exists(
        obj,
        method_name,
        return_value,
        num_args,
        args,
    );
    if status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            return;
        }
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
}
unsafe fn zif_zend_get_unit_enum(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __o: *mut zend_object = zend_enum_get_case_cstr(
        zend_test_unit_enum,
        b"Foo\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_gc_addref(&mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
unsafe fn zif_zend_test_zend_ini_parse_quantity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut str,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = zend_ini_parse_quantity(str, &raw mut errstr);
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    if php_zend_type_core::ptr_is_present(errstr.is_null()) {
        zend_error(
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*errstr).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(errstr as *mut zend_string);
    }
}
unsafe fn zif_zend_test_zend_ini_parse_uquantity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut errstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut str,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = zend_ini_parse_uquantity(str, &raw mut errstr) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    if php_zend_type_core::ptr_is_present(errstr.is_null()) {
        zend_error(
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*errstr).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(errstr as *mut zend_string);
    }
}
unsafe fn zif_zend_test_zend_ini_str(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_test_globals.str_test;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
unsafe fn zif_zend_test_is_string_marked_as_valid_utf8(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut str,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = (if zval_gc_flags((*str).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe fn zif_ZendTestNS2_namespaced_func(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
use self::zif_zend_test_array_return as zif_ZendTestNS2_namespaced_deprecated_func;
use self::zif_ZendTestNS2_namespaced_func as zif_ZendTestNS2_ZendSubNS_namespaced_func;
use self::zif_zend_test_array_return as zif_ZendTestNS2_ZendSubNS_namespaced_deprecated_func;
unsafe fn zif_zend_test_parameter_with_attribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut parameter,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = 1 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
use self::zif_zend_test_array_return as zif_zend_test_attribute_with_named_argument;
unsafe fn zif_zend_test_zend_call_stack_get(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stack: zend_call_stack = _zend_call_stack {
        base: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        max_size: 0,
    };
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if zend_call_stack_get(&raw mut stack) {
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
        str = zend_strpprintf(
            0 as size_t,
            b"%p\0" as *const u8 as *const ::core::ffi::c_char,
            stack.base,
        );
        add_assoc_str(
            return_value,
            b"base\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        );
        str = zend_strpprintf(
            0 as size_t,
            b"0x%zx\0" as *const u8 as *const ::core::ffi::c_char,
            stack.max_size,
        );
        add_assoc_str(
            return_value,
            b"max_size\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        );
        str = zend_strpprintf(
            0 as size_t,
            b"%p\0" as *const u8 as *const ::core::ffi::c_char,
            zend_call_stack_position(),
        );
        add_assoc_str(
            return_value,
            b"position\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        );
        str = zend_strpprintf(
            0 as size_t,
            b"%p\0" as *const u8 as *const ::core::ffi::c_char,
            executor_globals.stack_limit,
        );
        add_assoc_str(
            return_value,
            b"EG(stack_limit)\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        );
        return;
    }
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
pub static zend_call_stack_use_all_fun: php_zend_helpers::SyncStatic<php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, zend_long>> = php_zend_helpers::SyncStatic(None);
unsafe extern "C" fn zend_call_stack_use_all(
    mut limit: *mut ::core::ffi::c_void,
) -> zend_long {
    if zend_call_stack_overflowed(limit) {
        return 1 as zend_long;
    }
    return 1 as zend_long
        + zend_call_stack_use_all_fun.expect("non-null function pointer")(limit);
}
unsafe fn zif_zend_test_zend_call_stack_use_all(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stack: zend_call_stack = _zend_call_stack {
        base: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        max_size: 0,
    };
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if !zend_call_stack_get(&raw mut stack) {
        return;
    }
    ::core::ptr::write_volatile(
        &mut *zend_call_stack_use_all_fun
            as *mut php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, zend_long>,
        Some(
            zend_call_stack_use_all
               ,
        ),
    );
    let mut limit: *mut ::core::ffi::c_void = zend_call_stack_limit(
        stack.base,
        stack.max_size,
        4096 as size_t,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_call_stack_use_all(limit);
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe fn zif_zend_get_map_ptr_last(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = compiler_globals.map_ptr_last as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe fn zif_zend_test_crash(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _optional = true;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut message,
                    true,
                    _i,
                )
                {
                    _expected_type = (if true {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(message.is_null()) {
        php_printf(
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
        );
    }
    let mut invalid: *mut ::core::ffi::c_char = 1 as ::core::ffi::c_int
        as *mut ::core::ffi::c_char;
    php_printf(b"%s\0" as *const u8 as *const ::core::ffi::c_char, invalid);
}
unsafe fn zif_zend_test_uri_parser(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut uri_string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut parser_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_70 = 4746626699541760585;
            } else {
                current_block_70 = 13797916685926291137;
            }
        } else {
            current_block_70 = 13797916685926291137;
        }
        match current_block_70 {
            4746626699541760585 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut uri_string,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_70 = 4746626699541760585;
                        } else {
                            current_block_70 = 1924505913685386279;
                        }
                    } else {
                        current_block_70 = 1924505913685386279;
                    }
                    match current_block_70 {
                        4746626699541760585 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut parser_name,
                                false,
                                _i,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut parser: *const php_uri_parser = php_uri_get_parser(parser_name);
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        zend_argument_value_error(
            1 as uint32_t,
            b"Unknown parser\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut uri: *mut php_uri_internal = php_uri_parse(
        parser,
        &raw mut (*uri_string).val as *mut ::core::ffi::c_char,
        (*uri_string).len,
        false_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return;
    }
    let mut uri_struct: *mut php_uri = php_uri_parse_to_struct(
        parser,
        &raw mut (*uri_string).val as *mut ::core::ffi::c_char,
        (*uri_string).len,
        PHP_URI_COMPONENT_READ_MODE_RAW,
        false_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(uri_struct.is_null()) {
        return;
    }
    let mut value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr_1: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut normalized: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr_2: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_2: *mut zval = &raw mut normalized;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    php_uri_get_scheme(
        uri,
        PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII,
        &raw mut value,
    );
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_SCHEME as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_username(
        uri,
        PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII,
        &raw mut value,
    );
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_USERNAME as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_password(
        uri,
        PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII,
        &raw mut value,
    );
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PASSWORD as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_host(uri, PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII, &raw mut value);
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_HOST as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_port(uri, PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII, &raw mut value);
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PORT as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_path(uri, PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII, &raw mut value);
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PATH as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_query(uri, PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII, &raw mut value);
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_QUERY as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_fragment(
        uri,
        PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII,
        &raw mut value,
    );
    zend_hash_add(
        normalized.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_FRAGMENT as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    zend_hash_str_add(
        (*return_value).value.arr as *mut HashTable,
        b"normalized\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"normalized\0" as *const u8 as *const ::core::ffi::c_char),
        &raw mut normalized,
    );
    let mut raw: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr_3: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_3: *mut zval = &raw mut raw;
    (*__z_3).value.arr = __arr_3 as *mut zend_array;
    (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
    php_uri_get_scheme(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_SCHEME as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_username(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_USERNAME as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_password(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PASSWORD as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_host(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_HOST as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_port(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PORT as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_path(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PATH as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_query(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_QUERY as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    php_uri_get_fragment(uri, PHP_URI_COMPONENT_READ_MODE_RAW, &raw mut value);
    zend_hash_add(
        raw.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_FRAGMENT as ::core::ffi::c_int as isize),
        &raw mut value,
    );
    zend_hash_str_add(
        (*return_value).value.arr as *mut HashTable,
        b"raw\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"raw\0" as *const u8 as *const ::core::ffi::c_char),
        &raw mut raw,
    );
    let mut from_struct: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr_4: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_4: *mut zval = &raw mut from_struct;
    (*__z_4).value.arr = __arr_4 as *mut zend_array;
    (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
    if php_zend_type_core::ptr_is_present((*uri_struct).scheme.is_null()) {
        let mut __z_5: *mut zval = &raw mut dummy;
        let mut __s: *mut zend_string = (*uri_struct).scheme;
        (*__z_5).value.str_0 = __s as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_5).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s).gc);
            (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        dummy.u1.type_info = IS_NULL as uint32_t;
    }
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_SCHEME as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    if php_zend_type_core::ptr_is_present((*uri_struct).user.is_null()) {
        let mut __z_6: *mut zval = &raw mut dummy;
        let mut __s_0: *mut zend_string = (*uri_struct).user;
        (*__z_6).value.str_0 = __s_0 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_6).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s_0).gc);
            (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        dummy.u1.type_info = IS_NULL as uint32_t;
    }
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_USERNAME as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    if php_zend_type_core::ptr_is_present((*uri_struct).password.is_null()) {
        let mut __z_7: *mut zval = &raw mut dummy;
        let mut __s_1: *mut zend_string = (*uri_struct).password;
        (*__z_7).value.str_0 = __s_1 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_7).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s_1).gc);
            (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        dummy.u1.type_info = IS_NULL as uint32_t;
    }
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PASSWORD as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    if php_zend_type_core::ptr_is_present((*uri_struct).host.is_null()) {
        let mut __z_8: *mut zval = &raw mut dummy;
        let mut __s_2: *mut zend_string = (*uri_struct).host;
        (*__z_8).value.str_0 = __s_2 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_8).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s_2).gc);
            (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        dummy.u1.type_info = IS_NULL as uint32_t;
    }
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_HOST as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    let mut __z_9: *mut zval = &raw mut dummy;
    (*__z_9).value.lval = (*uri_struct).port;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PORT as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    if php_zend_type_core::ptr_is_present((*uri_struct).path.is_null()) {
        let mut __z_10: *mut zval = &raw mut dummy;
        let mut __s_3: *mut zend_string = (*uri_struct).path;
        (*__z_10).value.str_0 = __s_3 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_10).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s_3).gc);
            (*__z_10).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        dummy.u1.type_info = IS_NULL as uint32_t;
    }
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_PATH as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    if php_zend_type_core::ptr_is_present((*uri_struct).query.is_null()) {
        let mut __z_11: *mut zval = &raw mut dummy;
        let mut __s_4: *mut zend_string = (*uri_struct).query;
        (*__z_11).value.str_0 = __s_4 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_4).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_11).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s_4).gc);
            (*__z_11).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        dummy.u1.type_info = IS_NULL as uint32_t;
    }
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_QUERY as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    if php_zend_type_core::ptr_is_present((*uri_struct).fragment.is_null()) {
        let mut __z_12: *mut zval = &raw mut dummy;
        let mut __s_5: *mut zend_string = (*uri_struct).fragment;
        (*__z_12).value.str_0 = __s_5 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_5).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_12).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&mut (*__s_5).gc);
            (*__z_12).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        dummy.u1.type_info = IS_NULL as uint32_t;
    }
    zend_hash_add(
        from_struct.value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_FRAGMENT as ::core::ffi::c_int as isize),
        &raw mut dummy,
    );
    zend_hash_str_add(
        (*return_value).value.arr as *mut HashTable,
        b"struct\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"struct\0" as *const u8 as *const ::core::ffi::c_char),
        &raw mut from_struct,
    );
    php_uri_struct_free(uri_struct);
    php_uri_free(uri);
}
unsafe fn zif_zend_test_raise_and_throw(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut signo: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut signo,
                    &raw mut _dummy,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if raise(signo as ::core::ffi::c_int) != 0 as ::core::ffi::c_int {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"raise() failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    zend_throw_exception(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Exception after raise()\0" as *const u8 as *const ::core::ffi::c_char,
        0 as zend_long,
    );
}
unsafe fn has_opline(mut execute_data: *mut zend_execute_data) -> bool {
    return php_zend_type_core::ptr_is_present(execute_data.is_null()) && php_zend_type_core::ptr_is_present((*execute_data).func.is_null())
        && (*(*execute_data).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
        && php_zend_type_core::ptr_is_present((*execute_data).opline.is_null());
}
pub unsafe extern "C" fn zend_test_custom_malloc(
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    has_opline(executor_globals.current_execute_data as *mut zend_execute_data);
    return _zend_mm_alloc(zend_test_globals.zend_orig_heap, len);
}
pub unsafe extern "C" fn zend_test_custom_free(mut ptr: *mut ::core::ffi::c_void) {
    has_opline(executor_globals.current_execute_data as *mut zend_execute_data);
    _zend_mm_free(zend_test_globals.zend_orig_heap, ptr);
}
pub unsafe extern "C" fn zend_test_custom_realloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    has_opline(executor_globals.current_execute_data as *mut zend_execute_data);
    return _zend_mm_realloc(zend_test_globals.zend_orig_heap, ptr, len);
}
unsafe fn zend_test_reset_heap(
    mut zend_test_globals_0: *mut zend_zend_test_globals,
) {
    if php_zend_type_core::ptr_is_present((*zend_test_globals_0).zend_test_heap.is_null()) {
        free((*zend_test_globals_0).zend_test_heap as *mut ::core::ffi::c_void);
        (*zend_test_globals_0).zend_test_heap = ::core::ptr::null_mut::<zend_mm_heap>();
        zend_mm_set_heap((*zend_test_globals_0).zend_orig_heap);
    }
}
unsafe fn OnUpdateZendTestObserveOplineInZendMM(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(new_value.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut int_value: ::core::ffi::c_int = zend_ini_parse_bool(new_value)
        as ::core::ffi::c_int;
    if int_value == 1 as ::core::ffi::c_int {
        zend_test_globals.zend_test_heap = malloc(4096 as size_t) as *mut zend_mm_heap;
        memset(
            zend_test_globals.zend_test_heap as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            4096 as size_t,
        );
        zend_mm_set_custom_handlers(
            zend_test_globals.zend_test_heap,
            Some(
                zend_test_custom_malloc
                   ,
            ),
            Some(
                zend_test_custom_free
                   ,
            ),
            Some(
                zend_test_custom_realloc
                   ,
            ),
        );
        zend_test_globals.zend_orig_heap = zend_mm_get_heap();
        zend_mm_set_heap(zend_test_globals.zend_test_heap);
    } else {
        zend_test_reset_heap(&raw mut zend_test_globals);
    }
    return OnUpdateBool(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe fn zif_zend_test_fill_packed_array(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if (zval_get_type(_arg) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                }
                let mut _zv: *mut zval = _arg;
                if zval_get_type(_zv) as ::core::ffi::c_int == IS_ARRAY {
                    let mut __zv: *mut zval = _zv;
                    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
                    if (zend_gc_refcount(&(*_arr).gc) > 1 as uint32_t)
                    {
                        let mut __arr: *mut zend_array = zend_array_dup(_arr)
                            as *mut zend_array;
                        let mut __z: *mut zval = __zv;
                        (*__z).value.arr = __arr as *mut zend_array;
                        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                        zend_gc_try_delref(&mut (*_arr).gc);
                    }
                }
                if !zend_parse_arg_array_ht(
                    _arg,
                    &raw mut parameter,
                    false,
                    false,
                    true,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !(php_zend_type_core::flags_any_set((*parameter).u.flags, HASH_FLAG_PACKED as uint32_t)) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be a packed array\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    zend_hash_extend(
        parameter,
        (*parameter).nNumUsed.wrapping_add(10 as uint32_t),
        true_0 != 0,
    );
    let mut __fill_ht: *mut HashTable = parameter;
    let mut __fill_val: *mut zval = (*__fill_ht)
        .c2rust_unnamed
        .arPacked
        .offset((*__fill_ht).nNumUsed as isize);
    let mut __fill_idx: uint32_t = (*__fill_ht).nNumUsed;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < 10 as ::core::ffi::c_int {
        let mut value: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z_0: *mut zval = &raw mut value;
        (*__z_0).value.lval = i as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        let mut _z1: *mut zval = __fill_val;
        let mut _z2: *const zval = &raw mut value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        __fill_val = __fill_val.offset(1);
        __fill_idx = __fill_idx.wrapping_add(1);
        i += 1;
    }
    (*__fill_ht).nNumOfElements = (*__fill_ht)
        .nNumOfElements
        .wrapping_add(__fill_idx.wrapping_sub((*__fill_ht).nNumUsed));
    (*__fill_ht).nNumUsed = __fill_idx;
    (*__fill_ht).nNextFreeElement = __fill_idx as zend_long;
    (*__fill_ht).nInternalPointer = 0 as uint32_t;
}
unsafe fn zif_get_open_basedir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null()) {
        let mut _s: *const ::core::ffi::c_char = core_globals.open_basedir;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
unsafe fn OnUpdateZendTestWarnOnStartup(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut result: zend_result = OnUpdateBool(
        entry,
        new_value,
        mh_arg1,
        mh_arg2,
        mh_arg3,
        stage,
    ) as zend_result;
    if result as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int {
        if *((mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize)
            as *mut bool)
        {
            zend_error(
                E_WARNING,
                b"Test startup warning from zend_test\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    return result as ::core::ffi::c_int;
}
use self::zif_ZendTestNS2_namespaced_func as zif_zend_test_is_pcre_bundled;
unsafe fn zif_zend_test_cast_fread(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 1345366029464561491;
            } else {
                current_block_42 = 26972500619410423;
            }
        } else {
            current_block_42 = 26972500619410423;
        }
        match current_block_42 {
            1345366029464561491 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_resource(
                    _arg,
                    &raw mut stream_zv,
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    stream = zend_fetch_resource2_ex(
        stream_zv,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return;
    }
    if _php_stream_cast(
        stream,
        0 as ::core::ffi::c_int,
        &raw mut fp as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
        0x8 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut size: size_t = 10240 as size_t;
    let mut buf: *mut ::core::ffi::c_char = malloc(size) as *mut ::core::ffi::c_char;
    let mut bail: bool = false_0 != 0;
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        (fread(buf as *mut ::core::ffi::c_void, 1 as size_t, size, fp) == 0)
            as ::core::ffi::c_int;
    } else {
        executor_globals.bailout = __orig_bailout;
        bail = true_0 != 0;
    }
    executor_globals.bailout = __orig_bailout;
    free(buf as *mut ::core::ffi::c_void);
    if bail {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/zend_test/test.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1124 as uint32_t,
        );
    }
}
unsafe fn zif_zend_test_is_zend_ptr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut addr: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 12124785117276362961;
            }
        } else {
            current_block_42 = 12124785117276362961;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut addr,
                    &raw mut _dummy,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = (if is_zend_ptr(addr as *mut ::core::ffi::c_void)
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe fn zif_zend_test_log_err_debug(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 12124785117276362961;
            }
        } else {
            current_block_42 = 12124785117276362961;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut str,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_log_err_with_severity(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        LOG_DEBUG,
    );
}
static mut zend_test_post_stream: *mut php_stream = ::core::ptr::null::<php_stream>()
    as *mut php_stream;
unsafe fn zend_test_reset_track_vars(
    mut track_vars: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) {
    zend_is_auto_global_str(name, name_len);
    let mut zv: *mut zval = (&raw mut core_globals.http_globals as *mut zval)
        .offset(track_vars as isize) as *mut zval;
    zval_ptr_dtor_nogc(zv as *mut zval);
    let mut __arr: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
}
unsafe fn zend_test_publish_track_vars(
    mut track_vars: ::core::ffi::c_int,
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) {
    let mut zv: *mut zval = (&raw mut core_globals.http_globals as *mut zval)
        .offset(track_vars as isize) as *mut zval;
    zend_hash_str_update(
        &raw mut executor_globals.symbol_table,
        name,
        name_len,
        zv as *mut zval,
    );
    zval_addref_p(zv as *mut zval);
}
unsafe fn zend_test_read_post(
    mut buffer: *mut ::core::ffi::c_char,
    mut count_bytes: size_t,
) -> size_t {
    let mut read_bytes: ssize_t = _php_stream_read(
        zend_test_post_stream,
        buffer,
        count_bytes,
    );
    return if php_zend_type_core::value_is_positive(read_bytes) { read_bytes as size_t } else { 0 as size_t };
}
unsafe fn zif_zend_test_handle_post_data(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut content_type: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut content_type_len: size_t = 0;
    let mut content_length: zend_long = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_102: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_102 = 8140372313878014523;
            } else {
                current_block_102 = 5601891728916014340;
            }
        } else {
            current_block_102 = 5601891728916014340;
        }
        match current_block_102 {
            8140372313878014523 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_resource(
                    _arg,
                    &raw mut stream_zv,
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_102 = 8140372313878014523;
                        } else {
                            current_block_102 = 14945149239039849694;
                        }
                    } else {
                        current_block_102 = 14945149239039849694;
                    }
                    match current_block_102 {
                        8140372313878014523 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut content_type,
                                &raw mut content_type_len,
                                false,
                                _i,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_102 = 8140372313878014523;
                                    } else {
                                        current_block_102 = 16108440464692313034;
                                    }
                                } else {
                                    current_block_102 = 16108440464692313034;
                                }
                                match current_block_102 {
                                    8140372313878014523 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut content_length,
                                            &raw mut _dummy,
                                            false,
                                            _i,
                                        )
                                        {
                                            _expected_type = (if false {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    stream = zend_fetch_resource2_ex(
        stream_zv,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return;
    }
    zend_test_reset_track_vars(
        TRACK_VARS_POST,
        b"_POST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_test_reset_track_vars(
        TRACK_VARS_FILES,
        b"_FILES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    if php_zend_type_core::ptr_is_present(sapi_globals.rfc1867_uploaded_files.is_null()) {
        destroy_uploaded_files_hash();
    }
    let mut old_stream: *mut php_stream = zend_test_post_stream;
    let mut old_read_post: php_zend_layout::OptRustFn2<*mut ::core::ffi::c_char, size_t, size_t> = sapi_module.read_post;
    let mut old_request_info: sapi_request_info = sapi_globals.request_info;
    let mut old_read_post_bytes: int64_t = sapi_globals.read_post_bytes;
    let mut old_post_read: ::core::ffi::c_uchar = sapi_globals.post_read;
    zend_test_post_stream = stream;
    sapi_module.read_post = Some(
        zend_test_read_post
           ,
    );
    sapi_globals.request_info.request_method = b"POST\0" as *const u8
        as *const ::core::ffi::c_char;
    sapi_globals.request_info.content_type = content_type;
    sapi_globals.request_info.content_length = content_length;
    sapi_globals.request_info.content_type_dup = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    sapi_globals.request_info.post_entry = ::core::ptr::null_mut::<sapi_post_entry>();
    sapi_globals.request_info.request_body = ::core::ptr::null_mut::<_php_stream>();
    sapi_globals.read_post_bytes = 0 as int64_t;
    sapi_globals.post_read = 0 as ::core::ffi::c_uchar;
    let mut bailed_out: bool = false_0 != 0;
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        sapi_read_post_data();
        sapi_handle_post(
            (&raw mut core_globals.http_globals as *mut zval)
                .offset(TRACK_VARS_POST as isize) as *mut zval
                as *mut ::core::ffi::c_void,
        );
    } else {
        executor_globals.bailout = __orig_bailout;
        bailed_out = true_0 != 0;
    }
    executor_globals.bailout = __orig_bailout;
    zend_test_publish_track_vars(
        TRACK_VARS_POST,
        b"_POST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    zend_test_publish_track_vars(
        TRACK_VARS_FILES,
        b"_FILES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    if php_zend_type_core::ptr_is_present(sapi_globals.request_info.request_body.is_null()) {
        _php_stream_free(
            sapi_globals.request_info.request_body as *mut php_stream,
            PHP_STREAM_FREE_CLOSE,
        );
    }
    if php_zend_type_core::ptr_is_present(sapi_globals.request_info.content_type_dup.is_null()) {
        _efree(sapi_globals.request_info.content_type_dup as *mut ::core::ffi::c_void);
    }
    zend_test_post_stream = old_stream;
    sapi_module.read_post = old_read_post;
    sapi_globals.request_info = old_request_info;
    sapi_globals.read_post_bytes = old_read_post_bytes;
    sapi_globals.post_read = old_post_read;
    if bailed_out {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/zend_test/test.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1256 as uint32_t,
        );
    }
}
unsafe fn zif_zend_new_singleton_array(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __arr: *mut zend_array = zend_new_array_singleton() as *mut zend_array;
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
}
unsafe fn zif_zend_test_set_local_var(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_69: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_69 = 777662472977924419;
            } else {
                current_block_69 = 13797916685926291137;
            }
        } else {
            current_block_69 = 13797916685926291137;
        }
        match current_block_69 {
            777662472977924419 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut name,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_69 = 777662472977924419;
                        } else {
                            current_block_69 = 1924505913685386279;
                        }
                    } else {
                        current_block_69 = 1924505913685386279;
                    }
                    match current_block_69 {
                        777662472977924419 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut value,
                                false,
                            );
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut _pz: *mut zval = value;
    if php_zend_type_core::TypeFlags::new((*_pz).u1.v.type_flags).is_nonzero() {
        zval_addref_p(_pz as *mut zval);
    }
    if zend_set_local_var(name, value, false_0 != 0) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        zval_ptr_dtor(value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe fn zend_test_class_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut obj: *mut zend_object = zend_objects_new(class_type);
    object_properties_init(obj, class_type);
    (*obj).handlers = &raw mut zend_test_class_handlers;
    return obj;
}
unsafe fn zend_test_class_method_get(
    mut object: *mut *mut zend_object,
    mut name: *mut zend_string,
    mut key: *const zval,
) -> *mut zend_function {
    if (*name).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            b"test\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        let mut fptr: *mut zend_internal_function = ::core::ptr::null_mut::<
            zend_internal_function,
        >();
        if php_zend_type_core::ptr_is_absent(executor_globals.trampoline.common.function_name.is_null())
        {
            fptr = &raw mut executor_globals.trampoline as *mut zend_internal_function;
        } else {
            fptr = (if false {
                if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<zend_internal_function>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<zend_internal_function>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_internal_function>() as size_t)
            }) as *mut zend_internal_function;
        }
        memset(
            fptr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        (*fptr).type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
        (*fptr).num_args = 0 as uint32_t;
        (*fptr).scope = (**object).ce as *mut zend_class_entry;
        (*fptr).fn_flags = ZEND_ACC_CALL_VIA_HANDLER as uint32_t;
        (*fptr).function_name = zend_string_copy(name as *mut zend_string)
            as *mut zend_string;
        (*fptr).handler = Some(
            zif_zend_test_func
               ,
        );
        (*fptr).doc_comment = ::core::ptr::null_mut::<zend_string>();
        return fptr as *mut zend_function;
    }
    return zend_std_get_method(object, name, key as *const zval) as *mut zend_function;
}
unsafe fn zend_test_class_static_method_get(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
) -> *mut zend_function {
    if (*name).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            b"test\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        let mut fptr: *mut zend_internal_function = ::core::ptr::null_mut::<
            zend_internal_function,
        >();
        if php_zend_type_core::ptr_is_absent(executor_globals.trampoline.common.function_name.is_null())
        {
            fptr = &raw mut executor_globals.trampoline as *mut zend_internal_function;
        } else {
            fptr = (if false {
                if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_internal_function>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<zend_internal_function>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<zend_internal_function>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_internal_function>() as size_t)
            }) as *mut zend_internal_function;
        }
        memset(
            fptr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        (*fptr).type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
        (*fptr).num_args = 0 as uint32_t;
        (*fptr).scope = ce;
        (*fptr).fn_flags = (ZEND_ACC_CALL_VIA_HANDLER | ZEND_ACC_STATIC) as uint32_t;
        (*fptr).function_name = zend_string_copy(name as *mut zend_string)
            as *mut zend_string;
        (*fptr).handler = Some(
            zif_zend_test_func
               ,
        );
        (*fptr).doc_comment = ::core::ptr::null_mut::<zend_string>();
        return fptr as *mut zend_function;
    }
    return zend_std_get_static_method(ce, name, ::core::ptr::null::<zval>())
        as *mut zend_function;
}
pub unsafe extern "C" fn zend_attribute_validate_zendtestattribute(
    mut attr: *mut zend_attribute,
    mut target: uint32_t,
    mut scope: *mut zend_class_entry,
) -> *mut zend_string {
    if target != ZEND_ATTRIBUTE_TARGET_CLASS as uint32_t {
        return zend_string_init(
            b"Only classes can be marked with #[ZendTestAttribute]\0" as *const u8
                as *const ::core::ffi::c_char,
            strlen(
                b"Only classes can be marked with #[ZendTestAttribute]\0" as *const u8
                    as *const ::core::ffi::c_char,
            ),
            false,
        ) as *mut zend_string;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
unsafe fn zim__ZendTestClass___toString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
}
unsafe fn zim__ZendTestClass_is_object(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = 42 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe fn zim__ZendTestClass_returnsStatic(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    object_init_ex(return_value, zend_get_called_scope(execute_data));
}
unsafe fn zim__ZendTestClass_returnsThrowable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Dummy\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe fn zim__ZendTestClass_variadicTest(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        let mut _num_varargs: uint32_t = _num_args
            .wrapping_sub(_i)
            .wrapping_sub(0 as uint32_t);
        if (php_zend_type_core::value_is_positive(_num_varargs))
        {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs as ::core::ffi::c_int;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as ::core::ffi::c_int;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t != 0)
        {
            _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        let mut arg: *mut zval = args.offset(i as isize);
        if !(zval_get_type(arg) as ::core::ffi::c_int == IS_STRING) {
            if !(zval_get_type(arg) as ::core::ffi::c_int == IS_OBJECT
                && instanceof_function((*(*arg).value.obj).ce, zend_ce_iterator)
                    as ::core::ffi::c_int != 0)
            {
                zend_argument_type_error(
                    (i + 1 as ::core::ffi::c_int) as uint32_t,
                    b"must be of class Iterator or a string, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    zend_zval_type_name(arg),
                );
                return;
            }
        }
        i += 1;
    }
    object_init_ex(return_value, zend_get_called_scope(execute_data));
}
use self::zim__ZendTestClass_returnsThrowable as zim__ZendTestChildClass_returnsThrowable;
use self::zif_ZendTestNS2_namespaced_func as zim_ZendAttributeTest_testMethod;
use self::zif_ZendTestNS2_namespaced_func as zim__ZendTestTrait_testMethod;
unsafe fn zim_ZendTestNS_Foo_method(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = 0 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
use self::zif_zend_test_nullable_array_return as zim_ZendTestNS_UnlikelyCompileError_method;
use self::zif_zend_test_nullable_array_return as zim_ZendTestNS_NotUnlikelyCompileError_method;
use self::zif_zend_test_array_return as zim_ZendTestNS2_Foo_method;
use self::zif_zend_test_array_return as zim_ZendTestNS2_ZendSubNS_Foo_method;
unsafe fn zim_ZendTestParameterAttribute___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut parameter,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = (&raw mut (*(*execute_data).This.value.obj)
        .properties_table as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = parameter;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&mut (*__s).gc);
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    };
}
use self::zim_ZendTestParameterAttribute___construct as zim_ZendTestPropertyAttribute___construct;
unsafe fn zim_ZendTestAttributeWithArguments___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_40: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_40 = 2543120759711851213;
            } else {
                current_block_40 = 12124785117276362961;
            }
        } else {
            current_block_40 = 12124785117276362961;
        }
        match current_block_40 {
            2543120759711851213 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg,
                    &raw mut arg,
                    false,
                );
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut property_name: *mut zend_string = zend_string_init(
        b"arg\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"arg\0" as *const u8 as *const ::core::ffi::c_char),
        false,
    ) as *mut zend_string;
    zend_update_property_ex(
        zend_test_attribute_with_arguments,
        (*execute_data).This.value.obj as *mut zend_object,
        property_name,
        arg,
    );
    zend_string_release(property_name as *mut zend_string);
}
unsafe fn zim_ZendTestClassWithMethodWithParameterAttribute_no_override(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut parameter,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = 2 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
unsafe fn zim_ZendTestClassWithMethodWithParameterAttribute_override(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut parameter,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = 3 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
unsafe fn zim_ZendTestChildClassWithMethodWithParameterAttribute_override(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut parameter,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = 4 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
unsafe fn zim_ZendTestForbidDynamicCall_call(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    zend_forbid_dynamic_call();
}
use self::zim_ZendTestForbidDynamicCall_call as zim_ZendTestForbidDynamicCall_callStatic;
unsafe fn zim__ZendTestMagicCall___call(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arguments: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_70 = 4746626699541760585;
            } else {
                current_block_70 = 13797916685926291137;
            }
        } else {
            current_block_70 = 13797916685926291137;
        }
        match current_block_70 {
            4746626699541760585 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut name,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_70 = 4746626699541760585;
                        } else {
                            current_block_70 = 1924505913685386279;
                        }
                    } else {
                        current_block_70 = 1924505913685386279;
                    }
                    match current_block_70 {
                        4746626699541760585 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array(
                                _arg,
                                &raw mut arguments,
                                false,
                                false,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut name_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut name_zv;
    let mut __s: *mut zend_string = name;
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    zend_string_addref(name as *mut zend_string);
    let mut _pz: *mut zval = arguments;
    if php_zend_type_core::TypeFlags::new((*_pz).u1.v.type_flags).is_nonzero() {
        zval_addref_p(_pz as *mut zval);
    }
    let mut __arr_1: *mut zend_array = zend_new_pair(&raw mut name_zv, arguments)
        as *mut zend_array;
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr_1 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
}
unsafe fn zim__ZendTestMagicCallForward___call(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arguments: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_70 = 4746626699541760585;
            } else {
                current_block_70 = 13797916685926291137;
            }
        } else {
            current_block_70 = 13797916685926291137;
        }
        match current_block_70 {
            4746626699541760585 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut name,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_70 = 4746626699541760585;
                        } else {
                            current_block_70 = 1924505913685386279;
                        }
                    } else {
                        current_block_70 = 1924505913685386279;
                    }
                    match current_block_70 {
                        4746626699541760585 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array(
                                _arg,
                                &raw mut arguments,
                                false,
                                false,
                            )
                            {
                                _expected_type = (if false {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    ({
        let mut __x: *mut zval = arguments as *mut zval;
    });
    let mut func: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut func;
    let mut __s: *mut zend_string = name;
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    _call_user_function_impl(
        ::core::ptr::null_mut::<zval>(),
        &raw mut func,
        &raw mut rv,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<HashTable>(),
    );
    let mut _z3: *mut zval = &raw mut rv;
    if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
        if (php_zend_type_core::TypeInfo::new((*_z3).u1.type_info).type_tag() == 10)
        {
            _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
            if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                zval_addref_p(_z3 as *mut zval);
            }
        } else {
            zval_addref_p(_z3 as *mut zval);
        }
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = _z3;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    zval_ptr_dtor(&raw mut rv);
}
static mut zend_test_prev_interrupt_function: php_zend_layout::OptRustFn1<*mut zend_execute_data, ()> = None;
unsafe extern "C" fn zend_test_rearm_interrupt_function(
    mut execute_data: *mut zend_execute_data,
) {
    zend_atomic_bool_store_ex(&raw mut executor_globals.vm_interrupt, true_0 != 0);
    if zend_test_prev_interrupt_function.is_some() {
        zend_test_prev_interrupt_function
            .expect("non-null function pointer")(execute_data);
    }
}
static mut ini_entries: [zend_ini_entry_def; 12] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 12];
pub static mut old_zend_execute_ex: php_zend_layout::OptRustFn1<*mut zend_execute_data, ()> = None;
unsafe extern "C" fn custom_zend_execute_ex(mut execute_data: *mut zend_execute_data) {
    old_zend_execute_ex.expect("non-null function pointer")(execute_data);
}
unsafe extern "C" fn le_throwing_resource_dtor(mut rsrc: *mut zend_resource) {
    zend_throw_exception(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Throwing resource destructor called\0" as *const u8
            as *const ::core::ffi::c_char,
        0 as zend_long,
    );
}
unsafe fn zim__ZendTestClass_takesUnionType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut type_matches: bool = instanceof_function((*obj).ce, zend_standard_class_def)
        as ::core::ffi::c_int != 0
        || php_zend_type_core::value_is_nonzero(instanceof_function((*obj).ce, zend_ce_iterator) as ::core::ffi::c_int);
    if !type_matches {
        let mut ty: *mut zend_string = zend_type_to_string(
            (*(*(*execute_data).func).internal_function.arg_info).type_0,
        );
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type %s, %s given\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*ty).val as *mut ::core::ffi::c_char,
            &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(ty as *mut zend_string);
        return;
    }
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
unsafe fn create_test_dnf_type() -> zend_type {
    let mut class_Iterator: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Iterator\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true_0 != 0,
    ) as *mut zend_string;
    zend_alloc_ce_cache(class_Iterator as *mut zend_string);
    let mut class_Traversable: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_TRAVERSABLE as ::core::ffi::c_int as isize) as *mut zend_string;
    let mut class_Countable: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Countable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true_0 != 0,
    ) as *mut zend_string;
    zend_alloc_ce_cache(class_Countable as *mut zend_string);
    let mut intersection_list: *mut zend_type_list = malloc(
        (::core::mem::size_of::<zend_type_list>() as size_t)
            .wrapping_add(
                ((2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
            ),
    ) as *mut zend_type_list;
    (*intersection_list).num_types = 2 as uint32_t;
    *(&raw mut (*intersection_list).types as *mut zend_type)
        .offset(0 as ::core::ffi::c_int as isize) = zend_type {
        ptr: class_Traversable as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    *(&raw mut (*intersection_list).types as *mut zend_type)
        .offset(1 as ::core::ffi::c_int as isize) = zend_type {
        ptr: class_Countable as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    let mut union_list: *mut zend_type_list = malloc(
        (::core::mem::size_of::<zend_type_list>() as size_t)
            .wrapping_add(
                ((2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
            ),
    ) as *mut zend_type_list;
    (*union_list).num_types = 2 as uint32_t;
    *(&raw mut (*union_list).types as *mut zend_type)
        .offset(0 as ::core::ffi::c_int as isize) = zend_type {
        ptr: class_Iterator as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    *(&raw mut (*union_list).types as *mut zend_type)
        .offset(1 as ::core::ffi::c_int as isize) = zend_type {
        ptr: intersection_list as *mut ::core::ffi::c_void,
        type_mask: _ZEND_TYPE_LIST_BIT as uint32_t
            | _ZEND_TYPE_INTERSECTION_BIT as uint32_t | 0 as uint32_t,
    };
    return zend_type {
        ptr: union_list as *mut ::core::ffi::c_void,
        type_mask: _ZEND_TYPE_LIST_BIT as uint32_t | _ZEND_TYPE_UNION_BIT as uint32_t
            | 0 as uint32_t,
    };
}
unsafe fn register_ZendTestClass_dnf_property(mut ce: *mut zend_class_entry) {
    let mut prop_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"dnfProperty\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true_0 != 0,
    ) as *mut zend_string;
    let mut default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut type_0: zend_type = create_test_dnf_type();
    zend_declare_typed_property(
        ce,
        prop_name,
        &raw mut default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        type_0,
    );
}
static arginfo_zend_test_internal_dnf_arguments: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic({
    [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: ::core::ptr::null::<::core::ffi::c_void>()
                    as *mut ::core::ffi::c_void,
                type_mask: 0,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: ::core::ptr::null::<::core::ffi::c_void>()
                    as *mut ::core::ffi::c_void,
                type_mask: 0,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]
});
unsafe extern "C" fn zend_test_internal_dnf_arguments(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    false,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut type_matches: bool = instanceof_function((*obj).ce, zend_ce_iterator)
        as ::core::ffi::c_int != 0
        || php_zend_type_core::value_is_nonzero(instanceof_function((*obj).ce, zend_ce_traversable) as ::core::ffi::c_int)
            && instanceof_function((*obj).ce, zend_ce_countable) as ::core::ffi::c_int
                != 0;
    if !type_matches {
        let mut ty: *mut zend_string = zend_type_to_string(
            arginfo_zend_test_internal_dnf_arguments[1 as ::core::ffi::c_int as usize]
                .type_0,
        );
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type %s, %s given\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*ty).val as *mut ::core::ffi::c_char,
            &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(ty as *mut zend_string);
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __o: *mut zend_object = obj;
    zend_gc_addref(&mut (*__o).gc);
    (*__z_0).value.obj = __o as *mut zend_object;
    (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
}
static mut dynamic_function_entries: [zend_function_entry; 2] = {
    [
        _zend_function_entry {
            fname: b"zend_test_internal_dnf_arguments\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zend_test_internal_dnf_arguments
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_internal_dnf_arguments.0
                as *mut zend_internal_arg_info,
            num_args: 1 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]
};
unsafe fn register_dynamic_function_entries(
    mut module_type: ::core::ffi::c_int,
) {
    arginfo_zend_test_internal_dnf_arguments[0 as ::core::ffi::c_int as usize].type_0 = create_test_dnf_type();
    arginfo_zend_test_internal_dnf_arguments[1 as ::core::ffi::c_int as usize].type_0 = create_test_dnf_type();
    zend_register_functions(
        ::core::ptr::null_mut::<zend_class_entry>(),
        &raw const dynamic_function_entries as *const zend_function_entry,
        ::core::ptr::null_mut::<HashTable>(),
        module_type,
    );
}
pub unsafe fn zm_startup_zend_test(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    register_dynamic_function_entries(type_0);
    zend_test_interface = register_class__ZendTestInterface();
    zend_test_class = register_class__ZendTestClass(zend_test_interface);
    register_ZendTestClass_dnf_property(zend_test_class);
    (*zend_test_class).c2rust_unnamed_0.create_object = Some(
        zend_test_class_new
           ,
    );
    (*zend_test_class).get_static_method = Some(
        zend_test_class_static_method_get
           ,
    )
       ;
    zend_test_child_class = register_class__ZendTestChildClass(zend_test_class);
    memcpy(
        &raw mut zend_test_class_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    zend_test_class_handlers.get_method = Some(
        zend_test_class_method_get
           ,
    );
    zend_test_gen_stub_flag_compatibility_test = register_class_ZendTestGenStubFlagCompatibilityTest();
    zend_attribute_test_class = register_class_ZendAttributeTest();
    zend_test_trait = register_class__ZendTestTrait();
    register_test_symbols(module_number);
    zend_test_attribute = register_class_ZendTestAttribute();
    let mut attr: *mut zend_internal_attribute = zend_mark_internal_attribute(
        zend_test_attribute,
    );
    (*attr).validator = Some(
        zend_attribute_validate_zendtestattribute
           ,
    )
       ;
    zend_test_repeatable_attribute = register_class_ZendTestRepeatableAttribute();
    zend_mark_internal_attribute(zend_test_repeatable_attribute);
    zend_test_parameter_attribute = register_class_ZendTestParameterAttribute();
    zend_mark_internal_attribute(zend_test_parameter_attribute);
    zend_test_property_attribute = register_class_ZendTestPropertyAttribute();
    zend_mark_internal_attribute(zend_test_property_attribute);
    zend_test_attribute_with_arguments = register_class_ZendTestAttributeWithArguments();
    zend_mark_internal_attribute(zend_test_attribute_with_arguments);
    zend_test_class_with_method_with_parameter_attribute = register_class_ZendTestClassWithMethodWithParameterAttribute();
    zend_test_child_class_with_method_with_parameter_attribute = register_class_ZendTestChildClassWithMethodWithParameterAttribute(
        zend_test_class_with_method_with_parameter_attribute,
    );
    zend_test_class_with_property_attribute = register_class_ZendTestClassWithPropertyAttribute();
    let mut prop_info: *mut zend_property_info = zend_hash_str_find_ptr(
        &raw mut (*zend_test_class_with_property_attribute).properties_info,
        b"attributed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_property_info;
    zend_add_property_attribute(
        zend_test_class_with_property_attribute,
        prop_info,
        (*zend_test_attribute).name,
        0 as uint32_t,
    );
    zend_test_forbid_dynamic_call = register_class_ZendTestForbidDynamicCall();
    zend_test_ns_foo_class = register_class_ZendTestNS_Foo();
    zend_test_ns_unlikely_compile_error_class = register_class_ZendTestNS_UnlikelyCompileError();
    zend_test_ns_not_unlikely_compile_error_class = register_class_ZendTestNS_NotUnlikelyCompileError();
    zend_test_ns_bar_class = register_class_ZendTestNS_Bar();
    zend_test_ns2_foo_class = register_class_ZendTestNS2_Foo();
    zend_test_ns2_ns_foo_class = register_class_ZendTestNS2_ZendSubNS_Foo();
    zend_test_unit_enum = register_class_ZendTestUnitEnum();
    zend_test_string_enum = register_class_ZendTestStringEnum();
    zend_test_int_enum = register_class_ZendTestIntEnum();
    zend_test_enum_with_interface = register_class_ZendTestEnumWithInterface(
        zend_test_interface,
    );
    zend_test_magic_call = register_class__ZendTestMagicCall();
    register_class__ZendTestMagicCallForward();
    zend_register_functions(
        ::core::ptr::null_mut::<zend_class_entry>(),
        &raw const ext_function_legacy as *const zend_function_entry,
        ::core::ptr::null_mut::<HashTable>(),
        (*executor_globals.current_module).type_0 as ::core::ffi::c_int,
    );
    if type_0 != MODULE_TEMPORARY {
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
        if zend_ini_long(
            b"zend_test.register_system_entropy\0" as *const u8
                as *const ::core::ffi::c_char,
            strlen(
                b"zend_test.register_system_entropy\0" as *const u8
                    as *const ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int,
        ) != 0
            && zend_add_system_entropy(
                b"zend_test\0" as *const u8 as *const ::core::ffi::c_char,
                b"test\0" as *const u8 as *const ::core::ffi::c_char,
                b"test entropy\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to register system entropy\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if php_zend_type_core::value_is_nonzero(zend_test_globals.replace_zend_execute_ex) {
        old_zend_execute_ex = zend_execute_ex;
        zend_execute_ex = Some(
            custom_zend_execute_ex,
        );
    }
    if php_zend_type_core::value_is_nonzero(zend_test_globals.register_passes) {
        zend_optimizer_register_pass(
            Some(
                pass1
                   ,
            ),
        );
        zend_optimizer_register_pass(
            Some(
                pass2
                   ,
            ),
        );
    }
    if zend_test_globals.rearm_vm_interrupt {
        zend_test_prev_interrupt_function = zend_interrupt_function;
        zend_interrupt_function = Some(
            zend_test_rearm_interrupt_function
               ,
        );
    }
    zend_test_observer_init(type_0, module_number);
    zend_test_mm_custom_handlers_minit(type_0, module_number);
    zend_test_fiber_init();
    zend_test_iterators_init();
    zend_test_object_handlers_init();
    le_throwing_resource = zend_register_list_destructors_ex(
        Some(
            le_throwing_resource_dtor,
        ),
        None,
        b"throwing resource\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    return SUCCESS;
}
pub unsafe fn zm_shutdown_zend_test(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if type_0 != MODULE_TEMPORARY {
        zend_unregister_ini_entries_ex(module_number, type_0);
    }
    zend_test_observer_shutdown(type_0, module_number);
    if zend_interrupt_function
        == Some(
            zend_test_rearm_interrupt_function
               ,
        )
    {
        zend_interrupt_function = zend_test_prev_interrupt_function;
        zend_test_prev_interrupt_function = None;
    }
    if zend_test_globals.print_stderr_mshutdown {
        fprintf(
            stderr,
            b"[zend_test] MSHUTDOWN\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return SUCCESS;
}
pub unsafe fn zm_activate_zend_test(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_test_globals.global_weakmap = (if false {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        zend_test_globals.global_weakmap,
        8 as uint32_t,
        Some(zval_ptr_dtor),
        false,
    );
    zend_test_globals.observer_nesting_depth = 0 as ::core::ffi::c_int;
    zend_test_globals.observer_throw_on_vm_interrupt = false_0 != 0;
    zend_test_mm_custom_handlers_rinit();
    if zend_test_globals.rearm_vm_interrupt {
        zend_atomic_bool_store_ex(&raw mut executor_globals.vm_interrupt, true_0 != 0);
    }
    return SUCCESS;
}
pub unsafe fn zm_deactivate_zend_test(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_weakrefs_hash_destroy(zend_test_globals.global_weakmap);
    if false {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _efree_large(
                zend_test_globals.global_weakmap as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                zend_test_globals.global_weakmap as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree(zend_test_globals.global_weakmap as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(zend_test_globals.zend_test_heap.is_null()) {
        free(zend_test_globals.zend_test_heap as *mut ::core::ffi::c_void);
        zend_test_globals.zend_test_heap = ::core::ptr::null_mut::<zend_mm_heap>();
        zend_mm_set_heap(zend_test_globals.zend_orig_heap);
    }
    zend_test_mm_custom_handlers_rshutdown();
    return SUCCESS;
}
unsafe fn zm_globals_ctor_zend_test(
    mut zend_test_globals_0: *mut zend_zend_test_globals,
) {
    memset(
        zend_test_globals_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_zend_test_globals>() as size_t,
    );
    zend_test_observer_ginit(zend_test_globals_0);
}
unsafe fn zm_globals_dtor_zend_test(
    mut zend_test_globals_0: *mut zend_zend_test_globals,
) {
    zend_test_observer_gshutdown(zend_test_globals_0);
    zend_test_reset_heap(zend_test_globals_0);
}
pub unsafe fn zm_info_zend_test(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"zend_test extension\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
pub static mut zend_test_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"zend_test\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_zend_test
               ,
        ),
        module_shutdown_func: Some(
            zm_shutdown_zend_test
               ,
        ),
        request_startup_func: Some(
            zm_activate_zend_test
               ,
        ),
        request_shutdown_func: Some(
            zm_deactivate_zend_test
               ,
        ),
        info_func: Some(
            zm_info_zend_test,
        ),
        version: PHP_ZEND_TEST_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_zend_test_globals>() as size_t,
        globals_ptr: &raw const zend_test_globals as *mut zend_zend_test_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            php_zend_layout::OptRustFn1<*mut zend_zend_test_globals, ()>,
            php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
        >(
            Some(
                zm_globals_ctor_zend_test
                   ,
            ),
        ),
        globals_dtor: ::core::mem::transmute::<
            php_zend_layout::OptRustFn1<*mut zend_zend_test_globals, ()>,
            php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
        >(
            Some(
                zm_globals_dtor_zend_test
                   ,
            ),
        ),
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_1,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
pub extern "C" fn get_module() -> *mut zend_module_entry {
    return &raw mut zend_test_module_entry;
}
pub unsafe fn bug78270(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> ::core::ffi::c_int {
    let mut copy: *mut ::core::ffi::c_char = zend_strndup(str, str_len);
    let mut r: ::core::ffi::c_int = atoll(copy) as ::core::ffi::c_int;
    free(copy as *mut ::core::ffi::c_void);
    return r;
}
pub extern "C" fn bug79096() -> bug79096 {
    let mut b: bug79096 = bug79096 { a: 0, b: 0 };
    b.a = 1 as uint64_t;
    b.b = 1 as uint64_t;
    return b;
}
pub unsafe fn bug79532(mut array: *mut off_t, mut elems: size_t) {
    let mut i: size_t = 0 as size_t;
    while i < elems {
        *array.offset(i as isize) = i as off_t;
        i = i.wrapping_add(1);
    }
}
pub static bug79177_cb: php_zend_layout::OptRustFn0<*mut ::core::ffi::c_int> = None;
pub unsafe fn bug79177() {
    bug79177_cb.expect("non-null function pointer")();
}
pub fn ffi_bug80847(mut s: bug80847_02) -> bug80847_02 {
    s.a.b = s.a.b.wrapping_add(10 as uint64_t);
    s.a.c -= 10.0f64;
    return s;
}
pub static bug_gh9090_void_none_ptr: php_zend_layout::OptRustFn0<()> = None;
pub static bug_gh9090_void_int_char_ptr: php_zend_layout::OptRustFn2<::core::ffi::c_int, *mut ::core::ffi::c_char, ()> = None;
pub static mut bug_gh9090_void_int_char_var_ptr: Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, ...) -> (),
> = None;
pub static bug_gh9090_void_char_int_ptr: php_zend_layout::OptRustFn2<*mut ::core::ffi::c_char, ::core::ffi::c_int, ()> = None;
pub static bug_gh9090_int_int_char_ptr: php_zend_layout::OptRustFn2<::core::ffi::c_int, *mut ::core::ffi::c_char, ::core::ffi::c_int> = None;
pub unsafe fn bug_gh9090_void_none() {
    php_printf(b"bug_gh9090_none\n\0" as *const u8 as *const ::core::ffi::c_char);
}
pub unsafe fn bug_gh9090_void_int_char(
    mut i: ::core::ffi::c_int,
    mut s: *mut ::core::ffi::c_char,
) {
    php_printf(
        b"bug_gh9090_int_char %d %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        i,
        s,
    );
}
pub unsafe extern "C" fn bug_gh9090_void_int_char_var(
    mut i: ::core::ffi::c_int,
    mut fmt: *mut ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: crate::valist::VaListImpl;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    zend_vspprintf(&raw mut buffer, 0 as size_t, fmt, args_0.as_va_list());
    php_printf(
        b"bug_gh9090_void_int_char_var %s\n\0" as *const u8
            as *const ::core::ffi::c_char,
        buffer,
    );
    _efree(buffer as *mut ::core::ffi::c_void);
}
pub static gh11934b_ffi_var_test_cdata: ::core::ffi::c_int = 0;
pub fn bug_gh16013_return_char() -> ::core::ffi::c_char {
    return 'A' as i32 as ::core::ffi::c_char;
}
pub fn bug_gh16013_return_bool() -> bool {
    return true_0 != 0;
}
pub fn bug_gh16013_return_short() -> ::core::ffi::c_short {
    return 12345 as ::core::ffi::c_short;
}
pub fn bug_gh16013_return_int() -> ::core::ffi::c_int {
    return 123456789 as ::core::ffi::c_int;
}
pub fn bug_gh16013_return_enum() -> bug_gh16013_enum {
    return BUG_GH16013_B;
}
pub fn bug_gh16013_return_struct() -> bug_gh16013_int_struct {
    let mut ret: bug_gh16013_int_struct = bug_gh16013_int_struct { field: 0 };
    ret.field = 123456789 as ::core::ffi::c_int;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn copy_file_range(
    mut fd_in: ::core::ffi::c_int,
    mut off_in: *mut off64_t,
    mut fd_out: ::core::ffi::c_int,
    mut off_out: *mut off64_t,
    mut len: size_t,
    mut flags: ::core::ffi::c_uint,
) -> ssize_t {
    let mut original_copy_file_range: php_zend_layout::OptRustFn6<::core::ffi::c_int, *mut off64_t, ::core::ffi::c_int, *mut off64_t, size_t, ::core::ffi::c_uint, ssize_t> = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        php_zend_layout::OptRustFn6<::core::ffi::c_int, *mut off64_t, ::core::ffi::c_int, *mut off64_t, size_t, ::core::ffi::c_uint, ssize_t>,
    >(dlsym(RTLD_NEXT, b"copy_file_range\0" as *const u8 as *const ::core::ffi::c_char));
    if php_zend_type_core::value_is_nonnegative(zend_test_globals.limit_copy_file_range) {
        len = zend_test_globals.limit_copy_file_range as size_t;
    }
    return original_copy_file_range
        .expect("non-null function pointer")(fd_in, off_in, fd_out, off_out, len, flags);
}
unsafe fn zif_zend_test_create_throwing_resource(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut res: *mut zend_resource = zend_register_resource(
        NULL_1,
        le_throwing_resource,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.res = res;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
}
unsafe fn zif_zend_test_compile_to_ast(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut str,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut ast_arena: *mut zend_arena = ::core::ptr::null_mut::<zend_arena>();
    let mut ast: *mut zend_ast = zend_compile_string_to_ast(
        str,
        &raw mut ast_arena,
        zend_empty_string as *mut zend_string,
    );
    if php_zend_type_core::ptr_is_absent(ast.is_null()) {
        return;
    }
    let mut result: *mut zend_string = zend_ast_export(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        ast,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut zend_string;
    zend_ast_destroy(ast);
    zend_arena_destroy(ast_arena);
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = result;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
unsafe fn zif_zend_test_gh18756(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut heap: *mut zend_mm_heap = zend_mm_startup();
    zend_mm_gc(heap);
    zend_mm_gc(heap);
    zend_mm_shutdown(heap, true_0 != 0, false_0 != 0);
}
unsafe fn zif_zend_test_opcache_preloading(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(opcache_preloading() as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe fn zif_zend_test_gh19792(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut _s: *const ::core::ffi::c_char = b"this is a non-interned string\0"
        as *const u8 as *const ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_error(E_WARNING, b"a warning\0" as *const u8 as *const ::core::ffi::c_char);
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"an exception\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
pub const PHP_ZEND_TEST_VERSION: [::core::ffi::c_char; 6] = { const __S: &[u8; 6] = b"0.1.0\0"; let mut __a = [0 as ::core::ffi::c_char; 6]; let mut __i = 0usize; while __i < 6 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
pub const ZEND_ATTRIBUTE_TARGET_CLASS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
use php_zend_helpers::zend_add_class_attribute;

use php_zend_helpers::zend_add_function_attribute;

use php_zend_helpers::zend_add_parameter_attribute;

#[inline(always)]
unsafe fn zend_add_property_attribute(
    mut ce: *mut zend_class_entry,
    mut info: *mut zend_property_info,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*ce).type_0 as ::core::ffi::c_int != ZEND_USER_CLASS {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*info).attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    );
}
use php_zend_helpers::zend_add_class_constant_attribute;

use php_zend_helpers::zend_add_global_constant_attribute;

pub const TRACK_VARS_POST: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const TRACK_VARS_FILES: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
#[inline(always)]
unsafe fn zend_weakrefs_hash_destroy(mut ht: *mut HashTable) {
    zend_weakrefs_hash_clean(ht);
    zend_hash_destroy(ht);
}
static arginfo_zend_trigger_bailout: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 17 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 17 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 17 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_array_return: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_nullable_array_return: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_void_return: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_compile_string: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"source_string\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"position\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_deprecated: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_zend_test_nodiscard: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_create_unterminated_string: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_terminate_string: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_leak_variable: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"variable\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_leak_bytes: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"bytes\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"3\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_zend_test_erealloc_block_size: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"old_size\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"new_size\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_emalloc: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"size\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_callback: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"callback\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_string_or_object: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_string_or_object_or_null: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_string_or_stdclass: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"stdClass\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_string_or_stdclass_or_null: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"stdClass\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_number_or_string: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_number_or_string_or_null: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"param\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_iterable: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Traversable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Traversable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_zend_weakmap_attach: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_weakmap_remove: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_get_unit_enum: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"ZendTestUnitEnum\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_parameter_with_attribute: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"parameter\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_get_current_func_name: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_call_method: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"obj_or_class\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_object_init_with_constructor: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"class\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_object_init_with_constructor_array: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"class\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_call_method_if_exists: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"obj\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_zend_ini_parse_quantity: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_zend_call_stack_get: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_zend_call_stack_use_all: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_is_string_marked_as_valid_utf8: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"string\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_crash: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"message\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_zend_test_raise_and_throw: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"signal\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_fill_packed_array: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"array\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_create_throwing_resource: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_get_open_basedir: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_override_libxml_global_state: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_is_pcre_bundled: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_cast_fread: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_is_zend_ptr: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"addr\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_log_err_debug: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_uri_parser: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"uri\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_handle_post_data: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"content_type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"content_length\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_zend_test_set_local_var: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class__ZendTestClass_returnsStatic: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 15 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 15 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 15 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class__ZendTestClass_returnsThrowable: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"Throwable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class__ZendTestClass_variadicTest: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 15 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 15 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 15 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"elements\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Iterator\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if true {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class__ZendTestClass_takesUnionType: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"stdclass|Iterator\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class__ZendTestMagicCall___call: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class__ZendTestChildClass_returnsThrowable: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"Exception\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_ZendTestAttributeWithArguments___construct: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arg\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_ZendTestParameterAttribute___construct: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"parameter\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_ZendTestNS_Foo_method: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_ZendTestNS_UnlikelyCompileError_method: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"ZendTestNS\\UnlikelyCompileError\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if true {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_ZendTestNS_NotUnlikelyCompileError_method: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"ZendTestNS\\NotUnlikelyCompileError\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if true {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static mut ext_functions: [zend_function_entry; 71] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 71];
static mut class__ZendTestClass_methods: [zend_function_entry; 7] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut class__ZendTestMagicCall_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class__ZendTestMagicCallForward_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class__ZendTestChildClass_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendAttributeTest_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class__ZendTestTrait_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestAttributeWithArguments_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestParameterAttribute_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestPropertyAttribute_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestClassWithMethodWithParameterAttribute_methods: [zend_function_entry; 3] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut class_ZendTestChildClassWithMethodWithParameterAttribute_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestForbidDynamicCall_methods: [zend_function_entry; 3] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut class_ZendTestNS_Foo_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestNS_UnlikelyCompileError_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestNS_NotUnlikelyCompileError_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestNS2_Foo_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_ZendTestNS2_ZendSubNS_Foo_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
unsafe fn register_test_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"ZEND_TEST_DEPRECATED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        42 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"ZEND_CONSTANT_A\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"global\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ZEND_TEST_ATTRIBUTED_CONSTANT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        42 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"ZendTestNS2\\ZEND_CONSTANT_A\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"namespaced\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"ZendTestNS2\\ZendSubNS\\ZEND_CONSTANT_A\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"namespaced\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut attribute_name_Deprecated_func_zend_test_deprecated_attr_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Deprecated\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Deprecated_func_zend_test_deprecated_attr_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zend_test_deprecated_attr\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        attribute_name_Deprecated_func_zend_test_deprecated_attr_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Deprecated_func_zend_test_deprecated_attr_0 as *mut zend_string,
    );
    let mut attribute_Deprecated_func_zend_test_deprecated_attr_0_arg0_str: *mut zend_string = zend_string_init(
        b"custom message\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"custom message\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zend_test_deprecated_attr_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = attribute_Deprecated_func_zend_test_deprecated_attr_0_arg0_str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh0 = (*(&raw mut (*attribute_Deprecated_func_zend_test_deprecated_attr_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_name_NoDiscard_func_zend_test_nodiscard_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"NoDiscard\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_NoDiscard_func_zend_test_nodiscard_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zend_test_nodiscard\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        attribute_name_NoDiscard_func_zend_test_nodiscard_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_NoDiscard_func_zend_test_nodiscard_0 as *mut zend_string,
    );
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_NoDiscard_func_zend_test_nodiscard_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_0: *mut zend_string = attribute_Deprecated_func_zend_test_deprecated_attr_0_arg0_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&mut (*__s_0).gc);
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let ref mut fresh1 = (*(&raw mut (*attribute_NoDiscard_func_zend_test_nodiscard_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_name_Deprecated_func_zend_test_deprecated_nodiscard_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Deprecated\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Deprecated_func_zend_test_deprecated_nodiscard_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zend_test_deprecated_nodiscard\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        attribute_name_Deprecated_func_zend_test_deprecated_nodiscard_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Deprecated_func_zend_test_deprecated_nodiscard_0
            as *mut zend_string,
    );
    let mut __z_1: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zend_test_deprecated_nodiscard_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_1: *mut zend_string = attribute_Deprecated_func_zend_test_deprecated_attr_0_arg0_str;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&mut (*__s_1).gc);
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let ref mut fresh2 = (*(&raw mut (*attribute_Deprecated_func_zend_test_deprecated_nodiscard_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh2 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_name_NoDiscard_func_zend_test_deprecated_nodiscard_1: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"NoDiscard\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_NoDiscard_func_zend_test_deprecated_nodiscard_1: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zend_test_deprecated_nodiscard\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        attribute_name_NoDiscard_func_zend_test_deprecated_nodiscard_1,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_NoDiscard_func_zend_test_deprecated_nodiscard_1
            as *mut zend_string,
    );
    let mut attribute_NoDiscard_func_zend_test_deprecated_nodiscard_1_arg0_str: *mut zend_string = zend_string_init(
        b"custom message 2\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"custom message 2\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_2: *mut zval = &raw mut (*(&raw mut (*attribute_NoDiscard_func_zend_test_deprecated_nodiscard_1)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_2: *mut zend_string = attribute_NoDiscard_func_zend_test_deprecated_nodiscard_1_arg0_str;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh3 = (*(&raw mut (*attribute_NoDiscard_func_zend_test_deprecated_nodiscard_1)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh3 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_name_ZendTestParameterAttribute_func_zend_test_parameter_with_attribute_arg0_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestParameterAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_ZendTestParameterAttribute_func_zend_test_parameter_with_attribute_arg0_0: *mut zend_attribute = zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zend_test_parameter_with_attribute\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        0 as uint32_t,
        attribute_name_ZendTestParameterAttribute_func_zend_test_parameter_with_attribute_arg0_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestParameterAttribute_func_zend_test_parameter_with_attribute_arg0_0
            as *mut zend_string,
    );
    let mut attribute_ZendTestParameterAttribute_func_zend_test_parameter_with_attribute_arg0_0_arg0_str: *mut zend_string = zend_string_init(
        b"value1\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"value1\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_3: *mut zval = &raw mut (*(&raw mut (*attribute_ZendTestParameterAttribute_func_zend_test_parameter_with_attribute_arg0_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_3: *mut zend_string = attribute_ZendTestParameterAttribute_func_zend_test_parameter_with_attribute_arg0_0_arg0_str;
    (*__z_3).value.str_0 = __s_3 as *mut zend_string;
    (*__z_3).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let mut attribute_name_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestAttributeWithArguments\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zend_test_attribute_with_named_argument\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        attribute_name_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0
            as *mut zend_string,
    );
    let mut attribute_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0_arg0_str: *mut zend_string = zend_string_init(
        b"foo\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"foo\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_4: *mut zval = &raw mut (*(&raw mut (*attribute_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_4: *mut zend_string = attribute_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0_arg0_str;
    (*__z_4).value.str_0 = __s_4 as *mut zend_string;
    (*__z_4).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_4).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh4 = (*(&raw mut (*attribute_ZendTestAttributeWithArguments_func_zend_test_attribute_with_named_argument_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh4 = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"arg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut const_ZEND_TEST_ATTRIBUTED_CONSTANT: *mut zend_constant = zend_hash_str_find_ptr(
        executor_globals.zend_constants,
        b"ZEND_TEST_ATTRIBUTED_CONSTANT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_constant;
    let mut attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0: *mut zend_attribute = zend_add_global_constant_attribute(
        const_ZEND_TEST_ATTRIBUTED_CONSTANT,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0_arg0_str: *mut zend_string = zend_string_init(
        b"use something else\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"use something else\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_5: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_5: *mut zend_string = attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0_arg0_str;
    (*__z_5).value.str_0 = __s_5 as *mut zend_string;
    (*__z_5).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_5).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh5 = (*(&raw mut (*attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh5 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0_arg1_str: *mut zend_string = zend_string_init(
        b"version 1.5\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"version 1.5\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_6: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_6: *mut zend_string = attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0_arg1_str;
    (*__z_6).value.str_0 = __s_6 as *mut zend_string;
    (*__z_6).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_6).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh6 = (*(&raw mut (*attribute_Deprecated_const_ZEND_TEST_ATTRIBUTED_CONSTANT_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh6 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
}
unsafe fn register_class__ZendTestInterface() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"_ZendTestInterface\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_ZendTestInterface\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_interface(&raw mut ce);
    let mut const_DUMMY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_DUMMY_value;
    (*__z).value.lval = 0 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_DUMMY_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"DUMMY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut const_DUMMY_comment: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"/**\n         * \"Lorem ipsum\"\n         * @see https://www.php.net\n         * @since 8.2\n         */\0"
            as *const u8 as *const ::core::ffi::c_char,
        98 as size_t,
        true,
    ) as *mut zend_string;
    zend_declare_class_constant_ex(
        class_entry,
        const_DUMMY_name,
        &raw mut const_DUMMY_value,
        ZEND_ACC_PUBLIC,
        const_DUMMY_comment,
    );
    zend_string_release(const_DUMMY_name as *mut zend_string);
    return class_entry;
}
unsafe fn register_class__ZendTestClass(
    mut class_entry__ZendTestInterface: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"_ZendTestClass\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_ZendTestClass\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class__ZendTestClass_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    zend_class_implements(
        class_entry,
        1 as ::core::ffi::c_int,
        class_entry__ZendTestInterface,
    );
    zend_register_class_alias(
        b"_ZendTestClassAlias\0" as *const u8 as *const ::core::ffi::c_char,
        class_entry,
    );
    let mut const_TYPED_CLASS_CONST1_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_TYPED_CLASS_CONST1_value;
    (*__z).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY as uint32_t;
    let mut const_TYPED_CLASS_CONST1_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"TYPED_CLASS_CONST1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_TYPED_CLASS_CONST1_name,
        &raw mut const_TYPED_CLASS_CONST1_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_TYPED_CLASS_CONST1_name as *mut zend_string);
    let mut const_TYPED_CLASS_CONST2_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_TYPED_CLASS_CONST2_value;
    (*__z_0).value.lval = 42 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_TYPED_CLASS_CONST2_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"TYPED_CLASS_CONST2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_TYPED_CLASS_CONST2_name,
        &raw mut const_TYPED_CLASS_CONST2_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_TYPED_CLASS_CONST2_name as *mut zend_string);
    let mut const_TYPED_CLASS_CONST3_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_TYPED_CLASS_CONST3_value;
    (*__z_1).value.lval = 1 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_TYPED_CLASS_CONST3_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"TYPED_CLASS_CONST3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_TYPED_CLASS_CONST3_name,
        &raw mut const_TYPED_CLASS_CONST3_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_TYPED_CLASS_CONST3_name as *mut zend_string);
    let mut const_ZEND_TEST_DEPRECATED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut const_ZEND_TEST_DEPRECATED_value;
    (*__z_2).value.lval = 42 as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut const_ZEND_TEST_DEPRECATED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZEND_TEST_DEPRECATED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ZEND_TEST_DEPRECATED_name,
        &raw mut const_ZEND_TEST_DEPRECATED_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_DEPRECATED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ZEND_TEST_DEPRECATED_name as *mut zend_string);
    let mut const_ZEND_TEST_DEPRECATED_ATTR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut const_ZEND_TEST_DEPRECATED_ATTR_value;
    (*__z_3).value.lval = 42 as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut const_ZEND_TEST_DEPRECATED_ATTR_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZEND_TEST_DEPRECATED_ATTR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut const_ZEND_TEST_DEPRECATED_ATTR: *mut zend_class_constant = zend_declare_typed_class_constant(
        class_entry,
        const_ZEND_TEST_DEPRECATED_ATTR_name,
        &raw mut const_ZEND_TEST_DEPRECATED_ATTR_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_DEPRECATED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ZEND_TEST_DEPRECATED_ATTR_name as *mut zend_string);
    let mut property__StaticProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property__StaticProp_default_value.u1.type_info = IS_NULL as uint32_t;
    let mut property__StaticProp_name: *mut zend_string = zend_string_init(
        b"_StaticProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property__StaticProp_name,
        &raw mut property__StaticProp_default_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: 0 as uint32_t,
        },
    );
    zend_string_release(property__StaticProp_name as *mut zend_string);
    let mut property_staticIntProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_4: *mut zval = &raw mut property_staticIntProp_default_value;
    (*__z_4).value.lval = 123 as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut property_staticIntProp_name: *mut zend_string = zend_string_init(
        b"staticIntProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_staticIntProp_name,
        &raw mut property_staticIntProp_default_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_staticIntProp_name as *mut zend_string);
    let mut property_intProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_5: *mut zval = &raw mut property_intProp_default_value;
    (*__z_5).value.lval = 123 as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut property_intProp_name: *mut zend_string = zend_string_init(
        b"intProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_intProp_name,
        &raw mut property_intProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_intProp_name as *mut zend_string);
    let mut property_classProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_classProp_default_value.u1.type_info = IS_NULL as uint32_t;
    let mut property_classProp_name: *mut zend_string = zend_string_init(
        b"classProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classProp_class_stdClass: *mut zend_string = zend_string_init(
        b"stdClass\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_classProp_name,
        &raw mut property_classProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: property_classProp_class_stdClass as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
                | (if false {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                }) | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_classProp_name as *mut zend_string);
    let mut property_classUnionProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_classUnionProp_default_value.u1.type_info = IS_NULL as uint32_t;
    let mut property_classUnionProp_name: *mut zend_string = zend_string_init(
        b"classUnionProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classUnionProp_class_stdClass: *mut zend_string = zend_string_init(
        b"stdClass\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classUnionProp_class_Iterator: *mut zend_string = zend_string_init(
        b"Iterator\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classUnionProp_type_list: *mut zend_type_list = malloc(
        (::core::mem::size_of::<zend_type_list>() as size_t)
            .wrapping_add(
                ((2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
            ),
    ) as *mut zend_type_list;
    (*property_classUnionProp_type_list).num_types = 2 as uint32_t;
    *(&raw mut (*property_classUnionProp_type_list).types as *mut zend_type)
        .offset(0 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_classUnionProp_class_stdClass as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    *(&raw mut (*property_classUnionProp_type_list).types as *mut zend_type)
        .offset(1 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_classUnionProp_class_Iterator as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    let mut property_classUnionProp_type: zend_type = zend_type {
        ptr: property_classUnionProp_type_list as *mut ::core::ffi::c_void,
        type_mask: _ZEND_TYPE_LIST_BIT as uint32_t | _ZEND_TYPE_UNION_BIT as uint32_t
            | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t,
    };
    zend_declare_typed_property(
        class_entry,
        property_classUnionProp_name,
        &raw mut property_classUnionProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        property_classUnionProp_type,
    );
    zend_string_release(property_classUnionProp_name as *mut zend_string);
    let mut property_classIntersectionProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_classIntersectionProp_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_classIntersectionProp_name: *mut zend_string = zend_string_init(
        b"classIntersectionProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classIntersectionProp_class_Traversable: *mut zend_string = zend_string_init(
        b"Traversable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classIntersectionProp_class_Countable: *mut zend_string = zend_string_init(
        b"Countable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classIntersectionProp_type_list: *mut zend_type_list = malloc(
        (::core::mem::size_of::<zend_type_list>() as size_t)
            .wrapping_add(
                ((2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
            ),
    ) as *mut zend_type_list;
    (*property_classIntersectionProp_type_list).num_types = 2 as uint32_t;
    *(&raw mut (*property_classIntersectionProp_type_list).types as *mut zend_type)
        .offset(0 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_classIntersectionProp_class_Traversable
            as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    *(&raw mut (*property_classIntersectionProp_type_list).types as *mut zend_type)
        .offset(1 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_classIntersectionProp_class_Countable as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    let mut property_classIntersectionProp_type: zend_type = zend_type {
        ptr: property_classIntersectionProp_type_list as *mut ::core::ffi::c_void,
        type_mask: _ZEND_TYPE_LIST_BIT as uint32_t
            | _ZEND_TYPE_INTERSECTION_BIT as uint32_t | 0 as uint32_t,
    };
    zend_declare_typed_property(
        class_entry,
        property_classIntersectionProp_name,
        &raw mut property_classIntersectionProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        property_classIntersectionProp_type,
    );
    zend_string_release(property_classIntersectionProp_name as *mut zend_string);
    let mut property_readonlyProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_readonlyProp_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_readonlyProp_name: *mut zend_string = zend_string_init(
        b"readonlyProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_readonlyProp_name,
        &raw mut property_readonlyProp_default_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_READONLY,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_readonlyProp_name as *mut zend_string);
    let mut property_finalProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_finalProp_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_finalProp_name: *mut zend_string = zend_string_init(
        b"finalProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_finalProp_name,
        &raw mut property_finalProp_default_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_FINAL,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_finalProp_name as *mut zend_string);
    let mut attribute_name_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Deprecated\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0: *mut zend_attribute = zend_add_class_constant_attribute(
        class_entry,
        const_ZEND_TEST_DEPRECATED_ATTR,
        attribute_name_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0 as *mut zend_string,
    );
    let mut attribute_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0_arg0_str: *mut zend_string = zend_string_init(
        b"custom message\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"custom message\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_6: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = attribute_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0_arg0_str;
    (*__z_6).value.str_0 = __s as *mut zend_string;
    (*__z_6).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh7 = (*(&raw mut (*attribute_Deprecated_const_ZEND_TEST_DEPRECATED_ATTR_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh7 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    return class_entry;
}
unsafe fn register_class__ZendTestMagicCall() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"_ZendTestMagicCall\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_ZendTestMagicCall\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class__ZendTestMagicCall_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class__ZendTestMagicCallForward() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"_ZendTestMagicCallForward\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"_ZendTestMagicCallForward\0" as *const u8 as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class__ZendTestMagicCallForward_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class__ZendTestChildClass(
    mut class_entry__ZendTestClass: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"_ZendTestChildClass\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_ZendTestChildClass\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class__ZendTestChildClass_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry__ZendTestClass,
        0 as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestGenStubFlagCompatibilityTest() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestGenStubFlagCompatibilityTest\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestGenStubFlagCompatibilityTest\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NOT_SERIALIZABLE) as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class_ZendAttributeTest() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendAttributeTest\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ZendAttributeTest\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendAttributeTest_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    let mut const_TEST_CONST_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_TEST_CONST_value;
    (*__z).value.lval = 1 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_TEST_CONST_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"TEST_CONST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut const_TEST_CONST: *mut zend_class_constant = zend_declare_class_constant_ex(
        class_entry,
        const_TEST_CONST_name,
        &raw mut const_TEST_CONST_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
    );
    zend_string_release(const_TEST_CONST_name as *mut zend_string);
    let mut property_testProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_testProp_default_value.u1.type_info = IS_NULL as uint32_t;
    let mut property_testProp_name: *mut zend_string = zend_string_init(
        b"testProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_testProp: *mut zend_property_info = zend_declare_typed_property(
        class_entry,
        property_testProp_name,
        &raw mut property_testProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: 0 as uint32_t,
        },
    );
    zend_string_release(property_testProp_name as *mut zend_string);
    let mut attribute_name_ZendTestRepeatableAttribute_const_TEST_CONST_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestRepeatableAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_add_class_constant_attribute(
        class_entry,
        const_TEST_CONST,
        attribute_name_ZendTestRepeatableAttribute_const_TEST_CONST_0,
        0 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestRepeatableAttribute_const_TEST_CONST_0 as *mut zend_string,
    );
    let mut attribute_name_ZendTestRepeatableAttribute_const_TEST_CONST_1: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestRepeatableAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_add_class_constant_attribute(
        class_entry,
        const_TEST_CONST,
        attribute_name_ZendTestRepeatableAttribute_const_TEST_CONST_1,
        0 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestRepeatableAttribute_const_TEST_CONST_1 as *mut zend_string,
    );
    let mut attribute_name_ZendTestRepeatableAttribute_property_testProp_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestRepeatableAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_add_property_attribute(
        class_entry,
        property_testProp,
        attribute_name_ZendTestRepeatableAttribute_property_testProp_0,
        0 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestRepeatableAttribute_property_testProp_0
            as *mut zend_string,
    );
    let mut attribute_name_ZendTestPropertyAttribute_property_testProp_1: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestPropertyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_ZendTestPropertyAttribute_property_testProp_1: *mut zend_attribute = zend_add_property_attribute(
        class_entry,
        property_testProp,
        attribute_name_ZendTestPropertyAttribute_property_testProp_1,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestPropertyAttribute_property_testProp_1 as *mut zend_string,
    );
    let mut attribute_ZendTestPropertyAttribute_property_testProp_1_arg0_str: *mut zend_string = zend_string_init(
        b"testProp\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"testProp\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_ZendTestPropertyAttribute_property_testProp_1)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = attribute_ZendTestPropertyAttribute_property_testProp_1_arg0_str;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let mut attribute_name_ZendTestAttribute_func_testmethod_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_add_function_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"testmethod\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        attribute_name_ZendTestAttribute_func_testmethod_0,
        0 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestAttribute_func_testmethod_0 as *mut zend_string,
    );
    return class_entry;
}
unsafe fn register_class__ZendTestTrait() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"_ZendTestTrait\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"_ZendTestTrait\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class__ZendTestTrait_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_TRAIT as uint32_t,
    );
    let mut property_testProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_testProp_default_value.u1.type_info = IS_NULL as uint32_t;
    let mut property_testProp_name: *mut zend_string = zend_string_init(
        b"testProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_testProp_name,
        &raw mut property_testProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: 0 as uint32_t,
        },
    );
    zend_string_release(property_testProp_name as *mut zend_string);
    let mut property_classUnionProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_classUnionProp_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_classUnionProp_name: *mut zend_string = zend_string_init(
        b"classUnionProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classUnionProp_class_Traversable: *mut zend_string = zend_string_init(
        b"Traversable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classUnionProp_class_Countable: *mut zend_string = zend_string_init(
        b"Countable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_classUnionProp_type_list: *mut zend_type_list = malloc(
        (::core::mem::size_of::<zend_type_list>() as size_t)
            .wrapping_add(
                ((2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
            ),
    ) as *mut zend_type_list;
    (*property_classUnionProp_type_list).num_types = 2 as uint32_t;
    *(&raw mut (*property_classUnionProp_type_list).types as *mut zend_type)
        .offset(0 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_classUnionProp_class_Traversable as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    *(&raw mut (*property_classUnionProp_type_list).types as *mut zend_type)
        .offset(1 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_classUnionProp_class_Countable as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    let mut property_classUnionProp_type: zend_type = zend_type {
        ptr: property_classUnionProp_type_list as *mut ::core::ffi::c_void,
        type_mask: _ZEND_TYPE_LIST_BIT as uint32_t | _ZEND_TYPE_UNION_BIT as uint32_t
            | 0 as uint32_t,
    };
    zend_declare_typed_property(
        class_entry,
        property_classUnionProp_name,
        &raw mut property_classUnionProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        property_classUnionProp_type,
    );
    zend_string_release(property_classUnionProp_name as *mut zend_string);
    return class_entry;
}
unsafe fn register_class_ZendTestAttribute() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ZendTestAttribute\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    let mut attribute_name_Attribute_class_ZendTestAttribute_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Attribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Attribute_class_ZendTestAttribute_0: *mut zend_attribute = zend_add_class_attribute(
        class_entry,
        attribute_name_Attribute_class_ZendTestAttribute_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Attribute_class_ZendTestAttribute_0 as *mut zend_string,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Attribute_class_ZendTestAttribute_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    (*__z).value.lval = (((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
        - 1 as ::core::ffi::c_int) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return class_entry;
}
unsafe fn register_class_ZendTestAttributeWithArguments() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestAttributeWithArguments\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestAttributeWithArguments\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestAttributeWithArguments_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    let mut property_arg_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_arg_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_arg_name: *mut zend_string = zend_string_init(
        b"arg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_arg_name,
        &raw mut property_arg_default_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_READONLY,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_arg_name as *mut zend_string);
    let mut attribute_name_Attribute_class_ZendTestAttributeWithArguments_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Attribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Attribute_class_ZendTestAttributeWithArguments_0: *mut zend_attribute = zend_add_class_attribute(
        class_entry,
        attribute_name_Attribute_class_ZendTestAttributeWithArguments_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Attribute_class_ZendTestAttributeWithArguments_0
            as *mut zend_string,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Attribute_class_ZendTestAttributeWithArguments_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    (*__z).value.lval = (((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
        - 1 as ::core::ffi::c_int) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return class_entry;
}
unsafe fn register_class_ZendTestRepeatableAttribute() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestRepeatableAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestRepeatableAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    let mut attribute_name_Attribute_class_ZendTestRepeatableAttribute_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Attribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Attribute_class_ZendTestRepeatableAttribute_0: *mut zend_attribute = zend_add_class_attribute(
        class_entry,
        attribute_name_Attribute_class_ZendTestRepeatableAttribute_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Attribute_class_ZendTestRepeatableAttribute_0 as *mut zend_string,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Attribute_class_ZendTestRepeatableAttribute_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    (*__z).value.lval = (((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
        - 1 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return class_entry;
}
unsafe fn register_class_ZendTestParameterAttribute() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestParameterAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestParameterAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestParameterAttribute_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    let mut property_parameter_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_parameter_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_parameter_name: *mut zend_string = zend_string_init(
        b"parameter\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_parameter_name,
        &raw mut property_parameter_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_parameter_name as *mut zend_string);
    let mut attribute_name_Attribute_class_ZendTestParameterAttribute_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Attribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Attribute_class_ZendTestParameterAttribute_0: *mut zend_attribute = zend_add_class_attribute(
        class_entry,
        attribute_name_Attribute_class_ZendTestParameterAttribute_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Attribute_class_ZendTestParameterAttribute_0 as *mut zend_string,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Attribute_class_ZendTestParameterAttribute_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    (*__z).value.lval = ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return class_entry;
}
unsafe fn register_class_ZendTestPropertyAttribute() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestPropertyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestPropertyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestPropertyAttribute_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    (*class_entry).doc_comment = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"/**\n     * \"Lorem ipsum\"\n     * @see https://www.php.net\n     * @since 8.1\n     */\0"
            as *const u8 as *const ::core::ffi::c_char,
        82 as size_t,
        true,
    ) as *mut zend_string;
    let mut property_parameter_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_parameter_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_parameter_name: *mut zend_string = zend_string_init(
        b"parameter\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_parameter_comment: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"/**\n         * \"Lorem ipsum\"\n         * @see https://www.php.net\n         * @since 8.4\n         */\0"
            as *const u8 as *const ::core::ffi::c_char,
        98 as size_t,
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_parameter_name,
        &raw mut property_parameter_default_value,
        ZEND_ACC_PUBLIC,
        property_parameter_comment,
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_parameter_name as *mut zend_string);
    let mut attribute_name_Attribute_class_ZendTestPropertyAttribute_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Attribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_Attribute_class_ZendTestPropertyAttribute_0: *mut zend_attribute = zend_add_class_attribute(
        class_entry,
        attribute_name_Attribute_class_ZendTestPropertyAttribute_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_Attribute_class_ZendTestPropertyAttribute_0 as *mut zend_string,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Attribute_class_ZendTestPropertyAttribute_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    (*__z).value.lval = ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return class_entry;
}
unsafe fn register_class_ZendTestClassWithMethodWithParameterAttribute() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestClassWithMethodWithParameterAttribute\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestClassWithMethodWithParameterAttribute\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestClassWithMethodWithParameterAttribute_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    let mut attribute_name_ZendTestParameterAttribute_func_no_override_arg0_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestParameterAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_ZendTestParameterAttribute_func_no_override_arg0_0: *mut zend_attribute = zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"no_override\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        0 as uint32_t,
        attribute_name_ZendTestParameterAttribute_func_no_override_arg0_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestParameterAttribute_func_no_override_arg0_0
            as *mut zend_string,
    );
    let mut attribute_ZendTestParameterAttribute_func_no_override_arg0_0_arg0_str: *mut zend_string = zend_string_init(
        b"value2\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"value2\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_ZendTestParameterAttribute_func_no_override_arg0_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = attribute_ZendTestParameterAttribute_func_no_override_arg0_0_arg0_str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let mut attribute_name_ZendTestParameterAttribute_func_override_arg0_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestParameterAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_ZendTestParameterAttribute_func_override_arg0_0: *mut zend_attribute = zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"override\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        0 as uint32_t,
        attribute_name_ZendTestParameterAttribute_func_override_arg0_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestParameterAttribute_func_override_arg0_0
            as *mut zend_string,
    );
    let mut attribute_ZendTestParameterAttribute_func_override_arg0_0_arg0_str: *mut zend_string = zend_string_init(
        b"value3\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"value3\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_ZendTestParameterAttribute_func_override_arg0_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_0: *mut zend_string = attribute_ZendTestParameterAttribute_func_override_arg0_0_arg0_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return class_entry;
}
unsafe fn register_class_ZendTestChildClassWithMethodWithParameterAttribute(
    mut class_entry_ZendTestClassWithMethodWithParameterAttribute: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestChildClassWithMethodWithParameterAttribute\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestChildClassWithMethodWithParameterAttribute\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestChildClassWithMethodWithParameterAttribute_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_ZendTestClassWithMethodWithParameterAttribute,
        0 as uint32_t,
    );
    let mut attribute_name_ZendTestParameterAttribute_func_override_arg0_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestParameterAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut attribute_ZendTestParameterAttribute_func_override_arg0_0: *mut zend_attribute = zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"override\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        0 as uint32_t,
        attribute_name_ZendTestParameterAttribute_func_override_arg0_0,
        1 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestParameterAttribute_func_override_arg0_0
            as *mut zend_string,
    );
    let mut attribute_ZendTestParameterAttribute_func_override_arg0_0_arg0_str: *mut zend_string = zend_string_init(
        b"value4\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"value4\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_ZendTestParameterAttribute_func_override_arg0_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = attribute_ZendTestParameterAttribute_func_override_arg0_0_arg0_str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return class_entry;
}
unsafe fn register_class_ZendTestClassWithPropertyAttribute() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestClassWithPropertyAttribute\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestClassWithPropertyAttribute\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    let mut property_attributed_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_attributed_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_attributed_name: *mut zend_string = zend_string_init(
        b"attributed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_attributed: *mut zend_property_info = zend_declare_typed_property(
        class_entry,
        property_attributed_name,
        &raw mut property_attributed_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_attributed_name as *mut zend_string);
    let mut attribute_name_ZendTestAttribute_property_attributed_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_add_property_attribute(
        class_entry,
        property_attributed,
        attribute_name_ZendTestAttribute_property_attributed_0,
        0 as uint32_t,
    );
    zend_string_release(
        attribute_name_ZendTestAttribute_property_attributed_0 as *mut zend_string,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestForbidDynamicCall() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestForbidDynamicCall\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestForbidDynamicCall\0" as *const u8 as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestForbidDynamicCall_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestUnitEnum() -> *mut zend_class_entry {
    let mut class_entry: *mut zend_class_entry = zend_register_internal_enum(
        b"ZendTestUnitEnum\0" as *const u8 as *const ::core::ffi::c_char,
        IS_UNDEF as uint8_t,
        ::core::ptr::null::<zend_function_entry>(),
    );
    zend_enum_add_case_cstr(
        class_entry,
        b"Foo\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_enum_add_case_cstr(
        class_entry,
        b"Bar\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null_mut::<zval>(),
    );
    return class_entry;
}
unsafe fn register_class_ZendTestStringEnum() -> *mut zend_class_entry {
    let mut class_entry: *mut zend_class_entry = zend_register_internal_enum(
        b"ZendTestStringEnum\0" as *const u8 as *const ::core::ffi::c_char,
        IS_STRING as uint8_t,
        ::core::ptr::null::<zend_function_entry>(),
    );
    let mut enum_case_Foo_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut enum_case_Foo_value_str: *mut zend_string = zend_string_init(
        b"Test1\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Test1\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z: *mut zval = &raw mut enum_case_Foo_value;
    let mut __s: *mut zend_string = enum_case_Foo_value_str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    zend_enum_add_case_cstr(
        class_entry,
        b"Foo\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enum_case_Foo_value,
    );
    let mut enum_case_Bar_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut enum_case_Bar_value_str: *mut zend_string = zend_string_init(
        b"Test2\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Test2\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut enum_case_Bar_value;
    let mut __s_0: *mut zend_string = enum_case_Bar_value_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    zend_enum_add_case_cstr(
        class_entry,
        b"Bar\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enum_case_Bar_value,
    );
    let mut enum_case_Baz_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut enum_case_Baz_value_str: *mut zend_string = zend_string_init(
        b"Test2\\a\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Test2\\a\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_1: *mut zval = &raw mut enum_case_Baz_value;
    let mut __s_1: *mut zend_string = enum_case_Baz_value_str;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    zend_enum_add_case_cstr(
        class_entry,
        b"Baz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enum_case_Baz_value,
    );
    let mut enum_case_FortyTwo_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut enum_case_FortyTwo_value_str: *mut zend_string = zend_string_init(
        b"42\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"42\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    let mut __z_2: *mut zval = &raw mut enum_case_FortyTwo_value;
    let mut __s_2: *mut zend_string = enum_case_FortyTwo_value_str;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    zend_enum_add_case_cstr(
        class_entry,
        b"FortyTwo\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enum_case_FortyTwo_value,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestIntEnum() -> *mut zend_class_entry {
    let mut class_entry: *mut zend_class_entry = zend_register_internal_enum(
        b"ZendTestIntEnum\0" as *const u8 as *const ::core::ffi::c_char,
        IS_LONG as uint8_t,
        ::core::ptr::null::<zend_function_entry>(),
    );
    let mut enum_case_Foo_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut enum_case_Foo_value;
    (*__z).value.lval = 1 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_enum_add_case_cstr(
        class_entry,
        b"Foo\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enum_case_Foo_value,
    );
    let mut enum_case_Bar_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut enum_case_Bar_value;
    (*__z_0).value.lval = 3 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    zend_enum_add_case_cstr(
        class_entry,
        b"Bar\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enum_case_Bar_value,
    );
    let mut enum_case_Baz_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut enum_case_Baz_value;
    (*__z_1).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    zend_enum_add_case_cstr(
        class_entry,
        b"Baz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enum_case_Baz_value,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestEnumWithInterface(
    mut class_entry__ZendTestInterface: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut class_entry: *mut zend_class_entry = zend_register_internal_enum(
        b"ZendTestEnumWithInterface\0" as *const u8 as *const ::core::ffi::c_char,
        IS_UNDEF as uint8_t,
        ::core::ptr::null::<zend_function_entry>(),
    );
    zend_class_implements(
        class_entry,
        1 as ::core::ffi::c_int,
        class_entry__ZendTestInterface,
    );
    zend_enum_add_case_cstr(
        class_entry,
        b"Foo\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null_mut::<zval>(),
    );
    zend_enum_add_case_cstr(
        class_entry,
        b"Bar\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null_mut::<zval>(),
    );
    return class_entry;
}
unsafe fn register_class_ZendTestNS_Foo() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestNS\\Foo\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ZendTestNS\\Foo\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestNS_Foo_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestNS_Bar() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestNS\\Bar\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ZendTestNS\\Bar\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_interface(&raw mut ce);
    return class_entry;
}
unsafe fn register_class_ZendTestNS_UnlikelyCompileError() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestNS\\UnlikelyCompileError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestNS\\UnlikelyCompileError\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestNS_UnlikelyCompileError_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestNS_NotUnlikelyCompileError() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestNS\\NotUnlikelyCompileError\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestNS\\NotUnlikelyCompileError\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestNS_NotUnlikelyCompileError_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class_ZendTestNS2_Foo() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestNS2\\Foo\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ZendTestNS2\\Foo\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestNS2_Foo_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    let mut property_foo_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_foo_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_foo_name: *mut zend_string = zend_string_init(
        b"foo\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_foo_class_ZendTestNS2_ZendSubNS_Foo: *mut zend_string = zend_string_init(
        b"ZendTestNS2\\ZendSubNS\\Foo\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_foo_name,
        &raw mut property_foo_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: property_foo_class_ZendTestNS2_ZendSubNS_Foo
                as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
                | (if false {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                }) | 0 as uint32_t,
        },
    );
    zend_string_release(property_foo_name as *mut zend_string);
    let mut property_intersectionProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_intersectionProp_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_intersectionProp_name: *mut zend_string = zend_string_init(
        b"intersectionProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_intersectionProp_class_ZendTestNS2_ZendSubNS_Foo: *mut zend_string = zend_string_init(
        b"ZendTestNS2\\ZendSubNS\\Foo\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_intersectionProp_class_ZendTestNS_Bar: *mut zend_string = zend_string_init(
        b"ZendTestNS\\Bar\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_intersectionProp_type_list: *mut zend_type_list = malloc(
        (::core::mem::size_of::<zend_type_list>() as size_t)
            .wrapping_add(
                ((2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
            ),
    ) as *mut zend_type_list;
    (*property_intersectionProp_type_list).num_types = 2 as uint32_t;
    *(&raw mut (*property_intersectionProp_type_list).types as *mut zend_type)
        .offset(0 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_intersectionProp_class_ZendTestNS2_ZendSubNS_Foo
            as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    *(&raw mut (*property_intersectionProp_type_list).types as *mut zend_type)
        .offset(1 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_intersectionProp_class_ZendTestNS_Bar as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    let mut property_intersectionProp_type: zend_type = zend_type {
        ptr: property_intersectionProp_type_list as *mut ::core::ffi::c_void,
        type_mask: _ZEND_TYPE_LIST_BIT as uint32_t
            | _ZEND_TYPE_INTERSECTION_BIT as uint32_t | 0 as uint32_t,
    };
    zend_declare_typed_property(
        class_entry,
        property_intersectionProp_name,
        &raw mut property_intersectionProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        property_intersectionProp_type,
    );
    zend_string_release(property_intersectionProp_name as *mut zend_string);
    let mut property_unionProp_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_unionProp_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_unionProp_name: *mut zend_string = zend_string_init(
        b"unionProp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_unionProp_class_ZendTestNS2_ZendSubNS_Foo: *mut zend_string = zend_string_init(
        b"ZendTestNS2\\ZendSubNS\\Foo\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_unionProp_class_ZendTestNS_Bar: *mut zend_string = zend_string_init(
        b"ZendTestNS\\Bar\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut property_unionProp_type_list: *mut zend_type_list = malloc(
        (::core::mem::size_of::<zend_type_list>() as size_t)
            .wrapping_add(
                ((2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
            ),
    ) as *mut zend_type_list;
    (*property_unionProp_type_list).num_types = 2 as uint32_t;
    *(&raw mut (*property_unionProp_type_list).types as *mut zend_type)
        .offset(0 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_unionProp_class_ZendTestNS2_ZendSubNS_Foo
            as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    *(&raw mut (*property_unionProp_type_list).types as *mut zend_type)
        .offset(1 as ::core::ffi::c_int as isize) = zend_type {
        ptr: property_unionProp_class_ZendTestNS_Bar as *mut ::core::ffi::c_void,
        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
            | (if false {
                _ZEND_TYPE_NULLABLE_BIT as uint32_t
            } else {
                0 as uint32_t
            }) | 0 as uint32_t,
    };
    let mut property_unionProp_type: zend_type = zend_type {
        ptr: property_unionProp_type_list as *mut ::core::ffi::c_void,
        type_mask: _ZEND_TYPE_LIST_BIT as uint32_t | _ZEND_TYPE_UNION_BIT as uint32_t
            | 0 as uint32_t,
    };
    zend_declare_typed_property(
        class_entry,
        property_unionProp_name,
        &raw mut property_unionProp_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        property_unionProp_type,
    );
    zend_string_release(property_unionProp_name as *mut zend_string);
    return class_entry;
}
unsafe fn register_class_ZendTestNS2_ZendSubNS_Foo() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZendTestNS2\\ZendSubNS\\Foo\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"ZendTestNS2\\ZendSubNS\\Foo\0" as *const u8 as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.info.internal.builtin_functions = &raw const class_ZendTestNS2_ZendSubNS_Foo_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    return class_entry;
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __ATOMIC_SEQ_CST: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
unsafe fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"zend_test.register_system_entropy\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.replace_zend_execute_ex\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                   ,
            ),
            mh_arg1: 104 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                   ,
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.register_passes\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                   ,
            ),
            mh_arg1: 108 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                   ,
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.rearm_vm_interrupt\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                   ,
            ),
            mh_arg1: 112 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                   ,
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.print_stderr_mshutdown\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                   ,
            ),
            mh_arg1: 113 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                   ,
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.limit_copy_file_range\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                   ,
            ),
            mh_arg1: 120 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.quantity_value\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                   ,
            ),
            mh_arg1: 160 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.str_test\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStr
                   ,
            ),
            mh_arg1: 168 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.not_empty_str_test\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStrNotEmpty
                   ,
            ),
            mh_arg1: 176 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"val\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observe_opline_in_zendmm\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateZendTestObserveOplineInZendMM
                   ,
            ),
            mh_arg1: 128 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                   ,
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.warn_on_startup\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateZendTestWarnOnStartup
                   ,
            ),
            mh_arg1: 114 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                   ,
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_1,
            mh_arg2: NULL_1,
            mh_arg3: NULL_1,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
    ext_function_legacy = [
        _zend_function_entry {
            fname: b"zend_iterable_legacy\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_iterable_legacy
                   ,
            ),
            arg_info: &raw const arginfo_zend_iterable_legacy.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class__ZendTestMagicCallForward_methods = [
        _zend_function_entry {
            fname: b"__call\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestMagicCallForward___call
                   ,
            ),
            arg_info: &raw const arginfo_class__ZendTestMagicCall___call.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class__ZendTestMagicCall_methods = [
        _zend_function_entry {
            fname: b"__call\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestMagicCall___call
                   ,
            ),
            arg_info: &raw const arginfo_class__ZendTestMagicCall___call.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestNS2_ZendSubNS_Foo_methods = [
        _zend_function_entry {
            fname: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestNS2_ZendSubNS_Foo_method
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestNS2_Foo_methods = [
        _zend_function_entry {
            fname: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestNS2_Foo_method
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestNS_NotUnlikelyCompileError_methods = [
        _zend_function_entry {
            fname: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestNS_NotUnlikelyCompileError_method
                   ,
            ),
            arg_info: &raw const arginfo_class_ZendTestNS_NotUnlikelyCompileError_method.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestNS_UnlikelyCompileError_methods = [
        _zend_function_entry {
            fname: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestNS_UnlikelyCompileError_method
                   ,
            ),
            arg_info: &raw const arginfo_class_ZendTestNS_UnlikelyCompileError_method.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestNS_Foo_methods = [
        _zend_function_entry {
            fname: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestNS_Foo_method
                   ,
            ),
            arg_info: &raw const arginfo_class_ZendTestNS_Foo_method.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestForbidDynamicCall_methods = [
        _zend_function_entry {
            fname: b"call\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestForbidDynamicCall_call
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"callStatic\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestForbidDynamicCall_callStatic
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestChildClassWithMethodWithParameterAttribute_methods = [
        _zend_function_entry {
            fname: b"override\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestChildClassWithMethodWithParameterAttribute_override
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_parameter_with_attribute.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestClassWithMethodWithParameterAttribute_methods = [
        _zend_function_entry {
            fname: b"no_override\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestClassWithMethodWithParameterAttribute_no_override
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_parameter_with_attribute.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"override\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestClassWithMethodWithParameterAttribute_override
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_parameter_with_attribute.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestAttributeWithArguments_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestAttributeWithArguments___construct
                   ,
            ),
            arg_info: &raw const arginfo_class_ZendTestAttributeWithArguments___construct.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestPropertyAttribute_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestPropertyAttribute___construct
                   ,
            ),
            arg_info: &raw const arginfo_class_ZendTestParameterAttribute___construct.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendTestParameterAttribute_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendTestParameterAttribute___construct
                   ,
            ),
            arg_info: &raw const arginfo_class_ZendTestParameterAttribute___construct.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class__ZendTestTrait_methods = [
        _zend_function_entry {
            fname: b"testMethod\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestTrait_testMethod
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_pcre_bundled.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_ZendAttributeTest_methods = [
        _zend_function_entry {
            fname: b"testMethod\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZendAttributeTest_testMethod
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_pcre_bundled.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class__ZendTestChildClass_methods = [
        _zend_function_entry {
            fname: b"returnsThrowable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestChildClass_returnsThrowable
                   ,
            ),
            arg_info: &raw const arginfo_class__ZendTestChildClass_returnsThrowable.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class__ZendTestClass_methods = [
        _zend_function_entry {
            fname: b"is_object\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestClass_is_object
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_nodiscard.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__toString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestClass___toString
                   ,
            ),
            arg_info: &raw const arginfo_zend_get_current_func_name.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"returnsStatic\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestClass_returnsStatic
                   ,
            ),
            arg_info: &raw const arginfo_class__ZendTestClass_returnsStatic.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"returnsThrowable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestClass_returnsThrowable
                   ,
            ),
            arg_info: &raw const arginfo_class__ZendTestClass_returnsThrowable.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"variadicTest\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestClass_variadicTest
                   ,
            ),
            arg_info: &raw const arginfo_class__ZendTestClass_variadicTest.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"takesUnionType\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim__ZendTestClass_takesUnionType
                   ,
            ),
            arg_info: &raw const arginfo_class__ZendTestClass_takesUnionType.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"zend_trigger_bailout\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_trigger_bailout
                   ,
            ),
            arg_info: &raw const arginfo_zend_trigger_bailout.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_array_return\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_array_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_array_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_nullable_array_return\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_nullable_array_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_nullable_array_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: b"/**\n     * \"Lorem ipsum\"\n     * @see https://www.php.net\n     * @since 8.3\n     */\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_function_entry {
            fname: b"zend_test_void_return\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_void_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_compile_string\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_compile_string
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_compile_string.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_deprecated\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_deprecated
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_deprecated.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_deprecated_attr\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_deprecated_attr
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_nodiscard\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_nodiscard
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_nodiscard.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_deprecated_nodiscard\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_deprecated_nodiscard
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_nodiscard.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_aliased\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_void_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_deprecated_aliased\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_void_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_create_unterminated_string\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_create_unterminated_string
                   ,
            ),
            arg_info: &raw const arginfo_zend_create_unterminated_string.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_terminate_string\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_terminate_string
                   ,
            ),
            arg_info: &raw const arginfo_zend_terminate_string.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_leak_variable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_leak_variable
                   ,
            ),
            arg_info: &raw const arginfo_zend_leak_variable.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_leak_bytes\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_leak_bytes
                   ,
            ),
            arg_info: &raw const arginfo_zend_leak_bytes.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_delref\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_delref
                   ,
            ),
            arg_info: &raw const arginfo_zend_leak_variable.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_erealloc_block_size\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_erealloc_block_size
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_erealloc_block_size.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_emalloc\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_emalloc
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_emalloc.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_callback\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_callback
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_callback.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_string_or_object\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_string_or_object
                   ,
            ),
            arg_info: &raw const arginfo_zend_string_or_object.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_string_or_object_or_null\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_string_or_object_or_null
                   ,
            ),
            arg_info: &raw const arginfo_zend_string_or_object_or_null.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_string_or_stdclass\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_string_or_stdclass
                   ,
            ),
            arg_info: &raw const arginfo_zend_string_or_stdclass.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_string_or_stdclass_or_null\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_string_or_stdclass_or_null
                   ,
            ),
            arg_info: &raw const arginfo_zend_string_or_stdclass_or_null.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_number_or_string\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_number_or_string
                   ,
            ),
            arg_info: &raw const arginfo_zend_number_or_string.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_number_or_string_or_null\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_number_or_string_or_null
                   ,
            ),
            arg_info: &raw const arginfo_zend_number_or_string_or_null.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_iterable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_iterable
                   ,
            ),
            arg_info: &raw const arginfo_zend_iterable.0 as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_weakmap_attach\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_weakmap_attach
                   ,
            ),
            arg_info: &raw const arginfo_zend_weakmap_attach.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_weakmap_remove\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_weakmap_remove
                   ,
            ),
            arg_info: &raw const arginfo_zend_weakmap_remove.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_weakmap_dump\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_weakmap_dump
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_array_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_get_unit_enum\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_get_unit_enum
                   ,
            ),
            arg_info: &raw const arginfo_zend_get_unit_enum.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_parameter_with_attribute\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_parameter_with_attribute
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_parameter_with_attribute.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_attribute_with_named_argument\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_attribute_with_named_argument
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_get_current_func_name\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_get_current_func_name
                   ,
            ),
            arg_info: &raw const arginfo_zend_get_current_func_name.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_call_method\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_call_method
                   ,
            ),
            arg_info: &raw const arginfo_zend_call_method.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_object_init_with_constructor\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_object_init_with_constructor
                   ,
            ),
            arg_info: &raw const arginfo_zend_object_init_with_constructor.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_object_init_with_constructor_array\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_object_init_with_constructor_array
                   ,
            ),
            arg_info: &raw const arginfo_zend_object_init_with_constructor_array.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_call_method_if_exists\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_call_method_if_exists
                   ,
            ),
            arg_info: &raw const arginfo_zend_call_method_if_exists.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_zend_ini_parse_quantity\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_zend_ini_parse_quantity
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_zend_ini_parse_quantity.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_zend_ini_parse_uquantity\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_zend_ini_parse_uquantity
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_zend_ini_parse_quantity.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_zend_ini_str\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_zend_ini_str
                   ,
            ),
            arg_info: &raw const arginfo_zend_get_current_func_name.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_zend_call_stack_get\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_zend_call_stack_get
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_zend_call_stack_get.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_zend_call_stack_use_all\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_zend_call_stack_use_all
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_zend_call_stack_use_all.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_is_string_marked_as_valid_utf8\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_is_string_marked_as_valid_utf8
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_string_marked_as_valid_utf8.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_get_map_ptr_last\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_get_map_ptr_last
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_nodiscard.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_crash\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_crash
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_crash.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_raise_and_throw\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_raise_and_throw
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_raise_and_throw.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_fill_packed_array\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_fill_packed_array
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_fill_packed_array.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_create_throwing_resource\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_create_throwing_resource
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_create_throwing_resource.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"get_open_basedir\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_get_open_basedir
                   ,
            ),
            arg_info: &raw const arginfo_get_open_basedir.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_override_libxml_global_state\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_override_libxml_global_state
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_override_libxml_global_state.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_is_pcre_bundled\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_is_pcre_bundled
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_pcre_bundled.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_cast_fread\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_cast_fread
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_cast_fread.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_is_zend_ptr\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_is_zend_ptr
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_zend_ptr.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_log_err_debug\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_log_err_debug
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_log_err_debug.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_compile_to_ast\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_compile_to_ast
                   ,
            ),
            arg_info: &raw const arginfo_zend_create_unterminated_string.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_gh18756\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_gh18756
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_opcache_preloading\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_opcache_preloading
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_pcre_bundled.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_uri_parser\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_uri_parser
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_uri_parser.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_gh19792\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_gh19792
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_handle_post_data\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_handle_post_data
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_handle_post_data.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_new_singleton_array\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_new_singleton_array
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_array_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zend_test_set_local_var\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_set_local_var
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_set_local_var.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\namespaced_func\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_ZendTestNS2_namespaced_func
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_pcre_bundled.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\namespaced_deprecated_func\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_ZendTestNS2_namespaced_deprecated_func
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\namespaced_aliased_func\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_void_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\namespaced_deprecated_aliased_func\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_void_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\ZendSubNS\\namespaced_func\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_ZendTestNS2_ZendSubNS_namespaced_func
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_is_pcre_bundled.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\ZendSubNS\\namespaced_deprecated_func\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_ZendTestNS2_ZendSubNS_namespaced_deprecated_func
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\ZendSubNS\\namespaced_aliased_func\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_void_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ZendTestNS2\\ZendSubNS\\namespaced_deprecated_aliased_func\0"
                as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zend_test_void_return
                   ,
            ),
            arg_info: &raw const arginfo_zend_test_void_return.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [php_zend_layout::ExternFn0<()>; 1] = [run_static_initializers];

// Header static-inline zend_call_stack_position (zend_call_stack.h):
// c2rust left the calls undefined; the address of a stack slot is a
// faithful stand-in, as in the main crate (round 6/8 precedent).
use php_zend_helpers::zend_call_stack_position;

