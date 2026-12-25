#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ASN1_VALUE_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct asn1_object_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bio_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_pkey_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct x509_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct X509_name_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct x509_store_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct x509_store_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_GENERAL_NAME {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bio_method_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_X509 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct X509_name_entry_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_X509_NAME {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_method_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_cipher_st {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn fdopen(
        __fd: ::core::ffi::c_int,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_bool_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        b: bool,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_stream_context_get_option(
        context: *const php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn php_stream_context_set_option(
        context: *mut php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
        optionvalue: *mut zval,
    );
    fn php_stream_context_get_uri_parser(
        wrappername: *const ::core::ffi::c_char,
        context: *mut php_stream_context,
    ) -> *const php_uri_parser;
    fn php_stream_notification_notify(
        context: *mut php_stream_context,
        notifycode: ::core::ffi::c_int,
        severity: ::core::ffi::c_int,
        xmsg: *mut ::core::ffi::c_char,
        xcode: ::core::ffi::c_int,
        bytes_sofar: size_t,
        bytes_max: size_t,
        ptr: *mut ::core::ffi::c_void,
    );
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_fill_read_buffer(
        stream: *mut php_stream,
        size: size_t,
    ) -> zend_result;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn recv(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn php_stream_xport_shutdown(
        stream: *mut php_stream,
        how: stream_shutdown_t,
    ) -> ::core::ffi::c_int;
    fn php_stream_xport_crypto_setup(
        stream: *mut php_stream,
        crypto_method: php_stream_xport_crypt_method_t,
        session_stream: *mut php_stream,
    ) -> ::core::ffi::c_int;
    fn php_stream_xport_crypto_enable(
        stream: *mut php_stream,
        activate: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut file_globals: php_file_globals;
    fn php_uri_parse(
        uri_parser: *const php_uri_parser,
        uri_str: *const ::core::ffi::c_char,
        uri_str_len: size_t,
        silent: bool,
    ) -> *mut php_uri_internal;
    fn php_uri_get_host(
        internal_uri: *const php_uri_internal,
        read_mode: php_uri_component_read_mode,
        zv: *mut zval,
    ) -> zend_result;
    fn php_uri_free(internal_uri: *mut php_uri_internal);
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_openssl_check_path_ex(
        file_path: *const ::core::ffi::c_char,
        file_path_len: size_t,
        real_path: *mut ::core::ffi::c_char,
        arg_num: uint32_t,
        contains_file_protocol: bool,
        is_from_array: bool,
        option_name: *const ::core::ffi::c_char,
    ) -> bool;
    static mut php_openssl_certificate_ce: *mut zend_class_entry;
    fn OPENSSL_sk_num(_: *const OPENSSL_STACK) -> ::core::ffi::c_int;
    fn OPENSSL_sk_value(
        _: *const OPENSSL_STACK,
        _: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn OPENSSL_sk_pop_free(
        st: *mut OPENSSL_STACK,
        func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    fn php_socket_strerror(
        err: ::core::ffi::c_long,
        buf: *mut ::core::ffi::c_char,
        bufsize: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_network_accept_incoming(
        srvsock: php_socket_t,
        textaddr: *mut *mut zend_string,
        addr: *mut *mut sockaddr,
        addrlen: *mut socklen_t,
        timeout: *mut timeval,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
        tcp_nodelay: ::core::ffi::c_int,
    ) -> php_socket_t;
    static php_stream_socket_ops: php_stream_ops;
    fn php_set_sock_blocking(socketd: php_socket_t, block: bool) -> zend_result;
    fn ERR_get_error() -> ::core::ffi::c_ulong;
    fn ERR_peek_error() -> ::core::ffi::c_ulong;
    fn ERR_clear_error();
    fn ERR_error_string_n(
        e: ::core::ffi::c_ulong,
        buf: *mut ::core::ffi::c_char,
        len: size_t,
    );
    fn X509_verify_cert_error_string(
        n: ::core::ffi::c_long,
    ) -> *const ::core::ffi::c_char;
    fn X509_dup(a: *const X509) -> *mut X509;
    fn X509_free(a: *mut X509);
    fn X509_get_subject_name(a: *const X509) -> *mut X509_NAME;
    fn X509_NAME_get_index_by_NID(
        name: *const X509_NAME,
        nid: ::core::ffi::c_int,
        lastpos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_NAME_get_entry(
        name: *const X509_NAME,
        loc: ::core::ffi::c_int,
    ) -> *mut X509_NAME_ENTRY;
    fn X509_NAME_ENTRY_get_data(ne: *const X509_NAME_ENTRY) -> *mut ASN1_STRING;
    fn X509_get_ext_d2i(
        x: *const X509,
        nid: ::core::ffi::c_int,
        crit: *mut ::core::ffi::c_int,
        idx: *mut ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn ASN1_STRING_length(x: *const ASN1_STRING) -> ::core::ffi::c_int;
    fn ASN1_STRING_get0_data(x: *const ASN1_STRING) -> *const ::core::ffi::c_uchar;
    fn ASN1_STRING_to_UTF8(
        out: *mut *mut ::core::ffi::c_uchar,
        in_0: *const ASN1_STRING,
    ) -> ::core::ffi::c_int;
    fn GENERAL_NAME_free(a: *mut GENERAL_NAME);
    fn CRYPTO_free(
        ptr: *mut ::core::ffi::c_void,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );
    fn X509_STORE_add_cert(ctx: *mut X509_STORE, x: *mut X509) -> ::core::ffi::c_int;
    fn X509_STORE_CTX_get_ex_data(
        ctx: *const X509_STORE_CTX,
        idx: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn X509_STORE_CTX_get_error(ctx: *const X509_STORE_CTX) -> ::core::ffi::c_int;
    fn X509_STORE_CTX_set_error(ctx: *mut X509_STORE_CTX, s: ::core::ffi::c_int);
    fn X509_STORE_CTX_get_error_depth(ctx: *const X509_STORE_CTX) -> ::core::ffi::c_int;
    fn PEM_read_bio_Parameters(bp: *mut BIO, x: *mut *mut EVP_PKEY) -> *mut EVP_PKEY;
    fn BIO_new_file(
        filename: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut BIO;
    fn BIO_new(type_0: *const BIO_METHOD) -> *mut BIO;
    fn BIO_free(a: *mut BIO) -> ::core::ffi::c_int;
    fn BIO_puts(bp: *mut BIO, buf: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn BIO_s_mem() -> *const BIO_METHOD;
    fn SSL_CTX_get_options(ctx: *const SSL_CTX) -> uint64_t;
    fn SSL_CTX_set_options(ctx: *mut SSL_CTX, op: uint64_t) -> uint64_t;
    fn SSL_select_next_proto(
        out: *mut *mut ::core::ffi::c_uchar,
        outlen: *mut ::core::ffi::c_uchar,
        in_0: *const ::core::ffi::c_uchar,
        inlen: ::core::ffi::c_uint,
        client: *const ::core::ffi::c_uchar,
        client_len: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_set_alpn_protos(
        ctx: *mut SSL_CTX,
        protos: *const ::core::ffi::c_uchar,
        protos_len: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_set_alpn_select_cb(
        ctx: *mut SSL_CTX,
        cb: SSL_CTX_alpn_select_cb_func,
        arg: *mut ::core::ffi::c_void,
    );
    fn SSL_get0_alpn_selected(
        ssl: *const SSL,
        data: *mut *const ::core::ffi::c_uchar,
        len: *mut ::core::ffi::c_uint,
    );
    fn SSL_CTX_set0_tmp_dh_pkey(
        ctx: *mut SSL_CTX,
        dhpkey: *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_set_cipher_list(
        _: *mut SSL_CTX,
        str: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_new(meth: *const SSL_METHOD) -> *mut SSL_CTX;
    fn SSL_CTX_free(_: *mut SSL_CTX);
    fn SSL_CTX_get_cert_store(_: *const SSL_CTX) -> *mut X509_STORE;
    fn SSL_get_current_cipher(s: *const SSL) -> *const SSL_CIPHER;
    fn SSL_CIPHER_get_bits(
        c: *const SSL_CIPHER,
        alg_bits: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_CIPHER_get_version(c: *const SSL_CIPHER) -> *const ::core::ffi::c_char;
    fn SSL_CIPHER_get_name(c: *const SSL_CIPHER) -> *const ::core::ffi::c_char;
    fn SSL_pending(s: *const SSL) -> ::core::ffi::c_int;
    fn SSL_set_fd(s: *mut SSL, fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn SSL_CTX_use_PrivateKey_file(
        ctx: *mut SSL_CTX,
        file: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_use_certificate_chain_file(
        ctx: *mut SSL_CTX,
        file: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn SSL_load_client_CA_file(
        file: *const ::core::ffi::c_char,
    ) -> *mut stack_st_X509_NAME;
    fn SSL_copy_session_id(to: *mut SSL, from: *const SSL) -> ::core::ffi::c_int;
    fn SSL_get1_peer_certificate(s: *const SSL) -> *mut X509;
    fn SSL_get_peer_cert_chain(s: *const SSL) -> *mut stack_st_X509;
    fn SSL_CTX_set_verify(
        ctx: *mut SSL_CTX,
        mode: ::core::ffi::c_int,
        callback: SSL_verify_cb,
    );
    fn SSL_CTX_set_default_passwd_cb(ctx: *mut SSL_CTX, cb: Option<pem_password_cb>);
    fn SSL_CTX_set_default_passwd_cb_userdata(
        ctx: *mut SSL_CTX,
        u: *mut ::core::ffi::c_void,
    );
    fn SSL_CTX_check_private_key(ctx: *const SSL_CTX) -> ::core::ffi::c_int;
    fn SSL_new(ctx: *mut SSL_CTX) -> *mut SSL;
    fn SSL_free(ssl: *mut SSL);
    fn SSL_accept(ssl: *mut SSL) -> ::core::ffi::c_int;
    fn SSL_connect(ssl: *mut SSL) -> ::core::ffi::c_int;
    fn SSL_read(
        ssl: *mut SSL,
        buf: *mut ::core::ffi::c_void,
        num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_peek(
        ssl: *mut SSL,
        buf: *mut ::core::ffi::c_void,
        num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_write(
        ssl: *mut SSL,
        buf: *const ::core::ffi::c_void,
        num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_ctrl(
        ssl: *mut SSL,
        cmd: ::core::ffi::c_int,
        larg: ::core::ffi::c_long,
        parg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_long;
    fn SSL_CTX_ctrl(
        ctx: *mut SSL_CTX,
        cmd: ::core::ffi::c_int,
        larg: ::core::ffi::c_long,
        parg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_long;
    fn SSL_CTX_callback_ctrl(
        _: *mut SSL_CTX,
        _: ::core::ffi::c_int,
        _: Option<unsafe extern "C" fn() -> ()>,
    ) -> ::core::ffi::c_long;
    fn SSL_get_error(s: *const SSL, ret_code: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn TLS_server_method() -> *const SSL_METHOD;
    fn TLS_client_method() -> *const SSL_METHOD;
    fn SSL_shutdown(s: *mut SSL) -> ::core::ffi::c_int;
    fn SSL_CTX_set_client_CA_list(ctx: *mut SSL_CTX, name_list: *mut stack_st_X509_NAME);
    fn SSL_set_connect_state(s: *mut SSL);
    fn SSL_set_accept_state(s: *mut SSL);
    fn SSL_set_shutdown(ssl: *mut SSL, mode: ::core::ffi::c_int);
    fn SSL_version(ssl: *const SSL) -> ::core::ffi::c_int;
    fn SSL_CTX_set_default_verify_paths(ctx: *mut SSL_CTX) -> ::core::ffi::c_int;
    fn SSL_CTX_load_verify_locations(
        ctx: *mut SSL_CTX,
        CAfile: *const ::core::ffi::c_char,
        CApath: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn SSL_set_SSL_CTX(ssl: *mut SSL, ctx: *mut SSL_CTX) -> *mut SSL_CTX;
    fn SSL_set_info_callback(
        ssl: *mut SSL,
        cb: Option<
            unsafe extern "C" fn(
                *const SSL,
                ::core::ffi::c_int,
                ::core::ffi::c_int,
            ) -> (),
        >,
    );
    fn SSL_get_verify_result(ssl: *const SSL) -> ::core::ffi::c_long;
    fn SSL_set_ex_data(
        ssl: *mut SSL,
        idx: ::core::ffi::c_int,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn SSL_get_ex_data(
        ssl: *const SSL,
        idx: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn SSL_get_ex_data_X509_STORE_CTX_idx() -> ::core::ffi::c_int;
    fn SSL_CTX_set_security_level(ctx: *mut SSL_CTX, level: ::core::ffi::c_int);
    fn SSL_get_servername(
        s: *const SSL,
        type_0: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn php_openssl_get_stream_from_ssl_handle(ssl: *const SSL) -> *mut php_stream;
    fn php_openssl_get_ssl_stream_data_index() -> ::core::ffi::c_int;
    fn php_openssl_pem_read_bio_x509(in_0: *mut BIO) -> *mut X509;
    fn php_openssl_x509_fingerprint(
        peer: *mut X509,
        method: *const ::core::ffi::c_char,
        raw: bool,
    ) -> *mut zend_string;
    fn inet_pton(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_free(pkey: *mut EVP_PKEY);
    fn OBJ_obj2txt(
        buf: *mut ::core::ffi::c_char,
        buf_len: ::core::ffi::c_int,
        a: *const ASN1_OBJECT,
        no_name: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object {
    pub gc: zend_refcounted_h,
    pub handle: uint32_t,
    pub extra_flags: uint32_t,
    pub ce: *mut zend_class_entry,
    pub handlers: *const zend_object_handlers,
    pub properties: *mut HashTable,
    pub properties_table: [zval; 1],
}
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub next: uint32_t,
    pub cache_slot: uint32_t,
    pub opline_num: uint32_t,
    pub lineno: uint32_t,
    pub num_args: uint32_t,
    pub fe_pos: uint32_t,
    pub fe_iter_idx: uint32_t,
    pub guard: uint32_t,
    pub constant_flags: uint32_t,
    pub extra: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub extra: uint16_t,
}
pub type zend_value = _zend_value;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_value {
    pub lval: zend_long,
    pub dval: ::core::ffi::c_double,
    pub counted: *mut zend_refcounted,
    pub str_0: *mut zend_string,
    pub arr: *mut zend_array,
    pub obj: *mut zend_object,
    pub res: *mut zend_resource,
    pub ref_0: *mut zend_reference,
    pub ast: *mut zend_ast_ref,
    pub zv: *mut zval,
    pub ptr: *mut ::core::ffi::c_void,
    pub ce: *mut zend_class_entry,
    pub func: *mut zend_function,
    pub ww: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_internal_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub handler: zif_handler,
    pub module: *mut _zend_module_entry,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_frameless_function_info {
    pub handler: *mut ::core::ffi::c_void,
    pub num_args: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_entry {
    pub size: ::core::ffi::c_ushort,
    pub zend_api: ::core::ffi::c_uint,
    pub zend_debug: ::core::ffi::c_uchar,
    pub zts: ::core::ffi::c_uchar,
    pub ini_entry: *const _zend_ini_entry,
    pub deps: *const _zend_module_dep,
    pub name: *const ::core::ffi::c_char,
    pub functions: *const _zend_function_entry,
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub info_func: Option<unsafe extern "C" fn(*mut zend_module_entry) -> ()>,
    pub version: *const ::core::ffi::c_char,
    pub globals_size: size_t,
    pub globals_ptr: *mut ::core::ffi::c_void,
    pub globals_ctor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub globals_dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub post_deactivate_func: Option<unsafe extern "C" fn() -> zend_result>,
    pub module_started: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_uchar,
    pub handle: *mut ::core::ffi::c_void,
    pub module_number: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_module_entry = _zend_module_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_function_entry {
    pub fname: *const ::core::ffi::c_char,
    pub handler: zif_handler,
    pub arg_info: *const _zend_internal_arg_info,
    pub num_args: uint32_t,
    pub flags: uint32_t,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub doc_comment: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
}
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_execute_data = _zend_execute_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_execute_data {
    pub opline: *const zend_op,
    pub call: *mut zend_execute_data,
    pub return_value: *mut zval,
    pub func: *mut zend_function,
    pub This: zval,
    pub prev_execute_data: *mut zend_execute_data,
    pub symbol_table: *mut zend_array,
    pub run_time_cache: *mut *mut ::core::ffi::c_void,
    pub extra_named_params: *mut zend_array,
}
pub type zend_array = _zend_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_array {
    pub gc: zend_refcounted_h,
    pub u: C2RustUnnamed_6,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_4,
    pub nNumUsed: uint32_t,
    pub nNumOfElements: uint32_t,
    pub nTableSize: uint32_t,
    pub nInternalPointer: uint32_t,
    pub nNextFreeElement: zend_long,
    pub pDestructor: dtor_func_t,
}
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub arHash: *mut uint32_t,
    pub arData: *mut Bucket,
    pub arPacked: *mut zval,
}
pub type Bucket = _Bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Bucket {
    pub val: zval,
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub v: C2RustUnnamed_7,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub flags: uint8_t,
    pub _unused: uint8_t,
    pub nIteratorsCount: uint8_t,
    pub _unused2: uint8_t,
}
pub type zend_op = _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op {
    pub handler: zend_vm_opcode_handler_t,
    pub op1: znode_op,
    pub op2: znode_op,
    pub result: znode_op,
    pub extended_value: uint32_t,
    pub lineno: uint32_t,
    pub opcode: uint8_t,
    pub op1_type: uint8_t,
    pub op2_type: uint8_t,
    pub result_type: uint8_t,
}
pub type znode_op = _znode_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _znode_op {
    pub constant: uint32_t,
    pub var: uint32_t,
    pub num: uint32_t,
    pub opline_num: uint32_t,
    pub jmp_offset: uint32_t,
}
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry {
    pub name: *mut zend_string,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *mut zend_string,
    pub orig_value: *mut zend_string,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub module_number: ::core::ffi::c_int,
    pub modifiable: uint8_t,
    pub orig_modifiable: uint8_t,
    pub modified: uint8_t,
    pub def: *const zend_ini_entry_def,
}
pub type zend_ini_entry_def = _zend_ini_entry_def;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry_def {
    pub name: *const ::core::ffi::c_char,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *const ::core::ffi::c_char,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub value_length: uint32_t,
    pub name_length: uint16_t,
    pub modifiable: uint8_t,
}
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_property_info {
    pub offset: uint32_t,
    pub flags: uint32_t,
    pub name: *mut zend_string,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
    pub prototype: *const zend_property_info,
    pub hooks: *mut *mut zend_function,
}
pub type zend_class_entry = _zend_class_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_entry {
    pub type_0: ::core::ffi::c_char,
    pub name: *mut zend_string,
    pub c2rust_unnamed: C2RustUnnamed_13,
    pub refcount: ::core::ffi::c_int,
    pub ce_flags: uint32_t,
    pub default_properties_count: ::core::ffi::c_int,
    pub default_static_members_count: ::core::ffi::c_int,
    pub default_properties_table: *mut zval,
    pub default_static_members_table: *mut zval,
    pub static_members_table__ptr: *mut zval,
    pub function_table: HashTable,
    pub properties_info: HashTable,
    pub constants_table: HashTable,
    pub mutable_data__ptr: *mut zend_class_mutable_data,
    pub inheritance_cache: *mut zend_inheritance_cache_entry,
    pub properties_info_table: *mut *mut _zend_property_info,
    pub constructor: *mut zend_function,
    pub destructor: *mut zend_function,
    pub clone: *mut zend_function,
    pub __get: *mut zend_function,
    pub __set: *mut zend_function,
    pub __unset: *mut zend_function,
    pub __isset: *mut zend_function,
    pub __call: *mut zend_function,
    pub __callstatic: *mut zend_function,
    pub __tostring: *mut zend_function,
    pub __debugInfo: *mut zend_function,
    pub __serialize: *mut zend_function,
    pub __unserialize: *mut zend_function,
    pub default_object_handlers: *const zend_object_handlers,
    pub iterator_funcs_ptr: *mut zend_class_iterator_funcs,
    pub arrayaccess_funcs_ptr: *mut zend_class_arrayaccess_funcs,
    pub c2rust_unnamed_0: C2RustUnnamed_12,
    pub get_iterator: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zval,
            ::core::ffi::c_int,
        ) -> *mut zend_object_iterator,
    >,
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
    pub serialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut ::core::ffi::c_uchar,
            *mut size_t,
            *mut zend_serialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut zend_class_entry,
            *const ::core::ffi::c_uchar,
            size_t,
            *mut zend_unserialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub num_interfaces: uint32_t,
    pub num_traits: uint32_t,
    pub num_hooked_props: uint32_t,
    pub num_hooked_prop_variance_checks: uint32_t,
    pub c2rust_unnamed_1: C2RustUnnamed_11,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub user: C2RustUnnamed_10,
    pub internal: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
}
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_precedence {
    pub trait_method: zend_trait_method_reference,
    pub num_excludes: uint32_t,
    pub exclude_class_names: [*mut zend_string; 1],
}
pub type zend_trait_method_reference = _zend_trait_method_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_method_reference {
    pub method_name: *mut zend_string,
    pub class_name: *mut zend_string,
}
pub type zend_trait_alias = _zend_trait_alias;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_alias {
    pub trait_method: zend_trait_method_reference,
    pub alias: *mut zend_string,
    pub modifiers: uint32_t,
}
pub type zend_class_name = _zend_class_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_name {
    pub name: *mut zend_string,
    pub lc_name: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_11 {
    pub interfaces: *mut *mut zend_class_entry,
    pub interface_names: *mut zend_class_name,
}
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator {
    pub std: zend_object,
    pub data: zval,
    pub funcs: *const zend_object_iterator_funcs,
    pub index: zend_ulong,
}
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator_funcs {
    pub dtor: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub valid: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result>,
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
    pub get_gc: Option<
        unsafe extern "C" fn(
            *mut zend_object_iterator,
            *mut *mut zval,
            *mut ::core::ffi::c_int,
        ) -> *mut HashTable,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_arrayaccess_funcs {
    pub zf_offsetget: *mut zend_function,
    pub zf_offsetexists: *mut zend_function,
    pub zf_offsetset: *mut zend_function,
    pub zf_offsetunset: *mut zend_function,
}
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_iterator_funcs {
    pub zf_new_iterator: *mut zend_function,
    pub zf_valid: *mut zend_function,
    pub zf_current: *mut zend_function,
    pub zf_key: *mut zend_function,
    pub zf_next: *mut zend_function,
    pub zf_rewind: *mut zend_function,
}
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_inheritance_cache_entry {
    pub next: *mut zend_inheritance_cache_entry,
    pub ce: *mut zend_class_entry,
    pub parent: *mut zend_class_entry,
    pub dependencies: *mut zend_class_dependency,
    pub dependencies_count: uint32_t,
    pub num_warnings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub traits_and_interfaces: [*mut zend_class_entry; 1],
}
pub type zend_error_info = _zend_error_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_error_info {
    pub type_0: ::core::ffi::c_int,
    pub lineno: uint32_t,
    pub filename: *mut zend_string,
    pub message: *mut zend_string,
}
pub type zend_class_dependency = _zend_class_dependency;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_dependency {
    pub name: *mut zend_string,
    pub ce: *mut zend_class_entry,
}
pub type zend_class_mutable_data = _zend_class_mutable_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_mutable_data {
    pub default_properties_table: *mut zval,
    pub constants_table: *mut HashTable,
    pub ce_flags: uint32_t,
    pub backed_enum_table: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_13 {
    pub parent: *mut zend_class_entry,
    pub parent_name: *mut zend_string,
}
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op_array {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub cache_size: ::core::ffi::c_int,
    pub last_var: ::core::ffi::c_int,
    pub last: uint32_t,
    pub opcodes: *mut zend_op,
    pub static_variables_ptr__ptr: *mut HashTable,
    pub static_variables: *mut HashTable,
    pub vars: *mut *mut zend_string,
    pub refcount: *mut uint32_t,
    pub last_live_range: ::core::ffi::c_int,
    pub last_try_catch: ::core::ffi::c_int,
    pub live_range: *mut zend_live_range,
    pub try_catch_array: *mut zend_try_catch_element,
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
    pub last_literal: ::core::ffi::c_int,
    pub num_dynamic_func_defs: uint32_t,
    pub literals: *mut zval,
    pub dynamic_func_defs: *mut *mut zend_op_array,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_try_catch_element = _zend_try_catch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_try_catch_element {
    pub try_op: uint32_t,
    pub catch_op: uint32_t,
    pub finally_op: uint32_t,
    pub finally_end: uint32_t,
}
pub type zend_live_range = _zend_live_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_live_range {
    pub var: uint32_t,
    pub start: uint32_t,
    pub end: uint32_t,
}
pub type zend_arg_info = _zend_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arg_info {
    pub name: *mut zend_string,
    pub type_0: zend_type,
    pub default_value: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
}
pub type zend_ast_ref = _zend_ast_ref;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_ref {
    pub gc: zend_refcounted_h,
}
pub type zend_reference = _zend_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_reference {
    pub gc: zend_refcounted_h,
    pub val: zval,
    pub sources: zend_property_info_source_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_property_info_source_list {
    pub ptr: *mut _zend_property_info,
    pub list: uintptr_t,
}
pub type zend_resource = _zend_resource;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_resource {
    pub gc: zend_refcounted_h,
    pub handle: zend_long,
    pub type_0: ::core::ffi::c_int,
    pub ptr: *mut ::core::ffi::c_void,
}
pub type zend_refcounted = _zend_refcounted;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted {
    pub gc: zend_refcounted_h,
}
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
pub type socklen_t = __socklen_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
// Hand-written bitfield accessors (round 496): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_parser {
    pub name: *const ::core::ffi::c_char,
    pub parse: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
            *const ::core::ffi::c_void,
            *mut zval,
            bool,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub clone: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
    >,
    pub to_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            php_uri_recomposition_mode,
            bool,
        ) -> *mut zend_string,
    >,
    pub destroy: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub property_handler: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub scheme: php_uri_property_handler,
    pub username: php_uri_property_handler,
    pub password: php_uri_property_handler,
    pub host: php_uri_property_handler,
    pub port: php_uri_property_handler,
    pub path: php_uri_property_handler,
    pub query: php_uri_property_handler,
    pub fragment: php_uri_property_handler,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_property_handler {
    pub read: php_uri_property_handler_read,
    pub write: php_uri_property_handler_write,
}
pub type php_uri_property_handler_write = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval, *mut zval) -> zend_result,
>;
pub type php_uri_property_handler_read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        php_uri_component_read_mode,
        *mut zval,
    ) -> zend_result,
>;
pub type php_uri_component_read_mode = ::core::ffi::c_uint;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_UNICODE: php_uri_component_read_mode = 2;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII: php_uri_component_read_mode = 1;
pub const PHP_URI_COMPONENT_READ_MODE_RAW: php_uri_component_read_mode = 0;
pub type php_uri_recomposition_mode = ::core::ffi::c_uint;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_UNICODE: php_uri_recomposition_mode = 3;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_ASCII: php_uri_recomposition_mode = 2;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_UNICODE: php_uri_recomposition_mode = 1;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_ASCII: php_uri_recomposition_mode = 0;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const MSG_CMSG_CLOEXEC: C2RustUnnamed_16 = 1073741824;
pub const MSG_FASTOPEN: C2RustUnnamed_16 = 536870912;
pub const MSG_ZEROCOPY: C2RustUnnamed_16 = 67108864;
pub const MSG_BATCH: C2RustUnnamed_16 = 262144;
pub const MSG_WAITFORONE: C2RustUnnamed_16 = 65536;
pub const MSG_MORE: C2RustUnnamed_16 = 32768;
pub const MSG_NOSIGNAL: C2RustUnnamed_16 = 16384;
pub const MSG_ERRQUEUE: C2RustUnnamed_16 = 8192;
pub const MSG_RST: C2RustUnnamed_16 = 4096;
pub const MSG_CONFIRM: C2RustUnnamed_16 = 2048;
pub const MSG_SYN: C2RustUnnamed_16 = 1024;
pub const MSG_FIN: C2RustUnnamed_16 = 512;
pub const MSG_WAITALL: C2RustUnnamed_16 = 256;
pub const MSG_EOR: C2RustUnnamed_16 = 128;
pub const MSG_DONTWAIT: C2RustUnnamed_16 = 64;
pub const MSG_TRUNC: C2RustUnnamed_16 = 32;
pub const MSG_PROXY: C2RustUnnamed_16 = 16;
pub const MSG_CTRUNC: C2RustUnnamed_16 = 8;
pub const MSG_TRYHARD: C2RustUnnamed_16 = 4;
pub const MSG_DONTROUTE: C2RustUnnamed_16 = 4;
pub const MSG_PEEK: C2RustUnnamed_16 = 2;
pub const MSG_OOB: C2RustUnnamed_16 = 1;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const SHUT_RDWR: C2RustUnnamed_17 = 2;
pub const SHUT_WR: C2RustUnnamed_17 = 1;
pub const SHUT_RD: C2RustUnnamed_17 = 0;
pub type php_stream_transport_factory_func = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut timeval,
    *mut php_stream_context,
) -> *mut php_stream;
pub type stream_shutdown_t = ::core::ffi::c_uint;
pub const STREAM_SHUT_RDWR: stream_shutdown_t = 2;
pub const STREAM_SHUT_WR: stream_shutdown_t = 1;
pub const STREAM_SHUT_RD: stream_shutdown_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_xport_param {
    pub op: C2RustUnnamed_20,
    pub want_addr_want_textaddr_want_errortext_how: [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub inputs: C2RustUnnamed_19,
    pub outputs: C2RustUnnamed_18,
}
// Hand-written bitfield accessors (round 496): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream_xport_param {
    pub fn want_addr(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 0) & 1) as u32
    }
    pub fn set_want_addr(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
    pub fn want_textaddr(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 1) & 1) as u32
    }
    pub fn set_want_textaddr(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
    pub fn want_errortext(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 2) & 1) as u32
    }
    pub fn set_want_errortext(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
    pub fn how(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 3) & 3) as u32
    }
    pub fn set_how(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(3 << 3)) | ((value & 3) << 3);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub client: *mut php_stream,
    pub addr: *mut sockaddr,
    pub addrlen: socklen_t,
    pub textaddr: *mut zend_string,
    pub error_text: *mut zend_string,
    pub returncode: ::core::ffi::c_int,
    pub error_code: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub name: *mut ::core::ffi::c_char,
    pub namelen: size_t,
    pub timeout: *mut timeval,
    pub addr: *mut sockaddr,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub addrlen: socklen_t,
    pub backlog: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
}
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const STREAM_XPORT_OP_SHUTDOWN: C2RustUnnamed_20 = 9;
pub const STREAM_XPORT_OP_SEND: C2RustUnnamed_20 = 8;
pub const STREAM_XPORT_OP_RECV: C2RustUnnamed_20 = 7;
pub const STREAM_XPORT_OP_GET_PEER_NAME: C2RustUnnamed_20 = 6;
pub const STREAM_XPORT_OP_GET_NAME: C2RustUnnamed_20 = 5;
pub const STREAM_XPORT_OP_CONNECT_ASYNC: C2RustUnnamed_20 = 4;
pub const STREAM_XPORT_OP_ACCEPT: C2RustUnnamed_20 = 3;
pub const STREAM_XPORT_OP_LISTEN: C2RustUnnamed_20 = 2;
pub const STREAM_XPORT_OP_CONNECT: C2RustUnnamed_20 = 1;
pub const STREAM_XPORT_OP_BIND: C2RustUnnamed_20 = 0;
pub type php_stream_xport_param = _php_stream_xport_param;
pub type php_stream_xport_crypt_method_t = ::core::ffi::c_uint;
pub const STREAM_CRYPTO_METHOD_ANY_SERVER: php_stream_xport_crypt_method_t = 126;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLS_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_SERVER: php_stream_xport_crypt_method_t = 64;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_SERVER: php_stream_xport_crypt_method_t = 32;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_SERVER: php_stream_xport_crypt_method_t = 16;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_SERVER: php_stream_xport_crypt_method_t = 8;
pub const STREAM_CRYPTO_METHOD_SSLv23_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_SSLv3_SERVER: php_stream_xport_crypt_method_t = 4;
pub const STREAM_CRYPTO_METHOD_SSLv2_SERVER: php_stream_xport_crypt_method_t = 2;
pub const STREAM_CRYPTO_METHOD_ANY_CLIENT: php_stream_xport_crypt_method_t = 127;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLS_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT: php_stream_xport_crypt_method_t = 65;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT: php_stream_xport_crypt_method_t = 33;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT: php_stream_xport_crypt_method_t = 17;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT: php_stream_xport_crypt_method_t = 9;
pub const STREAM_CRYPTO_METHOD_SSLv23_CLIENT: php_stream_xport_crypt_method_t = 57;
pub const STREAM_CRYPTO_METHOD_SSLv3_CLIENT: php_stream_xport_crypt_method_t = 5;
pub const STREAM_CRYPTO_METHOD_SSLv2_CLIENT: php_stream_xport_crypt_method_t = 3;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_xport_crypto_param {
    pub inputs: C2RustUnnamed_23,
    pub outputs: C2RustUnnamed_22,
    pub op: C2RustUnnamed_21,
}
pub type C2RustUnnamed_21 = ::core::ffi::c_uint;
pub const STREAM_XPORT_CRYPTO_OP_ENABLE: C2RustUnnamed_21 = 1;
pub const STREAM_XPORT_CRYPTO_OP_SETUP: C2RustUnnamed_21 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub returncode: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub session: *mut php_stream,
    pub activate: ::core::ffi::c_int,
    pub method: php_stream_xport_crypt_method_t,
}
pub type php_stream_xport_crypto_param = _php_stream_xport_crypto_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
pub type php_socket_t = ::core::ffi::c_int;
pub type nfds_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub type php_pollfd = pollfd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_netstream_data_t {
    pub socket: php_socket_t,
    pub is_blocked: bool,
    pub timeout_event: bool,
    pub timeout: timeval,
    pub ownsize: size_t,
}
pub type php_netstream_data_t = _php_netstream_data_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_file_globals {
    pub pclose_ret: ::core::ffi::c_int,
    pub def_chunk_size: size_t,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: zend_long,
    pub user_agent: *mut ::core::ffi::c_char,
    pub from_address: *mut ::core::ffi::c_char,
    pub user_stream_current_filename: *const ::core::ffi::c_char,
    pub default_context: *mut php_stream_context,
    pub stream_wrappers: *mut HashTable,
    pub stream_filters: *mut HashTable,
    pub wrapper_errors: *mut HashTable,
    pub pclose_wait: ::core::ffi::c_int,
    pub tmp_host_info: hostent,
    pub tmp_host_buf: *mut ::core::ffi::c_char,
    pub tmp_host_buf_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_internal {
    pub parser: *const php_uri_parser,
    pub uri: *mut ::core::ffi::c_void,
}
pub type OPENSSL_STACK = stack_st;
pub type OPENSSL_sk_freefunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct asn1_string_st {
    pub length: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub data: *mut ::core::ffi::c_uchar,
    pub flags: ::core::ffi::c_long,
}
pub type ASN1_INTEGER = asn1_string_st;
pub type ASN1_ENUMERATED = asn1_string_st;
pub type ASN1_BIT_STRING = asn1_string_st;
pub type ASN1_OCTET_STRING = asn1_string_st;
pub type ASN1_PRINTABLESTRING = asn1_string_st;
pub type ASN1_T61STRING = asn1_string_st;
pub type ASN1_IA5STRING = asn1_string_st;
pub type ASN1_GENERALSTRING = asn1_string_st;
pub type ASN1_UNIVERSALSTRING = asn1_string_st;
pub type ASN1_BMPSTRING = asn1_string_st;
pub type ASN1_UTCTIME = asn1_string_st;
pub type ASN1_GENERALIZEDTIME = asn1_string_st;
pub type ASN1_VISIBLESTRING = asn1_string_st;
pub type ASN1_UTF8STRING = asn1_string_st;
pub type ASN1_STRING = asn1_string_st;
pub type ASN1_BOOLEAN = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct asn1_type_st {
    pub type_0: ::core::ffi::c_int,
    pub value: C2RustUnnamed_24,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_24 {
    pub ptr: *mut ::core::ffi::c_char,
    pub boolean: ASN1_BOOLEAN,
    pub asn1_string: *mut ASN1_STRING,
    pub object: *mut ASN1_OBJECT,
    pub integer: *mut ASN1_INTEGER,
    pub enumerated: *mut ASN1_ENUMERATED,
    pub bit_string: *mut ASN1_BIT_STRING,
    pub octet_string: *mut ASN1_OCTET_STRING,
    pub printablestring: *mut ASN1_PRINTABLESTRING,
    pub t61string: *mut ASN1_T61STRING,
    pub ia5string: *mut ASN1_IA5STRING,
    pub generalstring: *mut ASN1_GENERALSTRING,
    pub bmpstring: *mut ASN1_BMPSTRING,
    pub universalstring: *mut ASN1_UNIVERSALSTRING,
    pub utctime: *mut ASN1_UTCTIME,
    pub generalizedtime: *mut ASN1_GENERALIZEDTIME,
    pub visiblestring: *mut ASN1_VISIBLESTRING,
    pub utf8string: *mut ASN1_UTF8STRING,
    pub set: *mut ASN1_STRING,
    pub sequence: *mut ASN1_STRING,
    pub asn1_value: *mut ASN1_VALUE,
}
pub type ASN1_VALUE = ASN1_VALUE_st;
pub type ASN1_OBJECT = asn1_object_st;
pub type ASN1_TYPE = asn1_type_st;
pub type BIO = bio_st;
pub type EVP_PKEY = evp_pkey_st;
pub type X509 = x509_st;
pub type X509_NAME = X509_name_st;
pub type X509_STORE = x509_store_st;
pub type X509_STORE_CTX = x509_store_ctx_st;
pub type SSL = ssl_st;
pub type SSL_CTX = ssl_ctx_st;
pub type GENERAL_NAMES = stack_st_GENERAL_NAME;
pub type pem_password_cb = unsafe extern "C" fn(
    *mut ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type BIO_METHOD = bio_method_st;
pub type php_openssl_netstream_data_t = _php_openssl_netstream_data_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_netstream_data_t {
    pub s: php_netstream_data_t,
    pub ssl_handle: *mut SSL,
    pub ctx: *mut SSL_CTX,
    pub connect_timeout: timeval,
    pub enable_on_connect: ::core::ffi::c_int,
    pub is_client: ::core::ffi::c_int,
    pub ssl_active: ::core::ffi::c_int,
    pub method: php_stream_xport_crypt_method_t,
    pub reneg: *mut php_openssl_handshake_bucket_t,
    pub sni_certs: *mut php_openssl_sni_cert_t,
    pub sni_cert_count: ::core::ffi::c_uint,
    pub alpn_ctx: php_openssl_alpn_ctx,
    pub url_name: *mut ::core::ffi::c_char,
    pub state_set__spare: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 496): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_openssl_netstream_data_t {
    pub fn state_set(&self) -> u32 {
        ((u32::from_le_bytes(self.state_set__spare) >> 0) & 1) as u32
    }
    pub fn set_state_set(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.state_set__spare);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.state_set__spare = bits.to_le_bytes();
    }
    pub fn _spare(&self) -> u32 {
        ((u32::from_le_bytes(self.state_set__spare) >> 1) & 2147483647) as u32
    }
    pub fn set__spare(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.state_set__spare);
        bits = (bits & !(2147483647 << 1)) | ((value & 2147483647) << 1);
        self.state_set__spare = bits.to_le_bytes();
    }
}
pub type php_openssl_alpn_ctx = _php_openssl_alpn_ctx_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_alpn_ctx_t {
    pub data: *mut ::core::ffi::c_uchar,
    pub len: ::core::ffi::c_ushort,
}
pub type php_openssl_sni_cert_t = _php_openssl_sni_cert_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_sni_cert_t {
    pub name: *mut ::core::ffi::c_char,
    pub ctx: *mut SSL_CTX,
}
pub type php_openssl_handshake_bucket_t = _php_openssl_handshake_bucket_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_handshake_bucket_t {
    pub prev_handshake: zend_long,
    pub limit: zend_long,
    pub window: zend_long,
    pub tokens: ::core::ffi::c_float,
    pub should_close: ::core::ffi::c_uint,
}
pub type php_openssl_certificate_object = _php_openssl_certificate_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_certificate_object {
    pub x509: *mut X509,
    pub std: zend_object,
}
pub type X509_NAME_ENTRY = X509_name_entry_st;
pub type GENERAL_NAME = GENERAL_NAME_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct GENERAL_NAME_st {
    pub type_0: ::core::ffi::c_int,
    pub d: C2RustUnnamed_25,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_25 {
    pub ptr: *mut ::core::ffi::c_char,
    pub otherName: *mut OTHERNAME,
    pub rfc822Name: *mut ASN1_IA5STRING,
    pub dNSName: *mut ASN1_IA5STRING,
    pub x400Address: *mut ASN1_STRING,
    pub directoryName: *mut X509_NAME,
    pub ediPartyName: *mut EDIPARTYNAME,
    pub uniformResourceIdentifier: *mut ASN1_IA5STRING,
    pub iPAddress: *mut ASN1_OCTET_STRING,
    pub registeredID: *mut ASN1_OBJECT,
    pub ip: *mut ASN1_OCTET_STRING,
    pub dirn: *mut X509_NAME,
    pub ia5: *mut ASN1_IA5STRING,
    pub rid: *mut ASN1_OBJECT,
    pub other: *mut ASN1_TYPE,
}
pub type EDIPARTYNAME = EDIPartyName_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EDIPartyName_st {
    pub nameAssigner: *mut ASN1_STRING,
    pub partyName: *mut ASN1_STRING,
}
pub type OTHERNAME = otherName_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct otherName_st {
    pub type_id: *mut ASN1_OBJECT,
    pub value: *mut ASN1_TYPE,
}
pub type sk_GENERAL_NAME_freefunc = Option<
    unsafe extern "C" fn(*mut GENERAL_NAME) -> (),
>;
pub type SSL_verify_cb = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut X509_STORE_CTX) -> ::core::ffi::c_int,
>;
pub type SSL_METHOD = ssl_method_st;
pub type SSL_CTX_alpn_select_cb_func = Option<
    unsafe extern "C" fn(
        *mut SSL,
        *mut *const ::core::ffi::c_uchar,
        *mut ::core::ffi::c_uchar,
        *const ::core::ffi::c_uchar,
        ::core::ffi::c_uint,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type SSL_CIPHER = ssl_cipher_st;
pub const SSL_R_NO_SHARED_CIPHER: ::core::ffi::c_int = 193;
pub const TLS1_VERSION: ::core::ffi::c_int = 0x301 as ::core::ffi::c_int;
pub const TLS1_1_VERSION: ::core::ffi::c_int = 0x302 as ::core::ffi::c_int;
pub const TLS1_2_VERSION: ::core::ffi::c_int = 0x303 as ::core::ffi::c_int;
pub const TLS1_3_VERSION: ::core::ffi::c_int = 0x304 as ::core::ffi::c_int;
pub const NID_commonName: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const NID_subject_alt_name: ::core::ffi::c_int = 85 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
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
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_bool(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut b: bool,
) {
    add_assoc_bool_ex(arg, key, strlen(key), b);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zval_gc_flags((*s).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        };
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = zend_string_copy(
            (*op).value.str_0 as *mut zend_string,
        ) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
pub const PHP_STREAM_NOTIFIER_PROGRESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_PROGRESS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_SEVERITY_INFO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_FCLOSE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_IO: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_OPTION_XPORT_API: ::core::ffi::c_int = 7;
pub const PHP_STREAM_OPTION_CRYPTO_API: ::core::ffi::c_int = 8;
pub const PHP_STREAM_OPTION_META_DATA_API: ::core::ffi::c_int = 11;
pub const PHP_STREAM_OPTION_CHECK_LIVENESS: ::core::ffi::c_int = 12;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_STREAM_AS_STDIO: ::core::ffi::c_int = 0;
pub const PHP_STREAM_AS_FD: ::core::ffi::c_int = 1;
pub const PHP_STREAM_AS_SOCKETD: ::core::ffi::c_int = 2;
pub const PHP_STREAM_AS_FD_FOR_SELECT: ::core::ffi::c_int = 3;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 16530692840260974365;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 16530692840260974365;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        16530692840260974365 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const OPENSSL_DEFAULT_RENEG_LIMIT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const OPENSSL_DEFAULT_RENEG_WINDOW: ::core::ffi::c_int = 300 as ::core::ffi::c_int;
pub const OPENSSL_DEFAULT_STREAM_VERIFY_DEPTH: ::core::ffi::c_int = 9
    as ::core::ffi::c_int;
pub const OPENSSL_DEFAULT_STREAM_CIPHERS: [::core::ffi::c_char; 595] = unsafe {
    ::core::mem::transmute::<
        [u8; 595],
        [::core::ffi::c_char; 595],
    >(
        *b"ECDHE-RSA-AES128-GCM-SHA256:ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES256-GCM-SHA384:ECDHE-ECDSA-AES256-GCM-SHA384:DHE-RSA-AES128-GCM-SHA256:DHE-DSS-AES128-GCM-SHA256:kEDH+AESGCM:ECDHE-RSA-AES128-SHA256:ECDHE-ECDSA-AES128-SHA256:ECDHE-RSA-AES128-SHA:ECDHE-ECDSA-AES128-SHA:ECDHE-RSA-AES256-SHA384:ECDHE-ECDSA-AES256-SHA384:ECDHE-RSA-AES256-SHA:ECDHE-ECDSA-AES256-SHA:DHE-RSA-AES128-SHA256:DHE-RSA-AES128-SHA:DHE-DSS-AES128-SHA256:DHE-RSA-AES256-SHA256:DHE-DSS-AES256-SHA:DHE-RSA-AES256-SHA:AES128-GCM-SHA256:AES256-GCM-SHA384:AES128:AES256:HIGH:!SSLv2:!aNULL:!eNULL:!EXPORT:!DES:!MD5:!RC4:!ADH\0",
    )
};
#[inline]
unsafe extern "C" fn php_openssl_check_path_str_ex(
    mut file_path: *mut zend_string,
    mut real_path: *mut ::core::ffi::c_char,
    mut arg_num: uint32_t,
    mut contains_file_protocol: bool,
    mut is_from_array: bool,
    mut option_name: *const ::core::ffi::c_char,
) -> bool {
    return php_openssl_check_path_ex(
        &raw mut (*file_path).val as *mut ::core::ffi::c_char,
        (*file_path).len,
        real_path,
        arg_num,
        contains_file_protocol,
        is_from_array,
        option_name,
    );
}
#[inline]
unsafe extern "C" fn php_openssl_certificate_from_obj(
    mut obj: *mut zend_object,
) -> *mut php_openssl_certificate_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize))
        as *mut php_openssl_certificate_object;
}
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const SOCK_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_POLLREADABLE: ::core::ffi::c_int = POLLIN | POLLERR | POLLHUP;
#[inline]
unsafe extern "C" fn php_tvtoto(mut timeouttv: *mut timeval) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(timeouttv.is_null()) && php_zend_type_core::value_is_nonnegative((*timeouttv).tv_sec)
        && (*timeouttv).tv_sec
            <= ((INT_MAX - 1000 as ::core::ffi::c_int) / 1000 as ::core::ffi::c_int)
                as __time_t
    {
        return ((*timeouttv).tv_sec as __suseconds_t * 1000 as __suseconds_t
            + (*timeouttv).tv_usec / 1000 as __suseconds_t) as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
#[inline]
unsafe extern "C" fn php_pollfd_for(
    mut fd: php_socket_t,
    mut events: ::core::ffi::c_int,
    mut timeouttv: *mut timeval,
) -> ::core::ffi::c_int {
    let mut p: php_pollfd = pollfd {
        fd: 0,
        events: 0,
        revents: 0,
    };
    let mut n: ::core::ffi::c_int = 0;
    p.fd = fd as ::core::ffi::c_int;
    p.events = events as ::core::ffi::c_short;
    p.revents = 0 as ::core::ffi::c_short;
    n = poll(&raw mut p, 1 as nfds_t, php_tvtoto(timeouttv));
    if n > 0 as ::core::ffi::c_int {
        return p.revents as ::core::ffi::c_int;
    }
    return n;
}
pub const ERR_SYSTEM_FLAG: ::core::ffi::c_uint = (INT_MAX as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const ERR_SYSTEM_MASK: ::core::ffi::c_uint = INT_MAX as ::core::ffi::c_uint;
pub const ERR_REASON_MASK: ::core::ffi::c_int = 0x7fffff as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn ERR_GET_REASON(
    mut errcode: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_any_set(errcode, ERR_SYSTEM_FLAG as ::core::ffi::c_ulong) {
        return (errcode & ERR_SYSTEM_MASK as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    }
    return (errcode & ERR_REASON_MASK as ::core::ffi::c_ulong) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn ossl_check_const_X509_sk_type(
    mut sk: *const stack_st_X509,
) -> *const OPENSSL_STACK {
    return sk as *const OPENSSL_STACK;
}
pub const X509_FILETYPE_PEM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GEN_OTHERNAME: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GEN_DNS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const GEN_URI: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GEN_IPADD: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn ossl_check_GENERAL_NAME_freefunc_type(
    mut fr: sk_GENERAL_NAME_freefunc,
) -> OPENSSL_sk_freefunc {
    return ::core::mem::transmute::<sk_GENERAL_NAME_freefunc, OPENSSL_sk_freefunc>(fr);
}
#[inline]
unsafe extern "C" fn ossl_check_GENERAL_NAME_sk_type(
    mut sk: *mut stack_st_GENERAL_NAME,
) -> *mut OPENSSL_STACK {
    return sk as *mut OPENSSL_STACK;
}
#[inline]
unsafe extern "C" fn ossl_check_const_GENERAL_NAME_sk_type(
    mut sk: *const stack_st_GENERAL_NAME,
) -> *const OPENSSL_STACK {
    return sk as *const OPENSSL_STACK;
}
pub const X509_V_OK: ::core::ffi::c_int = 0;
pub const X509_V_ERR_DEPTH_ZERO_SELF_SIGNED_CERT: ::core::ffi::c_int = 18;
pub const X509_V_ERR_CERT_CHAIN_TOO_LONG: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const SSL_SENT_SHUTDOWN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SSL_RECEIVED_SHUTDOWN: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SSL_FILETYPE_PEM: ::core::ffi::c_int = X509_FILETYPE_PEM;
pub const SSL_OP_TLSEXT_PADDING: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 4 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_SAFARI_ECDHE_ECDSA_BUG: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 6 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_IGNORE_UNEXPECTED_EOF: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 7 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS: uint64_t = (1 as ::core::ffi::c_int
    as uint64_t) << 11 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_NO_TICKET: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 14 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_NO_COMPRESSION: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 17 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_CIPHER_SERVER_PREFERENCE: uint64_t = (1 as ::core::ffi::c_int
    as uint64_t) << 22 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_CRYPTOPRO_TLSEXT_BUG: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 31 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_ALL: uint64_t = SSL_OP_CRYPTOPRO_TLSEXT_BUG
    | SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS | SSL_OP_TLSEXT_PADDING
    | SSL_OP_SAFARI_ECDHE_ECDSA_BUG;
pub const SSL_OP_SINGLE_DH_USE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const OPENSSL_NPN_NEGOTIATED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SSL_CB_HANDSHAKE_START: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const SSL_VERIFY_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SSL_VERIFY_PEER: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const SSL_ERROR_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SSL_ERROR_WANT_READ: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SSL_ERROR_WANT_WRITE: ::core::ffi::c_int = 3;
pub const SSL_ERROR_SYSCALL: ::core::ffi::c_int = 5;
pub const SSL_ERROR_ZERO_RETURN: ::core::ffi::c_int = 6;
pub const SSL_CTRL_MODE: ::core::ffi::c_int = 33 as ::core::ffi::c_int;
pub const SSL_CTRL_SET_TLSEXT_SERVERNAME_CB: ::core::ffi::c_int = 53
    as ::core::ffi::c_int;
pub const SSL_CTRL_SET_TLSEXT_HOSTNAME: ::core::ffi::c_int = 55 as ::core::ffi::c_int;
pub const SSL_CTRL_SET_MIN_PROTO_VERSION: ::core::ffi::c_int = 123 as ::core::ffi::c_int;
pub const SSL_CTRL_SET_MAX_PROTO_VERSION: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
pub const TLSEXT_NAMETYPE_host_name: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SSL_TLSEXT_ERR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SSL_TLSEXT_ERR_NOACK: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const STREAM_CRYPTO_IS_CLIENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const STREAM_CRYPTO_METHOD_TLSv1_0: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const STREAM_CRYPTO_METHOD_TLSv1_1: ::core::ffi::c_int = 16;
pub const STREAM_CRYPTO_METHOD_TLSv1_2: ::core::ffi::c_int = 32;
pub const STREAM_CRYPTO_METHOD_TLSv1_3: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const PHP_OPENSSL_MIN_PROTO_VERSION: ::core::ffi::c_int = STREAM_CRYPTO_METHOD_TLSv1_0;
pub const PHP_OPENSSL_MAX_PROTO_VERSION: ::core::ffi::c_int = STREAM_CRYPTO_METHOD_TLSv1_3;
unsafe extern "C" fn php_openssl_is_http_stream_talking_to_iis(
    mut stream: *mut php_stream,
) -> ::core::ffi::c_int {
    if zval_get_type(&raw mut (*stream).wrapperdata) as ::core::ffi::c_int == IS_ARRAY
        && php_zend_type_core::ptr_is_present((*stream).wrapper.is_null())
        && strcasecmp(
            (*(*(*stream).wrapper).wops).label,
            b"HTTP\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht: *const HashTable = (*stream).wrapperdata.value.arr;
        let mut _count: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp = _z;
                if (*(*tmp).value.str_0).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*tmp).value.str_0).len,
                        b"Server: Microsoft-IIS\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    return 1 as ::core::ffi::c_int
                } else if (*(*tmp).value.str_0).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*tmp).value.str_0).len,
                        b"Server: GFE/\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    return 1 as ::core::ffi::c_int
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_openssl_handle_ssl_error(
    mut stream: *mut php_stream,
    mut nr_bytes: ::core::ffi::c_int,
    mut is_init: bool,
) -> ::core::ffi::c_int {
    let mut sslsock: *mut php_openssl_netstream_data_t = (*stream).abstract_0
        as *mut php_openssl_netstream_data_t;
    let mut err: ::core::ffi::c_int = SSL_get_error((*sslsock).ssl_handle, nr_bytes);
    let mut esbuf: [::core::ffi::c_char; 512] = [0; 512];
    let mut ebuf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut ecode: ::core::ffi::c_ulong = 0;
    let mut retry: bool = true_0 != 0;
    let mut current_block_33: u64;
    match err {
        SSL_ERROR_ZERO_RETURN => {
            retry = 0 as ::core::ffi::c_int != 0;
            current_block_33 = 18153031941552419006;
        }
        SSL_ERROR_WANT_READ | SSL_ERROR_WANT_WRITE => {
            *__errno_location() = EAGAIN;
            retry = if php_zend_type_core::value_is_nonzero(is_init as ::core::ffi::c_int) {
                true_0
            } else {
                (*sslsock).s.is_blocked as ::core::ffi::c_int
            } != 0;
            current_block_33 = 18153031941552419006;
        }
        SSL_ERROR_SYSCALL => {
            if ERR_peek_error() == 0 as ::core::ffi::c_ulong {
                if nr_bytes == 0 as ::core::ffi::c_int {
                    if php_openssl_is_http_stream_talking_to_iis(stream) == 0
                        && ERR_get_error() != 0 as ::core::ffi::c_ulong
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"SSL: fatal protocol error\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    SSL_set_shutdown(
                        (*sslsock).ssl_handle,
                        SSL_SENT_SHUTDOWN | SSL_RECEIVED_SHUTDOWN,
                    );
                    (*stream).set_eof(1 as uint16_t as uint16_t);
                    retry = 0 as ::core::ffi::c_int != 0;
                } else {
                    let mut estr: *mut ::core::ffi::c_char = php_socket_strerror(
                        *__errno_location() as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        0 as size_t,
                    );
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"SSL: %s\0" as *const u8 as *const ::core::ffi::c_char,
                        estr,
                    );
                    _efree(estr as *mut ::core::ffi::c_void);
                    retry = 0 as ::core::ffi::c_int != 0;
                }
                current_block_33 = 18153031941552419006;
            } else {
                current_block_33 = 14954689966560198520;
            }
        }
        _ => {
            current_block_33 = 14954689966560198520;
        }
    }
    match current_block_33 {
        14954689966560198520 => {
            ecode = ERR_get_error();
            match ERR_GET_REASON(ecode) {
                SSL_R_NO_SHARED_CIPHER => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"SSL_R_NO_SHARED_CIPHER: no suitable shared cipher could be used.  This could be because the server is missing an SSL certificate (local_cert context option)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    retry = 0 as ::core::ffi::c_int != 0;
                }
                _ => {
                    loop {
                        ERR_error_string_n(
                            ecode,
                            &raw mut esbuf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 512]>()
                                as size_t,
                        );
                        if php_zend_type_core::ptr_is_present(ebuf.s.is_null()) {
                            smart_str_appendc(
                                &raw mut ebuf,
                                '\n' as i32 as ::core::ffi::c_char,
                            );
                        }
                        smart_str_appends(
                            &raw mut ebuf,
                            &raw mut esbuf as *mut ::core::ffi::c_char,
                        );
                        ecode = ERR_get_error();
                        if !(ecode != 0 as ::core::ffi::c_ulong) {
                            break;
                        }
                    }
                    smart_str_0(&raw mut ebuf);
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"SSL operation failed with code %d. %s%s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        err,
                        if php_zend_type_core::ptr_is_present(ebuf.s.is_null()) {
                            b"OpenSSL Error messages:\n\0" as *const u8
                                as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(ebuf.s.is_null()) {
                            &raw mut (*ebuf.s).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                    if php_zend_type_core::ptr_is_present(ebuf.s.is_null()) {
                        smart_str_free(&raw mut ebuf);
                    }
                }
            }
            retry = 0 as ::core::ffi::c_int != 0;
            *__errno_location() = 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    return retry as ::core::ffi::c_int;
}
unsafe extern "C" fn verify_callback(
    mut preverify_ok: ::core::ffi::c_int,
    mut ctx: *mut X509_STORE_CTX,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut ssl: *mut SSL = ::core::ptr::null_mut::<SSL>();
    let mut err: ::core::ffi::c_int = 0;
    let mut depth: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut allowed_depth: zend_ulong = OPENSSL_DEFAULT_STREAM_VERIFY_DEPTH
        as zend_ulong;
    ret = preverify_ok;
    err = X509_STORE_CTX_get_error(ctx);
    depth = X509_STORE_CTX_get_error_depth(ctx);
    ssl = X509_STORE_CTX_get_ex_data(ctx, SSL_get_ex_data_X509_STORE_CTX_idx())
        as *mut SSL;
    stream = SSL_get_ex_data(ssl, php_openssl_get_ssl_stream_data_index())
        as *mut php_stream;
    if err == X509_V_ERR_DEPTH_ZERO_SELF_SIGNED_CERT
        && (!((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context)
            .is_null()
            && {
                val = php_stream_context_get_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL_0
                    }) as *mut php_stream_context,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    b"allow_self_signed\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(val.is_null())
            }) && php_zend_type_core::value_is_nonzero(zend_is_true(val) as ::core::ffi::c_int)
    {
        ret = 1 as ::core::ffi::c_int;
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"verify_depth\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        allowed_depth = zval_get_long(val) as zend_ulong;
    }
    if depth as zend_ulong > allowed_depth {
        ret = 0 as ::core::ffi::c_int;
        X509_STORE_CTX_set_error(ctx, X509_V_ERR_CERT_CHAIN_TOO_LONG);
    }
    return ret;
}
unsafe extern "C" fn php_openssl_x509_fingerprint_cmp(
    mut peer: *mut X509,
    mut method: *const ::core::ffi::c_char,
    mut expected: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fingerprint: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    fingerprint = php_openssl_x509_fingerprint(
        peer,
        method,
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_present(fingerprint.is_null()) {
        result = strcasecmp(
            expected,
            &raw mut (*fingerprint).val as *mut ::core::ffi::c_char,
        );
        zend_string_release_ex(
            fingerprint as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    return result;
}
unsafe extern "C" fn php_openssl_x509_fingerprint_match(
    mut peer: *mut X509,
    mut val: *mut zval,
) -> bool {
    if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
        let mut method: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        match (*(*val).value.str_0).len {
            32 => {
                method = b"md5\0" as *const u8 as *const ::core::ffi::c_char;
            }
            40 => {
                method = b"sha1\0" as *const u8 as *const ::core::ffi::c_char;
            }
            _ => {}
        }
        return php_zend_type_core::ptr_is_present(method.is_null())
            && php_openssl_x509_fingerprint_cmp(
                peer,
                method,
                &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int;
    } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
        let mut current: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if zend_hash_num_elements((*val).value.arr) == 0 {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid peer_fingerprint array; [algo => fingerprint] form required\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int != 0;
        }
        let mut __ht: *const HashTable = (*val).value.arr;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __key;
                current = _z;
                if php_zend_type_core::ptr_is_absent(key.is_null())
                    || zval_get_type(current) as ::core::ffi::c_int != IS_STRING
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Invalid peer_fingerprint array; [algo => fingerprint] form required\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return 0 as ::core::ffi::c_int != 0;
                }
                if php_openssl_x509_fingerprint_cmp(
                    peer,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*current).value.str_0).val as *mut ::core::ffi::c_char,
                ) != 0 as ::core::ffi::c_int
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _count = _count.wrapping_sub(1);
        }
        return 1 as ::core::ffi::c_int != 0;
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid peer_fingerprint value; fingerprint string or array of the form [algo => fingerprint] required\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_openssl_matches_wildcard_name(
    mut subjectname: *const ::core::ffi::c_char,
    mut certname: *const ::core::ffi::c_char,
) -> bool {
    let mut wildcard: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut prefix_len: size_t = 0;
    let mut suffix_len: size_t = 0;
    let mut subject_len: size_t = 0;
    if strcasecmp(subjectname, certname) == 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int != 0;
    }
    wildcard = strchr(certname, '*' as i32);
    if php_zend_type_core::ptr_is_absent(wildcard.is_null())
        || !memchr(
                certname as *const ::core::ffi::c_void,
                '.' as i32,
                wildcard.offset_from(certname) as ::core::ffi::c_long as size_t,
            )
            .is_null()
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    prefix_len = wildcard.offset_from(certname) as ::core::ffi::c_long as size_t;
    if php_zend_type_core::value_is_nonzero(prefix_len)
        && strncasecmp(subjectname, certname, prefix_len) != 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    suffix_len = strlen(wildcard.offset(1 as ::core::ffi::c_int as isize));
    subject_len = strlen(subjectname);
    if suffix_len.wrapping_add(prefix_len) <= subject_len {
        return strcasecmp(
            wildcard.offset(1 as ::core::ffi::c_int as isize),
            subjectname.offset(subject_len as isize).offset(-(suffix_len as isize)),
        ) == 0 as ::core::ffi::c_int
            && memchr(
                    subjectname.offset(prefix_len as isize)
                        as *const ::core::ffi::c_void,
                    '.' as i32,
                    subject_len.wrapping_sub(suffix_len).wrapping_sub(prefix_len),
                )
                .is_null();
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_openssl_matches_san_list(
    mut peer: *mut X509,
    mut subject_name: *const ::core::ffi::c_char,
    mut has_service_id: *mut bool,
) -> bool {
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut cert_name: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut ipbuffer: [::core::ffi::c_char; 64] = [0; 64];
    let mut alt_names: *mut GENERAL_NAMES = X509_get_ext_d2i(
        peer,
        NID_subject_alt_name,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    ) as *mut GENERAL_NAMES;
    let mut alt_name_count: ::core::ffi::c_int = OPENSSL_sk_num(
        ossl_check_const_GENERAL_NAME_sk_type(alt_names),
    );
    *has_service_id = false_0 != 0;
    let mut subject_name_ipv6_expanded: [::core::ffi::c_char; 40] = [0; 40];
    let mut ipv6: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut subject_name_is_ipv6: bool = false_0 != 0;
    subject_name_ipv6_expanded[0 as ::core::ffi::c_int as usize] = 0
        as ::core::ffi::c_char;
    if inet_pton(AF_INET6, subject_name, &raw mut ipv6 as *mut ::core::ffi::c_void) != 0
    {
        ap_php_snprintf(
            &raw mut subject_name_ipv6_expanded as *mut ::core::ffi::c_char,
            40 as size_t,
            b"%X:%X:%X:%X:%X:%X:%X:%X\0" as *const u8 as *const ::core::ffi::c_char,
            (ipv6[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            (ipv6[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            (ipv6[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            (ipv6[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            (ipv6[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[9 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            (ipv6[10 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[11 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            (ipv6[12 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[13 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            (ipv6[14 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | ipv6[15 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        );
        subject_name_is_ipv6 = true_0 != 0;
    }
    i = 0 as ::core::ffi::c_int;
    while i < alt_name_count {
        let mut san: *mut GENERAL_NAME = OPENSSL_sk_value(
            ossl_check_const_GENERAL_NAME_sk_type(alt_names),
            i,
        ) as *mut GENERAL_NAME;
        if (*san).type_0 == GEN_DNS {
            *has_service_id = true_0 != 0;
            if !(ASN1_STRING_to_UTF8(&raw mut cert_name, (*san).d.dNSName)
                < 0 as ::core::ffi::c_int)
            {
                if ASN1_STRING_length((*san).d.dNSName) as size_t
                    != strlen(cert_name as *const ::core::ffi::c_char)
                {
                    CRYPTO_free(
                        cert_name as *mut ::core::ffi::c_void,
                        b"/home/hatch/workspace/php-src/ext/openssl/xp_ssl.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        482 as ::core::ffi::c_int,
                    );
                } else {
                    len = strlen(cert_name as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int;
                    if php_zend_type_core::value_is_nonzero(len)
                        && strcmp(
                            cert_name.offset((len - 1 as ::core::ffi::c_int) as isize)
                                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_char,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                    {
                        *cert_name.offset((len - 1 as ::core::ffi::c_int) as isize) = '\0'
                            as i32 as ::core::ffi::c_uchar;
                    }
                    if php_openssl_matches_wildcard_name(
                        subject_name,
                        cert_name as *const ::core::ffi::c_char,
                    ) {
                        CRYPTO_free(
                            cert_name as *mut ::core::ffi::c_void,
                            b"/home/hatch/workspace/php-src/ext/openssl/xp_ssl.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            494 as ::core::ffi::c_int,
                        );
                        OPENSSL_sk_pop_free(
                            ossl_check_GENERAL_NAME_sk_type(
                                alt_names as *mut stack_st_GENERAL_NAME,
                            ),
                            ossl_check_GENERAL_NAME_freefunc_type(
                                Some(
                                    GENERAL_NAME_free
                                        as unsafe extern "C" fn(*mut GENERAL_NAME) -> (),
                                ),
                            )
                                as Option<
                                    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
                                >,
                        );
                        return 1 as ::core::ffi::c_int != 0;
                    }
                    CRYPTO_free(
                        cert_name as *mut ::core::ffi::c_void,
                        b"/home/hatch/workspace/php-src/ext/openssl/xp_ssl.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        499 as ::core::ffi::c_int,
                    );
                }
            }
        } else if (*san).type_0 == GEN_IPADD {
            if ASN1_STRING_length((*san).d.iPAddress) as size_t == 4 as size_t {
                ap_php_snprintf(
                    &raw mut ipbuffer as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
                    b"%d.%d.%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
                    *ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                );
                if strcasecmp(
                    subject_name,
                    &raw mut ipbuffer as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    OPENSSL_sk_pop_free(
                        ossl_check_GENERAL_NAME_sk_type(
                            alt_names as *mut stack_st_GENERAL_NAME,
                        ),
                        ossl_check_GENERAL_NAME_freefunc_type(
                            Some(
                                GENERAL_NAME_free
                                    as unsafe extern "C" fn(*mut GENERAL_NAME) -> (),
                            ),
                        ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                    );
                    return 1 as ::core::ffi::c_int != 0;
                }
            } else if ASN1_STRING_length((*san).d.ip) as size_t == 16 as size_t
                && php_zend_type_core::value_is_nonzero(subject_name_is_ipv6 as ::core::ffi::c_int)
            {
                ipbuffer[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
                ap_php_snprintf(
                    &raw mut ipbuffer as *mut ::core::ffi::c_char,
                    40 as size_t,
                    b"%X:%X:%X:%X:%X:%X:%X:%X\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(5 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(7 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(9 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(10 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(11 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(13 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                    (*ASN1_STRING_get0_data((*san).d.iPAddress)
                        .offset(14 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                        | *ASN1_STRING_get0_data((*san).d.iPAddress)
                            .offset(15 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int,
                );
                if strcasecmp(
                    &raw mut subject_name_ipv6_expanded as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char,
                    &raw mut ipbuffer as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    OPENSSL_sk_pop_free(
                        ossl_check_GENERAL_NAME_sk_type(
                            alt_names as *mut stack_st_GENERAL_NAME,
                        ),
                        ossl_check_GENERAL_NAME_freefunc_type(
                            Some(
                                GENERAL_NAME_free
                                    as unsafe extern "C" fn(*mut GENERAL_NAME) -> (),
                            ),
                        ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                    );
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
        } else if (*san).type_0 == GEN_URI {
            *has_service_id = true_0 != 0;
        } else if (*san).type_0 == GEN_OTHERNAME {
            let mut oid: [::core::ffi::c_char; 32] = [0; 32];
            if OBJ_obj2txt(
                &raw mut oid as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>()
                    as ::core::ffi::c_int,
                (*(*san).d.otherName).type_id,
                1 as ::core::ffi::c_int,
            ) > 0 as ::core::ffi::c_int
                && strcmp(
                    &raw mut oid as *mut ::core::ffi::c_char,
                    b"1.3.6.1.5.5.7.8.7\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
            {
                *has_service_id = true_0 != 0;
            }
        }
        i += 1;
    }
    OPENSSL_sk_pop_free(
        ossl_check_GENERAL_NAME_sk_type(alt_names as *mut stack_st_GENERAL_NAME),
        ossl_check_GENERAL_NAME_freefunc_type(
            Some(GENERAL_NAME_free as unsafe extern "C" fn(*mut GENERAL_NAME) -> ()),
        ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_openssl_matches_common_name(
    mut peer: *mut X509,
    mut subject_name: *const ::core::ffi::c_char,
) -> bool {
    let mut cert_name: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut name: *const X509_NAME = ::core::ptr::null::<X509_NAME>();
    let mut name_entry: *const X509_NAME_ENTRY = ::core::ptr::null::<X509_NAME_ENTRY>();
    let mut name_asn1: *const ASN1_STRING = ::core::ptr::null::<ASN1_STRING>();
    let mut is_match: bool = 0 as ::core::ffi::c_int != 0;
    let mut name_index: ::core::ffi::c_int = 0;
    let mut cert_name_len: ::core::ffi::c_int = 0;
    name = X509_get_subject_name(peer);
    name_index = X509_NAME_get_index_by_NID(
        name,
        NID_commonName,
        -(1 as ::core::ffi::c_int),
    );
    if name_index == -(1 as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to locate peer certificate CN\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    name_entry = X509_NAME_get_entry(name, name_index);
    if php_zend_type_core::ptr_is_absent(name_entry.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to locate peer certificate CN\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    name_asn1 = X509_NAME_ENTRY_get_data(name_entry);
    cert_name_len = ASN1_STRING_length(name_asn1) as size_t as ::core::ffi::c_int;
    cert_name = _estrndup(
        ASN1_STRING_get0_data(name_asn1) as *const ::core::ffi::c_char,
        cert_name_len as size_t,
    ) as *mut ::core::ffi::c_uchar;
    if cert_name_len as size_t != strlen(cert_name as *const ::core::ffi::c_char) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Peer certificate CN=`%.*s' is malformed\0" as *const u8
                as *const ::core::ffi::c_char,
            cert_name_len,
            cert_name as *const ::core::ffi::c_char,
        );
        _efree(cert_name as *mut ::core::ffi::c_void);
        return false_0 != 0;
    } else if php_openssl_matches_wildcard_name(
        subject_name,
        cert_name as *const ::core::ffi::c_char,
    ) {
        is_match = 1 as ::core::ffi::c_int != 0;
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Peer certificate CN=`%.*s' did not match expected CN=`%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            cert_name_len,
            cert_name as *const ::core::ffi::c_char,
            subject_name,
        );
        _efree(cert_name as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    _efree(cert_name as *mut ::core::ffi::c_void);
    return is_match;
}
unsafe extern "C" fn php_openssl_apply_peer_verification_policy(
    mut ssl: *mut SSL,
    mut peer: *mut X509,
    mut stream: *mut php_stream,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut peer_fingerprint: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut peer_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut err: ::core::ffi::c_int = 0;
    let mut must_verify_peer: ::core::ffi::c_int = 0;
    let mut must_verify_peer_name: ::core::ffi::c_int = 0;
    let mut must_verify_fingerprint: ::core::ffi::c_int = 0;
    let mut sslsock: *mut php_openssl_netstream_data_t = (*stream).abstract_0
        as *mut php_openssl_netstream_data_t;
    must_verify_peer = if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL_0
    }) as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"verify_peer\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        zend_is_true(val) as ::core::ffi::c_int
    } else {
        (*sslsock).is_client
    };
    must_verify_peer_name = if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL_0
    }) as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"verify_peer_name\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        zend_is_true(val) as ::core::ffi::c_int
    } else {
        (*sslsock).is_client
    };
    must_verify_fingerprint = (!((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL_0
    }) as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"peer_fingerprint\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }) as ::core::ffi::c_int;
    peer_fingerprint = val;
    if (php_zend_type_core::value_is_nonzero(must_verify_peer) || php_zend_type_core::value_is_nonzero(must_verify_peer_name)
        || php_zend_type_core::value_is_nonzero(must_verify_fingerprint)) && php_zend_type_core::ptr_is_absent(peer.is_null())
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Could not get peer certificate\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero(must_verify_peer) {
        err = SSL_get_verify_result(ssl) as ::core::ffi::c_int;
        let mut current_block_11: u64;
        match err {
            X509_V_OK => {
                current_block_11 = 12800627514080957624;
            }
            X509_V_ERR_DEPTH_ZERO_SELF_SIGNED_CERT => {
                if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL_0
                }) as *mut php_stream_context)
                    .is_null()
                    && {
                        val = php_stream_context_get_option(
                            (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                                (*(*stream).ctx).ptr
                            } else {
                                NULL_0
                            }) as *mut php_stream_context,
                            b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                            b"allow_self_signed\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        php_zend_type_core::ptr_is_present(val.is_null())
                    } && php_zend_type_core::value_is_nonzero(zend_is_true(val) as ::core::ffi::c_int)
                {
                    current_block_11 = 12800627514080957624;
                } else {
                    current_block_11 = 9224392726780236807;
                }
            }
            _ => {
                current_block_11 = 9224392726780236807;
            }
        }
        match current_block_11 {
            12800627514080957624 => {}
            _ => {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Could not verify peer: code:%d %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    err,
                    X509_verify_cert_error_string(err as ::core::ffi::c_long),
                );
                return FAILURE;
            }
        }
    }
    if php_zend_type_core::value_is_nonzero(must_verify_fingerprint) {
        if zval_get_type(peer_fingerprint) as ::core::ffi::c_int == IS_STRING
            || zval_get_type(peer_fingerprint) as ::core::ffi::c_int == IS_ARRAY
        {
            if !php_openssl_x509_fingerprint_match(peer, peer_fingerprint) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"peer_fingerprint match failure\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE;
            }
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Expected peer fingerprint must be a string or an array\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    if php_zend_type_core::value_is_nonzero(must_verify_peer_name) {
        if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context)
            .is_null()
            && {
                val = php_stream_context_get_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL_0
                    }) as *mut php_stream_context,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(val.is_null())
            }
        {
            if try_convert_to_string(val as *mut zval) {
                peer_name = &raw mut (*(*val).value.str_0).val
                    as *mut ::core::ffi::c_char;
            }
        }
        if php_zend_type_core::ptr_is_absent(peer_name.is_null()) && php_zend_type_core::value_is_nonzero((*sslsock).is_client) {
            peer_name = (*sslsock).url_name;
        }
        if php_zend_type_core::ptr_is_present(peer_name.is_null()) {
            let mut has_service_id: bool = false_0 != 0;
            if php_openssl_matches_san_list(peer, peer_name, &raw mut has_service_id) {
                return SUCCESS
            } else if has_service_id {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Peer certificate subjectAltName did not match expected name `%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    peer_name,
                );
                return FAILURE;
            } else if php_openssl_matches_common_name(peer, peer_name) {
                return SUCCESS
            } else {
                return FAILURE
            }
        } else {
            return FAILURE
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn php_openssl_passwd_callback(
    mut buf: *mut ::core::ffi::c_char,
    mut num: ::core::ffi::c_int,
    mut verify: ::core::ffi::c_int,
    mut data: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = data as *mut php_stream;
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut passphrase: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        if try_convert_to_string(val as *mut zval) {
            passphrase = &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::ptr_is_present(passphrase.is_null()) {
        if (*(*val).value.str_0).len < (num as size_t).wrapping_sub(1 as size_t) {
            memcpy(
                buf as *mut ::core::ffi::c_void,
                &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*(*val).value.str_0).len.wrapping_add(1 as size_t),
            );
            return (*(*val).value.str_0).len as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_openssl_load_stream_cafile(
    mut cert_store: *mut X509_STORE,
    mut cafile: *const ::core::ffi::c_char,
) -> ::core::ffi::c_long {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut cert: *mut X509 = ::core::ptr::null_mut::<X509>();
    let mut buffer: *mut BIO = ::core::ptr::null_mut::<BIO>();
    let mut buffer_active: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut line_len: size_t = 0;
    let mut certs_added: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    stream = _php_stream_open_wrapper_ex(
        cafile,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        zend_error(
            E_WARNING,
            b"failed loading cafile stream: `%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            cafile,
        );
        return 0 as ::core::ffi::c_long;
    } else if (*(*stream).wrapper).is_url != 0 {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        zend_error(
            E_WARNING,
            b"remote cafile streams are disabled for security purposes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_long;
    }
    's_48: loop {
        line = _php_stream_get_line(
            stream,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut line_len,
        );
        if php_zend_type_core::ptr_is_absent(line.is_null()) {
            break;
        }
        if strcmp(
            line,
            b"-----BEGIN CERTIFICATE-----\n\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
            || strcmp(
                line,
                b"-----BEGIN CERTIFICATE-----\r\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) == 0
        {
            buffer = BIO_new(BIO_s_mem());
            buffer_active = 1 as ::core::ffi::c_int;
            loop {
                BIO_puts(buffer, line);
                _efree(line as *mut ::core::ffi::c_void);
                line = _php_stream_get_line(
                    stream,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as size_t,
                    &raw mut line_len,
                );
                if php_zend_type_core::ptr_is_absent(line.is_null()) {
                    break 's_48;
                }
                if strcmp(
                    line,
                    b"-----END CERTIFICATE-----\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) == 0
                    || strcmp(
                        line,
                        b"-----END CERTIFICATE-----\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) == 0
                    || strcmp(
                        line,
                        b"-----END CERTIFICATE-----\r\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) == 0
                {
                    break;
                }
            }
            BIO_puts(buffer, line);
            _efree(line as *mut ::core::ffi::c_void);
            cert = php_openssl_pem_read_bio_x509(buffer);
            BIO_free(buffer);
            buffer_active = 0 as ::core::ffi::c_int;
            if php_zend_type_core::ptr_is_present(cert.is_null()) && X509_STORE_add_cert(cert_store, cert) != 0 {
                certs_added += 1;
            }
            X509_free(cert);
        } else {
            _efree(line as *mut ::core::ffi::c_void);
        }
    }
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    if buffer_active == 1 as ::core::ffi::c_int {
        BIO_free(buffer);
    }
    if certs_added == 0 as ::core::ffi::c_long {
        zend_error(
            E_WARNING,
            b"no valid certs found cafile stream: `%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            cafile,
        );
    }
    return certs_added;
}
unsafe extern "C" fn php_openssl_enable_peer_verification(
    mut ctx: *mut SSL_CTX,
    mut stream: *mut php_stream,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut cafile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut capath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sslsock: *mut php_openssl_netstream_data_t = (*stream).abstract_0
        as *mut php_openssl_netstream_data_t;
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"cafile\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        if try_convert_to_string(val as *mut zval) {
            cafile = &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char;
        }
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"capath\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        if try_convert_to_string(val as *mut zval) {
            capath = &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::ptr_is_absent(cafile.is_null()) {
        cafile = zend_ini_string(
            b"openssl.cafile\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        );
        cafile = if strlen(cafile) != 0 {
            cafile
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
    } else if php_zend_type_core::value_is_zero((*sslsock).is_client) {
        let mut cert_names: *mut stack_st_X509_NAME = SSL_load_client_CA_file(cafile);
        if php_zend_type_core::ptr_is_present(cert_names.is_null()) {
            SSL_CTX_set_client_CA_list(ctx, cert_names);
        } else {
            zend_error(
                E_WARNING,
                b"SSL: failed loading CA names from cafile\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    if php_zend_type_core::ptr_is_absent(capath.is_null()) {
        capath = zend_ini_string(
            b"openssl.capath\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        );
        capath = if strlen(capath) != 0 {
            capath
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
    }
    if php_zend_type_core::ptr_is_present(cafile.is_null()) || php_zend_type_core::ptr_is_present(capath.is_null()) {
        if SSL_CTX_load_verify_locations(ctx, cafile, capath) == 0 {
            ERR_clear_error();
            if php_zend_type_core::ptr_is_present(cafile.is_null())
                && php_openssl_load_stream_cafile(SSL_CTX_get_cert_store(ctx), cafile)
                    == 0
            {
                return FAILURE;
            }
        }
    } else if php_zend_type_core::value_is_nonzero((*sslsock).is_client) && SSL_CTX_set_default_verify_paths(ctx) == 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to set default verify locations and no CA settings specified\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    SSL_CTX_set_verify(
        ctx,
        SSL_VERIFY_PEER,
        Some(
            verify_callback
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut X509_STORE_CTX,
                ) -> ::core::ffi::c_int,
        ),
    );
    return SUCCESS;
}
unsafe extern "C" fn php_openssl_disable_peer_verification(
    mut ctx: *mut SSL_CTX,
    mut stream: *mut php_stream,
) {
    SSL_CTX_set_verify(ctx, SSL_VERIFY_NONE, None);
}
unsafe extern "C" fn php_openssl_set_local_cert(
    mut ctx: *mut SSL_CTX,
    mut stream: *mut php_stream,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut certfile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut certfile_len: size_t = 0;
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"local_cert\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        if try_convert_to_string(val as *mut zval) {
            certfile = &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char;
            certfile_len = (*(*val).value.str_0).len;
        }
    }
    if php_zend_type_core::ptr_is_present(certfile.is_null()) {
        let mut resolved_path_buff: [::core::ffi::c_char; 4096] = [0; 4096];
        let mut private_key: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut private_key_len: size_t = 0;
        if !php_openssl_check_path_ex(
            certfile,
            certfile_len,
            &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
            0 as uint32_t,
            false_0 != 0,
            false_0 != 0,
            b"local_cert in ssl stream context\0" as *const u8
                as *const ::core::ffi::c_char,
        ) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to get real path of certificate file `%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                certfile,
            );
            return FAILURE;
        }
        if SSL_CTX_use_certificate_chain_file(
            ctx,
            &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
        ) != 1 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to set local cert chain file `%s'; Check that your cafile/capath settings include details of your certificate and its issuer\0"
                    as *const u8 as *const ::core::ffi::c_char,
                certfile,
            );
            return FAILURE;
        }
        if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context)
            .is_null()
            && {
                val = php_stream_context_get_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL_0
                    }) as *mut php_stream_context,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    b"local_pk\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(val.is_null())
            }
        {
            if try_convert_to_string(val as *mut zval) {
                private_key = &raw mut (*(*val).value.str_0).val
                    as *mut ::core::ffi::c_char;
                private_key_len = (*(*val).value.str_0).len;
            }
        }
        if php_zend_type_core::ptr_is_present(private_key.is_null())
            && !php_openssl_check_path_ex(
                private_key,
                private_key_len,
                &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
                0 as uint32_t,
                false_0 != 0,
                false_0 != 0,
                b"local_pk in ssl stream context\0" as *const u8
                    as *const ::core::ffi::c_char,
            )
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to get real path of private key file `%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                private_key,
            );
            return FAILURE;
        }
        if SSL_CTX_use_PrivateKey_file(
            ctx,
            &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
            SSL_FILETYPE_PEM,
        ) != 1 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to set private key file `%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
            );
            return FAILURE;
        }
        if SSL_CTX_check_private_key(ctx) == 0 {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Private key does not match certificate!\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn php_openssl_get_min_proto_version_flag(
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ver: ::core::ffi::c_int = 0;
    ver = PHP_OPENSSL_MIN_PROTO_VERSION;
    while ver <= PHP_OPENSSL_MAX_PROTO_VERSION {
        if flags & ver != 0 {
            return ver;
        }
        ver <<= 1 as ::core::ffi::c_int;
    }
    return PHP_OPENSSL_MAX_PROTO_VERSION;
}
#[inline]
unsafe extern "C" fn php_openssl_get_max_proto_version_flag(
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ver: ::core::ffi::c_int = 0;
    ver = PHP_OPENSSL_MAX_PROTO_VERSION;
    while ver >= PHP_OPENSSL_MIN_PROTO_VERSION {
        if flags & ver != 0 {
            return ver;
        }
        ver >>= 1 as ::core::ffi::c_int;
    }
    return STREAM_CRYPTO_METHOD_TLSv1_3;
}
#[inline]
unsafe extern "C" fn php_openssl_map_proto_version(
    mut flag: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    match flag {
        STREAM_CRYPTO_METHOD_TLSv1_3 => return TLS1_3_VERSION,
        STREAM_CRYPTO_METHOD_TLSv1_2 => return TLS1_2_VERSION,
        STREAM_CRYPTO_METHOD_TLSv1_1 => return TLS1_1_VERSION,
        STREAM_CRYPTO_METHOD_TLSv1_0 => return TLS1_VERSION,
        _ => return TLS1_2_VERSION,
    };
}
unsafe extern "C" fn php_openssl_get_min_proto_version(
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return php_openssl_map_proto_version(php_openssl_get_min_proto_version_flag(flags));
}
unsafe extern "C" fn php_openssl_get_max_proto_version(
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return php_openssl_map_proto_version(php_openssl_get_max_proto_version_flag(flags));
}
unsafe extern "C" fn php_openssl_get_proto_version_flags(
    mut flags: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ver: ::core::ffi::c_int = 0;
    if php_zend_type_core::value_is_zero(min) {
        min = php_openssl_get_min_proto_version_flag(flags);
    }
    if php_zend_type_core::value_is_zero(max) {
        max = php_openssl_get_max_proto_version_flag(flags);
    }
    ver = PHP_OPENSSL_MIN_PROTO_VERSION;
    while ver <= PHP_OPENSSL_MAX_PROTO_VERSION {
        if ver >= min && ver <= max {
            if flags & ver == 0 {
                flags |= ver;
            }
        } else if flags & ver != 0 {
            flags &= !ver;
        }
        ver <<= 1 as ::core::ffi::c_int;
    }
    return flags;
}
unsafe extern "C" fn php_openssl_limit_handshake_reneg(mut ssl: *const SSL) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut sslsock: *mut php_openssl_netstream_data_t = ::core::ptr::null_mut::<
        php_openssl_netstream_data_t,
    >();
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut elapsed_time: zend_long = 0;
    stream = php_openssl_get_stream_from_ssl_handle(ssl);
    sslsock = (*stream).abstract_0 as *mut php_openssl_netstream_data_t;
    gettimeofday(&raw mut now, NULL_0);
    if (*(*sslsock).reneg).prev_handshake == 0 as zend_long {
        (*(*sslsock).reneg).prev_handshake = now.tv_sec as zend_long;
        return;
    }
    elapsed_time = now.tv_sec as zend_long - (*(*sslsock).reneg).prev_handshake;
    (*(*sslsock).reneg).prev_handshake = now.tv_sec as zend_long;
    (*(*sslsock).reneg).tokens
        -= (elapsed_time * ((*(*sslsock).reneg).limit / (*(*sslsock).reneg).window))
            as ::core::ffi::c_float;
    if (*(*sslsock).reneg).tokens < 0 as ::core::ffi::c_int as ::core::ffi::c_float {
        (*(*sslsock).reneg).tokens = 0 as ::core::ffi::c_int as ::core::ffi::c_float;
    }
    (*(*sslsock).reneg).tokens += 1.;
    if (*(*sslsock).reneg).tokens > (*(*sslsock).reneg).limit as ::core::ffi::c_float {
        let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
        (*(*sslsock).reneg).should_close = 1 as ::core::ffi::c_uint;
        if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context)
            .is_null()
            && {
                val = php_stream_context_get_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL_0
                    }) as *mut php_stream_context,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    b"reneg_limit_callback\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(val.is_null())
            }
        {
            let mut param: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut retval: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z: *mut zval = &raw mut param;
            (*__z).value.res = (*stream).res;
            (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
            (*stream).set___exposed(1 as uint16_t as uint16_t);
            (*stream).flags |= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
            if FAILURE as ::core::ffi::c_int
                == _call_user_function_impl(
                    ::core::ptr::null_mut::<zval>(),
                    val,
                    &raw mut retval,
                    1 as uint32_t,
                    &raw mut param,
                    ::core::ptr::null_mut::<HashTable>(),
                ) as ::core::ffi::c_int
            {
                zend_error(
                    E_WARNING,
                    b"SSL: failed invoking reneg limit notification callback\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*stream).flags ^= PHP_STREAM_FLAG_NO_FCLOSE as uint32_t;
            if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_TRUE {
                (*(*sslsock).reneg).should_close = 0 as ::core::ffi::c_uint;
            }
            zval_ptr_dtor(&raw mut retval);
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SSL: client-initiated handshake rate limit exceeded by peer\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
}
unsafe extern "C" fn php_openssl_info_callback(
    mut ssl: *const SSL,
    mut where_0: ::core::ffi::c_int,
    mut ret: ::core::ffi::c_int,
) {
    if php_zend_type_core::flags_any_set(where_0, SSL_CB_HANDSHAKE_START) {
        php_openssl_limit_handshake_reneg(ssl);
    }
}
unsafe extern "C" fn php_openssl_init_server_reneg_limit(
    mut stream: *mut php_stream,
    mut sslsock: *mut php_openssl_netstream_data_t,
) {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut limit: zend_long = OPENSSL_DEFAULT_RENEG_LIMIT as zend_long;
    let mut window: zend_long = OPENSSL_DEFAULT_RENEG_WINDOW as zend_long;
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"reneg_limit\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        limit = zval_get_long(val);
    }
    if php_zend_type_core::value_is_negative(limit) {
        return;
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"reneg_window\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        window = zval_get_long(val);
    }
    (*sslsock).reneg = (if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
        __zend_malloc(::core::mem::size_of::<php_openssl_handshake_bucket_t>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 8 as usize
        {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as size_t,
            )
        } else {
            _emalloc_huge(
                ::core::mem::size_of::<php_openssl_handshake_bucket_t>() as size_t,
            )
        }
    } else {
        _emalloc(::core::mem::size_of::<php_openssl_handshake_bucket_t>() as size_t)
    }) as *mut php_openssl_handshake_bucket_t;
    (*(*sslsock).reneg).limit = limit;
    (*(*sslsock).reneg).window = window;
    (*(*sslsock).reneg).prev_handshake = 0 as zend_long;
    (*(*sslsock).reneg).tokens = 0 as ::core::ffi::c_int as ::core::ffi::c_float;
    (*(*sslsock).reneg).should_close = 0 as ::core::ffi::c_uint;
    SSL_set_info_callback(
        (*sslsock).ssl_handle,
        Some(
            php_openssl_info_callback
                as unsafe extern "C" fn(
                    *const SSL,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
}
unsafe extern "C" fn php_openssl_set_server_dh_param(
    mut stream: *mut php_stream,
    mut ctx: *mut SSL_CTX,
) -> zend_result {
    let mut zdhpath: *mut zval = php_stream_context_get_option(
        (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context,
        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
        b"dh_param\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(zdhpath.is_null()) {
        return SUCCESS;
    }
    if !try_convert_to_string(zdhpath as *mut zval) {
        return FAILURE;
    }
    let mut bio: *mut BIO = BIO_new_file(
        &raw mut (*(*zdhpath).value.str_0).val as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid dh_param\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    let mut pkey: *mut EVP_PKEY = PEM_read_bio_Parameters(
        bio,
        ::core::ptr::null_mut::<*mut EVP_PKEY>(),
    );
    BIO_free(bio);
    if php_zend_type_core::ptr_is_absent(pkey.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed reading DH params\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if SSL_CTX_set0_tmp_dh_pkey(ctx, pkey) == 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed assigning DH params\0" as *const u8 as *const ::core::ffi::c_char,
        );
        EVP_PKEY_free(pkey);
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_openssl_set_server_specific_opts(
    mut stream: *mut php_stream,
    mut ctx: *mut SSL_CTX,
) -> zend_result {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ssl_ctx_options: ::core::ffi::c_long = SSL_CTX_get_options(ctx)
        as ::core::ffi::c_long;
    if !php_stream_context_get_option(
            (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                as *mut php_stream_context,
            b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
            b"rsa_key_size\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"rsa_key_size context option has been removed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_openssl_set_server_dh_param(stream, ctx) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    zv = php_stream_context_get_option(
        (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context,
        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
        b"single_dh_use\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(zv.is_null()) || php_zend_type_core::value_is_nonzero(zend_is_true(zv) as ::core::ffi::c_int) {
        ssl_ctx_options |= SSL_OP_SINGLE_DH_USE as ::core::ffi::c_long;
    }
    zv = php_stream_context_get_option(
        (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context,
        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
        b"honor_cipher_order\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(zv.is_null()) || php_zend_type_core::value_is_nonzero(zend_is_true(zv) as ::core::ffi::c_int) {
        ssl_ctx_options = (ssl_ctx_options as uint64_t | SSL_OP_CIPHER_SERVER_PREFERENCE)
            as ::core::ffi::c_long;
    }
    SSL_CTX_set_options(ctx, ssl_ctx_options as uint64_t);
    return SUCCESS;
}
unsafe extern "C" fn php_openssl_server_sni_callback(
    mut ssl_handle: *mut SSL,
    mut al: *mut ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut sslsock: *mut php_openssl_netstream_data_t = ::core::ptr::null_mut::<
        php_openssl_netstream_data_t,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut server_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    server_name = SSL_get_servername(ssl_handle, TLSEXT_NAMETYPE_host_name);
    if php_zend_type_core::ptr_is_absent(server_name.is_null()) {
        return SSL_TLSEXT_ERR_NOACK;
    }
    stream = SSL_get_ex_data(ssl_handle, php_openssl_get_ssl_stream_data_index())
        as *mut php_stream;
    sslsock = (*stream).abstract_0 as *mut php_openssl_netstream_data_t;
    if !(php_zend_type_core::value_is_nonzero((*sslsock).sni_cert_count) && php_zend_type_core::ptr_is_present((*sslsock).sni_certs.is_null())) {
        return SSL_TLSEXT_ERR_NOACK;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*sslsock).sni_cert_count {
        if php_openssl_matches_wildcard_name(
            server_name,
            (*(*sslsock).sni_certs.offset(i as isize)).name,
        ) {
            SSL_set_SSL_CTX(ssl_handle, (*(*sslsock).sni_certs.offset(i as isize)).ctx);
            return SSL_TLSEXT_ERR_OK;
        }
        i = i.wrapping_add(1);
    }
    return SSL_TLSEXT_ERR_NOACK;
}
unsafe extern "C" fn php_openssl_create_sni_server_ctx(
    mut cert_path: *mut ::core::ffi::c_char,
    mut key_path: *mut ::core::ffi::c_char,
) -> *mut SSL_CTX {
    let mut ctx: *mut SSL_CTX = SSL_CTX_new(TLS_server_method());
    if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to create the SSL context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<SSL_CTX>();
    }
    if SSL_CTX_use_certificate_chain_file(ctx, cert_path) != 1 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed setting local cert chain file `%s'; check that your cafile/capath settings include details of your certificate and its issuer\0"
                as *const u8 as *const ::core::ffi::c_char,
            cert_path,
        );
        SSL_CTX_free(ctx);
        return ::core::ptr::null_mut::<SSL_CTX>();
    } else if SSL_CTX_use_PrivateKey_file(ctx, key_path, SSL_FILETYPE_PEM)
        != 1 as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed setting private key from file `%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            key_path,
        );
        SSL_CTX_free(ctx);
        return ::core::ptr::null_mut::<SSL_CTX>();
    }
    return ctx;
}
unsafe extern "C" fn php_openssl_enable_server_sni(
    mut stream: *mut php_stream,
    mut sslsock: *mut php_openssl_netstream_data_t,
    mut verify_peer: bool,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut key_index: zend_ulong = 0;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut resolved_path_buff: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut ctx: *mut SSL_CTX = ::core::ptr::null_mut::<SSL_CTX>();
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"SNI_enabled\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        } && !zend_is_true(val)
    {
        return SUCCESS;
    }
    if !(!((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"SNI_server_certs\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        })
    {
        return SUCCESS;
    }
    if zval_get_type(val) as ::core::ffi::c_int != IS_ARRAY {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SNI_server_certs requires an array mapping host names to cert paths\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    (*sslsock).sni_cert_count = zend_hash_num_elements((*val).value.arr)
        as ::core::ffi::c_uint;
    if (*sslsock).sni_cert_count == 0 as ::core::ffi::c_uint {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SNI_server_certs host cert array must not be empty\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    (*sslsock).sni_certs = (if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
        _safe_malloc(
            (*sslsock).sni_cert_count as size_t,
            ::core::mem::size_of::<php_openssl_sni_cert_t>() as size_t,
            0 as size_t,
        )
    } else {
        _safe_emalloc(
            (*sslsock).sni_cert_count as size_t,
            ::core::mem::size_of::<php_openssl_sni_cert_t>() as size_t,
            0 as size_t,
        )
    }) as *mut php_openssl_sni_cert_t;
    memset(
        (*sslsock).sni_certs as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ((*sslsock).sni_cert_count as size_t)
            .wrapping_mul(::core::mem::size_of::<php_openssl_sni_cert_t>() as size_t),
    );
    let mut __ht: *const HashTable = (*val).value.arr;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            key_index = __h;
            key = __key;
            current = _z;
            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"SNI_server_certs array requires string host name keys\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return FAILURE;
            }
            if (zval_get_type(current) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                current = &raw mut (*(*current).value.ref_0).val as *mut zval;
            }
            if zval_get_type(current) as ::core::ffi::c_int == IS_ARRAY {
                let mut local_pk: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut local_cert: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut local_pk_str: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                let mut local_cert_str: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                let mut resolved_cert_path_buff: [::core::ffi::c_char; 4096] = [0; 4096];
                let mut resolved_pk_path_buff: [::core::ffi::c_char; 4096] = [0; 4096];
                local_cert = zend_hash_str_find(
                    (*current).value.arr,
                    b"local_cert\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_absent(local_cert.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"local_cert not present in the array\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return FAILURE;
                }
                local_cert_str = zval_try_get_string(local_cert as *mut zval);
                if php_zend_type_core::ptr_is_absent(local_cert_str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                }
                if !php_openssl_check_path_str_ex(
                    local_cert_str,
                    &raw mut resolved_cert_path_buff as *mut ::core::ffi::c_char,
                    0 as uint32_t,
                    false_0 != 0,
                    false_0 != 0,
                    b"SNI_server_certs local_cert in ssl stream context\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed setting local cert chain file `%s'; could not open file\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*local_cert_str).val as *mut ::core::ffi::c_char,
                    );
                    zend_string_release(local_cert_str as *mut zend_string);
                    return FAILURE;
                }
                zend_string_release(local_cert_str as *mut zend_string);
                local_pk = zend_hash_str_find(
                    (*current).value.arr,
                    b"local_pk\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_absent(local_pk.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"local_pk not present in the array\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return FAILURE;
                }
                local_pk_str = zval_try_get_string(local_pk as *mut zval);
                if php_zend_type_core::ptr_is_absent(local_pk_str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                }
                if !php_openssl_check_path_str_ex(
                    local_pk_str,
                    &raw mut resolved_pk_path_buff as *mut ::core::ffi::c_char,
                    0 as uint32_t,
                    false_0 != 0,
                    false_0 != 0,
                    b"SNI_server_certs local_pk in ssl stream context\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed setting local private key file `%s';  could not open file\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*local_pk_str).val as *mut ::core::ffi::c_char,
                    );
                    zend_string_release(local_pk_str as *mut zend_string);
                    return FAILURE;
                }
                zend_string_release(local_pk_str as *mut zend_string);
                ctx = php_openssl_create_sni_server_ctx(
                    &raw mut resolved_cert_path_buff as *mut ::core::ffi::c_char,
                    &raw mut resolved_pk_path_buff as *mut ::core::ffi::c_char,
                );
            } else if zval_get_type(current) as ::core::ffi::c_int == IS_STRING {
                if php_openssl_check_path_str_ex(
                    (*current).value.str_0 as *mut zend_string,
                    &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
                    0 as uint32_t,
                    false_0 != 0,
                    false_0 != 0,
                    b"SNI_server_certs in ssl stream context\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) {
                    ctx = php_openssl_create_sni_server_ctx(
                        &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
                        &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
                    );
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed setting local cert chain file `%s'; file not found\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*current).value.str_0).val
                            as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"SNI_server_certs options values must be of type array|string\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
                return FAILURE;
            }
            if !verify_peer {
                php_openssl_disable_peer_verification(ctx, stream);
            } else if FAILURE as ::core::ffi::c_int
                == php_openssl_enable_peer_verification(ctx, stream)
                    as ::core::ffi::c_int
            {
                return FAILURE
            }
            let ref mut fresh0 = (*(*sslsock).sni_certs.offset(i as isize)).name;
            *fresh0 = if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                __zend_strdup(&raw mut (*key).val as *mut ::core::ffi::c_char)
            } else {
                _estrdup(&raw mut (*key).val as *mut ::core::ffi::c_char)
            };
            let ref mut fresh1 = (*(*sslsock).sni_certs.offset(i as isize)).ctx;
            *fresh1 = ctx;
            i += 1;
        }
        _count = _count.wrapping_sub(1);
    }
    SSL_CTX_callback_ctrl(
        (*sslsock).ctx,
        SSL_CTRL_SET_TLSEXT_SERVERNAME_CB,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut SSL,
                    *mut ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
            Option<unsafe extern "C" fn() -> ()>,
        >(
            Some(
                php_openssl_server_sni_callback
                    as unsafe extern "C" fn(
                        *mut SSL,
                        *mut ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        ),
    );
    return SUCCESS;
}
unsafe extern "C" fn php_openssl_enable_client_sni(
    mut stream: *mut php_stream,
    mut sslsock: *mut php_openssl_netstream_data_t,
) {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sni_server_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"SNI_enabled\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        } && !zend_is_true(val)
    {
        return;
    }
    sni_server_name = (*sslsock).url_name;
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"peer_name\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        if try_convert_to_string(val as *mut zval) {
            sni_server_name = &raw mut (*(*val).value.str_0).val
                as *mut ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::ptr_is_present(sni_server_name.is_null()) {
        SSL_ctrl(
            (*sslsock).ssl_handle,
            SSL_CTRL_SET_TLSEXT_HOSTNAME,
            TLSEXT_NAMETYPE_host_name as ::core::ffi::c_long,
            sni_server_name as *mut ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn php_openssl_alpn_protos_parse(
    mut outlen: *mut ::core::ffi::c_ushort,
    mut in_0: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    let mut len: size_t = 0;
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut i: size_t = 0;
    let mut start: size_t = 0 as size_t;
    len = strlen(in_0);
    if len >= 65535 as size_t {
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
    out = (if 0 != 0 {
        if strlen(in_0).wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if strlen(in_0).wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(strlen(in_0).wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(strlen(in_0).wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(strlen(in_0).wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_uchar;
    i = 0 as size_t;
    while i <= len {
        if i == len || *in_0.offset(i as isize) as ::core::ffi::c_int == ',' as i32 {
            if i.wrapping_sub(start) > 255 as size_t {
                _efree(out as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
            }
            *out.offset(start as isize) = i.wrapping_sub(start) as ::core::ffi::c_uchar;
            start = i.wrapping_add(1 as size_t);
        } else {
            *out.offset(i.wrapping_add(1 as size_t) as isize) = *in_0.offset(i as isize)
                as ::core::ffi::c_uchar;
        }
        i = i.wrapping_add(1);
    }
    *outlen = len.wrapping_add(1 as size_t) as ::core::ffi::c_ushort;
    return out;
}
unsafe extern "C" fn php_openssl_server_alpn_callback(
    mut ssl_handle: *mut SSL,
    mut out: *mut *const ::core::ffi::c_uchar,
    mut outlen: *mut ::core::ffi::c_uchar,
    mut in_0: *const ::core::ffi::c_uchar,
    mut inlen: ::core::ffi::c_uint,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut sslsock: *mut php_openssl_netstream_data_t = arg
        as *mut php_openssl_netstream_data_t;
    if SSL_select_next_proto(
        out as *mut *mut ::core::ffi::c_uchar,
        outlen,
        (*sslsock).alpn_ctx.data,
        (*sslsock).alpn_ctx.len as ::core::ffi::c_uint,
        in_0,
        inlen,
    ) != OPENSSL_NPN_NEGOTIATED
    {
        return SSL_TLSEXT_ERR_NOACK;
    }
    return SSL_TLSEXT_ERR_OK;
}
unsafe extern "C" fn php_openssl_setup_crypto(
    mut stream: *mut php_stream,
    mut sslsock: *mut php_openssl_netstream_data_t,
    mut cparam: *mut php_stream_xport_crypto_param,
) -> zend_result {
    let mut method: *const SSL_METHOD = ::core::ptr::null::<SSL_METHOD>();
    let mut ssl_ctx_options: ::core::ffi::c_int = 0;
    let mut method_flags: ::core::ffi::c_int = 0;
    let mut min_version: zend_long = 0 as zend_long;
    let mut max_version: zend_long = 0 as zend_long;
    let mut cipherlist: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut alpn_protocols: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut verify_peer: bool = false_0 != 0;
    if php_zend_type_core::ptr_is_present((*sslsock).ssl_handle.is_null()) {
        if (*sslsock).s.is_blocked {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"SSL/TLS already set-up for this stream\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        } else {
            return SUCCESS
        }
    }
    ERR_clear_error();
    (*sslsock).is_client = ((*cparam).inputs.method as ::core::ffi::c_uint
        & STREAM_CRYPTO_IS_CLIENT as ::core::ffi::c_uint) as ::core::ffi::c_int;
    method_flags = ((*cparam).inputs.method as ::core::ffi::c_uint
        & !STREAM_CRYPTO_IS_CLIENT as ::core::ffi::c_uint) as ::core::ffi::c_int;
    method = if php_zend_type_core::value_is_nonzero((*sslsock).is_client) {
        TLS_client_method()
    } else {
        TLS_server_method()
    };
    (*sslsock).ctx = SSL_CTX_new(method);
    if php_zend_type_core::ptr_is_absent((*sslsock).ctx.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SSL context creation failure\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"min_proto_version\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        min_version = zval_get_long(val);
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"max_proto_version\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        max_version = zval_get_long(val);
    }
    method_flags = php_openssl_get_proto_version_flags(
        method_flags,
        min_version as ::core::ffi::c_int,
        max_version as ::core::ffi::c_int,
    );
    ssl_ctx_options = SSL_OP_ALL as ::core::ffi::c_int;
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"no_ticket\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        } && php_zend_type_core::value_is_nonzero(zend_is_true(val) as ::core::ffi::c_int)
    {
        ssl_ctx_options = (ssl_ctx_options as uint64_t | SSL_OP_NO_TICKET)
            as ::core::ffi::c_int;
    }
    ssl_ctx_options = (ssl_ctx_options as uint64_t & !SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS)
        as ::core::ffi::c_int;
    ssl_ctx_options = (ssl_ctx_options as uint64_t | SSL_OP_IGNORE_UNEXPECTED_EOF)
        as ::core::ffi::c_int;
    if !(!((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"disable_compression\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }) || php_zend_type_core::value_is_nonzero(zend_is_true(val) as ::core::ffi::c_int)
    {
        ssl_ctx_options = (ssl_ctx_options as uint64_t | SSL_OP_NO_COMPRESSION)
            as ::core::ffi::c_int;
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"verify_peer\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        } && !zend_is_true(val)
    {
        php_openssl_disable_peer_verification((*sslsock).ctx, stream);
    } else {
        verify_peer = true_0 != 0;
        if FAILURE as ::core::ffi::c_int
            == php_openssl_enable_peer_verification((*sslsock).ctx, stream)
                as ::core::ffi::c_int
        {
            return FAILURE;
        }
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"passphrase\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        SSL_CTX_set_default_passwd_cb_userdata(
            (*sslsock).ctx,
            stream as *mut ::core::ffi::c_void,
        );
        SSL_CTX_set_default_passwd_cb(
            (*sslsock).ctx,
            Some(
                php_openssl_passwd_callback
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_char,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"ciphers\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        if try_convert_to_string(val as *mut zval) {
            cipherlist = &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::ptr_is_absent(cipherlist.is_null()) {
        cipherlist = OPENSSL_DEFAULT_STREAM_CIPHERS.as_ptr() as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(cipherlist.is_null()) {
        if SSL_CTX_set_cipher_list((*sslsock).ctx, cipherlist) != 1 as ::core::ffi::c_int
        {
            return FAILURE;
        }
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"security_level\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        let mut lval: zend_long = zval_get_long(val);
        if php_zend_type_core::value_is_negative(lval) || lval > 5 as zend_long {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Security level must be between 0 and 5\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        SSL_CTX_set_security_level((*sslsock).ctx, lval as ::core::ffi::c_int);
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            val = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"alpn_protocols\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        if try_convert_to_string(val as *mut zval) {
            alpn_protocols = &raw mut (*(*val).value.str_0).val
                as *mut ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::ptr_is_present(alpn_protocols.is_null()) {
        let mut alpn_len: ::core::ffi::c_ushort = 0;
        let mut alpn: *mut ::core::ffi::c_uchar = php_openssl_alpn_protos_parse(
            &raw mut alpn_len,
            alpn_protocols,
        );
        if php_zend_type_core::ptr_is_absent(alpn.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed parsing comma-separated TLS ALPN protocol string\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            SSL_CTX_free((*sslsock).ctx);
            (*sslsock).ctx = ::core::ptr::null_mut::<SSL_CTX>();
            return FAILURE;
        }
        if php_zend_type_core::value_is_nonzero((*sslsock).is_client) {
            if SSL_CTX_set_alpn_protos(
                (*sslsock).ctx,
                alpn,
                alpn_len as ::core::ffi::c_uint,
            ) != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Failed setting TLS ALPN protocols, protocol names must not be empty\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                _efree(alpn as *mut ::core::ffi::c_void);
                SSL_CTX_free((*sslsock).ctx);
                (*sslsock).ctx = ::core::ptr::null_mut::<SSL_CTX>();
                return FAILURE;
            }
        } else {
            (*sslsock).alpn_ctx.data = (if (*stream).is_persistent()
                as ::core::ffi::c_int != 0
            {
                zend_strndup(alpn as *const ::core::ffi::c_char, alpn_len as size_t)
            } else {
                _estrndup(alpn as *const ::core::ffi::c_char, alpn_len as size_t)
            }) as *mut ::core::ffi::c_uchar;
            (*sslsock).alpn_ctx.len = alpn_len;
            SSL_CTX_set_alpn_select_cb(
                (*sslsock).ctx,
                Some(
                    php_openssl_server_alpn_callback
                        as unsafe extern "C" fn(
                            *mut SSL,
                            *mut *const ::core::ffi::c_uchar,
                            *mut ::core::ffi::c_uchar,
                            *const ::core::ffi::c_uchar,
                            ::core::ffi::c_uint,
                            *mut ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                sslsock as *mut ::core::ffi::c_void,
            );
        }
        _efree(alpn as *mut ::core::ffi::c_void);
    }
    if FAILURE as ::core::ffi::c_int
        == php_openssl_set_local_cert((*sslsock).ctx, stream) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    SSL_CTX_set_options((*sslsock).ctx, ssl_ctx_options as uint64_t);
    SSL_CTX_ctrl(
        (*sslsock).ctx,
        SSL_CTRL_SET_MIN_PROTO_VERSION,
        php_openssl_get_min_proto_version(method_flags) as ::core::ffi::c_long,
        NULL_0,
    );
    SSL_CTX_ctrl(
        (*sslsock).ctx,
        SSL_CTRL_SET_MAX_PROTO_VERSION,
        php_openssl_get_max_proto_version(method_flags) as ::core::ffi::c_long,
        NULL_0,
    );
    if (*sslsock).is_client == 0 as ::core::ffi::c_int
        && !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context)
            .is_null()
        && FAILURE as ::core::ffi::c_int
            == php_openssl_set_server_specific_opts(stream, (*sslsock).ctx)
                as ::core::ffi::c_int
    {
        return FAILURE;
    }
    (*sslsock).ssl_handle = SSL_new((*sslsock).ctx);
    if php_zend_type_core::ptr_is_absent((*sslsock).ssl_handle.is_null())
        || SSL_set_ex_data(
            (*sslsock).ssl_handle,
            php_openssl_get_ssl_stream_data_index(),
            stream as *mut ::core::ffi::c_void,
        ) == 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SSL handle creation failure\0" as *const u8 as *const ::core::ffi::c_char,
        );
        SSL_CTX_free((*sslsock).ctx);
        (*sslsock).ctx = ::core::ptr::null_mut::<SSL_CTX>();
        if php_zend_type_core::ptr_is_present((*sslsock).alpn_ctx.data.is_null()) {
            if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                free((*sslsock).alpn_ctx.data as *mut ::core::ffi::c_void);
            } else {
                _efree((*sslsock).alpn_ctx.data as *mut ::core::ffi::c_void);
            };
            (*sslsock).alpn_ctx.data = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        }
        return FAILURE;
    }
    if SSL_set_fd((*sslsock).ssl_handle, (*sslsock).s.socket as ::core::ffi::c_int) == 0
    {
        php_openssl_handle_ssl_error(
            stream,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::value_is_zero((*sslsock).is_client)
        && php_openssl_enable_server_sni(stream, sslsock, verify_peer)
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if php_zend_type_core::value_is_zero((*sslsock).is_client) {
        php_openssl_init_server_reneg_limit(stream, sslsock);
    }
    SSL_ctrl((*sslsock).ssl_handle, SSL_CTRL_MODE, 0x10 as ::core::ffi::c_long, NULL_0);
    if php_zend_type_core::ptr_is_present((*cparam).inputs.session.is_null()) {
        if (*(*cparam).inputs.session).ops != &raw const php_openssl_socket_ops {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Supplied session stream must be an SSL enabled stream\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else if (*((*(*cparam).inputs.session).abstract_0
            as *mut php_openssl_netstream_data_t))
            .ssl_handle
            .is_null()
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Supplied SSL session stream is not initialized\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            SSL_copy_session_id(
                (*sslsock).ssl_handle,
                (*((*(*cparam).inputs.session).abstract_0
                    as *mut php_openssl_netstream_data_t))
                    .ssl_handle,
            );
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn php_openssl_capture_peer_certs(
    mut stream: *mut php_stream,
    mut sslsock: *mut php_openssl_netstream_data_t,
    mut peer_cert: *mut X509,
) -> ::core::ffi::c_int {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zcert: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut cert_object: *mut php_openssl_certificate_object = ::core::ptr::null_mut::<
        php_openssl_certificate_object,
    >();
    let mut cert_captured: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    val = php_stream_context_get_option(
        (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context,
        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
        b"capture_peer_cert\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(val.is_null()) && php_zend_type_core::value_is_nonzero(zend_is_true(val) as ::core::ffi::c_int) {
        object_init_ex(&raw mut zcert, php_openssl_certificate_ce);
        cert_object = php_openssl_certificate_from_obj(
            zcert.value.obj as *mut zend_object,
        );
        (*cert_object).x509 = peer_cert;
        php_stream_context_set_option(
            (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                as *mut php_stream_context,
            b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
            b"peer_certificate\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut zcert,
        );
        zval_ptr_dtor(&raw mut zcert);
        cert_captured = 1 as ::core::ffi::c_int;
    }
    val = php_stream_context_get_option(
        (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
            as *mut php_stream_context,
        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
        b"capture_peer_cert_chain\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(val.is_null()) && php_zend_type_core::value_is_nonzero(zend_is_true(val) as ::core::ffi::c_int) {
        let mut arr: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut chain: *mut stack_st_X509 = ::core::ptr::null_mut::<stack_st_X509>();
        chain = SSL_get_peer_cert_chain((*sslsock).ssl_handle);
        if php_zend_type_core::ptr_is_present(chain.is_null())
            && OPENSSL_sk_num(ossl_check_const_X509_sk_type(chain))
                > 0 as ::core::ffi::c_int
        {
            let mut i: ::core::ffi::c_int = 0;
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval = &raw mut arr;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            i = 0 as ::core::ffi::c_int;
            while i < OPENSSL_sk_num(ossl_check_const_X509_sk_type(chain)) {
                let mut mycert: *mut X509 = X509_dup(
                    OPENSSL_sk_value(ossl_check_const_X509_sk_type(chain), i)
                        as *mut X509,
                );
                object_init_ex(&raw mut zcert, php_openssl_certificate_ce);
                cert_object = php_openssl_certificate_from_obj(
                    zcert.value.obj as *mut zend_object,
                );
                (*cert_object).x509 = mycert;
                add_next_index_zval(&raw mut arr, &raw mut zcert);
                i += 1;
            }
        } else {
            arr.u1.type_info = IS_NULL as uint32_t;
        }
        php_stream_context_set_option(
            (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                as *mut php_stream_context,
            b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
            b"peer_certificate_chain\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut arr,
        );
        zval_ptr_dtor(&raw mut arr);
    }
    return cert_captured;
}
unsafe extern "C" fn php_openssl_set_blocking(
    mut sslsock: *mut php_openssl_netstream_data_t,
    mut block: ::core::ffi::c_int,
) -> zend_result {
    let mut result: zend_result = php_set_sock_blocking((*sslsock).s.socket, php_zend_type_core::value_is_nonzero(block));
    if (SUCCESS as ::core::ffi::c_int == result as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*sslsock).s.is_blocked = php_zend_type_core::value_is_nonzero(block);
    }
    return result;
}
unsafe extern "C" fn php_openssl_enable_crypto(
    mut stream: *mut php_stream,
    mut sslsock: *mut php_openssl_netstream_data_t,
    mut cparam: *mut php_stream_xport_crypto_param,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut retry: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut cert_captured: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut peer_cert: *mut X509 = ::core::ptr::null_mut::<X509>();
    if php_zend_type_core::value_is_nonzero((*cparam).inputs.activate) && php_zend_type_core::value_is_zero((*sslsock).ssl_active) {
        let mut start_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        let mut timeout: *mut timeval = ::core::ptr::null_mut::<timeval>();
        let mut blocked: bool = (*sslsock).s.is_blocked;
        let mut has_timeout: bool = false_0 != 0;
        if php_zend_type_core::value_is_nonzero((*sslsock).is_client) {
            php_openssl_enable_client_sni(stream, sslsock);
        }
        if (*sslsock).state_set() == 0 {
            if php_zend_type_core::value_is_nonzero((*sslsock).is_client) {
                SSL_set_connect_state((*sslsock).ssl_handle);
            } else {
                SSL_set_accept_state((*sslsock).ssl_handle);
            }
            (*sslsock).set_state_set(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        }
        if SUCCESS as ::core::ffi::c_int
            == php_openssl_set_blocking(sslsock, 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int
        {
            SSL_ctrl(
                (*sslsock).ssl_handle,
                SSL_CTRL_MODE,
                (0x1 as ::core::ffi::c_uint | 0x2 as ::core::ffi::c_uint)
                    as ::core::ffi::c_long,
                NULL_0,
            );
        }
        timeout = if php_zend_type_core::value_is_nonzero((*sslsock).is_client) {
            &raw mut (*sslsock).connect_timeout
        } else {
            &raw mut (*sslsock).s.timeout
        };
        has_timeout = !(*sslsock).s.is_blocked
            && (php_zend_type_core::value_is_positive((*timeout).tv_sec)
                || php_zend_type_core::value_is_zero((*timeout).tv_sec) && php_zend_type_core::value_is_nonzero((*timeout).tv_usec));
        if has_timeout {
            gettimeofday(&raw mut start_time, NULL_0);
        }
        loop {
            let mut cur_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut elapsed_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            ERR_clear_error();
            if php_zend_type_core::value_is_nonzero((*sslsock).is_client) {
                n = SSL_connect((*sslsock).ssl_handle);
            } else {
                n = SSL_accept((*sslsock).ssl_handle);
            }
            if has_timeout {
                gettimeofday(&raw mut cur_time, NULL_0);
                elapsed_time = php_openssl_subtract_timeval(cur_time, start_time);
                if php_openssl_compare_timeval(elapsed_time, *timeout)
                    > 0 as ::core::ffi::c_int
                {
                    php_openssl_set_blocking(sslsock, blocked as ::core::ffi::c_int);
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"SSL: Handshake timed out\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
            if n <= 0 as ::core::ffi::c_int {
                retry = php_openssl_handle_ssl_error(stream, n, blocked);
                if php_zend_type_core::value_is_nonzero(retry) {
                    let mut err: ::core::ffi::c_int = SSL_get_error(
                        (*sslsock).ssl_handle,
                        n,
                    );
                    let mut left_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
                    if has_timeout {
                        left_time = php_openssl_subtract_timeval(*timeout, elapsed_time);
                    }
                    php_pollfd_for(
                        (*sslsock).s.socket,
                        if err == SSL_ERROR_WANT_READ {
                            POLLIN | POLLPRI
                        } else {
                            POLLOUT
                        },
                        if php_zend_type_core::value_is_nonzero(has_timeout as ::core::ffi::c_int) {
                            &raw mut left_time
                        } else {
                            ::core::ptr::null_mut::<timeval>()
                        },
                    );
                }
            } else {
                retry = 0 as ::core::ffi::c_int;
            }
            if !(php_zend_type_core::value_is_nonzero(retry)) {
                break;
            }
        }
        if (*sslsock).s.is_blocked as ::core::ffi::c_int != blocked as ::core::ffi::c_int
        {
            php_openssl_set_blocking(sslsock, blocked as ::core::ffi::c_int);
        }
        if n == 1 as ::core::ffi::c_int {
            peer_cert = SSL_get1_peer_certificate((*sslsock).ssl_handle);
            if php_zend_type_core::ptr_is_present(peer_cert.is_null())
                && !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL_0
                }) as *mut php_stream_context)
                    .is_null()
            {
                cert_captured = php_openssl_capture_peer_certs(
                    stream,
                    sslsock,
                    peer_cert,
                );
            }
            if FAILURE as ::core::ffi::c_int
                == php_openssl_apply_peer_verification_policy(
                    (*sslsock).ssl_handle,
                    peer_cert,
                    stream,
                ) as ::core::ffi::c_int
            {
                SSL_shutdown((*sslsock).ssl_handle);
                n = -(1 as ::core::ffi::c_int);
            } else {
                (*sslsock).ssl_active = 1 as ::core::ffi::c_int;
            }
        } else if *__errno_location() == EAGAIN {
            n = 0 as ::core::ffi::c_int;
        } else {
            n = -(1 as ::core::ffi::c_int);
            peer_cert = SSL_get1_peer_certificate((*sslsock).ssl_handle);
            if php_zend_type_core::ptr_is_present(peer_cert.is_null())
                && !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL_0
                }) as *mut php_stream_context)
                    .is_null()
            {
                cert_captured = php_openssl_capture_peer_certs(
                    stream,
                    sslsock,
                    peer_cert,
                );
            }
        }
        if php_zend_type_core::value_is_nonzero(n) && php_zend_type_core::ptr_is_present(peer_cert.is_null()) && cert_captured == 0 as ::core::ffi::c_int {
            X509_free(peer_cert);
        }
        return n;
    } else if php_zend_type_core::value_is_zero((*cparam).inputs.activate) && php_zend_type_core::value_is_nonzero((*sslsock).ssl_active) {
        SSL_shutdown((*sslsock).ssl_handle);
        (*sslsock).ssl_active = 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_openssl_sockop_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    return php_openssl_sockop_io(1 as ::core::ffi::c_int, stream, buf, count);
}
unsafe extern "C" fn php_openssl_sockop_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    return php_openssl_sockop_io(
        0 as ::core::ffi::c_int,
        stream,
        buf as *mut ::core::ffi::c_char,
        count,
    );
}
unsafe extern "C" fn php_openssl_sockop_io(
    mut read: ::core::ffi::c_int,
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut sslsock: *mut php_openssl_netstream_data_t = (*stream).abstract_0
        as *mut php_openssl_netstream_data_t;
    if php_zend_type_core::value_is_nonzero((*sslsock).ssl_active) {
        let mut supplemental: bool = (*stream).has_buffered_data() != 0;
        let mut retry: ::core::ffi::c_int = !supplemental as ::core::ffi::c_int;
        let mut start_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        let mut timeout: *mut timeval = ::core::ptr::null_mut::<timeval>();
        let mut began_blocked: bool = (*sslsock).s.is_blocked;
        let mut has_timeout: bool = false_0 != 0;
        let mut nr_bytes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if count > INT_MAX as size_t {
            count = INT_MAX as size_t;
        }
        if php_zend_type_core::value_is_nonzero(began_blocked as ::core::ffi::c_int) && !supplemental {
            timeout = &raw mut (*sslsock).s.timeout;
        }
        if php_zend_type_core::ptr_is_present(timeout.is_null()) || php_zend_type_core::value_is_nonzero(supplemental as ::core::ffi::c_int) {
            php_openssl_set_blocking(sslsock, 0 as ::core::ffi::c_int);
        }
        if !(*sslsock).s.is_blocked && php_zend_type_core::ptr_is_present(timeout.is_null())
            && (php_zend_type_core::value_is_positive((*timeout).tv_sec)
                || php_zend_type_core::value_is_zero((*timeout).tv_sec) && php_zend_type_core::value_is_nonzero((*timeout).tv_usec))
        {
            has_timeout = true_0 != 0;
            gettimeofday(&raw mut start_time, NULL_0);
        }
        loop {
            let mut cur_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut elapsed_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut left_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            if has_timeout {
                gettimeofday(&raw mut cur_time, NULL_0);
                elapsed_time = php_openssl_subtract_timeval(cur_time, start_time);
                if php_openssl_compare_timeval(elapsed_time, *timeout)
                    > 0 as ::core::ffi::c_int
                {
                    if began_blocked {
                        php_openssl_set_blocking(sslsock, 1 as ::core::ffi::c_int);
                    }
                    (*sslsock).s.timeout_event = true_0 != 0;
                    return -(1 as ::core::ffi::c_int) as ssize_t;
                }
            }
            ERR_clear_error();
            if php_zend_type_core::value_is_nonzero(read) {
                nr_bytes = SSL_read(
                    (*sslsock).ssl_handle,
                    buf as *mut ::core::ffi::c_void,
                    count as ::core::ffi::c_int,
                );
                if php_zend_type_core::ptr_is_present((*sslsock).reneg.is_null()) && (*(*sslsock).reneg).should_close != 0 {
                    php_stream_xport_shutdown(
                        stream,
                        SHUT_RDWR as ::core::ffi::c_int as stream_shutdown_t,
                    );
                    nr_bytes = 0 as ::core::ffi::c_int;
                    (*stream).set_eof(1 as uint16_t as uint16_t);
                    break;
                }
            } else {
                nr_bytes = SSL_write(
                    (*sslsock).ssl_handle,
                    buf as *const ::core::ffi::c_void,
                    count as ::core::ffi::c_int,
                );
            }
            if has_timeout {
                left_time = php_openssl_subtract_timeval(*timeout, elapsed_time);
            }
            if nr_bytes <= 0 as ::core::ffi::c_int {
                let mut err: ::core::ffi::c_int = SSL_get_error(
                    (*sslsock).ssl_handle,
                    nr_bytes,
                );
                retry = php_openssl_handle_ssl_error(
                    stream,
                    nr_bytes,
                    0 as ::core::ffi::c_int != 0,
                );
                if *__errno_location() == EAGAIN && err == SSL_ERROR_WANT_READ
                    && php_zend_type_core::value_is_nonzero(read)
                {
                    retry = 1 as ::core::ffi::c_int;
                }
                if *__errno_location() == EAGAIN && err == SSL_ERROR_WANT_WRITE
                    && read == 0 as ::core::ffi::c_int
                {
                    retry = 1 as ::core::ffi::c_int;
                }
                if php_zend_type_core::value_is_nonzero(read) {
                    (*stream)
                        .set_eof(
                            (retry == 0 as ::core::ffi::c_int
                                && err != SSL_ERROR_WANT_READ && err != SSL_ERROR_WANT_WRITE
                                && SSL_pending((*sslsock).ssl_handle) == 0)
                                as ::core::ffi::c_int as uint16_t as uint16_t,
                        );
                }
                if php_zend_type_core::value_is_zero(began_blocked as ::core::ffi::c_int)
                    || php_zend_type_core::value_is_nonzero(supplemental as ::core::ffi::c_int)
                {
                    break;
                }
                if php_zend_type_core::value_is_nonzero(retry) {
                    if php_zend_type_core::value_is_nonzero(read) {
                        php_pollfd_for(
                            (*sslsock).s.socket,
                            if err == SSL_ERROR_WANT_WRITE {
                                POLLOUT | POLLPRI
                            } else {
                                POLLIN | POLLPRI
                            },
                            if php_zend_type_core::value_is_nonzero(has_timeout as ::core::ffi::c_int) {
                                &raw mut left_time
                            } else {
                                ::core::ptr::null_mut::<timeval>()
                            },
                        );
                    } else {
                        php_pollfd_for(
                            (*sslsock).s.socket,
                            if err == SSL_ERROR_WANT_READ {
                                POLLIN | POLLPRI
                            } else {
                                POLLOUT | POLLPRI
                            },
                            if php_zend_type_core::value_is_nonzero(has_timeout as ::core::ffi::c_int) {
                                &raw mut left_time
                            } else {
                                ::core::ptr::null_mut::<timeval>()
                            },
                        );
                    }
                }
            } else {
                let mut err_0: ::core::ffi::c_int = SSL_get_error(
                    (*sslsock).ssl_handle,
                    nr_bytes,
                );
                if err_0 == SSL_ERROR_NONE {
                    break;
                }
                if began_blocked {
                    if php_zend_type_core::value_is_nonzero(read) {
                        php_pollfd_for(
                            (*sslsock).s.socket,
                            if err_0 == SSL_ERROR_WANT_WRITE {
                                POLLOUT | POLLPRI
                            } else {
                                POLLIN | POLLPRI
                            },
                            if php_zend_type_core::value_is_nonzero(has_timeout as ::core::ffi::c_int) {
                                &raw mut left_time
                            } else {
                                ::core::ptr::null_mut::<timeval>()
                            },
                        );
                    } else {
                        php_pollfd_for(
                            (*sslsock).s.socket,
                            if err_0 == SSL_ERROR_WANT_READ {
                                POLLIN | POLLPRI
                            } else {
                                POLLOUT | POLLPRI
                            },
                            if php_zend_type_core::value_is_nonzero(has_timeout as ::core::ffi::c_int) {
                                &raw mut left_time
                            } else {
                                ::core::ptr::null_mut::<timeval>()
                            },
                        );
                    }
                }
            }
            if !(php_zend_type_core::value_is_nonzero(retry)) {
                break;
            }
        }
        if nr_bytes > 0 as ::core::ffi::c_int {
            if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context)
                .is_null()
                && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier
                    .is_null()
                && (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context)).notifier).mask & PHP_STREAM_NOTIFIER_PROGRESS != 0
            {
                let ref mut fresh2 = (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier)
                    .progress;
                *fresh2 = (*fresh2).wrapping_add(nr_bytes as size_t);
                let ref mut fresh3 = (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier)
                    .progress_max;
                *fresh3 = (*fresh3).wrapping_add(0 as size_t);
                if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context)
                    .is_null()
                    && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context))
                        .notifier
                        .is_null()
                {
                    php_stream_notification_notify(
                        (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                            (*(*stream).ctx).ptr
                        } else {
                            ::core::ptr::null_mut::<::core::ffi::c_void>()
                        }) as *mut php_stream_context,
                        PHP_STREAM_NOTIFY_PROGRESS,
                        PHP_STREAM_NOTIFY_SEVERITY_INFO,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        0 as ::core::ffi::c_int,
                        (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                            (*(*stream).ctx).ptr
                        } else {
                            ::core::ptr::null_mut::<::core::ffi::c_void>()
                        }) as *mut php_stream_context))
                            .notifier)
                            .progress,
                        (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                            (*(*stream).ctx).ptr
                        } else {
                            ::core::ptr::null_mut::<::core::ffi::c_void>()
                        }) as *mut php_stream_context))
                            .notifier)
                            .progress_max,
                        NULL_0,
                    );
                }
            }
        }
        if began_blocked {
            php_openssl_set_blocking(sslsock, 1 as ::core::ffi::c_int);
        }
        return (if 0 as ::core::ffi::c_int > nr_bytes {
            0 as ::core::ffi::c_int
        } else {
            nr_bytes
        }) as ssize_t;
    } else {
        let mut nr_bytes_0: size_t = 0 as size_t;
        if php_zend_type_core::value_is_nonzero(read) {
            nr_bytes_0 = php_stream_socket_ops
                .read
                .expect("non-null function pointer")(stream, buf, count) as size_t;
        } else {
            nr_bytes_0 = php_stream_socket_ops
                .write
                .expect("non-null function pointer")(stream, buf, count) as size_t;
        }
        return nr_bytes_0 as ssize_t;
    };
}
unsafe extern "C" fn php_openssl_subtract_timeval(
    mut a: timeval,
    mut b: timeval,
) -> timeval {
    let mut difference: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    difference.tv_sec = a.tv_sec - b.tv_sec;
    difference.tv_usec = a.tv_usec - b.tv_usec;
    if a.tv_usec < b.tv_usec {
        difference.tv_sec -= 1 as ::core::ffi::c_long;
        difference.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    return difference;
}
unsafe extern "C" fn php_openssl_compare_timeval(
    mut a: timeval,
    mut b: timeval,
) -> ::core::ffi::c_int {
    if a.tv_sec > b.tv_sec || a.tv_sec == b.tv_sec && a.tv_usec > b.tv_usec {
        return 1 as ::core::ffi::c_int
    } else if a.tv_sec == b.tv_sec && a.tv_usec == b.tv_usec {
        return 0 as ::core::ffi::c_int
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn php_openssl_sockop_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut sslsock: *mut php_openssl_netstream_data_t = (*stream).abstract_0
        as *mut php_openssl_netstream_data_t;
    let mut i: ::core::ffi::c_uint = 0;
    if php_zend_type_core::value_is_nonzero(close_handle) {
        if php_zend_type_core::value_is_nonzero((*sslsock).ssl_active) {
            SSL_shutdown((*sslsock).ssl_handle);
            (*sslsock).ssl_active = 0 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present((*sslsock).ssl_handle.is_null()) {
            SSL_free((*sslsock).ssl_handle);
            (*sslsock).ssl_handle = ::core::ptr::null_mut::<SSL>();
        }
        if php_zend_type_core::ptr_is_present((*sslsock).ctx.is_null()) {
            SSL_CTX_free((*sslsock).ctx);
            (*sslsock).ctx = ::core::ptr::null_mut::<SSL_CTX>();
        }
        if php_zend_type_core::ptr_is_present((*sslsock).alpn_ctx.data.is_null()) {
            if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                free((*sslsock).alpn_ctx.data as *mut ::core::ffi::c_void);
            } else {
                _efree((*sslsock).alpn_ctx.data as *mut ::core::ffi::c_void);
            };
        }
        if (*sslsock).s.socket != SOCK_ERR {
            close((*sslsock).s.socket as ::core::ffi::c_int);
            (*sslsock).s.socket = SOCK_ERR as php_socket_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*sslsock).sni_certs.is_null()) {
        i = 0 as ::core::ffi::c_uint;
        while i < (*sslsock).sni_cert_count {
            if !(*(*sslsock).sni_certs.offset(i as isize)).ctx.is_null() {
                SSL_CTX_free((*(*sslsock).sni_certs.offset(i as isize)).ctx);
                if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                    free(
                        (*(*sslsock).sni_certs.offset(i as isize)).name
                            as *mut ::core::ffi::c_void,
                    );
                } else {
                    _efree(
                        (*(*sslsock).sni_certs.offset(i as isize)).name
                            as *mut ::core::ffi::c_void,
                    );
                };
            }
            i = i.wrapping_add(1);
        }
        if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
            free((*sslsock).sni_certs as *mut ::core::ffi::c_void);
        } else {
            _efree((*sslsock).sni_certs as *mut ::core::ffi::c_void);
        };
        (*sslsock).sni_certs = ::core::ptr::null_mut::<php_openssl_sni_cert_t>();
    }
    if php_zend_type_core::ptr_is_present((*sslsock).url_name.is_null()) {
        if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
            free((*sslsock).url_name as *mut ::core::ffi::c_void);
        } else {
            _efree((*sslsock).url_name as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::ptr_is_present((*sslsock).reneg.is_null()) {
        if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
            free((*sslsock).reneg as *mut ::core::ffi::c_void);
        } else {
            _efree((*sslsock).reneg as *mut ::core::ffi::c_void);
        };
    }
    if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
        free(sslsock as *mut ::core::ffi::c_void);
    } else {
        _efree(sslsock as *mut ::core::ffi::c_void);
    };
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_openssl_sockop_flush(
    mut stream: *mut php_stream,
) -> ::core::ffi::c_int {
    return php_stream_socket_ops.flush.expect("non-null function pointer")(stream);
}
unsafe extern "C" fn php_openssl_sockop_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    return php_stream_socket_ops.stat.expect("non-null function pointer")(stream, ssb);
}
#[inline]
unsafe extern "C" fn php_openssl_tcp_sockop_accept(
    mut stream: *mut php_stream,
    mut sock: *mut php_openssl_netstream_data_t,
    mut xparam: *mut php_stream_xport_param,
) -> ::core::ffi::c_int {
    let mut clisock: php_socket_t = 0;
    let mut nodelay: bool = 0 as ::core::ffi::c_int != 0;
    let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
    (*xparam).outputs.client = ::core::ptr::null_mut::<php_stream>();
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
        as *mut php_stream_context)
        .is_null()
        && {
            tmpzval = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) { (*(*stream).ctx).ptr } else { NULL_0 })
                    as *mut php_stream_context,
                b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                b"tcp_nodelay\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        } && php_zend_type_core::value_is_nonzero(zend_is_true(tmpzval) as ::core::ffi::c_int)
    {
        nodelay = 1 as ::core::ffi::c_int != 0;
    }
    clisock = php_network_accept_incoming(
        (*sock).s.socket,
        if php_zend_type_core::value_is_nonzero((*xparam).want_textaddr() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.textaddr
        } else {
            ::core::ptr::null_mut::<*mut zend_string>()
        },
        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.addr
        } else {
            ::core::ptr::null_mut::<*mut sockaddr>()
        },
        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.addrlen
        } else {
            ::core::ptr::null_mut::<socklen_t>()
        },
        (*xparam).inputs.timeout,
        if php_zend_type_core::value_is_nonzero((*xparam).want_errortext() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.error_text
        } else {
            ::core::ptr::null_mut::<*mut zend_string>()
        },
        &raw mut (*xparam).outputs.error_code,
        nodelay as ::core::ffi::c_int,
    );
    if clisock != SOCK_ERR {
        let mut clisockdata: *mut php_openssl_netstream_data_t = (if 0 != 0 {
            if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 8 as usize
            {
                _emalloc_8()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t,
                )
            } else {
                _emalloc_huge(
                    ::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t,
                )
            }
        } else {
            _emalloc(::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t)
        }) as *mut php_openssl_netstream_data_t;
        memset(
            clisockdata as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t,
        );
        memcpy(
            clisockdata as *mut ::core::ffi::c_void,
            sock as *const ::core::ffi::c_void,
            ::core::mem::size_of::<php_netstream_data_t>() as size_t,
        );
        (*clisockdata).s.socket = clisock;
        (*clisockdata).s.is_blocked = true_0 != 0;
        (*xparam).outputs.client = _php_stream_alloc(
            (*stream).ops,
            clisockdata as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present((*xparam).outputs.client.is_null()) {
            (*(*xparam).outputs.client).ctx = (*stream).ctx;
            if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                zend_gc_addref(&raw mut (*(*stream).ctx).gc);
            }
        }
        if php_zend_type_core::ptr_is_present((*xparam).outputs.client.is_null()) && php_zend_type_core::value_is_nonzero((*sock).enable_on_connect) {
            (*sock).method = ::core::mem::transmute::<
                ::core::ffi::c_uint,
                php_stream_xport_crypt_method_t,
            >(
                (*sock).method as ::core::ffi::c_uint
                    & !STREAM_CRYPTO_IS_CLIENT as ::core::ffi::c_uint,
            );
            (*clisockdata).method = (*sock).method;
            if php_stream_xport_crypto_setup(
                (*xparam).outputs.client,
                (*clisockdata).method,
                ::core::ptr::null_mut::<php_stream>(),
            ) < 0 as ::core::ffi::c_int
                || php_stream_xport_crypto_enable(
                    (*xparam).outputs.client,
                    1 as ::core::ffi::c_int,
                ) < 0 as ::core::ffi::c_int
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Failed to enable crypto\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                _php_stream_free((*xparam).outputs.client, PHP_STREAM_FREE_CLOSE);
                (*xparam).outputs.client = ::core::ptr::null_mut::<php_stream>();
                (*xparam).outputs.returncode = -(1 as ::core::ffi::c_int);
                if (*xparam).want_errortext() != 0 {
                    if php_zend_type_core::ptr_is_present((*xparam).outputs.error_text.is_null()) {
                        zend_string_free(
                            (*xparam).outputs.error_text as *mut zend_string,
                        );
                    }
                    (*xparam).outputs.error_text = zend_string_init(
                        b"Cannot enable crypto\0" as *const u8
                            as *const ::core::ffi::c_char,
                        strlen(
                            b"Cannot enable crypto\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
            }
        }
    }
    return if php_zend_type_core::ptr_is_absent((*xparam).outputs.client.is_null()) {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn php_openssl_sockop_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut sslsock: *mut php_openssl_netstream_data_t = (*stream).abstract_0
        as *mut php_openssl_netstream_data_t;
    let mut cparam: *mut php_stream_xport_crypto_param = ptrparam
        as *mut php_stream_xport_crypto_param;
    let mut xparam: *mut php_stream_xport_param = ptrparam
        as *mut php_stream_xport_param;
    match option {
        PHP_STREAM_OPTION_META_DATA_API => {
            if php_zend_type_core::value_is_nonzero((*sslsock).ssl_active) {
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut proto_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut cipher: *const SSL_CIPHER = ::core::ptr::null::<SSL_CIPHER>();
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z: *mut zval = &raw mut tmp;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                match SSL_version((*sslsock).ssl_handle) {
                    TLS1_3_VERSION => {
                        proto_str = b"TLSv1.3\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    }
                    TLS1_2_VERSION => {
                        proto_str = b"TLSv1.2\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    }
                    TLS1_1_VERSION => {
                        proto_str = b"TLSv1.1\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    }
                    TLS1_VERSION => {
                        proto_str = b"TLSv1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    }
                    _ => {
                        proto_str = b"UNKNOWN\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    }
                }
                cipher = SSL_get_current_cipher((*sslsock).ssl_handle);
                add_assoc_string(
                    &raw mut tmp,
                    b"protocol\0" as *const u8 as *const ::core::ffi::c_char,
                    proto_str,
                );
                add_assoc_string(
                    &raw mut tmp,
                    b"cipher_name\0" as *const u8 as *const ::core::ffi::c_char,
                    SSL_CIPHER_get_name(cipher) as *mut ::core::ffi::c_char,
                );
                add_assoc_long(
                    &raw mut tmp,
                    b"cipher_bits\0" as *const u8 as *const ::core::ffi::c_char,
                    SSL_CIPHER_get_bits(
                        cipher,
                        ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    ) as zend_long,
                );
                add_assoc_string(
                    &raw mut tmp,
                    b"cipher_version\0" as *const u8 as *const ::core::ffi::c_char,
                    SSL_CIPHER_get_version(cipher),
                );
                let mut alpn_proto: *const ::core::ffi::c_uchar = ::core::ptr::null::<
                    ::core::ffi::c_uchar,
                >();
                let mut alpn_proto_len: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                SSL_get0_alpn_selected(
                    (*sslsock).ssl_handle,
                    &raw mut alpn_proto,
                    &raw mut alpn_proto_len,
                );
                if php_zend_type_core::ptr_is_present(alpn_proto.is_null()) {
                    add_assoc_stringl(
                        &raw mut tmp,
                        b"alpn_protocol\0" as *const u8 as *const ::core::ffi::c_char,
                        alpn_proto as *mut ::core::ffi::c_char,
                        alpn_proto_len as size_t,
                    );
                }
                add_assoc_zval(
                    ptrparam as *mut zval,
                    b"crypto\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut tmp,
                );
            }
            add_assoc_bool(
                ptrparam as *mut zval,
                b"timed_out\0" as *const u8 as *const ::core::ffi::c_char,
                (*sslsock).s.timeout_event,
            );
            add_assoc_bool(
                ptrparam as *mut zval,
                b"blocked\0" as *const u8 as *const ::core::ffi::c_char,
                (*sslsock).s.is_blocked,
            );
            add_assoc_bool(
                ptrparam as *mut zval,
                b"eof\0" as *const u8 as *const ::core::ffi::c_char,
                (*stream).eof() != 0,
            );
            return PHP_STREAM_OPTION_RETURN_OK;
        }
        PHP_STREAM_OPTION_CHECK_LIVENESS => {
            let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut buf: ::core::ffi::c_char = 0;
            let mut alive: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            if value == -(1 as ::core::ffi::c_int) {
                if (*sslsock).s.timeout.tv_sec == -(1 as ::core::ffi::c_int) as __time_t
                {
                    tv.tv_sec = file_globals.default_socket_timeout as time_t
                        as __time_t;
                    tv.tv_usec = 0 as __suseconds_t;
                } else {
                    tv = (*sslsock).connect_timeout;
                }
            } else {
                tv.tv_sec = value as __time_t;
                tv.tv_usec = 0 as __suseconds_t;
            }
            if (*sslsock).s.socket == -(1 as ::core::ffi::c_int) {
                alive = 0 as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_zero((*sslsock).ssl_active) && value == 0 as ::core::ffi::c_int
                && php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_IO as uint32_t)
                && (php_zend_type_core::value_is_nonzero(MSG_DONTWAIT as ::core::ffi::c_int)
                    || !(*sslsock).s.is_blocked)
                || php_pollfd_for(
                    (*sslsock).s.socket,
                    PHP_POLLREADABLE | POLLPRI,
                    &raw mut tv,
                ) > 0 as ::core::ffi::c_int
            {
                if php_zend_type_core::value_is_nonzero((*sslsock).ssl_active) {
                    let mut retry: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                    let mut start_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
                    let mut timeout: *mut timeval = ::core::ptr::null_mut::<timeval>();
                    let mut began_blocked: bool = (*sslsock).s.is_blocked;
                    let mut has_timeout: bool = false_0 != 0;
                    if began_blocked {
                        timeout = &raw mut tv;
                    }
                    if php_zend_type_core::ptr_is_present(timeout.is_null()) {
                        php_openssl_set_blocking(sslsock, 0 as ::core::ffi::c_int);
                    }
                    if !(*sslsock).s.is_blocked && php_zend_type_core::ptr_is_present(timeout.is_null())
                        && (php_zend_type_core::value_is_positive((*timeout).tv_sec)
                            || php_zend_type_core::value_is_zero((*timeout).tv_sec)
                                && php_zend_type_core::value_is_nonzero((*timeout).tv_usec))
                    {
                        has_timeout = true_0 != 0;
                        gettimeofday(&raw mut start_time, NULL_0);
                    }
                    loop {
                        let mut cur_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
                        let mut elapsed_time: timeval = timeval {
                            tv_sec: 0,
                            tv_usec: 0,
                        };
                        let mut left_time: timeval = timeval { tv_sec: 0, tv_usec: 0 };
                        if has_timeout {
                            gettimeofday(&raw mut cur_time, NULL_0);
                            elapsed_time = php_openssl_subtract_timeval(
                                cur_time,
                                start_time,
                            );
                            if php_openssl_compare_timeval(elapsed_time, *timeout)
                                > 0 as ::core::ffi::c_int
                            {
                                if began_blocked {
                                    php_openssl_set_blocking(sslsock, 1 as ::core::ffi::c_int);
                                }
                                (*sslsock).s.timeout_event = true_0 != 0;
                                return PHP_STREAM_OPTION_RETURN_ERR;
                            }
                        }
                        let mut n: ::core::ffi::c_int = SSL_peek(
                            (*sslsock).ssl_handle,
                            &raw mut buf as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_char>()
                                as ::core::ffi::c_int,
                        );
                        if n <= 0 as ::core::ffi::c_int {
                            let mut err: ::core::ffi::c_int = SSL_get_error(
                                (*sslsock).ssl_handle,
                                n,
                            );
                            match err {
                                SSL_ERROR_SYSCALL => {
                                    retry = (*__errno_location() == EAGAIN)
                                        as ::core::ffi::c_int;
                                }
                                SSL_ERROR_WANT_READ | SSL_ERROR_WANT_WRITE => {
                                    retry = 1 as ::core::ffi::c_int;
                                }
                                _ => {
                                    retry = 0 as ::core::ffi::c_int;
                                }
                            }
                            if !began_blocked || !has_timeout {
                                alive = retry;
                                break;
                            } else if php_zend_type_core::value_is_nonzero(retry) {
                                left_time = php_openssl_subtract_timeval(
                                    *timeout,
                                    elapsed_time,
                                );
                                if php_pollfd_for(
                                    (*sslsock).s.socket,
                                    PHP_POLLREADABLE | POLLPRI | POLLOUT,
                                    (if php_zend_type_core::value_is_nonzero(has_timeout as ::core::ffi::c_int) {
                                        &raw mut left_time
                                    } else {
                                        ::core::ptr::null_mut::<timeval>()
                                    }),
                                ) <= 0 as ::core::ffi::c_int
                                {
                                    retry = 0 as ::core::ffi::c_int;
                                    alive = 0 as ::core::ffi::c_int;
                                }
                            }
                        } else {
                            retry = 0 as ::core::ffi::c_int;
                            alive = 1 as ::core::ffi::c_int;
                        }
                        if !(php_zend_type_core::value_is_nonzero(retry)) {
                            break;
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(began_blocked as ::core::ffi::c_int)
                        && !(*sslsock).s.is_blocked
                    {
                        php_openssl_set_blocking(sslsock, 1 as ::core::ffi::c_int);
                    }
                } else {
                    let mut ret: ssize_t = 0;
                    ret = recv(
                        (*sslsock).s.socket as ::core::ffi::c_int,
                        &raw mut buf as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        MSG_PEEK as ::core::ffi::c_int
                            | MSG_DONTWAIT as ::core::ffi::c_int,
                    );
                    if 0 as ssize_t == ret {
                        alive = 0 as ::core::ffi::c_int;
                    } else if 0 as ssize_t > ret {
                        let mut err_0: ::core::ffi::c_int = *__errno_location();
                        if err_0 != EWOULDBLOCK && err_0 != EMSGSIZE && err_0 != EAGAIN {
                            alive = 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
            return if php_zend_type_core::value_is_nonzero(alive) {
                PHP_STREAM_OPTION_RETURN_OK
            } else {
                PHP_STREAM_OPTION_RETURN_ERR
            };
        }
        PHP_STREAM_OPTION_CRYPTO_API => {
            match (*cparam).op as ::core::ffi::c_uint {
                0 => {
                    (*cparam).outputs.returncode = php_openssl_setup_crypto(
                        stream,
                        sslsock,
                        cparam,
                    ) as ::core::ffi::c_int;
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                1 => {
                    (*cparam).outputs.returncode = php_openssl_enable_crypto(
                        stream,
                        sslsock,
                        cparam,
                    );
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                _ => {}
            }
        }
        PHP_STREAM_OPTION_XPORT_API => {
            match (*xparam).op as ::core::ffi::c_uint {
                1 | 4 => {
                    php_stream_socket_ops
                        .set_option
                        .expect(
                            "non-null function pointer",
                        )(stream, option, value, ptrparam);
                    if php_zend_type_core::value_is_nonzero((*sslsock).enable_on_connect)
                        && ((*xparam).outputs.returncode == 0 as ::core::ffi::c_int
                            || (*xparam).op as ::core::ffi::c_uint
                                == STREAM_XPORT_OP_CONNECT_ASYNC as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                && (*xparam).outputs.returncode == 1 as ::core::ffi::c_int
                                && (*xparam).outputs.error_code == EINPROGRESS)
                    {
                        if php_stream_xport_crypto_setup(
                            stream,
                            (*sslsock).method,
                            ::core::ptr::null_mut::<php_stream>(),
                        ) < 0 as ::core::ffi::c_int
                            || php_stream_xport_crypto_enable(
                                stream,
                                1 as ::core::ffi::c_int,
                            ) < 0 as ::core::ffi::c_int
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Failed to enable crypto\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            (*xparam).outputs.returncode = -(1 as ::core::ffi::c_int);
                        }
                    }
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                3 => {
                    (*xparam).outputs.returncode = php_openssl_tcp_sockop_accept(
                        stream,
                        sslsock,
                        xparam,
                    );
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                _ => {}
            }
        }
        _ => {}
    }
    return php_stream_socket_ops
        .set_option
        .expect("non-null function pointer")(stream, option, value, ptrparam);
}
unsafe extern "C" fn php_openssl_sockop_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut sslsock: *mut php_openssl_netstream_data_t = (*stream).abstract_0
        as *mut php_openssl_netstream_data_t;
    match castas {
        PHP_STREAM_AS_STDIO => {
            if php_zend_type_core::value_is_nonzero((*sslsock).ssl_active) {
                return FAILURE as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                *ret = fdopen(
                    (*sslsock).s.socket as ::core::ffi::c_int,
                    &raw mut (*stream).mode as *mut ::core::ffi::c_char,
                ) as *mut ::core::ffi::c_void;
                if php_zend_type_core::ptr_is_present((*ret).is_null()) {
                    return SUCCESS as ::core::ffi::c_int;
                }
                return FAILURE as ::core::ffi::c_int;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        PHP_STREAM_AS_FD_FOR_SELECT => {
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                let mut pending: size_t = 0;
                if (*stream).writepos == (*stream).readpos && php_zend_type_core::value_is_nonzero((*sslsock).ssl_active)
                    && {
                        pending = SSL_pending((*sslsock).ssl_handle) as size_t;
                        php_zend_type_core::value_is_positive(pending)
                    }
                {
                    _php_stream_fill_read_buffer(
                        stream,
                        if pending < (*stream).chunk_size {
                            pending
                        } else {
                            (*stream).chunk_size
                        },
                    );
                }
                *(ret as *mut php_socket_t) = (*sslsock).s.socket;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        PHP_STREAM_AS_FD | PHP_STREAM_AS_SOCKETD => {
            if php_zend_type_core::value_is_nonzero((*sslsock).ssl_active) {
                return FAILURE as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                *(ret as *mut php_socket_t) = (*sslsock).s.socket;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        _ => return FAILURE as ::core::ffi::c_int,
    };
}
static mut php_openssl_socket_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_openssl_sockop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_openssl_sockop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_openssl_sockop_close
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_openssl_sockop_flush
                as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"tcp_socket/ssl\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: Some(
            php_openssl_sockop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_openssl_sockop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_openssl_sockop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
unsafe extern "C" fn php_openssl_get_crypto_method(
    mut ctx: *mut php_stream_context,
    mut crypto_method: zend_long,
) -> zend_long {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(ctx.is_null())
        && {
            val = php_stream_context_get_option(
                ctx,
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                b"crypto_method\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(val.is_null())
        }
    {
        crypto_method = zval_get_long(val);
        crypto_method |= STREAM_CRYPTO_IS_CLIENT as zend_long;
    }
    return crypto_method;
}
unsafe extern "C" fn php_openssl_get_url_name(
    mut resourcename: *const ::core::ffi::c_char,
    mut resourcenamelen: size_t,
    mut is_persistent: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_absent(resourcename.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut uri_parser: *const php_uri_parser = php_stream_context_get_uri_parser(
        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
        context,
    ) as *const php_uri_parser;
    if php_zend_type_core::ptr_is_absent(uri_parser.is_null()) {
        zend_value_error(
            b"%s(): Provided stream context has invalid value for the \"uri_parser_class\" option\0"
                as *const u8 as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut internal_uri: *mut php_uri_internal = php_uri_parse(
        uri_parser,
        resourcename,
        resourcenamelen,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(internal_uri.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut url_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut host_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result: zend_result = php_uri_get_host(
        internal_uri,
        PHP_URI_COMPONENT_READ_MODE_RAW,
        &raw mut host_zv,
    );
    if result as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        && zval_get_type(&raw mut host_zv) as ::core::ffi::c_int == IS_STRING
    {
        let mut host: *const ::core::ffi::c_char = &raw mut (*host_zv.value.str_0).val
            as *mut ::core::ffi::c_char;
        let mut len: size_t = (*host_zv.value.str_0).len;
        while php_zend_type_core::value_is_nonzero(len)
            && *host.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '.' as i32
        {
            len = len.wrapping_sub(1);
        }
        if php_zend_type_core::value_is_nonzero(len) {
            url_name = if php_zend_type_core::value_is_nonzero(is_persistent) {
                zend_strndup(host, len)
            } else {
                _estrndup(host, len)
            };
        }
    }
    php_uri_free(internal_uri);
    zval_ptr_dtor(&raw mut host_zv);
    return url_name;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_ssl_socket_factory(
    mut proto: *const ::core::ffi::c_char,
    mut protolen: size_t,
    mut resourcename: *const ::core::ffi::c_char,
    mut resourcenamelen: size_t,
    mut persistent_id: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut timeout: *mut timeval,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut sslsock: *mut php_openssl_netstream_data_t = ::core::ptr::null_mut::<
        php_openssl_netstream_data_t,
    >();
    sslsock = (if if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        __zend_malloc(::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize <= 8 as usize
        {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_openssl_netstream_data_t>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                ::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t,
            )
        } else {
            _emalloc_huge(
                ::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t,
            )
        }
    } else {
        _emalloc(::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t)
    }) as *mut php_openssl_netstream_data_t;
    memset(
        sslsock as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_openssl_netstream_data_t>() as size_t,
    );
    (*sslsock).s.is_blocked = true_0 != 0;
    (*sslsock).s.timeout.tv_sec = file_globals.default_socket_timeout as time_t
        as __time_t;
    (*sslsock).s.timeout.tv_usec = 0 as __suseconds_t;
    (*sslsock).connect_timeout.tv_sec = (*timeout).tv_sec;
    (*sslsock).connect_timeout.tv_usec = (*timeout).tv_usec;
    (*sslsock).s.socket = -(1 as ::core::ffi::c_int) as php_socket_t;
    (*sslsock).ctx = ::core::ptr::null_mut::<SSL_CTX>();
    stream = _php_stream_alloc(
        &raw const php_openssl_socket_ops,
        sslsock as *mut ::core::ffi::c_void,
        persistent_id,
        b"r+\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        if if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            free(sslsock as *mut ::core::ffi::c_void);
        } else {
            _efree(sslsock as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream>();
    }
    if strncmp(proto, b"ssl\0" as *const u8 as *const ::core::ffi::c_char, protolen)
        == 0 as ::core::ffi::c_int
    {
        (*sslsock).enable_on_connect = 1 as ::core::ffi::c_int;
        (*sslsock).method = php_openssl_get_crypto_method(
            context,
            STREAM_CRYPTO_METHOD_TLS_ANY_CLIENT as ::core::ffi::c_int as zend_long,
        ) as php_stream_xport_crypt_method_t;
    } else if strncmp(
        proto,
        b"sslv2\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SSLv2 unavailable in this PHP version\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        return ::core::ptr::null_mut::<php_stream>();
    } else if strncmp(
        proto,
        b"sslv3\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SSLv3 support is not compiled into the OpenSSL library against which PHP is linked\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        return ::core::ptr::null_mut::<php_stream>();
    } else if strncmp(
        proto,
        b"tls\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        (*sslsock).enable_on_connect = 1 as ::core::ffi::c_int;
        (*sslsock).method = php_openssl_get_crypto_method(
            context,
            STREAM_CRYPTO_METHOD_TLS_ANY_CLIENT as ::core::ffi::c_int as zend_long,
        ) as php_stream_xport_crypt_method_t;
    } else if strncmp(
        proto,
        b"tlsv1.0\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        (*sslsock).enable_on_connect = 1 as ::core::ffi::c_int;
        (*sslsock).method = STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT;
    } else if strncmp(
        proto,
        b"tlsv1.1\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        (*sslsock).enable_on_connect = 1 as ::core::ffi::c_int;
        (*sslsock).method = STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT;
    } else if strncmp(
        proto,
        b"tlsv1.2\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        (*sslsock).enable_on_connect = 1 as ::core::ffi::c_int;
        (*sslsock).method = STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT;
    } else if strncmp(
        proto,
        b"tlsv1.3\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        (*sslsock).enable_on_connect = 1 as ::core::ffi::c_int;
        (*sslsock).method = STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT;
    }
    (*sslsock).url_name = php_openssl_get_url_name(
        resourcename,
        resourcenamelen,
        php_zend_type_core::ptr_is_present(persistent_id.is_null()) as ::core::ffi::c_int,
        context,
    );
    return stream;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EMSGSIZE: ::core::ffi::c_int = 90 as ::core::ffi::c_int;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const POLLPRI: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const POLLOUT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const POLLERR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const POLLHUP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
