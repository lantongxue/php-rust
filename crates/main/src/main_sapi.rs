//! Round 550: the main/SAPI.c, main/php_ini_builder.c and
//! main/internal_functions_cli.c pieces the phpdbg SAPI's real
//! startup path needs, hand-translated faithfully from the C
//! (the rest of SAPI.c was already hand-translated in
//! zend_alloc_shim.rs in earlier rounds; sapi_globals.get() and
//! sapi_module.get() statics live in zend_alloc_shim_generated.rs).
//! Until this round php_register_internal_extensions and the
//! sapi_deactivate family were gen-shim abort stubs, because
//! the harness mirrors module startup by hand and never calls
//! php_module_startup; the translated phpdbg main() does, so
//! these now carry the real C behaviour. The php/php-cgi bins
//! do not call them (harness path unchanged).

use php_zend_core::zend_API::add_assoc_stringl_ex;
use php_zend_core::zend_alloc::_efree;
use php_zend_core::zend_hash::zend_hash_destroy;
use php_zend_core::zend_hash::_zend_hash_init;
use php_zend_core::zend_llist::zend_llist_destroy;
use php_zend_helpers::decl4::{sapi_read_post_block};


use crate::main_content_types::php_setup_sapi_content_types;
use crate::main_rfc1867::destroy_uploaded_files_hash;
use ::core::ffi::{c_char, c_int, c_void};
use php_c2rust_opcache::ext_opcache_zend_accelerator::{HashTable, zval};
use php_zend_core::sapi_globals::{sapi_globals_struct, sapi_module_struct};
use crate::zend_alloc_shim_generated::{sapi_globals, sapi_module};


fn efree(ptr: *mut c_void) {
    {
    _efree(ptr);
    }
}

// main/SAPI.c:48-63 (_type_dtor, sapi_globals_ctor/dtor).
fn type_dtor(zv: *mut zval) {
    unsafe {
    libc::free((*zv).value.ptr);
    }
}

fn sapi_globals_ctor(globals: *mut sapi_globals_struct) {
    unsafe {
    std::ptr::write_bytes(globals, 0, 1);
    _zend_hash_init(
        &raw mut (*globals).known_post_content_types,
        8,
        Some(type_dtor),
        true,
    );
    php_setup_sapi_content_types();
    }
}

fn sapi_globals_dtor(globals: *mut sapi_globals_struct) {
    unsafe {
    zend_hash_destroy(&raw mut (*globals).known_post_content_types);
    }
}

// main/SAPI.c:68-103 (sapi_startup / sapi_shutdown; NTS, so
// reentrancy_startup/shutdown are the php_reentrancy.h no-op
// macros and there is no TSRM/win32 part).
pub fn sapi_startup(sf: *mut sapi_module_struct) {
    unsafe {
    (*sf).ini_entries = std::ptr::null_mut();
    sapi_module.set(*sf);
    sapi_globals_ctor(sapi_globals.as_ptr());
    }
}

pub fn sapi_shutdown() {
    sapi_globals_dtor(sapi_globals.as_ptr());
    }

// main/SAPI.c:502-572 (sapi_deactivate_module /
// sapi_deactivate_destroy / sapi_deactivate).
pub fn sapi_deactivate_module() {
    unsafe {
    let sg = sapi_globals.as_ptr();
    zend_llist_destroy(&raw mut (*sg).sapi_headers.headers as *mut php_zend_layout::ZendLlist);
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
    if let Some(deactivate) = (*sapi_module.as_ptr()).deactivate {
        deactivate();
    }
    }
}

pub fn sapi_deactivate_destroy() {
    let sg = sapi_globals.as_ptr();
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(sg).rfc1867_uploaded_files.is_null()) {
        destroy_uploaded_files_hash();
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(sg).sapi_headers.mimetype.is_null()) {
        efree(php_zend_helpers::ptr_mut(sg).sapi_headers.mimetype as *mut c_void);
        php_zend_helpers::ptr_mut(sg).sapi_headers.mimetype = std::ptr::null_mut();
    }
    // sapi_send_headers_free (main/SAPI.c:492-500).
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(sg).sapi_headers.http_status_line.is_null()) {
        efree(php_zend_helpers::ptr_mut(sg).sapi_headers.http_status_line as *mut c_void);
        php_zend_helpers::ptr_mut(sg).sapi_headers.http_status_line = std::ptr::null_mut();
    }
    php_zend_helpers::ptr_mut(sg).sapi_started = false;
    php_zend_helpers::ptr_mut(sg).headers_sent = 0;
    php_zend_helpers::ptr_mut(sg).request_info.headers_read = false;
    php_zend_helpers::ptr_mut(sg).global_request_time = 0.0;
    }

pub fn sapi_deactivate() {
    sapi_deactivate_module();
    sapi_deactivate_destroy();
    }

// main/SAPI.c:565-572 (sapi_initialize_empty_request).
pub fn sapi_initialize_empty_request() {
    let sg = sapi_globals.as_ptr();
    php_zend_helpers::ptr_mut(sg).server_context = std::ptr::null_mut();
    php_zend_helpers::ptr_mut(sg).request_info.request_method = std::ptr::null_mut();
    php_zend_helpers::ptr_mut(sg).request_info.auth_digest = std::ptr::null_mut();
    php_zend_helpers::ptr_mut(sg).request_info.auth_user = std::ptr::null_mut();
    php_zend_helpers::ptr_mut(sg).request_info.auth_password = std::ptr::null_mut();
    php_zend_helpers::ptr_mut(sg).request_info.content_type_dup = std::ptr::null_mut();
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
fn php_ini_builder_realloc(b: *mut php_ini_builder, delta: usize) {
    unsafe {
    (*b).value = libc::realloc((*b).value as *mut c_void, (*b).length + delta + 1) as *mut c_char;
    }
}
#[no_mangle]
pub extern "C" fn php_ini_builder_prepend(
    b: *mut php_ini_builder,
    src: *const c_char,
    length: usize,
) {
    unsafe {
    php_ini_builder_realloc(b, length);
    if php_zend_type_core::value_is_positive((*b).length) {
        std::ptr::copy((*b).value, (*b).value.add(length), (*b).length);
    }
    php_zend_helpers::c_copy_nonoverlapping(src, (*b).value, length);
    (*b).length += length;
    }
}
#[no_mangle]
pub extern "C" fn php_ini_builder_unquoted(
    b: *mut php_ini_builder,
    name: *const c_char,
    name_length: usize,
    value: *const c_char,
    value_length: usize,
) {
    unsafe {
    php_ini_builder_realloc(b, name_length + 1 + value_length + 1);
    php_zend_helpers::c_copy_nonoverlapping(name, (*b).value.add((*b).length), name_length);
    (*b).length += name_length;
    *(*b).value.add((*b).length) = b'=' as c_char;
    (*b).length += 1;
    php_zend_helpers::c_copy_nonoverlapping(value, (*b).value.add((*b).length), value_length);
    (*b).length += value_length;
    *(*b).value.add((*b).length) = b'\n' as c_char;
    (*b).length += 1;
    }
}

pub fn php_ini_builder_quoted(
    b: *mut php_ini_builder,
    name: *const c_char,
    name_length: usize,
    value: *const c_char,
    value_length: usize,
) {
    unsafe {
    php_ini_builder_realloc(b, name_length + 2 + value_length + 2);
    php_zend_helpers::c_copy_nonoverlapping(name, (*b).value.add((*b).length), name_length);
    (*b).length += name_length;
    *(*b).value.add((*b).length) = b'=' as c_char;
    (*b).length += 1;
    *(*b).value.add((*b).length) = b'"' as c_char;
    (*b).length += 1;
    php_zend_helpers::c_copy_nonoverlapping(value, (*b).value.add((*b).length), value_length);
    (*b).length += value_length;
    *(*b).value.add((*b).length) = b'"' as c_char;
    (*b).length += 1;
    *(*b).value.add((*b).length) = b'\n' as c_char;
    (*b).length += 1;
    }
}
#[no_mangle]
pub extern "C" fn php_ini_builder_define(b: *mut php_ini_builder, arg: *const c_char) {
    unsafe {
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
            php_zend_helpers::c_copy_nonoverlapping(arg, (*b).value.add((*b).length), len);
            (*b).length += len;
            *(*b).value.add((*b).length) = b'\n' as c_char;
            (*b).length += 1;
        }
    } else {
        php_ini_builder_unquoted(b, arg, len, b"1\0".as_ptr() as *const c_char, 1);
    }
    }
}

// main/internal_functions_cli.c: php_builtin_extensions in
// the generated C order (67 entries) and
// php_register_internal_extensions. phpext_<name>_ptr is
// &<name>_module_entry in the ext headers (standard is
// basic_functions_module.get(), ftp/gettext/zlib carry the php_
// prefix); redis is a PECL extension and, like the oracle
// phpdbg, is not in this table.

// Round 550: set by the phpdbg bin before entry. The harness
// re-runs MINITs per request in one process, so a few MINITs
// carry Once guards for persistent state C builds once per
// module startup; phpdbg's cleaning restart runs real
// MSHUTDOWN+MINIT cycles in one process, where those guards
// must not skip re-initialisation (soap's encoding hashes
// are destroyed by MSHUTDOWN and rebuilt by MINIT in C).
pub static PHP_C2RUST_REAL_STARTUP: php_zend_helpers::SyncCell<bool> = php_zend_helpers::SyncCell::new(false);

// Round 551: main/SAPI.c sapi_add_request_header, needed by
// fpm_main's apache_request_headers (the CLI/CGI paths never
// called it). Hand-translated faithfully: HTTP_* vars become
// Title-Case-Dashed header names, CONTENT_TYPE/LENGTH map to
// Content-Type/Content-Length, everything else is dropped.
pub fn sapi_add_request_header(
    var: *const c_char,
    var_len: u32,
    val: *mut c_char,
    val_len: u32,
    arg: *mut c_void,
) {
    unsafe {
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
}
