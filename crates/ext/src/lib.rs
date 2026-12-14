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
//! harness depends on this crate. The only former cross-crate
//! reference, `crate::zend_API::VaListImpl`, is replaced by the
//! local `valist` module below (a verbatim copy).
//!
//! New extension modules land here, not in the main crate.

pub mod valist;
pub mod ext_mysqli_mysqli;
pub mod ext_mysqli_mysqli_api;
pub mod ext_mysqli_mysqli_driver;
pub mod ext_mysqli_mysqli_exception;
pub mod ext_mysqli_mysqli_nonapi;
pub mod ext_mysqli_mysqli_prop;
pub mod ext_mysqli_mysqli_report;
pub mod ext_mysqli_mysqli_result_iterator;
pub mod ext_mysqli_mysqli_warning;
pub mod ext_mysqlnd_mysqlnd_alloc;
pub mod ext_mysqlnd_mysqlnd_auth;
pub mod ext_mysqlnd_mysqlnd_block_alloc;
pub mod ext_mysqlnd_mysqlnd_charset;
pub mod ext_mysqlnd_mysqlnd_commands;
pub mod ext_mysqlnd_mysqlnd_connection;
pub mod ext_mysqlnd_mysqlnd_debug;
pub mod ext_mysqlnd_mysqlnd_driver;
pub mod ext_mysqlnd_mysqlnd_ext_plugin;
pub mod ext_mysqlnd_mysqlnd_loaddata;
pub mod ext_mysqlnd_mysqlnd_plugin;
pub mod ext_mysqlnd_mysqlnd_protocol_frame_codec;
pub mod ext_mysqlnd_mysqlnd_ps;
pub mod ext_mysqlnd_mysqlnd_ps_codec;
pub mod ext_mysqlnd_mysqlnd_read_buffer;
pub mod ext_mysqlnd_mysqlnd_result;
pub mod ext_mysqlnd_mysqlnd_result_meta;
pub mod ext_mysqlnd_mysqlnd_reverse_api;
pub mod ext_mysqlnd_mysqlnd_statistics;
pub mod ext_mysqlnd_mysqlnd_vio;
pub mod ext_mysqlnd_mysqlnd_wireprotocol;
pub mod ext_mysqlnd_php_mysqlnd;
pub mod ext_pdo_pdo;
pub mod ext_pdo_pdo_dbh;
pub mod ext_pdo_pdo_sql_parser;
pub mod ext_pdo_pdo_sqlstate;
pub mod ext_pdo_pdo_stmt;
pub mod ext_pdo_mysql_mysql_driver;
pub mod ext_pdo_mysql_mysql_sql_parser;
pub mod ext_pdo_mysql_mysql_statement;
pub mod ext_pdo_mysql_pdo_mysql;
pub mod ext_pdo_sqlite_pdo_sqlite;
pub mod ext_pdo_sqlite_sqlite_driver;
pub mod ext_pdo_sqlite_sqlite_sql_parser;
pub mod ext_pdo_sqlite_sqlite_statement;
pub mod ext_sqlite3_sqlite3;
pub mod ext_mbstring_libmbfl_filters_html_entities;
pub mod ext_mbstring_libmbfl_filters_mbfilter_7bit;
pub mod ext_mbstring_libmbfl_filters_mbfilter_base64;
pub mod ext_mbstring_libmbfl_filters_mbfilter_cjk;
pub mod ext_mbstring_libmbfl_filters_mbfilter_htmlent;
pub mod ext_mbstring_libmbfl_filters_mbfilter_qprint;
pub mod ext_mbstring_libmbfl_filters_mbfilter_singlebyte;
pub mod ext_mbstring_libmbfl_filters_mbfilter_ucs2;
pub mod ext_mbstring_libmbfl_filters_mbfilter_ucs4;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf16;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf32;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf7;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf7imap;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf8;
pub mod ext_mbstring_libmbfl_filters_mbfilter_uuencode;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter_8bit;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter_pass;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter_wchar;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_convert;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_encoding;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_filter_output;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_language;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_memory_device;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_string;
pub mod ext_mbstring_libmbfl_nls_nls_de;
pub mod ext_mbstring_libmbfl_nls_nls_en;
pub mod ext_mbstring_libmbfl_nls_nls_hy;
pub mod ext_mbstring_libmbfl_nls_nls_ja;
pub mod ext_mbstring_libmbfl_nls_nls_kr;
pub mod ext_mbstring_libmbfl_nls_nls_neutral;
pub mod ext_mbstring_libmbfl_nls_nls_ru;
pub mod ext_mbstring_libmbfl_nls_nls_tr;
pub mod ext_mbstring_libmbfl_nls_nls_ua;
pub mod ext_mbstring_libmbfl_nls_nls_uni;
pub mod ext_mbstring_libmbfl_nls_nls_zh;
pub mod ext_mbstring_mb_gpc;
pub mod ext_mbstring_mbstring;
pub mod ext_mbstring_php_mbregex;
pub mod ext_mbstring_php_unicode;
pub mod ext_zlib_zlib;
pub mod ext_zlib_zlib_fopen_wrapper;
pub mod ext_zlib_zlib_filter;
pub mod ext_session_session;
pub mod ext_session_mod_files;
pub mod ext_session_mod_user;
pub mod ext_session_mod_user_class;
pub mod ext_session_mod_mm;
pub mod ext_sockets_sockets;
pub mod ext_sockets_multicast;
pub mod ext_sockets_conversions;
pub mod ext_sockets_sockaddr_conv;
pub mod ext_sockets_sendrecvmsg;
pub mod ext_libxml_libxml;
pub mod ext_libxml_mime_sniff;
pub mod ext_libxml_image_svg;
pub mod ext_xml_xml;
pub mod ext_xml_compat;
pub mod ext_simplexml_simplexml;
pub mod ext_xmlreader_php_xmlreader;
pub mod ext_xmlwriter_php_xmlwriter;
pub mod ext_openssl_openssl;
pub mod ext_openssl_openssl_backend_common;
pub mod ext_openssl_openssl_backend_v1;
pub mod ext_openssl_openssl_backend_v3;
pub mod ext_openssl_openssl_pwhash;
pub mod ext_openssl_xp_ssl;
pub mod ext_curl_interface;
pub mod ext_curl_multi;
pub mod ext_curl_share;
pub mod ext_curl_curl_file;
pub mod ext_zip_php_zip;
pub mod ext_zip_zip_stream;
pub mod ext_dom_attr;
pub mod ext_dom_cdatasection;
pub mod ext_dom_characterdata;
pub mod ext_dom_comment;
pub mod ext_dom_css_selectors;
pub mod ext_dom_document;
pub mod ext_dom_documentfragment;
pub mod ext_dom_documenttype;
pub mod ext_dom_dom_iterators;
pub mod ext_dom_domexception;
pub mod ext_dom_domimplementation;
pub mod ext_dom_element;
pub mod ext_dom_entity;
pub mod ext_dom_entityreference;
pub mod ext_dom_html5_parser;
pub mod ext_dom_html5_serializer;
pub mod ext_dom_html_collection;
pub mod ext_dom_html_document;
pub mod ext_dom_infra;
pub mod ext_dom_inner_outer_html_mixin;
pub mod ext_dom_namednodemap;
pub mod ext_dom_namespace_compat;
pub mod ext_dom_node;
pub mod ext_dom_nodelist;
pub mod ext_dom_notation;
pub mod ext_dom_obj_map;
pub mod ext_dom_php_dom;
pub mod ext_dom_private_data;
pub mod ext_dom_processinginstruction;
pub mod ext_dom_selectors_adapted;
pub mod ext_dom_text;
pub mod ext_dom_token_list;
pub mod ext_dom_tree;
pub mod ext_dom_xml_document;
pub mod ext_dom_xml_serializer;
pub mod ext_dom_xpath;
pub mod ext_dom_xpath_callbacks;
