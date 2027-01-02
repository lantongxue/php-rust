//! main/internal_functions_cli.c php_builtin_extensions table and
//! php_register_internal_extensions, moved from crates/main in pure-Rust
//! round 200: sapi sits above every extension crate, so the table can
//! reference module_entry statics directly instead of through extern
//! declarations (which forced no_mangle exports on the definitions).
use ::core::ffi::{c_int, c_void};
use php_zend_helpers::core_api3::php_register_extensions;

use php_c2rust_date::ext_date::date_module_entry;
use php_c2rust_libxml::ext_libxml_libxml::libxml_module_entry;
use php_c2rust_openssl::ext_openssl_openssl::openssl_module_entry;
use php_c2rust_pcre::ext_pcre::pcre_module_entry;
use php_c2rust_sqlite3::ext_sqlite3_sqlite3::sqlite3_module_entry;
use php_c2rust_zlib::ext_zlib_zlib::php_zlib_module_entry;
use php_c2rust_bcmath::ext_bcmath_bcmath::bcmath_module_entry;
use php_c2rust_bz2::ext_bz2_bz2::bz2_module_entry;
use php_c2rust_calendar::ext_calendar_calendar::calendar_module_entry;
use php_c2rust_ctype::ext_ctype::ctype_module_entry;
use php_c2rust_curl::ext_curl_interface::curl_module_entry;
use php_c2rust_dba::ext_dba_dba::dba_module_entry;
use php_c2rust_lexbor_ext::ext_lexbor_php_lexbor::lexbor_module_entry;
use php_c2rust_dom::ext_dom_php_dom::dom_module_entry;
use php_c2rust_enchant::ext_enchant_enchant::enchant_module_entry;
use php_c2rust_mbstring::ext_mbstring_mbstring::mbstring_module_entry;
use php_c2rust_exif::ext_exif_exif::exif_module_entry;
use php_c2rust_ffi::ext_ffi_ffi::ffi_module_entry;
use php_c2rust_fileinfo::ext_fileinfo_fileinfo::fileinfo_module_entry;
use php_c2rust_filter::ext_filter_filter::filter_module_entry;
use php_c2rust_ftp::ext_ftp_php_ftp::php_ftp_module_entry;
use php_c2rust_gd::ext_gd_gd::gd_module_entry;
use php_c2rust_gettext::ext_gettext_gettext::php_gettext_module_entry;
use php_c2rust_gmp::ext_gmp_gmp::gmp_module_entry;
use php_c2rust_hash::ext_hash_hash::hash_module_entry;
use php_c2rust_iconv::ext_iconv_iconv::iconv_module_entry;
use php_c2rust_intl::ext_intl_php_intl::intl_module_entry;
use php_c2rust_json::ext_json::json_module_entry;
use php_c2rust_ldap::ext_ldap_ldap::ldap_module_entry;
use php_c2rust_standard::ext_standard_basic_functions::basic_functions_module;
use php_c2rust_spl::ext_spl_php_spl::spl_module_entry;
use php_c2rust_mysqlnd::ext_mysqlnd_php_mysqlnd::mysqlnd_module_entry;
use php_c2rust_mysqli::ext_mysqli_mysqli::mysqli_module_entry;
use php_c2rust_odbc::ext_odbc_php_odbc::odbc_module_entry;
use php_c2rust_opcache::ext_opcache_zend_accelerator_module::opcache_module_entry;
use php_c2rust_pcntl::ext_pcntl_pcntl::pcntl_module_entry;
use php_c2rust_pdo::ext_pdo_pdo::pdo_module_entry;
use php_c2rust_pdo::ext_pdo_dblib_pdo_dblib::pdo_dblib_module_entry;
use php_c2rust_pdo::ext_pdo_firebird_pdo_firebird::pdo_firebird_module_entry;
use php_c2rust_pdo::ext_pdo_mysql_pdo_mysql::pdo_mysql_module_entry;
use php_c2rust_pdo::ext_pdo_odbc_pdo_odbc::pdo_odbc_module_entry;
use php_c2rust_pdo::ext_pdo_pgsql_pdo_pgsql::pdo_pgsql_module_entry;
use php_c2rust_pdo::ext_pdo_sqlite_pdo_sqlite::pdo_sqlite_module_entry;
use php_c2rust_pgsql::ext_pgsql_pgsql::pgsql_module_entry;
use php_c2rust_phar::ext_phar_phar::phar_module_entry;
use php_c2rust_posix::ext_posix_posix::posix_module_entry;
use php_c2rust_random::ext_random_random::random_module_entry;
use php_c2rust_readline::ext_readline_readline::readline_module_entry;
use php_c2rust_reflection::ext_reflection::reflection_module_entry;
use php_c2rust_session::ext_session_session::session_module_entry;
use php_c2rust_shmop::ext_shmop_shmop::shmop_module_entry;
use php_c2rust_simplexml::ext_simplexml_simplexml::simplexml_module_entry;
use php_c2rust_snmp::ext_snmp_snmp::snmp_module_entry;
use php_c2rust_soap::ext_soap_soap::soap_module_entry;
use php_c2rust_sockets::ext_sockets_sockets::sockets_module_entry;
use php_c2rust_sodium::ext_sodium_libsodium::sodium_module_entry;
use php_c2rust_sysvmsg::ext_sysvmsg_sysvmsg::sysvmsg_module_entry;
use php_c2rust_sysvsem::ext_sysvsem_sysvsem::sysvsem_module_entry;
use php_c2rust_sysvshm::ext_sysvshm_sysvshm::sysvshm_module_entry;
use php_c2rust_tidy::ext_tidy_tidy::tidy_module_entry;
use php_c2rust_tokenizer::ext_tokenizer_tokenizer::tokenizer_module_entry;
use php_c2rust_uri::ext_uri_php_uri::uri_module_entry;
use php_c2rust_xml::ext_xml_xml::xml_module_entry;
use php_c2rust_xmlreader::ext_xmlreader_php_xmlreader::xmlreader_module_entry;
use php_c2rust_xmlwriter::ext_xmlwriter_php_xmlwriter::xmlwriter_module_entry;
use php_c2rust_xsl::ext_xsl_php_xsl::xsl_module_entry;
use php_c2rust_zip::ext_zip_php_zip::zip_module_entry;

pub fn php_register_internal_extensions() -> c_int {
    php_c2rust_standard::ext_standard_dl::register_dl_test_provider(dl_test::get_module);
    unsafe {
    static mut BUILTIN: [*mut c_void; 67] = [
        date_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_date_ptr
        libxml_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_libxml_ptr
        openssl_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_openssl_ptr
        pcre_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pcre_ptr
        sqlite3_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_sqlite3_ptr
        php_zlib_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_zlib_ptr
        bcmath_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_bcmath_ptr
        bz2_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_bz2_ptr
        calendar_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_calendar_ptr
        ctype_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_ctype_ptr
        curl_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_curl_ptr
        dba_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_dba_ptr
        lexbor_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_lexbor_ptr
        dom_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_dom_ptr
        enchant_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_enchant_ptr
        mbstring_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_mbstring_ptr
        exif_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_exif_ptr
        ffi_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_ffi_ptr
        fileinfo_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_fileinfo_ptr
        filter_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_filter_ptr
        php_ftp_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_ftp_ptr
        gd_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_gd_ptr
        php_gettext_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_gettext_ptr
        gmp_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_gmp_ptr
        hash_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_hash_ptr
        iconv_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_iconv_ptr
        intl_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_intl_ptr
        json_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_json_ptr
        ldap_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_ldap_ptr
        basic_functions_module.as_ptr() as *mut ::core::ffi::c_void, // phpext_standard_ptr
        spl_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_spl_ptr
        mysqlnd_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_mysqlnd_ptr
        mysqli_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_mysqli_ptr
        odbc_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_odbc_ptr
        opcache_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_opcache_ptr
        pcntl_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pcntl_ptr
        pdo_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pdo_ptr
        pdo_dblib_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pdo_dblib_ptr
        pdo_firebird_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pdo_firebird_ptr
        pdo_mysql_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pdo_mysql_ptr
        pdo_odbc_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pdo_odbc_ptr
        pdo_pgsql_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pdo_pgsql_ptr
        pdo_sqlite_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pdo_sqlite_ptr
        pgsql_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_pgsql_ptr
        phar_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_phar_ptr
        posix_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_posix_ptr
        random_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_random_ptr
        readline_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_readline_ptr
        reflection_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_reflection_ptr
        session_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_session_ptr
        shmop_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_shmop_ptr
        simplexml_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_simplexml_ptr
        snmp_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_snmp_ptr
        soap_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_soap_ptr
        sockets_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_sockets_ptr
        sodium_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_sodium_ptr
        sysvmsg_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_sysvmsg_ptr
        sysvsem_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_sysvsem_ptr
        sysvshm_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_sysvshm_ptr
        tidy_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_tidy_ptr
        tokenizer_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_tokenizer_ptr
        uri_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_uri_ptr
        xml_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_xml_ptr
        xmlreader_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_xmlreader_ptr
        xmlwriter_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_xmlwriter_ptr
        xsl_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_xsl_ptr
        zip_module_entry.as_ptr() as *mut ::core::ffi::c_void, // phpext_zip_ptr
    ];
    php_register_extensions((&raw mut BUILTIN) as *mut *mut c_void, 67)
    }
}
