//! Round 550: the main/SAPI.c, main/php_ini_builder.c and
//! main/internal_functions_cli.c pieces the phpdbg SAPI's real
//! startup path needs, hand-translated faithfully from the C
//! (the rest of SAPI.c was already hand-translated in
//! zend_alloc_shim.rs in earlier rounds; sapi_globals and
//! sapi_module statics live in zend_alloc_shim_generated.rs).
//! Until this round php_register_internal_extensions and the
//! sapi_deactivate family were gen-shim abort stubs, because
//! the harness mirrors module startup by hand and never calls
//! php_module_startup; the translated phpdbg main() does, so
//! these now carry the real C behaviour. The php/php-cgi bins
//! do not call them (harness path unchanged).

use php_c2rust_calendar::ext_calendar_calendar::calendar_module_entry;
use php_c2rust_ctype::ext_ctype::ctype_module_entry;
use php_c2rust_gettext::ext_gettext_gettext::php_gettext_module_entry;
use php_c2rust_shmop::ext_shmop_shmop::shmop_module_entry;
use php_c2rust_sysvsem::ext_sysvsem_sysvsem::sysvsem_module_entry;
use php_c2rust_tokenizer::ext_tokenizer_tokenizer::tokenizer_module_entry;
use php_c2rust_lexbor_ext::ext_lexbor_php_lexbor::lexbor_module_entry;
use php_c2rust_opcache::ext_opcache_zend_accelerator_module::opcache_module_entry;
use php_c2rust_pcre::ext_pcre::pcre_module_entry;
use crate::main_content_types::php_setup_sapi_content_types;
use crate::main_rfc1867::destroy_uploaded_files_hash;
use ::core::ffi::{c_char, c_int, c_void};
use php_c2rust_opcache::ext_opcache_zend_accelerator::{sapi_globals_struct, sapi_module_struct, HashTable, zval}; // pure-Rust line round 12
use crate::zend_alloc_shim_generated::{sapi_globals, sapi_module};

extern "C" {
    static mut uri_module_entry: ::core::ffi::c_void;
    fn php_register_extensions(modules: *mut *mut c_void, count: c_int) -> c_int;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: u32,
        pDestructor: php_zend_layout::OptExternFn1<*mut zval, ()>,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_llist_destroy(l: *mut c_void);
    fn sapi_read_post_block(buffer: *mut c_char, buflen: usize) -> usize;
    fn _efree(ptr: *mut c_void);
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const c_char,
        key_len: usize,
        str: *const c_char,
        length: usize,
    );
    // phpext_<name>_ptr statics (see php_register_internal_extensions).
    static mut date_module_entry: ::core::ffi::c_void;
    static mut libxml_module_entry: ::core::ffi::c_void;
    static mut openssl_module_entry: ::core::ffi::c_void;
    static mut sqlite3_module_entry: ::core::ffi::c_void;
    static mut php_zlib_module_entry: ::core::ffi::c_void;
    static mut bcmath_module_entry: ::core::ffi::c_void;
    static mut bz2_module_entry: ::core::ffi::c_void;
    static mut curl_module_entry: ::core::ffi::c_void;
    static mut dba_module_entry: ::core::ffi::c_void;
    static mut dom_module_entry: ::core::ffi::c_void;
    static mut enchant_module_entry: ::core::ffi::c_void;
    static mut mbstring_module_entry: ::core::ffi::c_void;
    static mut exif_module_entry: ::core::ffi::c_void;
    static mut ffi_module_entry: ::core::ffi::c_void;
    static mut fileinfo_module_entry: ::core::ffi::c_void;
    static mut filter_module_entry: ::core::ffi::c_void;
    static mut php_ftp_module_entry: ::core::ffi::c_void;
    static mut gd_module_entry: ::core::ffi::c_void;
    static mut gmp_module_entry: ::core::ffi::c_void;
    static mut hash_module_entry: ::core::ffi::c_void;
    static mut iconv_module_entry: ::core::ffi::c_void;
    static mut intl_module_entry: ::core::ffi::c_void;
    static mut json_module_entry: ::core::ffi::c_void;
    static mut ldap_module_entry: ::core::ffi::c_void;
    static mut basic_functions_module: ::core::ffi::c_void;
    static mut spl_module_entry: ::core::ffi::c_void;
    static mut mysqlnd_module_entry: ::core::ffi::c_void;
    static mut mysqli_module_entry: ::core::ffi::c_void;
    static mut odbc_module_entry: ::core::ffi::c_void;
    static mut pcntl_module_entry: ::core::ffi::c_void;
    static mut pdo_module_entry: ::core::ffi::c_void;
    static mut pdo_dblib_module_entry: ::core::ffi::c_void;
    static mut pdo_firebird_module_entry: ::core::ffi::c_void;
    static mut pdo_mysql_module_entry: ::core::ffi::c_void;
    static mut pdo_odbc_module_entry: ::core::ffi::c_void;
    static mut pdo_pgsql_module_entry: ::core::ffi::c_void;
    static mut pdo_sqlite_module_entry: ::core::ffi::c_void;
    static mut pgsql_module_entry: ::core::ffi::c_void;
    static mut phar_module_entry: ::core::ffi::c_void;
    static mut posix_module_entry: ::core::ffi::c_void;
    static mut random_module_entry: ::core::ffi::c_void;
    static mut readline_module_entry: ::core::ffi::c_void;
    static mut reflection_module_entry: ::core::ffi::c_void;
    static mut session_module_entry: ::core::ffi::c_void;
    static mut simplexml_module_entry: ::core::ffi::c_void;
    static mut snmp_module_entry: ::core::ffi::c_void;
    static mut soap_module_entry: ::core::ffi::c_void;
    static mut sockets_module_entry: ::core::ffi::c_void;
    static mut sodium_module_entry: ::core::ffi::c_void;
    static mut sysvmsg_module_entry: ::core::ffi::c_void;
    static mut sysvshm_module_entry: ::core::ffi::c_void;
    static mut tidy_module_entry: ::core::ffi::c_void;
    static mut xml_module_entry: ::core::ffi::c_void;
    static mut xmlreader_module_entry: ::core::ffi::c_void;
    static mut xmlwriter_module_entry: ::core::ffi::c_void;
    static mut xsl_module_entry: ::core::ffi::c_void;
    static mut zip_module_entry: ::core::ffi::c_void;
}

unsafe fn efree(ptr: *mut c_void) {
    _efree(ptr);
}

// main/SAPI.c:48-63 (_type_dtor, sapi_globals_ctor/dtor).
unsafe extern "C" fn type_dtor(zv: *mut zval) {
    libc::free((*zv).value.ptr);
}

unsafe fn sapi_globals_ctor(globals: *mut sapi_globals_struct) {
    std::ptr::write_bytes(globals, 0, 1);
    _zend_hash_init(
        &raw mut (*globals).known_post_content_types,
        8,
        Some(php_zend_helpers::transmute_const(type_dtor as *const ())),
        true,
    );
    php_setup_sapi_content_types();
}

unsafe fn sapi_globals_dtor(globals: *mut sapi_globals_struct) {
    zend_hash_destroy(&raw mut (*globals).known_post_content_types);
}

// main/SAPI.c:68-103 (sapi_startup / sapi_shutdown; NTS, so
// reentrancy_startup/shutdown are the php_reentrancy.h no-op
// macros and there is no TSRM/win32 part).
#[no_mangle]
pub unsafe extern "C" fn sapi_startup(sf: *mut sapi_module_struct) {
    (*sf).ini_entries = std::ptr::null_mut();
    sapi_module = *sf;
    sapi_globals_ctor(&raw mut sapi_globals);
}

pub unsafe extern "C" fn sapi_shutdown() {
    sapi_globals_dtor(&raw mut sapi_globals);
}

// main/SAPI.c:502-572 (sapi_deactivate_module /
// sapi_deactivate_destroy / sapi_deactivate).
pub unsafe extern "C" fn sapi_deactivate_module() {
    let sg = &raw mut sapi_globals;
    zend_llist_destroy(&raw mut (*sg).sapi_headers.headers as *mut c_void);
    if php_zend_type_core::ptr_is_present((*sg).request_info.request_body.is_null()) {
        (*sg).request_info.request_body = std::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present((*sg).server_context.is_null()) && php_zend_type_core::value_is_zero((*sg).post_read) {
        // Consume all remaining request input (SAPI_POST_BLOCK_SIZE
        // is 0x4000, main/SAPI.h:28).
        let mut dummy = [0u8; 0x4000];
        loop {
            let read_bytes = sapi_read_post_block(dummy.as_mut_ptr() as *mut c_char, 0x4000);
            if read_bytes != 0x4000 {
                break;
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*sg).request_info.auth_user.is_null()) {
        efree((*sg).request_info.auth_user as *mut c_void);
        (*sg).request_info.auth_user = std::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present((*sg).request_info.auth_password.is_null()) {
        efree((*sg).request_info.auth_password as *mut c_void);
        (*sg).request_info.auth_password = std::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present((*sg).request_info.auth_digest.is_null()) {
        efree((*sg).request_info.auth_digest as *mut c_void);
        (*sg).request_info.auth_digest = std::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present((*sg).request_info.content_type_dup.is_null()) {
        efree((*sg).request_info.content_type_dup as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*sg).request_info.current_user.is_null()) {
        efree((*sg).request_info.current_user as *mut c_void);
    }
    if let Some(deactivate) = sapi_module.deactivate {
        deactivate();
    }
}

pub unsafe extern "C" fn sapi_deactivate_destroy() {
    let sg = &raw mut sapi_globals;
    if php_zend_type_core::ptr_is_present((*sg).rfc1867_uploaded_files.is_null()) {
        destroy_uploaded_files_hash();
    }
    if php_zend_type_core::ptr_is_present((*sg).sapi_headers.mimetype.is_null()) {
        efree((*sg).sapi_headers.mimetype as *mut c_void);
        (*sg).sapi_headers.mimetype = std::ptr::null_mut();
    }
    // sapi_send_headers_free (main/SAPI.c:492-500).
    if php_zend_type_core::ptr_is_present((*sg).sapi_headers.http_status_line.is_null()) {
        efree((*sg).sapi_headers.http_status_line as *mut c_void);
        (*sg).sapi_headers.http_status_line = std::ptr::null_mut();
    }
    (*sg).sapi_started = false;
    (*sg).headers_sent = 0;
    (*sg).request_info.headers_read = false;
    (*sg).global_request_time = 0.0;
}

pub unsafe extern "C" fn sapi_deactivate() {
    sapi_deactivate_module();
    sapi_deactivate_destroy();
}

// main/SAPI.c:565-572 (sapi_initialize_empty_request).
pub unsafe extern "C" fn sapi_initialize_empty_request() {
    let sg = &raw mut sapi_globals;
    (*sg).server_context = std::ptr::null_mut();
    (*sg).request_info.request_method = std::ptr::null_mut();
    (*sg).request_info.auth_digest = std::ptr::null_mut();
    (*sg).request_info.auth_user = std::ptr::null_mut();
    (*sg).request_info.auth_password = std::ptr::null_mut();
    (*sg).request_info.content_type_dup = std::ptr::null_mut();
}

// main/php_ini_builder.c (82 lines) hand-translated whole:
// php_ini_builder_prepend / _unquoted / _quoted / _define.
// The init/deinit/finish/realloc pieces are static inline in
// php_ini_builder.h and c2rust already emitted them into the
// phpdbg TU; the struct layout matches that copy.
#[repr(C)]
pub struct php_ini_builder {
    pub value: *mut c_char,
    pub length: usize,
}

// php_ini_builder.h:62-66 static inline.
unsafe fn php_ini_builder_realloc(b: *mut php_ini_builder, delta: usize) {
    (*b).value = libc::realloc((*b).value as *mut c_void, (*b).length + delta + 1) as *mut c_char;
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_builder_prepend(
    b: *mut php_ini_builder,
    src: *const c_char,
    length: usize,
) {
    php_ini_builder_realloc(b, length);
    if php_zend_type_core::value_is_positive((*b).length) {
        std::ptr::copy((*b).value, (*b).value.add(length), (*b).length);
    }
    std::ptr::copy_nonoverlapping(src, (*b).value, length);
    (*b).length += length;
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_builder_unquoted(
    b: *mut php_ini_builder,
    name: *const c_char,
    name_length: usize,
    value: *const c_char,
    value_length: usize,
) {
    php_ini_builder_realloc(b, name_length + 1 + value_length + 1);
    std::ptr::copy_nonoverlapping(name, (*b).value.add((*b).length), name_length);
    (*b).length += name_length;
    *(*b).value.add((*b).length) = b'=' as c_char;
    (*b).length += 1;
    std::ptr::copy_nonoverlapping(value, (*b).value.add((*b).length), value_length);
    (*b).length += value_length;
    *(*b).value.add((*b).length) = b'\n' as c_char;
    (*b).length += 1;
}

pub unsafe fn php_ini_builder_quoted(
    b: *mut php_ini_builder,
    name: *const c_char,
    name_length: usize,
    value: *const c_char,
    value_length: usize,
) {
    php_ini_builder_realloc(b, name_length + 2 + value_length + 2);
    std::ptr::copy_nonoverlapping(name, (*b).value.add((*b).length), name_length);
    (*b).length += name_length;
    *(*b).value.add((*b).length) = b'=' as c_char;
    (*b).length += 1;
    *(*b).value.add((*b).length) = b'"' as c_char;
    (*b).length += 1;
    std::ptr::copy_nonoverlapping(value, (*b).value.add((*b).length), value_length);
    (*b).length += value_length;
    *(*b).value.add((*b).length) = b'"' as c_char;
    (*b).length += 1;
    *(*b).value.add((*b).length) = b'\n' as c_char;
    (*b).length += 1;
}
#[no_mangle]
pub unsafe extern "C" fn php_ini_builder_define(b: *mut php_ini_builder, arg: *const c_char) {
    let len = libc::strlen(arg);
    let val = libc::strchr(arg, b'=' as c_int);
    if php_zend_type_core::ptr_is_present(val.is_null()) {
        let val = val.add(1);
        let first = *val as u8;
        if !first.is_ascii_alphanumeric() && first != b'"' && first != b'\'' && php_zend_type_core::value_is_nonzero(first) {
            php_ini_builder_quoted(
                b,
                arg,
                (val as usize) - (arg as usize) - 1,
                val,
                (arg as usize) + len - (val as usize),
            );
        } else {
            php_ini_builder_realloc(b, len + 1);
            std::ptr::copy_nonoverlapping(arg, (*b).value.add((*b).length), len);
            (*b).length += len;
            *(*b).value.add((*b).length) = b'\n' as c_char;
            (*b).length += 1;
        }
    } else {
        php_ini_builder_unquoted(b, arg, len, b"1\0".as_ptr() as *const c_char, 1);
    }
}

// main/internal_functions_cli.c: php_builtin_extensions in
// the generated C order (67 entries) and
// php_register_internal_extensions. phpext_<name>_ptr is
// &<name>_module_entry in the ext headers (standard is
// basic_functions_module, ftp/gettext/zlib carry the php_
// prefix); redis is a PECL extension and, like the oracle
// phpdbg, is not in this table.
pub unsafe extern "C" fn php_register_internal_extensions() -> c_int {
    static mut BUILTIN: [*mut c_void; 67] = [
        &raw mut date_module_entry as *mut ::core::ffi::c_void, // phpext_date_ptr
        &raw mut libxml_module_entry as *mut ::core::ffi::c_void, // phpext_libxml_ptr
        &raw mut openssl_module_entry as *mut ::core::ffi::c_void, // phpext_openssl_ptr
        &raw mut pcre_module_entry as *mut ::core::ffi::c_void, // phpext_pcre_ptr
        &raw mut sqlite3_module_entry as *mut ::core::ffi::c_void, // phpext_sqlite3_ptr
        &raw mut php_zlib_module_entry as *mut ::core::ffi::c_void, // phpext_zlib_ptr
        &raw mut bcmath_module_entry as *mut ::core::ffi::c_void, // phpext_bcmath_ptr
        &raw mut bz2_module_entry as *mut ::core::ffi::c_void, // phpext_bz2_ptr
        &raw mut calendar_module_entry as *mut ::core::ffi::c_void, // phpext_calendar_ptr
        &raw mut ctype_module_entry as *mut ::core::ffi::c_void, // phpext_ctype_ptr
        &raw mut curl_module_entry as *mut ::core::ffi::c_void, // phpext_curl_ptr
        &raw mut dba_module_entry as *mut ::core::ffi::c_void, // phpext_dba_ptr
        &raw mut lexbor_module_entry as *mut ::core::ffi::c_void, // phpext_lexbor_ptr
        &raw mut dom_module_entry as *mut ::core::ffi::c_void, // phpext_dom_ptr
        &raw mut enchant_module_entry as *mut ::core::ffi::c_void, // phpext_enchant_ptr
        &raw mut mbstring_module_entry as *mut ::core::ffi::c_void, // phpext_mbstring_ptr
        &raw mut exif_module_entry as *mut ::core::ffi::c_void, // phpext_exif_ptr
        &raw mut ffi_module_entry as *mut ::core::ffi::c_void, // phpext_ffi_ptr
        &raw mut fileinfo_module_entry as *mut ::core::ffi::c_void, // phpext_fileinfo_ptr
        &raw mut filter_module_entry as *mut ::core::ffi::c_void, // phpext_filter_ptr
        &raw mut php_ftp_module_entry as *mut ::core::ffi::c_void, // phpext_ftp_ptr
        &raw mut gd_module_entry as *mut ::core::ffi::c_void, // phpext_gd_ptr
        &raw mut php_gettext_module_entry as *mut ::core::ffi::c_void, // phpext_gettext_ptr
        &raw mut gmp_module_entry as *mut ::core::ffi::c_void, // phpext_gmp_ptr
        &raw mut hash_module_entry as *mut ::core::ffi::c_void, // phpext_hash_ptr
        &raw mut iconv_module_entry as *mut ::core::ffi::c_void, // phpext_iconv_ptr
        &raw mut intl_module_entry as *mut ::core::ffi::c_void, // phpext_intl_ptr
        &raw mut json_module_entry as *mut ::core::ffi::c_void, // phpext_json_ptr
        &raw mut ldap_module_entry as *mut ::core::ffi::c_void, // phpext_ldap_ptr
        &raw mut basic_functions_module as *mut ::core::ffi::c_void, // phpext_standard_ptr
        &raw mut spl_module_entry as *mut ::core::ffi::c_void, // phpext_spl_ptr
        &raw mut mysqlnd_module_entry as *mut ::core::ffi::c_void, // phpext_mysqlnd_ptr
        &raw mut mysqli_module_entry as *mut ::core::ffi::c_void, // phpext_mysqli_ptr
        &raw mut odbc_module_entry as *mut ::core::ffi::c_void, // phpext_odbc_ptr
        &raw mut opcache_module_entry as *mut ::core::ffi::c_void, // phpext_opcache_ptr
        &raw mut pcntl_module_entry as *mut ::core::ffi::c_void, // phpext_pcntl_ptr
        &raw mut pdo_module_entry as *mut ::core::ffi::c_void, // phpext_pdo_ptr
        &raw mut pdo_dblib_module_entry as *mut ::core::ffi::c_void, // phpext_pdo_dblib_ptr
        &raw mut pdo_firebird_module_entry as *mut ::core::ffi::c_void, // phpext_pdo_firebird_ptr
        &raw mut pdo_mysql_module_entry as *mut ::core::ffi::c_void, // phpext_pdo_mysql_ptr
        &raw mut pdo_odbc_module_entry as *mut ::core::ffi::c_void, // phpext_pdo_odbc_ptr
        &raw mut pdo_pgsql_module_entry as *mut ::core::ffi::c_void, // phpext_pdo_pgsql_ptr
        &raw mut pdo_sqlite_module_entry as *mut ::core::ffi::c_void, // phpext_pdo_sqlite_ptr
        &raw mut pgsql_module_entry as *mut ::core::ffi::c_void, // phpext_pgsql_ptr
        &raw mut phar_module_entry as *mut ::core::ffi::c_void, // phpext_phar_ptr
        &raw mut posix_module_entry as *mut ::core::ffi::c_void, // phpext_posix_ptr
        &raw mut random_module_entry as *mut ::core::ffi::c_void, // phpext_random_ptr
        &raw mut readline_module_entry as *mut ::core::ffi::c_void, // phpext_readline_ptr
        &raw mut reflection_module_entry as *mut ::core::ffi::c_void, // phpext_reflection_ptr
        &raw mut session_module_entry as *mut ::core::ffi::c_void, // phpext_session_ptr
        &raw mut shmop_module_entry as *mut ::core::ffi::c_void, // phpext_shmop_ptr
        &raw mut simplexml_module_entry as *mut ::core::ffi::c_void, // phpext_simplexml_ptr
        &raw mut snmp_module_entry as *mut ::core::ffi::c_void, // phpext_snmp_ptr
        &raw mut soap_module_entry as *mut ::core::ffi::c_void, // phpext_soap_ptr
        &raw mut sockets_module_entry as *mut ::core::ffi::c_void, // phpext_sockets_ptr
        &raw mut sodium_module_entry as *mut ::core::ffi::c_void, // phpext_sodium_ptr
        &raw mut sysvmsg_module_entry as *mut ::core::ffi::c_void, // phpext_sysvmsg_ptr
        &raw mut sysvsem_module_entry as *mut ::core::ffi::c_void, // phpext_sysvsem_ptr
        &raw mut sysvshm_module_entry as *mut ::core::ffi::c_void, // phpext_sysvshm_ptr
        &raw mut tidy_module_entry as *mut ::core::ffi::c_void, // phpext_tidy_ptr
        &raw mut tokenizer_module_entry as *mut ::core::ffi::c_void, // phpext_tokenizer_ptr
        &raw mut uri_module_entry as *mut ::core::ffi::c_void, // phpext_uri_ptr
        &raw mut xml_module_entry as *mut ::core::ffi::c_void, // phpext_xml_ptr
        &raw mut xmlreader_module_entry as *mut ::core::ffi::c_void, // phpext_xmlreader_ptr
        &raw mut xmlwriter_module_entry as *mut ::core::ffi::c_void, // phpext_xmlwriter_ptr
        &raw mut xsl_module_entry as *mut ::core::ffi::c_void, // phpext_xsl_ptr
        &raw mut zip_module_entry as *mut ::core::ffi::c_void, // phpext_zip_ptr
    ];
    php_register_extensions((&raw mut BUILTIN) as *mut *mut c_void, 67)
}

// Round 550: set by the phpdbg bin before entry. The harness
// re-runs MINITs per request in one process, so a few MINITs
// carry Once guards for persistent state C builds once per
// module startup; phpdbg's cleaning restart runs real
// MSHUTDOWN+MINIT cycles in one process, where those guards
// must not skip re-initialisation (soap's encoding hashes
// are destroyed by MSHUTDOWN and rebuilt by MINIT in C).
pub static mut PHP_C2RUST_REAL_STARTUP: bool = false;

// Round 551: main/SAPI.c sapi_add_request_header, needed by
// fpm_main's apache_request_headers (the CLI/CGI paths never
// called it). Hand-translated faithfully: HTTP_* vars become
// Title-Case-Dashed header names, CONTENT_TYPE/LENGTH map to
// Content-Type/Content-Length, everything else is dropped.
pub unsafe extern "C" fn sapi_add_request_header(
    var: *const c_char,
    var_len: u32,
    val: *mut c_char,
    val_len: u32,
    arg: *mut c_void,
) {
    let return_value = arg as *mut zval;
    let mut buf: *mut c_char = std::ptr::null_mut();
    let mut var = var;
    let mut var_len = var_len;
    if var_len > 5
        && *var.offset(0) == b'H' as c_char
        && *var.offset(1) == b'T' as c_char
        && *var.offset(2) == b'T' as c_char
        && *var.offset(3) == b'P' as c_char
        && *var.offset(4) == b'_' as c_char
    {
        var_len -= 5;
        let mut p = var.offset(5);
        buf = libc::malloc(var_len as usize + 1) as *mut c_char;
        var = buf;
        let mut str_ = buf;
        *str_ = *p;
        str_ = str_.offset(1);
        p = p.offset(1);
        while *p != 0 {
            if *p == b'_' as c_char {
                *str_ = b'-' as c_char;
                str_ = str_.offset(1);
                p = p.offset(1);
                if *p != 0 {
                    *str_ = *p;
                    str_ = str_.offset(1);
                    p = p.offset(1);
                }
            } else if *p >= b'A' as c_char && *p <= b'Z' as c_char {
                *str_ = *p - b'A' as c_char + b'a' as c_char;
                str_ = str_.offset(1);
                p = p.offset(1);
            } else {
                *str_ = *p;
                str_ = str_.offset(1);
                p = p.offset(1);
            }
        }
        *str_ = 0;
    } else if var_len == 12
        && libc::memcmp(
            var as *const c_void,
            b"CONTENT_TYPE\0".as_ptr() as *const c_void,
            12,
        ) == 0
    {
        var = b"Content-Type\0".as_ptr() as *const c_char;
    } else if var_len == 14
        && libc::memcmp(
            var as *const c_void,
            b"CONTENT_LENGTH\0".as_ptr() as *const c_void,
            14,
        ) == 0
    {
        var = b"Content-Length\0".as_ptr() as *const c_char;
    } else {
        return;
    }
    add_assoc_stringl_ex(
        return_value,
        var,
        var_len as usize,
        val,
        val_len as usize,
    );
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        libc::free(buf as *mut c_void);
    }
}
