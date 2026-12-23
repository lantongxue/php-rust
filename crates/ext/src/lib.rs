//! Round-20 extension modules of the php-c2rust translation.
//!
//! Split out of the main crate in round 20: the single lib crate
//! (376 TUs) no longer fits the 6 GiB build cell — a full `cargo
//! check` / test build OOM-kills rustc at ~90s (rustc RSS 4.6 GiB
//! and climbing at 55s). The main crate is back to its round-19
//! size (336 TUs, which builds); this crate holds the 40 round-20
//! modules and is small on its own. The split is one-directional:
//! this crate depends on nothing in the main crate (the translated
//! modules talk to the rest of the translation through extern "C"
//! declarations, resolved by the linker), and the main crate's
//! harness depends on this crate. Use the compiler-provided `VaList`
//! to handle C variadic arguments without mirroring a platform ABI.
//!
//! New extension modules land here, not in the main crate.

// Round 535: local long-double (x87 80-bit) type for ext/ffi.
pub use php_c2rust_ffi::f128; // pure-Rust line: crates/ffi
pub use php_c2rust_mysqli::ext_mysqli_mysqli; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_api; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_driver; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_exception; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_nonapi; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_prop; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_report; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_result_iterator; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqli::ext_mysqli_mysqli_warning; // pure-Rust line: crates/mysqli
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_alloc; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_auth; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_block_alloc; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_charset; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_commands; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_connection; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_debug; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_driver; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_ext_plugin; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_loaddata; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_plugin; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_protocol_frame_codec; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_ps; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_ps_codec; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_read_buffer; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_result; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_result_meta; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_reverse_api; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_statistics; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_vio; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_mysqlnd_wireprotocol; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_mysqlnd::ext_mysqlnd_php_mysqlnd; // pure-Rust line: crates/mysqlnd
pub use php_c2rust_pdo::ext_pdo_pdo; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_pdo_dbh; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_pdo_sql_parser; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_pdo_sqlstate; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_pdo_stmt; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_mysql_mysql_driver; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_mysql_mysql_sql_parser; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_mysql_mysql_statement; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_mysql_pdo_mysql; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_sqlite_pdo_sqlite; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_sqlite_sqlite_driver; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_sqlite_sqlite_sql_parser; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_sqlite_sqlite_statement; // pure-Rust line: crates/pdo
pub use php_c2rust_sqlite3::ext_sqlite3_sqlite3; // pure-Rust line: crates/sqlite3
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_html_entities; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_7bit; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_base64; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_cjk; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_htmlent; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_qprint; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_singlebyte; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_ucs2; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_ucs4; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_utf16; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_utf32; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_utf7; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_utf7imap; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_utf8; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_filters_mbfilter_uuencode; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfilter; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfilter_8bit; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfilter_pass; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfilter_wchar; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfl_convert; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfl_encoding; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfl_filter_output; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfl_language; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfl_memory_device; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_mbfl_mbfl_string; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_de; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_en; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_hy; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_ja; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_kr; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_neutral; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_ru; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_tr; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_ua; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_uni; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_libmbfl_nls_nls_zh; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_mb_gpc; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_mbstring; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_php_mbregex; // pure-Rust line: crates/mbstring
pub use php_c2rust_mbstring::ext_mbstring_php_unicode; // pure-Rust line: crates/mbstring
pub use php_c2rust_zlib::ext_zlib_zlib; // pure-Rust line: crates/zlib
pub use php_c2rust_zlib::ext_zlib_zlib_fopen_wrapper; // pure-Rust line: crates/zlib
#[cfg(unix)]
pub use php_c2rust_zlib::gzip_reader; // pure-Rust line: crates/zlib
pub use php_c2rust_zlib::ext_zlib_zlib_filter; // pure-Rust line: crates/zlib
pub use php_c2rust_session::ext_session_session; // pure-Rust line: crates/session
pub use php_c2rust_session::ext_session_mod_files; // pure-Rust line: crates/session
pub use php_c2rust_session::ext_session_mod_user; // pure-Rust line: crates/session
pub use php_c2rust_session::ext_session_mod_user_class; // pure-Rust line: crates/session
pub use php_c2rust_session::ext_session_mod_mm; // pure-Rust line: crates/session
pub use php_c2rust_sockets::ext_sockets_sockets; // pure-Rust line: crates/sockets
pub use php_c2rust_sockets::ext_sockets_multicast; // pure-Rust line: crates/sockets
pub use php_c2rust_sockets::ext_sockets_conversions; // pure-Rust line: crates/sockets
pub use php_c2rust_sockets::ext_sockets_sockaddr_conv; // pure-Rust line: crates/sockets
pub use php_c2rust_sockets::ext_sockets_sendrecvmsg; // pure-Rust line: crates/sockets
pub use php_c2rust_libxml::ext_libxml_libxml; // pure-Rust line: crates/libxml
pub use php_c2rust_libxml::ext_libxml_mime_sniff; // pure-Rust line: crates/libxml
pub use php_c2rust_libxml::ext_libxml_image_svg; // pure-Rust line: crates/libxml
pub use php_c2rust_xml::ext_xml_xml; // pure-Rust line: crates/xml
pub use php_c2rust_xml::ext_xml_compat; // pure-Rust line: crates/xml
pub use php_c2rust_simplexml::ext_simplexml_simplexml; // pure-Rust line: crates/simplexml
pub use php_c2rust_xmlreader::ext_xmlreader_php_xmlreader; // pure-Rust line: crates/xmlreader
pub use php_c2rust_xmlwriter::ext_xmlwriter_php_xmlwriter; // pure-Rust line: crates/xmlwriter
pub use php_c2rust_openssl::ext_openssl_openssl; // pure-Rust line: crates/openssl
pub use php_c2rust_openssl::ext_openssl_openssl_backend_common; // pure-Rust line: crates/openssl
pub use php_c2rust_openssl::ext_openssl_openssl_backend_v1; // pure-Rust line: crates/openssl
pub use php_c2rust_openssl::ext_openssl_openssl_backend_v3; // pure-Rust line: crates/openssl
pub use php_c2rust_openssl::ext_openssl_openssl_pwhash; // pure-Rust line: crates/openssl
pub use php_c2rust_openssl::ext_openssl_xp_ssl; // pure-Rust line: crates/openssl
pub use php_c2rust_curl::ext_curl_interface; // pure-Rust line: crates/curl
pub use php_c2rust_curl::ext_curl_multi; // pure-Rust line: crates/curl
pub use php_c2rust_curl::ext_curl_share; // pure-Rust line: crates/curl
pub use php_c2rust_curl::ext_curl_curl_file; // pure-Rust line: crates/curl
pub use php_c2rust_zip::ext_zip_php_zip; // pure-Rust line: crates/zip
pub use php_c2rust_zip::ext_zip_zip_stream; // pure-Rust line: crates/zip
pub use php_c2rust_dom::ext_dom_attr; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_cdatasection; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_characterdata; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_comment; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_css_selectors; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_document; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_documentfragment; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_documenttype; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_dom_iterators; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_domexception; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_domimplementation; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_element; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_entity; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_entityreference; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_html5_parser; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_html5_serializer; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_html_collection; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_html_document; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_infra; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_inner_outer_html_mixin; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_namednodemap; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_namespace_compat; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_node; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_nodelist; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_notation; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_obj_map; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_php_dom; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_private_data; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_processinginstruction; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_selectors_adapted; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_text; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_token_list; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_tree; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_xml_document; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_xml_serializer; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_xpath; // pure-Rust line: crates/dom
pub use php_c2rust_dom::ext_dom_xpath_callbacks; // pure-Rust line: crates/dom
pub use php_c2rust_lexbor_ext::ext_lexbor_php_lexbor; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_array_obj; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_array; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_avl; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_bst; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_conv; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_diyfp; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_dobject; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_dtoa; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_hash; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_mem; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_mraw; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_plog; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_print; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_serialize; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_shs; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_str; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_strtod; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_lexbor_ext::ext_lexbor_memory; // pure-Rust line: crates/lexbor-ext
pub use php_c2rust_gd::ext_gd_gd; // pure-Rust line: crates/gd
pub use php_c2rust_gd::ext_gd_gd_compat; // pure-Rust line: crates/gd
pub use php_c2rust_filter::ext_filter_filter; // pure-Rust line: crates/filter
pub use php_c2rust_filter::ext_filter_callback_filter; // pure-Rust line: crates/filter
pub use php_c2rust_filter::ext_filter_logical_filters; // pure-Rust line: crates/filter
pub use php_c2rust_filter::ext_filter_sanitizing_filters; // pure-Rust line: crates/filter
pub use php_c2rust_phar::ext_phar_dirstream; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_func_interceptors; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_phar; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_phar_object; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_phar_path_check; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_stream; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_tar; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_util; // pure-Rust line: crates/phar
pub use php_c2rust_phar::ext_phar_zip; // pure-Rust line: crates/phar
// Pure-Rust line: ext/iconv split into crates/iconv
// (php-c2rust-iconv); re-exported here so existing paths keep
// working.
pub use php_c2rust_iconv::ext_iconv_iconv;
pub use php_c2rust_tokenizer::ext_tokenizer_tokenizer; // pure-Rust line: crates/tokenizer
#[cfg(unix)]
pub use php_c2rust_pcntl::ext_pcntl_pcntl; // pure-Rust line: crates/pcntl
#[cfg(unix)]
pub use php_c2rust_pcntl::ext_pcntl_php_signal; // pure-Rust line: crates/pcntl
#[cfg(unix)]
pub use php_c2rust_posix::ext_posix_posix; // pure-Rust line: crates/posix
// Round 527: sodium (2 TUs) + calendar (8 TUs) + exif (1 TU).
pub use php_c2rust_sodium::ext_sodium_libsodium; // pure-Rust line: crates/sodium
pub use php_c2rust_sodium::ext_sodium_sodium_pwhash; // pure-Rust line: crates/sodium
// Pure-Rust line: ext/calendar split into crates/calendar
// (php-c2rust-calendar); re-exported here so existing paths keep
// working.
pub use php_c2rust_calendar::{
    ext_calendar_cal_unix, ext_calendar_calendar, ext_calendar_dow, ext_calendar_easter,
    ext_calendar_french, ext_calendar_gregor, ext_calendar_jewish,
};
pub use php_c2rust_exif::ext_exif_exif; // pure-Rust line: crates/exif
// Round 528: pdo_pgsql (3 C TUs + re2c-generated sql parser) +
// ldap (1 TU) + pgsql (1 TU).
pub use php_c2rust_pdo::ext_pdo_pgsql_pdo_pgsql; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_pgsql_pgsql_driver; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_pgsql_pgsql_statement; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_pgsql_pgsql_sql_parser; // pure-Rust line: crates/pdo
pub use php_c2rust_ldap::ext_ldap_ldap; // pure-Rust line: crates/ldap
pub use php_c2rust_pgsql::ext_pgsql_pgsql; // pure-Rust line: crates/pgsql
// Round 529: bcmath (bcmath.c + 23 libbcmath TUs).
pub use php_c2rust_bcmath::ext_bcmath_bcmath; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_add; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_compare; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_convert; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_div; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_divmod; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_doaddsub; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_floor_or_ceil; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_long2num; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_init; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_int2num; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_nearzero; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_neg; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_num2long; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_num2str; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_raise; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_raisemod; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_recmul; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_rmzero; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_round; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_sqrt; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_str2num; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_sub; // pure-Rust line: crates/bcmath
pub use php_c2rust_bcmath::ext_bcmath_libbcmath_src_zero; // pure-Rust line: crates/bcmath
pub use php_c2rust_tokenizer::ext_tokenizer_tokenizer_data; // pure-Rust line: crates/tokenizer
pub use php_c2rust_gmp::ext_gmp_gmp; // pure-Rust line: crates/gmp
pub use php_c2rust_fileinfo::ext_fileinfo_fileinfo; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_php_libmagic; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_apprentice; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_apptype; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_ascmagic; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_buffer; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_cdf_time; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_cdf; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_compress; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_der; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_encoding; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_fsmagic; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_funcs; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_is_csv; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_is_json; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_is_simh; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_is_tar; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_magic; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_print; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_readcdf; // pure-Rust line: crates/fileinfo
pub use php_c2rust_fileinfo::ext_fileinfo_libmagic_softmagic; // pure-Rust line: crates/fileinfo
// Round 531: ext/soap (7 C TUs, oracle rebuilt --enable-soap).
pub use php_c2rust_soap::ext_soap_soap; // pure-Rust line: crates/soap
pub use php_c2rust_soap::ext_soap_php_encoding; // pure-Rust line: crates/soap
pub use php_c2rust_soap::ext_soap_php_http; // pure-Rust line: crates/soap
pub use php_c2rust_soap::ext_soap_php_packet_soap; // pure-Rust line: crates/soap
pub use php_c2rust_soap::ext_soap_php_schema; // pure-Rust line: crates/soap
pub use php_c2rust_soap::ext_soap_php_sdl; // pure-Rust line: crates/soap
pub use php_c2rust_soap::ext_soap_php_xml; // pure-Rust line: crates/soap
// Round 532: ext/xsl (2 C TUs, oracle rebuilt --with-xsl).
pub use php_c2rust_xsl::ext_xsl_php_xsl; // pure-Rust line: crates/xsl
pub use php_c2rust_xsl::ext_xsl_xsltprocessor; // pure-Rust line: crates/xsl
// Round 533: ext/ftp (2 C TUs, oracle rebuilt --enable-ftp,
// FTPS via the already-landed openssl).
pub use php_c2rust_ftp::ext_ftp_ftp; // pure-Rust line: crates/ftp
pub use php_c2rust_ftp::ext_ftp_php_ftp; // pure-Rust line: crates/ftp
// Round 534: ext/dba (14 C TUs + 5 bundled-lib TUs;
// oracle rebuilt --enable-dba with gdbm/dbm/ndbm/db4/db1/
// tcadb/lmdb + bundled cdb/inifile/flatfile; qdbm and
// db2/db3 excluded both sides, config.m4 conflicts).
pub use php_c2rust_dba::ext_dba_dba; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_cdb; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_db1; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_db2; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_db3; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_db4; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_dbm; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_flatfile; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_gdbm; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_inifile; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_lmdb; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_ndbm; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_qdbm; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_dba_tcadb; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_libcdb_cdb; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_libcdb_cdb_make; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_libcdb_uint32; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_libflatfile_flatfile; // pure-Rust line: crates/dba
pub use php_c2rust_dba::ext_dba_libinifile_inifile; // pure-Rust line: crates/dba
// Round 535: ext/ffi (2 C TUs; oracle rebuilt --with-ffi,
// system libffi 3.4.6, ffi.h in the multiarch include dir).
pub use php_c2rust_ffi::ext_ffi_ffi; // pure-Rust line: crates/ffi
pub use php_c2rust_ffi::ext_ffi_ffi_parser; // pure-Rust line: crates/ffi
// Round 536: ext/odbc (2 C TUs + main/php_odbc_utils.c;
// oracle rebuilt --with-unixODBC=<tmp/r536/root/usr>,
// unixODBC 2.3.12 .debs in tmp/r536/debs).
pub use php_c2rust_odbc::ext_odbc_php_odbc; // pure-Rust line: crates/odbc
pub use php_c2rust_odbc::ext_odbc_odbc_utils; // pure-Rust line: crates/odbc
pub use php_c2rust_odbc::main_php_odbc_utils; // pure-Rust line: crates/odbc
// Round 537: ext/tidy (1 C TU; oracle rebuilt
// --with-tidy=<tmp/r537/root/usr>, libtidy 5.6.0 .debs
// libtidy-dev + libtidy5deb1 in tmp/r537/debs).
// Pure-Rust line: ext/tidy split into crates/tidy
// (php-c2rust-tidy); re-exported here so existing paths keep
// working.
pub use php_c2rust_tidy::ext_tidy_tidy;
// Round 538: ext/pdo_firebird (3 C TUs c2rust-translated +
// pdo_firebird_utils.cpp hand-translated, FB_API_VER 30 so the
// tz wrappers are compiled out both sides; oracle rebuilt
// --with-pdo-firebird=<tmp/r538/root/usr>, Firebird 3.0.11
// .debs firebird-dev + libfbclient2 + libtommath1 in
// tmp/r538/debs).
pub use php_c2rust_pdo::ext_pdo_firebird_pdo_firebird; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_firebird_firebird_driver; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_firebird_firebird_statement; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_firebird_pdo_firebird_utils; // pure-Rust line: crates/pdo
// Round 539: ext/snmp (1 C TU; oracle rebuilt --with-snmp via
// pkg-config netsnmp, net-snmp 5.9.4 .debs libsnmp-dev +
// libsnmp40t64 + libnetsnmptrapd40t64 + snmpd + libsnmp-base +
// snmp-mibs-downloader + smistrip/libsmi2t64 in tmp/r539/debs,
// extracted to tmp/r539/root).
pub use php_c2rust_snmp::ext_snmp_snmp; // pure-Rust line: crates/snmp
// Round 540: ext/enchant (1 C TU; oracle rebuilt --with-enchant
// via pkg-config enchant-2, libenchant 2.3.3 .debs
// libenchant-2-dev + libenchant-2-2 + hunspell-en-us +
// libhunspell-1.7-0 + libaspell15 in tmp/r540/debs, extracted
// to tmp/r540/root; provider/ordering/hunspell-dict dirs
// symlinked into /usr so both sides load the same providers).
// Pure-Rust line: ext/enchant split into crates/enchant
// (php-c2rust-enchant); re-exported here so existing paths keep
// working.
pub use php_c2rust_enchant::ext_enchant_enchant;
// Round 541: ext/pdo_dblib (3 C TUs c2rust-translated,
// PDO_DBLIB_FLAVOUR="freetds"; oracle rebuilt
// --with-pdo-dblib=<tmp/r541/root/usr>, FreeTDS 1.3.17 .debs
// freetds-dev + libsybdb5 + libct4 + freetds-common in
// tmp/r541/debs, extracted to tmp/r541/root).
pub use php_c2rust_pdo::ext_pdo_dblib_pdo_dblib; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_dblib_dblib_driver; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_dblib_dblib_stmt; // pure-Rust line: crates/pdo
// Round 542: ext/readline (2 C TUs c2rust-translated; oracle
// rebuilt --with-readline=<tmp/r542/root/usr>, GNU readline
// 8.2 .debs libreadline-dev + libreadline8t64 + libncurses-dev
// + libtinfo6 in tmp/r542/debs, extracted to tmp/r542/root;
// NOT libedit, both sides).
pub use php_c2rust_readline::ext_readline_readline; // pure-Rust line: crates/readline
pub use php_c2rust_readline::ext_readline_readline_cli; // pure-Rust line: crates/readline
// Round 543: ext/bz2 (2 C TUs c2rust-translated; oracle
// rebuilt --with-bz2, system libbz2 1.0.8 dev present
// /usr/include/bzlib.h + libbz2.so).
pub use php_c2rust_bz2::ext_bz2_bz2; // pure-Rust line: crates/bz2
pub use php_c2rust_bz2::ext_bz2_bz2_filter; // pure-Rust line: crates/bz2
// Round 544: ext/pdo_odbc (3 C TUs c2rust-translated,
// PDO_ODBC_TYPE="unixODBC"; oracle rebuilt
// --with-pdo-odbc=unixODBC via local tmp/r544/pkgconfig/odbc.pc
// pointing at the R536 unixODBC 2.3.12 root, sqliteodbc
// driver live both sides).
pub use php_c2rust_pdo::ext_pdo_odbc_pdo_odbc; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_odbc_odbc_driver; // pure-Rust line: crates/pdo
pub use php_c2rust_pdo::ext_pdo_odbc_odbc_stmt; // pure-Rust line: crates/pdo
// Round 545: ext/gettext (1 C TU c2rust-translated;
// oracle rebuilt --with-gettext, glibc libintl present
// (/usr/include/libintl.h, symbols in libc, no -lintl
// either side)).
// Pure-Rust line: ext/gettext split into crates/gettext
// (php-c2rust-gettext); re-exported here so existing paths keep
// working.
pub use php_c2rust_gettext::ext_gettext_gettext;
// Round 546: ext/sysvshm + ext/sysvmsg + ext/shmop +
// ext/sysvsem (4 C TUs c2rust-translated; oracle rebuilt
// --enable-sysvshm --enable-sysvmsg --enable-shmop
// --enable-sysvsem; SysV IPC syscalls in libc, no extra
// link either side).
// Pure-Rust line: sysv family split into crates/sysvshm,
// crates/sysvmsg, crates/shmop, crates/sysvsem; re-exported here
// so existing paths keep working.
pub use php_c2rust_shmop::ext_shmop_shmop;
pub use php_c2rust_sysvmsg::ext_sysvmsg_sysvmsg;
pub use php_c2rust_sysvsem::ext_sysvsem_sysvsem;
pub use php_c2rust_sysvshm::ext_sysvshm_sysvshm;
