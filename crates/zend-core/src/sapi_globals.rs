//! SAPI globals/module definitions moved down from the sapi crate
//! (pure-Rust line round 180) so declaration crates can `use` them
//! directly instead of extern declarations (sapi sits above ext/main,
//! nothing below it could depend on it). Types are the same layout
//! instantiations the declaration TUs use.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code)]
pub type zval = php_zend_layout::NominalZval;
pub type HashTable = php_zend_layout::NominalArray;
pub type zend_string = php_zend_layout::ZendString;
pub type zend_resource = php_zend_layout::ZendResource;
pub type zend_function = php_zend_layout::NominalFunction;
pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type zend_object = php_zend_layout::NominalObject;
pub type ssize_t = isize;
pub type zend_stat_t = php_zend_layout::Stat;
pub type zend_llist = php_zend_layout::ZendLlist;
pub type zend_result = ::core::ffi::c_int;
pub type uid_t = ::core::ffi::c_uint;
pub type gid_t = ::core::ffi::c_uint;
pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type sapi_header_struct = php_zend_layout::SapiHeader;
pub type sapi_headers_struct = php_zend_layout::SapiHeaders<zend_llist>;
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub type sapi_post_entry = php_zend_layout::SapiPostEntry;
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
pub type sapi_request_info = php_zend_layout::SapiRequestInfo<_php_stream, sapi_post_entry>;
pub type sapi_request_parse_body_context = php_zend_layout::SapiRequestParseBodyContext<php_zend_layout::C2rustunnamed17V7>;
pub type sapi_globals_struct = php_zend_layout::SapiGlobals<sapi_request_info, sapi_headers_struct, zend_stat_t, HashTable, zval, zend_fcall_info_cache, sapi_request_parse_body_context>;
pub type sapi_module_struct = php_zend_layout::SapiModuleStruct<zval, HashTable, zend_stat_t, sapi_header_struct, sapi_header_op_enum, sapi_headers_struct, zend_result, uid_t, gid_t, zend_function_entry>;
#[no_mangle]
pub static sapi_globals: php_zend_helpers::SyncCell<sapi_globals_struct> = php_zend_helpers::SyncCell::new(unsafe { ::core::mem::zeroed() });
#[no_mangle]
pub static sapi_module: php_zend_helpers::SyncCell<sapi_module_struct> = php_zend_helpers::SyncCell::new(unsafe { ::core::mem::zeroed() });
pub type php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub static core_globals: php_zend_helpers::SyncCell<php_core_globals> = php_zend_helpers::SyncCell::new(unsafe { ::core::mem::zeroed() });
pub type _php_stream_context = php_zend_layout::PhpStreamContext<zval, zend_resource, ssize_t>;
pub type php_stream_context = _php_stream_context;
pub type hostent = php_zend_layout::Hostent;
pub type php_file_globals = php_zend_layout::PhpFileGlobals<HashTable, php_stream_context, hostent>;
pub static file_globals: php_zend_helpers::SyncCell<php_file_globals> = php_zend_helpers::SyncCell::new(unsafe { ::core::mem::zeroed() });
