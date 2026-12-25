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
pub struct ASN1_ITEM_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bio_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bignum_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bignum_ctx {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bn_mont_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_cipher_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_cipher_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_md_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_pkey_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_pkey_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct x509_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct X509_crl_st {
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
pub struct x509_lookup_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct x509_lookup_method_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_CONF_VALUE {
    _private: [u8; 0],
}
#[repr(C)]
pub struct X509_req_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ossl_lib_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct engine_st {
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
pub struct X509_extension_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_X509_INFO {
    _private: [u8; 0],
}
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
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
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_null(ref_0: *mut zend_reference) -> zend_result;
    fn zend_try_assign_typed_ref_str(
        ref_0: *mut zend_reference,
        str: *mut zend_string,
    ) -> zend_result;
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn _try_convert_to_string(op: *mut zval) -> bool;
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
    fn php_openssl_store_errors();
    fn php_openssl_errors_set_mark();
    fn php_openssl_errors_restore_mark();
    fn php_openssl_check_path_ex(
        file_path: *const ::core::ffi::c_char,
        file_path_len: size_t,
        real_path: *mut ::core::ffi::c_char,
        arg_num: uint32_t,
        contains_file_protocol: bool,
        is_from_array: bool,
        option_name: *const ::core::ffi::c_char,
    ) -> bool;
    fn php_openssl_is_certificate_ce(val: *mut zval) -> bool;
    fn php_openssl_is_pkey_ce(val: *mut zval) -> bool;
    fn OPENSSL_sk_num(_: *const OPENSSL_STACK) -> ::core::ffi::c_int;
    fn OPENSSL_sk_value(
        _: *const OPENSSL_STACK,
        _: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn OPENSSL_sk_new_null() -> *mut OPENSSL_STACK;
    fn OPENSSL_sk_free(_: *mut OPENSSL_STACK);
    fn OPENSSL_sk_pop_free(
        st: *mut OPENSSL_STACK,
        func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    fn OPENSSL_sk_push(
        st: *mut OPENSSL_STACK,
        data: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn OPENSSL_sk_pop(st: *mut OPENSSL_STACK) -> *mut ::core::ffi::c_void;
    fn ASN1_STRING_length(x: *const ASN1_STRING) -> ::core::ffi::c_int;
    fn ASN1_STRING_type(x: *const ASN1_STRING) -> ::core::ffi::c_int;
    fn ASN1_STRING_get0_data(x: *const ASN1_STRING) -> *const ::core::ffi::c_uchar;
    fn ASN1_STRING_to_UTF8(
        out: *mut *mut ::core::ffi::c_uchar,
        in_0: *const ASN1_STRING,
    ) -> ::core::ffi::c_int;
    fn ASN1_STRING_set_default_mask_asc(
        p: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ASN1_item_d2i(
        val: *mut *mut ASN1_VALUE,
        in_0: *mut *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_long,
        it: *const ASN1_ITEM,
    ) -> *mut ASN1_VALUE;
    fn ERR_set_mark() -> ::core::ffi::c_int;
    fn ERR_pop_to_mark() -> ::core::ffi::c_int;
    fn EVP_PKEY_CTX_set_rsa_keygen_bits(
        ctx: *mut EVP_PKEY_CTX,
        bits: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn mktime(__tp: *mut tm) -> time_t;
    fn X509_digest(
        data: *const X509,
        type_0: *const EVP_MD,
        md: *mut ::core::ffi::c_uchar,
        len: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn X509_dup(a: *const X509) -> *mut X509;
    fn X509_get_default_cert_area() -> *const ::core::ffi::c_char;
    fn X509_get_default_cert_dir() -> *const ::core::ffi::c_char;
    fn X509_get_default_cert_file() -> *const ::core::ffi::c_char;
    fn X509_get_default_cert_dir_env() -> *const ::core::ffi::c_char;
    fn X509_get_default_cert_file_env() -> *const ::core::ffi::c_char;
    fn X509_get_default_private_dir() -> *const ::core::ffi::c_char;
    fn X509_NAME_new() -> *mut X509_NAME;
    fn X509_NAME_free(a: *mut X509_NAME);
    fn X509_free(a: *mut X509);
    fn X509_INFO_free(a: *mut X509_INFO);
    fn X509_get_pubkey(x: *mut X509) -> *mut EVP_PKEY;
    fn X509_REQ_set_version(
        x: *mut X509_REQ,
        version: ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn X509_REQ_set_subject_name(
        req: *mut X509_REQ,
        name: *const X509_NAME,
    ) -> ::core::ffi::c_int;
    fn X509_REQ_set_pubkey(x: *mut X509_REQ, pkey: *mut EVP_PKEY) -> ::core::ffi::c_int;
    fn X509_REQ_get_attr_by_NID(
        req: *const X509_REQ,
        nid: ::core::ffi::c_int,
        lastpos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_REQ_add1_attr_by_NID(
        req: *mut X509_REQ,
        nid: ::core::ffi::c_int,
        type_0: ::core::ffi::c_int,
        bytes: *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_REQ_add1_attr_by_txt(
        req: *mut X509_REQ,
        attrname: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        bytes: *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_NAME_entry_count(name: *const X509_NAME) -> ::core::ffi::c_int;
    fn X509_NAME_get_index_by_NID(
        name: *const X509_NAME,
        nid: ::core::ffi::c_int,
        lastpos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_NAME_get_entry(
        name: *const X509_NAME,
        loc: ::core::ffi::c_int,
    ) -> *mut X509_NAME_ENTRY;
    fn X509_NAME_add_entry_by_NID(
        name: *mut X509_NAME,
        nid: ::core::ffi::c_int,
        type_0: ::core::ffi::c_int,
        bytes: *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_int,
        loc: ::core::ffi::c_int,
        set: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_NAME_add_entry_by_txt(
        name: *mut X509_NAME,
        field: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        bytes: *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_int,
        loc: ::core::ffi::c_int,
        set: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_NAME_ENTRY_get_object(ne: *const X509_NAME_ENTRY) -> *mut ASN1_OBJECT;
    fn X509_NAME_ENTRY_get_data(ne: *const X509_NAME_ENTRY) -> *mut ASN1_STRING;
    fn X509_EXTENSION_get_data(ne: *mut X509_EXTENSION) -> *mut ASN1_OCTET_STRING;
    fn RAND_bytes(
        buf: *mut ::core::ffi::c_uchar,
        num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn RAND_load_file(
        file: *const ::core::ffi::c_char,
        max_bytes: ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn RAND_write_file(file: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn RAND_file_name(
        file: *mut ::core::ffi::c_char,
        num: size_t,
    ) -> *const ::core::ffi::c_char;
    fn RAND_status() -> ::core::ffi::c_int;
    fn GENERAL_NAME_free(a: *mut GENERAL_NAME);
    fn GENERAL_NAME_print(out: *mut BIO, gen: *mut GENERAL_NAME) -> ::core::ffi::c_int;
    fn X509V3_EXT_add_nconf(
        conf: *mut CONF,
        ctx: *mut X509V3_CTX,
        section: *const ::core::ffi::c_char,
        cert: *mut X509,
    ) -> ::core::ffi::c_int;
    fn X509V3_set_nconf(ctx: *mut X509V3_CTX, conf: *mut CONF);
    fn X509V3_set_ctx(
        ctx: *mut X509V3_CTX,
        issuer: *mut X509,
        subject: *mut X509,
        req: *mut X509_REQ,
        crl: *mut X509_CRL,
        flags: ::core::ffi::c_int,
    );
    fn X509V3_EXT_get(ext: *mut X509_EXTENSION) -> *const X509V3_EXT_METHOD;
    fn NCONF_free(conf: *mut CONF);
    fn NCONF_load(
        conf: *mut CONF,
        file: *const ::core::ffi::c_char,
        eline: *mut ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn NCONF_get_section(
        conf: *const CONF,
        section: *const ::core::ffi::c_char,
    ) -> *mut stack_st_CONF_VALUE;
    fn NCONF_get_string(
        conf: *const CONF,
        group: *const ::core::ffi::c_char,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn NCONF_get_number_e(
        conf: *const CONF,
        group: *const ::core::ffi::c_char,
        name: *const ::core::ffi::c_char,
        result: *mut ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn CRYPTO_free(
        ptr: *mut ::core::ffi::c_void,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );
    fn EVP_PKEY_CTX_set_dh_paramgen_prime_len(
        ctx: *mut EVP_PKEY_CTX,
        pbits: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_CTX_set_dsa_paramgen_bits(
        ctx: *mut EVP_PKEY_CTX,
        nbits: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn X509_verify_cert(ctx: *mut X509_STORE_CTX) -> ::core::ffi::c_int;
    fn X509_STORE_new() -> *mut X509_STORE;
    fn X509_STORE_free(v: *mut X509_STORE);
    fn X509_STORE_CTX_new() -> *mut X509_STORE_CTX;
    fn X509_STORE_CTX_free(ctx: *mut X509_STORE_CTX);
    fn X509_STORE_CTX_init(
        ctx: *mut X509_STORE_CTX,
        trust_store: *mut X509_STORE,
        target: *mut X509,
        untrusted: *mut stack_st_X509,
    ) -> ::core::ffi::c_int;
    fn X509_STORE_add_lookup(
        v: *mut X509_STORE,
        m: *mut X509_LOOKUP_METHOD,
    ) -> *mut X509_LOOKUP;
    fn X509_LOOKUP_hash_dir() -> *mut X509_LOOKUP_METHOD;
    fn X509_LOOKUP_file() -> *mut X509_LOOKUP_METHOD;
    fn X509_LOOKUP_ctrl(
        ctx: *mut X509_LOOKUP,
        cmd: ::core::ffi::c_int,
        argc: *const ::core::ffi::c_char,
        argl: ::core::ffi::c_long,
        ret: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn X509_STORE_CTX_set_purpose(
        ctx: *mut X509_STORE_CTX,
        purpose: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn PEM_write_bio_PUBKEY(out: *mut BIO, x: *const EVP_PKEY) -> ::core::ffi::c_int;
    fn EVP_PKEY_CTX_set_ec_paramgen_curve_nid(
        ctx: *mut EVP_PKEY_CTX,
        nid: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_CTX_set_ec_param_enc(
        ctx: *mut EVP_PKEY_CTX,
        param_enc: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn BIO_new_file(
        filename: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut BIO;
    fn BIO_new(type_0: *const BIO_METHOD) -> *mut BIO;
    fn BIO_free(a: *mut BIO) -> ::core::ffi::c_int;
    fn BIO_write(
        b: *mut BIO,
        data: *const ::core::ffi::c_void,
        dlen: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn BIO_puts(bp: *mut BIO, buf: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn BIO_s_mem() -> *const BIO_METHOD;
    fn BIO_new_mem_buf(
        buf: *const ::core::ffi::c_void,
        len: ::core::ffi::c_int,
    ) -> *mut BIO;
    fn php_openssl_pem_read_asn1_bio_x509(in_0: *mut BIO) -> *mut X509;
    fn php_openssl_pem_read_bio_x509(in_0: *mut BIO) -> *mut X509;
    fn php_openssl_pem_read_bio_x509_req(in_0: *mut BIO) -> *mut X509_REQ;
    fn php_openssl_pem_read_bio_x509_info(in_0: *mut BIO) -> *mut stack_st_X509_INFO;
    fn php_openssl_pem_read_bio_public_key(in_0: *mut BIO) -> *mut EVP_PKEY;
    fn php_openssl_pem_read_bio_private_key(
        in_0: *mut BIO,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut EVP_PKEY;
    fn php_openssl_get_evp_cipher_from_algo(algo: zend_long) -> *const EVP_CIPHER;
    fn php_openssl_get_evp_md_by_name(name: *const ::core::ffi::c_char) -> *const EVP_MD;
    fn php_openssl_release_evp_md(md: *const EVP_MD);
    fn php_openssl_get_evp_cipher_by_name(
        name: *const ::core::ffi::c_char,
    ) -> *const EVP_CIPHER;
    fn php_openssl_release_evp_cipher(cipher: *const EVP_CIPHER);
    fn php_openssl_pkey_new_from_name(
        name: *const ::core::ffi::c_char,
        id: ::core::ffi::c_int,
    ) -> *mut EVP_PKEY_CTX;
    fn php_openssl_pkey_new_from_pkey(pkey: *mut EVP_PKEY) -> *mut EVP_PKEY_CTX;
    fn php_openssl_nconf_new() -> *mut CONF;
    static mut zend_ce_exception: *mut zend_class_entry;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn make_digest_ex(
        md5str: *mut ::core::ffi::c_char,
        digest: *const ::core::ffi::c_uchar,
        len: size_t,
    );
    fn php_base64_encode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        flags: zend_long,
    ) -> *mut zend_string;
    fn php_base64_decode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        _: bool,
    ) -> *mut zend_string;
    fn EVP_CIPHER_get_nid(cipher: *const EVP_CIPHER) -> ::core::ffi::c_int;
    fn EVP_CIPHER_get_block_size(cipher: *const EVP_CIPHER) -> ::core::ffi::c_int;
    fn EVP_CIPHER_get_key_length(cipher: *const EVP_CIPHER) -> ::core::ffi::c_int;
    fn EVP_CIPHER_get_iv_length(cipher: *const EVP_CIPHER) -> ::core::ffi::c_int;
    fn EVP_CIPHER_get_mode(cipher: *const EVP_CIPHER) -> ::core::ffi::c_int;
    fn EVP_EncryptFinal(
        ctx: *mut EVP_CIPHER_CTX,
        out: *mut ::core::ffi::c_uchar,
        outl: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_DecryptFinal(
        ctx: *mut EVP_CIPHER_CTX,
        outm: *mut ::core::ffi::c_uchar,
        outl: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_CipherInit_ex(
        ctx: *mut EVP_CIPHER_CTX,
        cipher: *const EVP_CIPHER,
        impl_0: *mut ENGINE,
        key: *const ::core::ffi::c_uchar,
        iv: *const ::core::ffi::c_uchar,
        enc: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_CipherUpdate(
        ctx: *mut EVP_CIPHER_CTX,
        out: *mut ::core::ffi::c_uchar,
        outl: *mut ::core::ffi::c_int,
        in_0: *const ::core::ffi::c_uchar,
        inl: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_CIPHER_CTX_new() -> *mut EVP_CIPHER_CTX;
    fn EVP_CIPHER_CTX_reset(c: *mut EVP_CIPHER_CTX) -> ::core::ffi::c_int;
    fn EVP_CIPHER_CTX_free(c: *mut EVP_CIPHER_CTX);
    fn EVP_CIPHER_CTX_set_key_length(
        x: *mut EVP_CIPHER_CTX,
        keylen: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_CIPHER_CTX_set_padding(
        c: *mut EVP_CIPHER_CTX,
        pad: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_CIPHER_CTX_ctrl(
        ctx: *mut EVP_CIPHER_CTX,
        type_0: ::core::ffi::c_int,
        arg: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn EVP_md_null() -> *const EVP_MD;
    fn EVP_PKEY_up_ref(pkey: *mut EVP_PKEY) -> ::core::ffi::c_int;
    fn EVP_PKEY_free(pkey: *mut EVP_PKEY);
    fn EVP_PKEY_CTX_new(pkey: *mut EVP_PKEY, e: *mut ENGINE) -> *mut EVP_PKEY_CTX;
    fn EVP_PKEY_CTX_free(ctx: *mut EVP_PKEY_CTX);
    fn EVP_PKEY_derive_init(ctx: *mut EVP_PKEY_CTX) -> ::core::ffi::c_int;
    fn EVP_PKEY_derive_set_peer(
        ctx: *mut EVP_PKEY_CTX,
        peer: *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_derive(
        ctx: *mut EVP_PKEY_CTX,
        key: *mut ::core::ffi::c_uchar,
        keylen: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_paramgen_init(ctx: *mut EVP_PKEY_CTX) -> ::core::ffi::c_int;
    fn EVP_PKEY_paramgen(
        ctx: *mut EVP_PKEY_CTX,
        ppkey: *mut *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_keygen_init(ctx: *mut EVP_PKEY_CTX) -> ::core::ffi::c_int;
    fn EVP_PKEY_keygen(
        ctx: *mut EVP_PKEY_CTX,
        ppkey: *mut *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn OBJ_NAME_do_all_sorted(
        type_0: ::core::ffi::c_int,
        fn_0: Option<
            unsafe extern "C" fn(*const OBJ_NAME, *mut ::core::ffi::c_void) -> (),
        >,
        arg: *mut ::core::ffi::c_void,
    );
    fn OBJ_nid2ln(n: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn OBJ_nid2sn(n: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn OBJ_obj2nid(o: *const ASN1_OBJECT) -> ::core::ffi::c_int;
    fn OBJ_txt2nid(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn OBJ_ln2nid(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn OBJ_sn2nid(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn OBJ_create(
        oid: *const ::core::ffi::c_char,
        sn: *const ::core::ffi::c_char,
        ln: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn OBJ_create_objects(in_0: *mut BIO) -> ::core::ffi::c_int;
    fn BN_with_flags(dest: *mut BIGNUM, b: *const BIGNUM, flags: ::core::ffi::c_int);
    fn BN_CTX_new() -> *mut BN_CTX;
    fn BN_CTX_free(c: *mut BN_CTX);
    fn BN_num_bits(a: *const BIGNUM) -> ::core::ffi::c_int;
    fn BN_new() -> *mut BIGNUM;
    fn BN_bn2bin(a: *const BIGNUM, to: *mut ::core::ffi::c_uchar) -> ::core::ffi::c_int;
    fn BN_free(a: *mut BIGNUM);
    fn BN_mod_exp_mont(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BN_CTX,
        m_ctx: *mut BN_MONT_CTX,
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
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
}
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
    pub value: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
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
pub type ASN1_ITEM = ASN1_ITEM_st;
pub type BIO = bio_st;
pub type BIGNUM = bignum_st;
pub type BN_CTX = bignum_ctx;
pub type BN_MONT_CTX = bn_mont_ctx_st;
pub type EVP_CIPHER = evp_cipher_st;
pub type EVP_CIPHER_CTX = evp_cipher_ctx_st;
pub type EVP_MD = evp_md_st;
pub type EVP_PKEY = evp_pkey_st;
pub type EVP_PKEY_CTX = evp_pkey_ctx_st;
pub type X509_ALGOR = X509_algor_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct X509_algor_st {
    pub algorithm: *mut ASN1_OBJECT,
    pub parameter: *mut ASN1_TYPE,
}
pub type X509 = x509_st;
pub type X509_CRL = X509_crl_st;
pub type X509_NAME = X509_name_st;
pub type X509_STORE = x509_store_st;
pub type X509_STORE_CTX = x509_store_ctx_st;
pub type X509_LOOKUP = x509_lookup_st;
pub type X509_LOOKUP_METHOD = x509_lookup_method_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct v3_ext_ctx {
    pub flags: ::core::ffi::c_int,
    pub issuer_cert: *mut X509,
    pub subject_cert: *mut X509,
    pub subject_req: *mut X509_REQ,
    pub crl: *mut X509_CRL,
    pub db_meth: *mut X509V3_CONF_METHOD,
    pub db: *mut ::core::ffi::c_void,
    pub issuer_pkey: *mut EVP_PKEY,
}
pub type X509V3_CONF_METHOD = X509V3_CONF_METHOD_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct X509V3_CONF_METHOD_st {
    pub get_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub get_section: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
        ) -> *mut stack_st_CONF_VALUE,
    >,
    pub free_string: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char) -> (),
    >,
    pub free_section: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut stack_st_CONF_VALUE) -> (),
    >,
}
pub type X509_REQ = X509_req_st;
pub type X509V3_CTX = v3_ext_ctx;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct conf_st {
    pub meth: *mut CONF_METHOD,
    pub meth_data: *mut ::core::ffi::c_void,
    pub data: *mut lhash_st_CONF_VALUE,
    pub flag_dollarid: ::core::ffi::c_int,
    pub flag_abspath: ::core::ffi::c_int,
    pub includedir: *mut ::core::ffi::c_char,
    pub libctx: *mut OSSL_LIB_CTX,
}
pub type OSSL_LIB_CTX = ossl_lib_ctx_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lhash_st_CONF_VALUE {
    pub dummy: lh_CONF_VALUE_dummy,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union lh_CONF_VALUE_dummy {
    pub d1: *mut ::core::ffi::c_void,
    pub d2: ::core::ffi::c_ulong,
    pub d3: ::core::ffi::c_int,
}
pub type CONF_METHOD = conf_method_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct conf_method_st {
    pub name: *const ::core::ffi::c_char,
    pub create: Option<unsafe extern "C" fn(*mut CONF_METHOD) -> *mut CONF>,
    pub init: Option<unsafe extern "C" fn(*mut CONF) -> ::core::ffi::c_int>,
    pub destroy: Option<unsafe extern "C" fn(*mut CONF) -> ::core::ffi::c_int>,
    pub destroy_data: Option<unsafe extern "C" fn(*mut CONF) -> ::core::ffi::c_int>,
    pub load_bio: Option<
        unsafe extern "C" fn(
            *mut CONF,
            *mut BIO,
            *mut ::core::ffi::c_long,
        ) -> ::core::ffi::c_int,
    >,
    pub dump: Option<unsafe extern "C" fn(*const CONF, *mut BIO) -> ::core::ffi::c_int>,
    pub is_number: Option<
        unsafe extern "C" fn(*const CONF, ::core::ffi::c_char) -> ::core::ffi::c_int,
    >,
    pub to_int: Option<
        unsafe extern "C" fn(*const CONF, ::core::ffi::c_char) -> ::core::ffi::c_int,
    >,
    pub load: Option<
        unsafe extern "C" fn(
            *mut CONF,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_long,
        ) -> ::core::ffi::c_int,
    >,
}
pub type CONF = conf_st;
pub type ENGINE = engine_st;
pub type GENERAL_NAMES = stack_st_GENERAL_NAME;
pub type pem_password_cb = unsafe extern "C" fn(
    *mut ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type BIO_METHOD = bio_method_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_openssl_cipher_mode {
    pub is_aead: bool,
    pub is_single_run_aead: bool,
    pub set_tag_length_always: bool,
    pub set_tag_length_when_encrypting: bool,
    pub aead_get_tag_flag: ::core::ffi::c_int,
    pub aead_set_tag_flag: ::core::ffi::c_int,
    pub aead_ivlen_flag: ::core::ffi::c_int,
}
pub type ASN1_ITEM_EXP = unsafe extern "C" fn() -> *const ASN1_ITEM;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct obj_name_st {
    pub type_0: ::core::ffi::c_int,
    pub alias: ::core::ffi::c_int,
    pub name: *const ::core::ffi::c_char,
    pub data: *const ::core::ffi::c_char,
}
pub type OBJ_NAME = obj_name_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct evp_cipher_info_st {
    pub cipher: *const EVP_CIPHER,
    pub iv: [::core::ffi::c_uchar; 16],
}
pub type EVP_CIPHER_INFO = evp_cipher_info_st;
pub type sk_X509_freefunc = Option<unsafe extern "C" fn(*mut X509) -> ()>;
pub type X509_NAME_ENTRY = X509_name_entry_st;
pub type X509_EXTENSION = X509_extension_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct private_key_st {
    pub version: ::core::ffi::c_int,
    pub enc_algor: *mut X509_ALGOR,
    pub enc_pkey: *mut ASN1_OCTET_STRING,
    pub dec_pkey: *mut EVP_PKEY,
    pub key_length: ::core::ffi::c_int,
    pub key_data: *mut ::core::ffi::c_char,
    pub key_free: ::core::ffi::c_int,
    pub cipher: EVP_CIPHER_INFO,
}
pub type X509_PKEY = private_key_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct X509_info_st {
    pub x509: *mut X509,
    pub crl: *mut X509_CRL,
    pub x_pkey: *mut X509_PKEY,
    pub enc_cipher: EVP_CIPHER_INFO,
    pub enc_len: ::core::ffi::c_int,
    pub enc_data: *mut ::core::ffi::c_char,
}
pub type X509_INFO = X509_info_st;
pub type sk_X509_INFO_freefunc = Option<unsafe extern "C" fn(*mut X509_INFO) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct CONF_VALUE {
    pub section: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_certificate_object {
    pub x509: *mut X509,
    pub std: zend_object,
}
pub type php_openssl_certificate_object = _php_openssl_certificate_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_x509_request_object {
    pub csr: *mut X509_REQ,
    pub std: zend_object,
}
pub type php_openssl_request_object = _php_openssl_x509_request_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_openssl_pkey_object {
    pub pkey: *mut EVP_PKEY,
    pub is_private: bool,
    pub std: zend_object,
}
pub type php_openssl_pkey_object = _php_openssl_pkey_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct v3_ext_method {
    pub ext_nid: ::core::ffi::c_int,
    pub ext_flags: ::core::ffi::c_int,
    pub it: Option<ASN1_ITEM_EXP>,
    pub ext_new: X509V3_EXT_NEW,
    pub ext_free: X509V3_EXT_FREE,
    pub d2i: X509V3_EXT_D2I,
    pub i2d: X509V3_EXT_I2D,
    pub i2s: X509V3_EXT_I2S,
    pub s2i: X509V3_EXT_S2I,
    pub i2v: X509V3_EXT_I2V,
    pub v2i: X509V3_EXT_V2I,
    pub i2r: X509V3_EXT_I2R,
    pub r2i: X509V3_EXT_R2I,
    pub usr_data: *mut ::core::ffi::c_void,
}
pub type X509V3_EXT_R2I = Option<
    unsafe extern "C" fn(
        *const v3_ext_method,
        *mut v3_ext_ctx,
        *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void,
>;
pub type X509V3_EXT_I2R = Option<
    unsafe extern "C" fn(
        *const v3_ext_method,
        *mut ::core::ffi::c_void,
        *mut BIO,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type X509V3_EXT_V2I = Option<
    unsafe extern "C" fn(
        *const v3_ext_method,
        *mut v3_ext_ctx,
        *mut stack_st_CONF_VALUE,
    ) -> *mut ::core::ffi::c_void,
>;
pub type X509V3_EXT_I2V = Option<
    unsafe extern "C" fn(
        *const v3_ext_method,
        *mut ::core::ffi::c_void,
        *mut stack_st_CONF_VALUE,
    ) -> *mut stack_st_CONF_VALUE,
>;
pub type X509V3_EXT_S2I = Option<
    unsafe extern "C" fn(
        *const v3_ext_method,
        *mut v3_ext_ctx,
        *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void,
>;
pub type X509V3_EXT_I2S = Option<
    unsafe extern "C" fn(
        *const v3_ext_method,
        *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_char,
>;
pub type X509V3_EXT_I2D = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_uchar,
    ) -> ::core::ffi::c_int,
>;
pub type X509V3_EXT_D2I = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut *const ::core::ffi::c_uchar,
        ::core::ffi::c_long,
    ) -> *mut ::core::ffi::c_void,
>;
pub type X509V3_EXT_FREE = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type X509V3_EXT_NEW = Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_void>;
pub type X509V3_EXT_METHOD = v3_ext_method;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct otherName_st {
    pub type_id: *mut ASN1_OBJECT,
    pub value: *mut ASN1_TYPE,
}
pub type OTHERNAME = otherName_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EDIPartyName_st {
    pub nameAssigner: *mut ASN1_STRING,
    pub partyName: *mut ASN1_STRING,
}
pub type EDIPARTYNAME = EDIPartyName_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct GENERAL_NAME_st {
    pub type_0: ::core::ffi::c_int,
    pub d: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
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
pub type GENERAL_NAME = GENERAL_NAME_st;
pub type sk_GENERAL_NAME_freefunc = Option<
    unsafe extern "C" fn(*mut GENERAL_NAME) -> (),
>;
pub type PHP_OPENSSL_X509_EXTENSION = X509_EXTENSION;
pub type php_openssl_key_type = ::core::ffi::c_uint;
pub const OPENSSL_KEYTYPE_DEFAULT: php_openssl_key_type = 0;
pub const OPENSSL_KEYTYPE_ED448: php_openssl_key_type = 7;
pub const OPENSSL_KEYTYPE_X448: php_openssl_key_type = 6;
pub const OPENSSL_KEYTYPE_ED25519: php_openssl_key_type = 5;
pub const OPENSSL_KEYTYPE_X25519: php_openssl_key_type = 4;
pub const OPENSSL_KEYTYPE_EC: php_openssl_key_type = 3;
pub const OPENSSL_KEYTYPE_DH: php_openssl_key_type = 2;
pub const OPENSSL_KEYTYPE_DSA: php_openssl_key_type = 1;
pub const OPENSSL_KEYTYPE_RSA: php_openssl_key_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_x509_request {
    pub global_config: *mut CONF,
    pub req_config: *mut CONF,
    pub md_alg: *const EVP_MD,
    pub digest: *const EVP_MD,
    pub section_name: *mut ::core::ffi::c_char,
    pub config_filename: *mut ::core::ffi::c_char,
    pub digest_name: *mut ::core::ffi::c_char,
    pub extensions_section: *mut ::core::ffi::c_char,
    pub request_extensions_section: *mut ::core::ffi::c_char,
    pub priv_key_bits: ::core::ffi::c_int,
    pub priv_key_type: ::core::ffi::c_int,
    pub priv_key_encrypt: ::core::ffi::c_int,
    pub curve_name: ::core::ffi::c_int,
    pub priv_key: *mut EVP_PKEY,
    pub priv_key_encrypt_cipher: *const EVP_CIPHER,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_openssl_pem_password {
    pub key: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_int,
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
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
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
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
pub const OPENSSL_RAW_DATA: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const OPENSSL_ZERO_PADDING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const OPENSSL_DONT_ZERO_PAD_KEY: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_openssl_check_path(
    mut file_path: *const ::core::ffi::c_char,
    mut file_path_len: size_t,
    mut real_path: *mut ::core::ffi::c_char,
    mut arg_num: uint32_t,
) -> bool {
    return php_openssl_check_path_ex(
        file_path,
        file_path_len,
        real_path,
        arg_num,
        false_0 != 0,
        false_0 != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
}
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
unsafe extern "C" fn php_openssl_check_path_str(
    mut file_path: *mut zend_string,
    mut real_path: *mut ::core::ffi::c_char,
    mut arg_num: uint32_t,
) -> bool {
    return php_openssl_check_path_str_ex(
        file_path,
        real_path,
        arg_num,
        true_0 != 0,
        false_0 != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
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
#[inline]
unsafe extern "C" fn php_openssl_request_from_obj(
    mut obj: *mut zend_object,
) -> *mut php_openssl_request_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize))
        as *mut php_openssl_request_object;
}
#[inline]
unsafe extern "C" fn php_openssl_pkey_from_obj(
    mut obj: *mut zend_object,
) -> *mut php_openssl_pkey_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut php_openssl_pkey_object;
}
pub const V_ASN1_UTF8STRING: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const V_ASN1_UTCTIME: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const V_ASN1_GENERALIZEDTIME: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const MBSTRING_FLAG: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const MBSTRING_UTF8: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn ossl_check_X509_type(mut ptr: *mut X509) -> *mut X509 {
    return ptr;
}
#[inline]
unsafe extern "C" fn ossl_check_const_X509_sk_type(
    mut sk: *const stack_st_X509,
) -> *const OPENSSL_STACK {
    return sk as *const OPENSSL_STACK;
}
#[inline]
unsafe extern "C" fn ossl_check_X509_sk_type(
    mut sk: *mut stack_st_X509,
) -> *mut OPENSSL_STACK {
    return sk as *mut OPENSSL_STACK;
}
#[inline]
unsafe extern "C" fn ossl_check_X509_freefunc_type(
    mut fr: sk_X509_freefunc,
) -> OPENSSL_sk_freefunc {
    return ::core::mem::transmute::<sk_X509_freefunc, OPENSSL_sk_freefunc>(fr);
}
#[inline]
unsafe extern "C" fn ossl_check_X509_INFO_sk_type(
    mut sk: *mut stack_st_X509_INFO,
) -> *mut OPENSSL_STACK {
    return sk as *mut OPENSSL_STACK;
}
#[inline]
unsafe extern "C" fn ossl_check_X509_INFO_freefunc_type(
    mut fr: sk_X509_INFO_freefunc,
) -> OPENSSL_sk_freefunc {
    return ::core::mem::transmute::<sk_X509_INFO_freefunc, OPENSSL_sk_freefunc>(fr);
}
#[inline]
unsafe extern "C" fn ossl_check_const_X509_INFO_sk_type(
    mut sk: *const stack_st_X509_INFO,
) -> *const OPENSSL_STACK {
    return sk as *const OPENSSL_STACK;
}
pub const X509V3_CTX_TEST: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const GEN_EMAIL: ::core::ffi::c_int = 1;
pub const GEN_DNS: ::core::ffi::c_int = 2;
pub const GEN_URI: ::core::ffi::c_int = 6;
#[inline]
unsafe extern "C" fn ossl_check_const_GENERAL_NAME_sk_type(
    mut sk: *const stack_st_GENERAL_NAME,
) -> *const OPENSSL_STACK {
    return sk as *const OPENSSL_STACK;
}
#[inline]
unsafe extern "C" fn ossl_check_GENERAL_NAME_sk_type(
    mut sk: *mut stack_st_GENERAL_NAME,
) -> *mut OPENSSL_STACK {
    return sk as *mut OPENSSL_STACK;
}
#[inline]
unsafe extern "C" fn ossl_check_GENERAL_NAME_freefunc_type(
    mut fr: sk_GENERAL_NAME_freefunc,
) -> OPENSSL_sk_freefunc {
    return ::core::mem::transmute::<sk_GENERAL_NAME_freefunc, OPENSSL_sk_freefunc>(fr);
}
#[inline]
unsafe extern "C" fn ossl_check_const_CONF_VALUE_sk_type(
    mut sk: *const stack_st_CONF_VALUE,
) -> *const OPENSSL_STACK {
    return sk as *const OPENSSL_STACK;
}
pub const X509_L_FILE_LOAD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const X509_L_ADD_DIR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const OPENSSL_EC_NAMED_CURVE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
static mut default_ssl_conf_filename: [::core::ffi::c_char; 4096] = [0; 4096];
#[no_mangle]
pub unsafe extern "C" fn php_openssl_add_assoc_name_entry(
    mut val: *mut zval,
    mut key: *mut ::core::ffi::c_char,
    mut name: *const X509_NAME,
    mut shortname: ::core::ffi::c_int,
) {
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut subitem: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut sname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut nid: ::core::ffi::c_int = 0;
    let mut ne: *const X509_NAME_ENTRY = ::core::ptr::null::<X509_NAME_ENTRY>();
    let mut str: *const ASN1_STRING = ::core::ptr::null::<ASN1_STRING>();
    let mut obj: *const ASN1_OBJECT = ::core::ptr::null::<ASN1_OBJECT>();
    if php_zend_type_core::ptr_is_present(key.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut subitem;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else {
        let mut _z1: *mut zval = &raw mut subitem;
        let mut _z2: *const zval = val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
    i = 0 as ::core::ffi::c_int;
    while i < X509_NAME_entry_count(name) {
        let mut to_add: *const ::core::ffi::c_uchar = ::core::ptr::null::<
            ::core::ffi::c_uchar,
        >();
        let mut to_add_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut to_add_buf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        ne = X509_NAME_get_entry(name, i);
        obj = X509_NAME_ENTRY_get_object(ne);
        nid = OBJ_obj2nid(obj);
        if php_zend_type_core::value_is_nonzero(shortname) {
            sname = OBJ_nid2sn(nid) as *mut ::core::ffi::c_char;
        } else {
            sname = OBJ_nid2ln(nid) as *mut ::core::ffi::c_char;
        }
        str = X509_NAME_ENTRY_get_data(ne);
        if ASN1_STRING_type(str) != V_ASN1_UTF8STRING {
            to_add_len = ASN1_STRING_to_UTF8(&raw mut to_add_buf, str);
            to_add = to_add_buf;
        } else {
            to_add = ASN1_STRING_get0_data(str);
            to_add_len = ASN1_STRING_length(str) as size_t as ::core::ffi::c_int;
        }
        if to_add_len != -(1 as ::core::ffi::c_int) {
            data = zend_hash_str_find(subitem.value.arr, sname, strlen(sname))
                as *mut zval;
            if php_zend_type_core::ptr_is_present(data.is_null()) {
                if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
                    add_next_index_stringl(
                        data,
                        to_add as *const ::core::ffi::c_char,
                        to_add_len as size_t,
                    );
                } else if zval_get_type(data) as ::core::ffi::c_int == IS_STRING {
                    let mut __arr_0: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_0: *mut zval = &raw mut tmp;
                    (*__z_0).value.arr = __arr_0 as *mut zend_array;
                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    add_next_index_str(
                        &raw mut tmp,
                        zend_string_copy((*data).value.str_0 as *mut zend_string)
                            as *mut zend_string,
                    );
                    add_next_index_stringl(
                        &raw mut tmp,
                        to_add as *const ::core::ffi::c_char,
                        to_add_len as size_t,
                    );
                    zend_hash_str_update(
                        subitem.value.arr as *mut HashTable,
                        sname,
                        strlen(sname),
                        &raw mut tmp,
                    );
                }
            } else {
                add_assoc_stringl(
                    &raw mut subitem,
                    sname,
                    to_add as *mut ::core::ffi::c_char,
                    to_add_len as size_t,
                );
            }
        } else {
            php_openssl_store_errors();
        }
        if php_zend_type_core::ptr_is_present(to_add_buf.is_null()) {
            CRYPTO_free(
                to_add_buf as *mut ::core::ffi::c_void,
                b"/home/hatch/workspace/php-src/ext/openssl/openssl_backend_common.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                102 as ::core::ffi::c_int,
            );
        }
        i += 1;
    }
    if php_zend_type_core::ptr_is_present(key.is_null()) {
        zend_hash_str_update(
            (*val).value.arr as *mut HashTable,
            key,
            strlen(key),
            &raw mut subitem,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_add_assoc_asn1_string(
    mut val: *mut zval,
    mut key: *mut ::core::ffi::c_char,
    mut str: *const ASN1_STRING,
) {
    add_assoc_stringl(
        val,
        key,
        ASN1_STRING_get0_data(str) as *const ::core::ffi::c_char,
        ASN1_STRING_length(str) as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_asn1_time_to_time_t(
    mut timestr: *mut ASN1_UTCTIME,
) -> time_t {
    let mut ret: time_t = 0;
    let mut thetime: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut strbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut thestr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut timestr_data: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut gmadjust: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut timestr_len: size_t = 0;
    if ASN1_STRING_type(timestr) != V_ASN1_UTCTIME
        && ASN1_STRING_type(timestr) != V_ASN1_GENERALIZEDTIME
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Illegal ASN1 data type for timestamp\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    timestr_len = ASN1_STRING_length(timestr) as size_t;
    timestr_data = if php_zend_type_core::value_is_nonzero(timestr_len) {
        ASN1_STRING_get0_data(timestr) as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    if !memchr(timestr_data as *const ::core::ffi::c_void, '\0' as i32, timestr_len)
        .is_null()
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Illegal length in timestamp\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    if timestr_len < 13 as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to parse time string %.*s correctly\0" as *const u8
                as *const ::core::ffi::c_char,
            timestr_len as ::core::ffi::c_int,
            timestr_data,
        );
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    if ASN1_STRING_type(timestr) == V_ASN1_GENERALIZEDTIME && timestr_len < 15 as size_t
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to parse time string %.*s correctly\0" as *const u8
                as *const ::core::ffi::c_char,
            timestr_len as ::core::ffi::c_int,
            timestr_data,
        );
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    strbuf = _estrndup(timestr_data, timestr_len);
    memset(
        &raw mut thetime as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<tm>() as size_t,
    );
    thestr = strbuf
        .offset(timestr_len as isize)
        .offset(-(3 as ::core::ffi::c_int as isize));
    thetime.tm_sec = atoi(thestr);
    *thestr = '\0' as i32 as ::core::ffi::c_char;
    thestr = thestr.offset(-(2 as ::core::ffi::c_int as isize));
    thetime.tm_min = atoi(thestr);
    *thestr = '\0' as i32 as ::core::ffi::c_char;
    thestr = thestr.offset(-(2 as ::core::ffi::c_int as isize));
    thetime.tm_hour = atoi(thestr);
    *thestr = '\0' as i32 as ::core::ffi::c_char;
    thestr = thestr.offset(-(2 as ::core::ffi::c_int as isize));
    thetime.tm_mday = atoi(thestr);
    *thestr = '\0' as i32 as ::core::ffi::c_char;
    thestr = thestr.offset(-(2 as ::core::ffi::c_int as isize));
    thetime.tm_mon = atoi(thestr) - 1 as ::core::ffi::c_int;
    *thestr = '\0' as i32 as ::core::ffi::c_char;
    if ASN1_STRING_type(timestr) == V_ASN1_UTCTIME {
        thestr = thestr.offset(-(2 as ::core::ffi::c_int as isize));
        thetime.tm_year = atoi(thestr);
        if thetime.tm_year < 68 as ::core::ffi::c_int {
            thetime.tm_year += 100 as ::core::ffi::c_int;
        }
    } else if ASN1_STRING_type(timestr) == V_ASN1_GENERALIZEDTIME {
        thestr = thestr.offset(-(4 as ::core::ffi::c_int as isize));
        thetime.tm_year = atoi(thestr) - 1900 as ::core::ffi::c_int;
    }
    thetime.tm_isdst = -(1 as ::core::ffi::c_int);
    ret = mktime(&raw mut thetime);
    gmadjust = thetime.tm_gmtoff;
    ret += gmadjust;
    _efree(strbuf as *mut ::core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_config_check_syntax(
    mut section_label: *const ::core::ffi::c_char,
    mut config_filename: *const ::core::ffi::c_char,
    mut section: *const ::core::ffi::c_char,
    mut config: *mut CONF,
) -> ::core::ffi::c_int {
    let mut ctx: X509V3_CTX = v3_ext_ctx {
        flags: 0,
        issuer_cert: ::core::ptr::null_mut::<X509>(),
        subject_cert: ::core::ptr::null_mut::<X509>(),
        subject_req: ::core::ptr::null_mut::<X509_REQ>(),
        crl: ::core::ptr::null_mut::<X509_CRL>(),
        db_meth: ::core::ptr::null_mut::<X509V3_CONF_METHOD>(),
        db: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        issuer_pkey: ::core::ptr::null_mut::<EVP_PKEY>(),
    };
    X509V3_set_ctx(
        &raw mut ctx,
        ::core::ptr::null_mut::<X509>(),
        ::core::ptr::null_mut::<X509>(),
        ::core::ptr::null_mut::<X509_REQ>(),
        ::core::ptr::null_mut::<X509_CRL>(),
        X509V3_CTX_TEST,
    );
    X509V3_set_nconf(&raw mut ctx, config);
    if X509V3_EXT_add_nconf(
        config,
        &raw mut ctx,
        section as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<X509>(),
    ) == 0
    {
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error loading %s section %s of %s\0" as *const u8
                as *const ::core::ffi::c_char,
            section_label,
            section,
            config_filename,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_conf_get_string(
    mut conf: *mut CONF,
    mut group: *const ::core::ffi::c_char,
    mut name: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    ERR_set_mark();
    let mut str: *mut ::core::ffi::c_char = NCONF_get_string(conf, group, name);
    ERR_pop_to_mark();
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_conf_get_number(
    mut conf: *mut CONF,
    mut group: *const ::core::ffi::c_char,
    mut name: *const ::core::ffi::c_char,
) -> ::core::ffi::c_long {
    let mut res: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    ERR_set_mark();
    NCONF_get_number_e(conf, group, name, &raw mut res);
    ERR_pop_to_mark();
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_add_oid_section(
    mut req: *mut php_x509_request,
) -> ::core::ffi::c_int {
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sktmp: *mut stack_st_CONF_VALUE = ::core::ptr::null_mut::<
        stack_st_CONF_VALUE,
    >();
    let mut cnf: *mut CONF_VALUE = ::core::ptr::null_mut::<CONF_VALUE>();
    let mut i: ::core::ffi::c_int = 0;
    str = php_openssl_conf_get_string(
        (*req).req_config,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"oid_section\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return SUCCESS as ::core::ffi::c_int;
    }
    sktmp = NCONF_get_section((*req).req_config, str);
    if php_zend_type_core::ptr_is_absent(sktmp.is_null()) {
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Problem loading oid section %s\0" as *const u8
                as *const ::core::ffi::c_char,
            str,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < OPENSSL_sk_num(ossl_check_const_CONF_VALUE_sk_type(sktmp)) {
        cnf = OPENSSL_sk_value(ossl_check_const_CONF_VALUE_sk_type(sktmp), i)
            as *mut CONF_VALUE;
        if OBJ_sn2nid((*cnf).name) == NID_undef && OBJ_ln2nid((*cnf).name) == NID_undef
            && OBJ_create((*cnf).value, (*cnf).name, (*cnf).name) == NID_undef
        {
            php_openssl_store_errors();
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Problem creating object %s=%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*cnf).name,
                (*cnf).value,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        i += 1;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_spki_cleanup(
    mut src: *const ::core::ffi::c_char,
    mut dest: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut removed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while *src != 0 {
        if *src as ::core::ffi::c_int != '\n' as i32
            && *src as ::core::ffi::c_int != '\r' as i32
        {
            let fresh0 = dest;
            dest = dest.offset(1);
            *fresh0 = *src;
        } else {
            removed += 1;
        }
        src = src.offset(1);
    }
    *dest = 0 as ::core::ffi::c_char;
    return removed;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_parse_config(
    mut req: *mut php_x509_request,
    mut optional_args: *mut zval,
) -> ::core::ffi::c_int {
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut item: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"config\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_STRING
    {
        (*req).config_filename = &raw mut (*(*item).value.str_0).val
            as *mut ::core::ffi::c_char;
    } else {
        (*req).config_filename = &raw mut default_ssl_conf_filename
            as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent((*req).config_filename.is_null()) {
            php_openssl_store_errors();
        }
    }
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"config_section_name\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_STRING
    {
        (*req).section_name = &raw mut (*(*item).value.str_0).val
            as *mut ::core::ffi::c_char;
    } else {
        (*req).section_name = b"req\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent((*req).section_name.is_null()) {
            php_openssl_store_errors();
        }
    }
    (*req).global_config = php_openssl_nconf_new();
    if NCONF_load(
        (*req).global_config,
        &raw mut default_ssl_conf_filename as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<::core::ffi::c_long>(),
    ) == 0
    {
        php_openssl_store_errors();
    }
    (*req).req_config = php_openssl_nconf_new();
    if NCONF_load(
        (*req).req_config,
        (*req).config_filename,
        ::core::ptr::null_mut::<::core::ffi::c_long>(),
    ) == 0
    {
        return FAILURE as ::core::ffi::c_int;
    }
    str = php_openssl_conf_get_string(
        (*req).req_config,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"oid_file\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(str.is_null())
        && php_openssl_check_path_ex(
            str,
            strlen(str),
            &raw mut path as *mut ::core::ffi::c_char,
            0 as uint32_t,
            false_0 != 0,
            false_0 != 0,
            b"oid_file\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        let mut oid_bio: *mut BIO = BIO_new_file(
            &raw mut path as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(oid_bio.is_null()) {
            OBJ_create_objects(oid_bio);
            BIO_free(oid_bio);
            php_openssl_store_errors();
        }
    }
    if php_openssl_add_oid_section(req) == FAILURE as ::core::ffi::c_int {
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"digest_alg\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_STRING
    {
        (*req).digest_name = &raw mut (*(*item).value.str_0).val
            as *mut ::core::ffi::c_char;
    } else {
        (*req).digest_name = php_openssl_conf_get_string(
            (*req).req_config,
            (*req).section_name,
            b"default_md\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent((*req).digest_name.is_null()) {
            php_openssl_store_errors();
        }
    }
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"x509_extensions\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_STRING
    {
        (*req).extensions_section = &raw mut (*(*item).value.str_0).val
            as *mut ::core::ffi::c_char;
    } else {
        (*req).extensions_section = php_openssl_conf_get_string(
            (*req).req_config,
            (*req).section_name,
            b"x509_extensions\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent((*req).extensions_section.is_null()) {
            php_openssl_store_errors();
        }
    }
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"req_extensions\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_STRING
    {
        (*req).request_extensions_section = &raw mut (*(*item).value.str_0).val
            as *mut ::core::ffi::c_char;
    } else {
        (*req).request_extensions_section = php_openssl_conf_get_string(
            (*req).req_config,
            (*req).section_name,
            b"req_extensions\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent((*req).request_extensions_section.is_null()) {
            php_openssl_store_errors();
        }
    }
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"private_key_bits\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_LONG
    {
        (*req).priv_key_bits = (*item).value.lval as ::core::ffi::c_int;
    } else {
        (*req).priv_key_bits = php_openssl_conf_get_number(
            (*req).req_config,
            (*req).section_name,
            b"default_bits\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"private_key_type\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_LONG
    {
        (*req).priv_key_type = (*item).value.lval as ::core::ffi::c_int;
    } else {
        (*req).priv_key_type = OPENSSL_KEYTYPE_DEFAULT as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"encrypt_key\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        }
    {
        (*req).priv_key_encrypt = if zval_get_type(item) as ::core::ffi::c_int == IS_TRUE
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
    } else {
        str = php_openssl_conf_get_string(
            (*req).req_config,
            (*req).section_name,
            b"encrypt_rsa_key\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(str.is_null()) {
            str = php_openssl_conf_get_string(
                (*req).req_config,
                (*req).section_name,
                b"encrypt_key\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::ptr_is_present(str.is_null())
            && strcmp(str, b"no\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
        {
            (*req).priv_key_encrypt = 0 as ::core::ffi::c_int;
        } else {
            (*req).priv_key_encrypt = 1 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::value_is_nonzero((*req).priv_key_encrypt) && php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"encrypt_key_cipher\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_LONG
    {
        let mut cipher_algo: zend_long = (*item).value.lval;
        let mut cipher: *const EVP_CIPHER = php_openssl_get_evp_cipher_from_algo(
            cipher_algo,
        );
        if php_zend_type_core::ptr_is_absent(cipher.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unknown cipher algorithm for private key\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        } else {
            (*req).priv_key_encrypt_cipher = cipher;
        }
    } else {
        (*req).priv_key_encrypt_cipher = ::core::ptr::null::<EVP_CIPHER>();
    }
    if php_zend_type_core::ptr_is_absent((*req).digest_name.is_null()) {
        (*req).digest_name = php_openssl_conf_get_string(
            (*req).req_config,
            (*req).section_name,
            b"default_md\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present((*req).digest_name.is_null()) {
        if strcmp(
            (*req).digest_name,
            b"null\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            (*req).md_alg = EVP_md_null();
            (*req).digest = (*req).md_alg;
        } else {
            (*req).md_alg = php_openssl_get_evp_md_by_name((*req).digest_name);
            (*req).digest = (*req).md_alg;
        }
    }
    if php_zend_type_core::ptr_is_absent((*req).md_alg.is_null()) {
        (*req).digest = php_openssl_get_evp_md_by_name(
            b"sha1\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*req).md_alg = (*req).digest;
        php_openssl_store_errors();
    }
    if php_zend_type_core::ptr_is_present((*req).extensions_section.is_null())
        && php_openssl_config_check_syntax(
            b"extensions_section\0" as *const u8 as *const ::core::ffi::c_char,
            (*req).config_filename,
            (*req).extensions_section,
            (*req).req_config,
        ) == FAILURE as ::core::ffi::c_int
    {
        return FAILURE as ::core::ffi::c_int;
    }
    (*req).curve_name = NID_undef;
    if php_zend_type_core::ptr_is_present(optional_args.is_null())
        && {
            item = zend_hash_str_find(
                (*optional_args).value.arr,
                b"curve_name\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(item.is_null())
        } && zval_get_type(item) as ::core::ffi::c_int == IS_STRING
    {
        (*req).curve_name = OBJ_sn2nid(
            &raw mut (*(*item).value.str_0).val as *mut ::core::ffi::c_char,
        );
        if (*req).curve_name == NID_undef {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unknown elliptic curve (short) name %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*item).value.str_0).val as *mut ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
    }
    str = php_openssl_conf_get_string(
        (*req).req_config,
        (*req).section_name,
        b"string_mask\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(str.is_null()) && ASN1_STRING_set_default_mask_asc(str) == 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid global string mask setting %s\0" as *const u8
                as *const ::core::ffi::c_char,
            str,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*req).request_extensions_section.is_null())
        && php_openssl_config_check_syntax(
            b"request_extensions_section\0" as *const u8 as *const ::core::ffi::c_char,
            (*req).config_filename,
            (*req).request_extensions_section,
            (*req).req_config,
        ) == FAILURE as ::core::ffi::c_int
    {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_dispose_config(mut req: *mut php_x509_request) {
    if php_zend_type_core::ptr_is_present((*req).priv_key.is_null()) {
        EVP_PKEY_free((*req).priv_key);
        (*req).priv_key = ::core::ptr::null_mut::<EVP_PKEY>();
    }
    if php_zend_type_core::ptr_is_present((*req).global_config.is_null()) {
        NCONF_free((*req).global_config);
        (*req).global_config = ::core::ptr::null_mut::<CONF>();
    }
    if php_zend_type_core::ptr_is_present((*req).req_config.is_null()) {
        NCONF_free((*req).req_config);
        (*req).req_config = ::core::ptr::null_mut::<CONF>();
    }
    if php_zend_type_core::ptr_is_present((*req).md_alg.is_null()) && (*req).md_alg != EVP_md_null() {
        php_openssl_release_evp_md((*req).md_alg);
    }
    php_openssl_release_evp_cipher((*req).priv_key_encrypt_cipher);
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_load_rand_file(
    mut file: *const ::core::ffi::c_char,
    mut egdsocket: *mut ::core::ffi::c_int,
    mut seeded: *mut ::core::ffi::c_int,
) -> zend_result {
    let mut buffer: [::core::ffi::c_char; 4096] = [0; 4096];
    *egdsocket = 0 as ::core::ffi::c_int;
    *seeded = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(file.is_null()) {
        file = RAND_file_name(
            &raw mut buffer as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        );
    }
    if php_zend_type_core::ptr_is_absent(file.is_null())
        || RAND_load_file(file, -(1 as ::core::ffi::c_int) as ::core::ffi::c_long)
            < 0 as ::core::ffi::c_int
    {
        if RAND_status() == 0 as ::core::ffi::c_int {
            php_openssl_store_errors();
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to load random state; not enough random data!\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        return FAILURE;
    }
    *seeded = 1 as ::core::ffi::c_int;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_write_rand_file(
    mut file: *const ::core::ffi::c_char,
    mut egdsocket: ::core::ffi::c_int,
    mut seeded: ::core::ffi::c_int,
) -> zend_result {
    let mut buffer: [::core::ffi::c_char; 4096] = [0; 4096];
    if php_zend_type_core::value_is_nonzero(egdsocket) || php_zend_type_core::value_is_zero(seeded) {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_absent(file.is_null()) {
        file = RAND_file_name(
            &raw mut buffer as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        );
    }
    if php_zend_type_core::ptr_is_absent(file.is_null()) || RAND_write_file(file) < 0 as ::core::ffi::c_int {
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to write random state\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_backend_init_common() {
    let mut config_filename: *mut ::core::ffi::c_char = getenv(
        b"OPENSSL_CONF\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(config_filename.is_null()) {
        config_filename = getenv(
            b"SSLEAY_CONF\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(config_filename.is_null()) {
        ap_php_snprintf(
            &raw mut default_ssl_conf_filename as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
            b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
            X509_get_default_cert_area(),
            b"openssl.cnf\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        strlcpy(
            &raw mut default_ssl_conf_filename as *mut ::core::ffi::c_char,
            config_filename,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_conf_filename() -> *const ::core::ffi::c_char {
    return &raw mut default_ssl_conf_filename as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_set_cert_locations(mut return_value: *mut zval) {
    add_assoc_string(
        return_value,
        b"default_cert_file\0" as *const u8 as *const ::core::ffi::c_char,
        X509_get_default_cert_file() as *mut ::core::ffi::c_char,
    );
    add_assoc_string(
        return_value,
        b"default_cert_file_env\0" as *const u8 as *const ::core::ffi::c_char,
        X509_get_default_cert_file_env() as *mut ::core::ffi::c_char,
    );
    add_assoc_string(
        return_value,
        b"default_cert_dir\0" as *const u8 as *const ::core::ffi::c_char,
        X509_get_default_cert_dir() as *mut ::core::ffi::c_char,
    );
    add_assoc_string(
        return_value,
        b"default_cert_dir_env\0" as *const u8 as *const ::core::ffi::c_char,
        X509_get_default_cert_dir_env() as *mut ::core::ffi::c_char,
    );
    add_assoc_string(
        return_value,
        b"default_private_dir\0" as *const u8 as *const ::core::ffi::c_char,
        X509_get_default_private_dir() as *mut ::core::ffi::c_char,
    );
    add_assoc_string(
        return_value,
        b"default_default_cert_area\0" as *const u8 as *const ::core::ffi::c_char,
        X509_get_default_cert_area() as *mut ::core::ffi::c_char,
    );
    add_assoc_string(
        return_value,
        b"ini_cafile\0" as *const u8 as *const ::core::ffi::c_char,
        zend_ini_string(
            b"openssl.cafile\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ),
    );
    add_assoc_string(
        return_value,
        b"ini_capath\0" as *const u8 as *const ::core::ffi::c_char,
        zend_ini_string(
            b"openssl.capath\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_x509_from_str(
    mut cert_str: *mut zend_string,
    mut arg_num: uint32_t,
    mut is_from_array: bool,
    mut option_name: *const ::core::ffi::c_char,
) -> *mut X509 {
    let mut cert: *mut X509 = ::core::ptr::null_mut::<X509>();
    let mut cert_path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut in_0: *mut BIO = ::core::ptr::null_mut::<BIO>();
    if (*cert_str).len > 7 as size_t
        && memcmp(
            &raw mut (*cert_str).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            b"file://\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0 as ::core::ffi::c_int
    {
        if !php_openssl_check_path_str_ex(
            cert_str,
            &raw mut cert_path as *mut ::core::ffi::c_char,
            arg_num,
            true_0 != 0,
            is_from_array,
            option_name,
        ) {
            return ::core::ptr::null_mut::<X509>();
        }
        in_0 = BIO_new_file(
            &raw mut cert_path as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(in_0.is_null()) {
            php_openssl_store_errors();
            return ::core::ptr::null_mut::<X509>();
        }
        cert = php_openssl_pem_read_bio_x509(in_0);
    } else {
        in_0 = BIO_new_mem_buf(
            &raw mut (*cert_str).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (*cert_str).len as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_absent(in_0.is_null()) {
            php_openssl_store_errors();
            return ::core::ptr::null_mut::<X509>();
        }
        cert = php_openssl_pem_read_asn1_bio_x509(in_0);
    }
    if BIO_free(in_0) == 0 {
        php_openssl_store_errors();
    }
    if php_zend_type_core::ptr_is_absent(cert.is_null()) {
        php_openssl_store_errors();
        return ::core::ptr::null_mut::<X509>();
    }
    return cert;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_x509_from_param(
    mut cert_obj: *mut zend_object,
    mut cert_str: *mut zend_string,
    mut arg_num: uint32_t,
) -> *mut X509 {
    if php_zend_type_core::ptr_is_present(cert_obj.is_null()) {
        return (*php_openssl_certificate_from_obj(cert_obj)).x509;
    }
    return php_openssl_x509_from_str(
        cert_str,
        arg_num,
        false_0 != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_x509_from_zval(
    mut val: *mut zval,
    mut free_cert: *mut bool,
    mut arg_num: uint32_t,
    mut is_from_array: bool,
    mut option_name: *const ::core::ffi::c_char,
) -> *mut X509 {
    if php_openssl_is_certificate_ce(val) {
        *free_cert = 0 as ::core::ffi::c_int != 0;
        return (*php_openssl_certificate_from_obj((*val).value.obj as *mut zend_object))
            .x509;
    }
    *free_cert = 1 as ::core::ffi::c_int != 0;
    let mut str: *mut zend_string = zval_try_get_string(val as *mut zval);
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return ::core::ptr::null_mut::<X509>();
    }
    let mut cert: *mut X509 = php_openssl_x509_from_str(
        str,
        arg_num,
        is_from_array,
        option_name,
    );
    zend_string_release(str as *mut zend_string);
    return cert;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_x509_fingerprint(
    mut peer: *mut X509,
    mut method: *const ::core::ffi::c_char,
    mut raw: bool,
) -> *mut zend_string {
    let mut md: [::core::ffi::c_uchar; 64] = [0; 64];
    let mut mdtype: *const EVP_MD = ::core::ptr::null::<EVP_MD>();
    let mut n: ::core::ffi::c_uint = 0;
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    mdtype = php_openssl_get_evp_md_by_name(method);
    if php_zend_type_core::ptr_is_absent(mdtype.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unknown digest algorithm\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    } else if X509_digest(
        peer,
        mdtype,
        &raw mut md as *mut ::core::ffi::c_uchar,
        &raw mut n,
    ) == 0
    {
        php_openssl_release_evp_md(mdtype);
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Could not generate signature\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if raw {
        ret = zend_string_init(
            &raw mut md as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
            n as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        ret = zend_string_alloc(
            n.wrapping_mul(2 as ::core::ffi::c_uint) as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        make_digest_ex(
            &raw mut (*ret).val as *mut ::core::ffi::c_char,
            &raw mut md as *mut ::core::ffi::c_uchar,
            n as size_t,
        );
        *(&raw mut (*ret).val as *mut ::core::ffi::c_char)
            .offset(n.wrapping_mul(2 as ::core::ffi::c_uint) as isize) = '\0' as i32
            as ::core::ffi::c_char;
    }
    php_openssl_release_evp_md(mdtype);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn openssl_x509v3_subjectAltName(
    mut bio: *mut BIO,
    mut extension: *mut PHP_OPENSSL_X509_EXTENSION,
) -> ::core::ffi::c_int {
    let mut names: *mut GENERAL_NAMES = ::core::ptr::null_mut::<GENERAL_NAMES>();
    let mut method: *const X509V3_EXT_METHOD = ::core::ptr::null::<X509V3_EXT_METHOD>();
    let mut extension_data: *const ASN1_OCTET_STRING = ::core::ptr::null::<
        ASN1_OCTET_STRING,
    >();
    let mut i: ::core::ffi::c_long = 0;
    let mut length: ::core::ffi::c_long = 0;
    let mut num: ::core::ffi::c_long = 0;
    let mut p: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    method = X509V3_EXT_get(extension as *mut X509_EXTENSION);
    if php_zend_type_core::ptr_is_absent(method.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    extension_data = X509_EXTENSION_get_data(extension as *mut X509_EXTENSION);
    p = ASN1_STRING_get0_data(extension_data as *const ASN1_STRING);
    length = ASN1_STRING_length(extension_data as *const ASN1_STRING) as size_t
        as ::core::ffi::c_long;
    if (*method).it.is_some() {
        names = ASN1_item_d2i(
            ::core::ptr::null_mut::<*mut ASN1_VALUE>(),
            &raw mut p,
            length,
            (*method).it.expect("non-null function pointer")(),
        ) as *mut GENERAL_NAMES;
    } else {
        names = (*method)
            .d2i
            .expect("non-null function pointer")(NULL_0, &raw mut p, length)
            as *mut GENERAL_NAMES;
    }
    if php_zend_type_core::ptr_is_absent(names.is_null()) {
        php_openssl_store_errors();
        return -(1 as ::core::ffi::c_int);
    }
    num = OPENSSL_sk_num(ossl_check_const_GENERAL_NAME_sk_type(names))
        as ::core::ffi::c_long;
    i = 0 as ::core::ffi::c_long;
    while i < num {
        let mut name: *mut GENERAL_NAME = ::core::ptr::null_mut::<GENERAL_NAME>();
        let mut as_0: *mut ASN1_STRING = ::core::ptr::null_mut::<ASN1_STRING>();
        name = OPENSSL_sk_value(
            ossl_check_const_GENERAL_NAME_sk_type(names),
            i as ::core::ffi::c_int,
        ) as *mut GENERAL_NAME;
        match (*name).type_0 {
            GEN_EMAIL => {
                BIO_puts(bio, b"email:\0" as *const u8 as *const ::core::ffi::c_char);
                as_0 = (*name).d.rfc822Name as *mut ASN1_STRING;
                BIO_write(
                    bio,
                    ASN1_STRING_get0_data(as_0) as *const ::core::ffi::c_void,
                    ASN1_STRING_length(as_0) as size_t as ::core::ffi::c_int,
                );
            }
            GEN_DNS => {
                BIO_puts(bio, b"DNS:\0" as *const u8 as *const ::core::ffi::c_char);
                as_0 = (*name).d.dNSName as *mut ASN1_STRING;
                BIO_write(
                    bio,
                    ASN1_STRING_get0_data(as_0) as *const ::core::ffi::c_void,
                    ASN1_STRING_length(as_0) as size_t as ::core::ffi::c_int,
                );
            }
            GEN_URI => {
                BIO_puts(bio, b"URI:\0" as *const u8 as *const ::core::ffi::c_char);
                as_0 = (*name).d.uniformResourceIdentifier as *mut ASN1_STRING;
                BIO_write(
                    bio,
                    ASN1_STRING_get0_data(as_0) as *const ::core::ffi::c_void,
                    ASN1_STRING_length(as_0) as size_t as ::core::ffi::c_int,
                );
            }
            _ => {
                GENERAL_NAME_print(bio, name);
            }
        }
        if i < num - 1 as ::core::ffi::c_long {
            BIO_puts(bio, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        i += 1;
    }
    OPENSSL_sk_pop_free(
        ossl_check_GENERAL_NAME_sk_type(names as *mut stack_st_GENERAL_NAME),
        ossl_check_GENERAL_NAME_freefunc_type(
            Some(GENERAL_NAME_free as unsafe extern "C" fn(*mut GENERAL_NAME) -> ()),
        ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_load_all_certs_from_file(
    mut cert_file: *mut ::core::ffi::c_char,
    mut cert_file_len: size_t,
    mut arg_num: uint32_t,
) -> *mut stack_st_X509 {
    let mut current_block: u64;
    let mut sk: *mut stack_st_X509_INFO = ::core::ptr::null_mut::<stack_st_X509_INFO>();
    let mut stack: *mut stack_st_X509 = ::core::ptr::null_mut::<stack_st_X509>();
    let mut ret: *mut stack_st_X509 = ::core::ptr::null_mut::<stack_st_X509>();
    let mut in_0: *mut BIO = ::core::ptr::null_mut::<BIO>();
    let mut xi: *mut X509_INFO = ::core::ptr::null_mut::<X509_INFO>();
    let mut cert_path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut i: ::core::ffi::c_int = 0;
    if php_openssl_check_path(
        cert_file,
        cert_file_len,
        &raw mut cert_path as *mut ::core::ffi::c_char,
        arg_num,
    ) {
        in_0 = BIO_new_file(
            &raw mut cert_path as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(in_0.is_null()) {
            php_openssl_store_errors();
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Error opening the file, %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut cert_path as *mut ::core::ffi::c_char,
            );
        } else {
            sk = php_openssl_pem_read_bio_x509_info(in_0);
            if php_zend_type_core::ptr_is_absent(sk.is_null()) {
                php_openssl_store_errors();
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Error reading the file, %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut cert_path as *mut ::core::ffi::c_char,
                );
            } else {
                stack = OPENSSL_sk_new_null() as *mut stack_st_X509;
                if php_zend_type_core::ptr_is_absent(stack.is_null()) {
                    php_openssl_store_errors();
                } else {
                    i = 0 as ::core::ffi::c_int;
                    loop {
                        if !(i < OPENSSL_sk_num(ossl_check_const_X509_INFO_sk_type(sk)))
                        {
                            current_block = 6009453772311597924;
                            break;
                        }
                        xi = OPENSSL_sk_value(ossl_check_const_X509_INFO_sk_type(sk), i)
                            as *mut X509_INFO;
                        if php_zend_type_core::ptr_is_present((*xi).x509.is_null()) {
                            if OPENSSL_sk_push(
                                ossl_check_X509_sk_type(stack),
                                ossl_check_X509_type((*xi).x509)
                                    as *const ::core::ffi::c_void,
                            ) == 0
                            {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_ERROR,
                                    b"Memory allocation failure\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                current_block = 8409177195534347436;
                                break;
                            } else {
                                (*xi).x509 = ::core::ptr::null_mut::<X509>();
                            }
                        }
                        i += 1;
                    }
                    match current_block {
                        8409177195534347436 => {}
                        _ => {
                            if OPENSSL_sk_num(ossl_check_const_X509_sk_type(stack)) == 0
                            {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"No certificates in file, %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut cert_path as *mut ::core::ffi::c_char,
                                );
                            } else {
                                ret = stack;
                                stack = ::core::ptr::null_mut::<stack_st_X509>();
                            }
                        }
                    }
                }
            }
        }
    }
    BIO_free(in_0);
    OPENSSL_sk_pop_free(
        ossl_check_X509_INFO_sk_type(sk),
        ossl_check_X509_INFO_freefunc_type(
            Some(X509_INFO_free as unsafe extern "C" fn(*mut X509_INFO) -> ()),
        ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    OPENSSL_sk_pop_free(
        ossl_check_X509_sk_type(stack),
        ossl_check_X509_freefunc_type(
            Some(X509_free as unsafe extern "C" fn(*mut X509) -> ()),
        ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    );
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_check_cert(
    mut ctx: *mut X509_STORE,
    mut x: *mut X509,
    mut untrustedchain: *mut stack_st_X509,
    mut purpose: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut csc: *mut X509_STORE_CTX = ::core::ptr::null_mut::<X509_STORE_CTX>();
    csc = X509_STORE_CTX_new();
    if php_zend_type_core::ptr_is_absent(csc.is_null()) {
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Memory allocation failure\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if X509_STORE_CTX_init(csc, ctx, x, untrustedchain) == 0 {
        X509_STORE_CTX_free(csc);
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Certificate store initialization failed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if purpose >= 0 as ::core::ffi::c_int
        && X509_STORE_CTX_set_purpose(csc, purpose) == 0
    {
        php_openssl_store_errors();
    }
    ret = X509_verify_cert(csc);
    if ret < 0 as ::core::ffi::c_int {
        php_openssl_store_errors();
    }
    X509_STORE_CTX_free(csc);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_setup_verify(
    mut calist: *mut zval,
    mut arg_num: uint32_t,
) -> *mut X509_STORE {
    let mut store: *mut X509_STORE = ::core::ptr::null_mut::<X509_STORE>();
    let mut dir_lookup: *mut X509_LOOKUP = ::core::ptr::null_mut::<X509_LOOKUP>();
    let mut file_lookup: *mut X509_LOOKUP = ::core::ptr::null_mut::<X509_LOOKUP>();
    let mut ndirs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut nfiles: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut item: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sb: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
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
    let mut file_path: [::core::ffi::c_char; 4096] = [0; 4096];
    store = X509_STORE_new();
    if php_zend_type_core::ptr_is_absent(store.is_null()) {
        php_openssl_store_errors();
        return ::core::ptr::null_mut::<X509_STORE>();
    }
    if php_zend_type_core::ptr_is_present(calist.is_null()) && zval_get_type(calist) as ::core::ffi::c_int == IS_ARRAY {
        let mut __ht: *const HashTable = (*calist).value.arr;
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
                item = _z;
                let mut str: *mut zend_string = zval_try_get_string(item as *mut zval);
                if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    X509_STORE_free(store);
                    return ::core::ptr::null_mut::<X509_STORE>();
                }
                if !php_openssl_check_path_str_ex(
                    str,
                    &raw mut file_path as *mut ::core::ffi::c_char,
                    arg_num,
                    false_0 != 0,
                    true_0 != 0,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ) {
                    zend_string_release(str as *mut zend_string);
                } else {
                    zend_string_release(str as *mut zend_string);
                    if stat(&raw mut file_path as *mut ::core::ffi::c_char, &raw mut sb)
                        == -(1 as ::core::ffi::c_int)
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Unable to stat %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut file_path as *mut ::core::ffi::c_char,
                        );
                    } else if sb.st_mode & S_IFREG as __mode_t == S_IFREG as __mode_t {
                        file_lookup = X509_STORE_add_lookup(store, X509_LOOKUP_file());
                        if php_zend_type_core::ptr_is_absent(file_lookup.is_null())
                            || X509_LOOKUP_ctrl(
                                file_lookup,
                                X509_L_FILE_LOAD,
                                &raw mut file_path as *mut ::core::ffi::c_char,
                                1 as ::core::ffi::c_int as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            ) == 0
                        {
                            php_openssl_store_errors();
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Error loading file %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut file_path as *mut ::core::ffi::c_char,
                            );
                        } else {
                            nfiles += 1;
                        }
                        file_lookup = ::core::ptr::null_mut::<X509_LOOKUP>();
                    } else {
                        dir_lookup = X509_STORE_add_lookup(
                            store,
                            X509_LOOKUP_hash_dir(),
                        );
                        if php_zend_type_core::ptr_is_absent(dir_lookup.is_null())
                            || X509_LOOKUP_ctrl(
                                dir_lookup,
                                X509_L_ADD_DIR,
                                &raw mut file_path as *mut ::core::ffi::c_char,
                                1 as ::core::ffi::c_int as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            ) == 0
                        {
                            php_openssl_store_errors();
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Error loading directory %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut file_path as *mut ::core::ffi::c_char,
                            );
                        } else {
                            ndirs += 1;
                        }
                        dir_lookup = ::core::ptr::null_mut::<X509_LOOKUP>();
                    }
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if nfiles == 0 as ::core::ffi::c_int {
        file_lookup = X509_STORE_add_lookup(store, X509_LOOKUP_file());
        if php_zend_type_core::ptr_is_absent(file_lookup.is_null())
            || X509_LOOKUP_ctrl(
                file_lookup,
                X509_L_FILE_LOAD,
                ::core::ptr::null::<::core::ffi::c_char>(),
                3 as ::core::ffi::c_int as ::core::ffi::c_long,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            ) == 0
        {
            php_openssl_store_errors();
        }
    }
    if ndirs == 0 as ::core::ffi::c_int {
        dir_lookup = X509_STORE_add_lookup(store, X509_LOOKUP_hash_dir());
        if php_zend_type_core::ptr_is_absent(dir_lookup.is_null())
            || X509_LOOKUP_ctrl(
                dir_lookup,
                X509_L_ADD_DIR,
                ::core::ptr::null::<::core::ffi::c_char>(),
                3 as ::core::ffi::c_int as ::core::ffi::c_long,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            ) == 0
        {
            php_openssl_store_errors();
        }
    }
    return store;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_sk_X509_free(mut sk: *mut stack_st_X509) {
    loop {
        let mut x: *mut X509 = OPENSSL_sk_pop(ossl_check_X509_sk_type(sk)) as *mut X509;
        if php_zend_type_core::ptr_is_absent(x.is_null()) {
            break;
        }
        X509_free(x);
    }
    OPENSSL_sk_free(ossl_check_X509_sk_type(sk));
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_array_to_X509_sk(
    mut zcerts: *mut zval,
    mut arg_num: uint32_t,
    mut option_name: *const ::core::ffi::c_char,
) -> *mut stack_st_X509 {
    let mut current_block: u64;
    let mut zcertval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sk: *mut stack_st_X509 = ::core::ptr::null_mut::<stack_st_X509>();
    let mut cert: *mut X509 = ::core::ptr::null_mut::<X509>();
    let mut free_cert: bool = false;
    sk = OPENSSL_sk_new_null() as *mut stack_st_X509;
    if php_zend_type_core::ptr_is_present(sk.is_null()) {
        if zval_get_type(zcerts) as ::core::ffi::c_int == IS_ARRAY {
            let mut __ht: *const HashTable = (*zcerts).value.arr;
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
            loop {
                if !(php_zend_type_core::value_is_positive(_count)) {
                    current_block = 8780555277781410820;
                    break;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    zcertval = _z;
                    cert = php_openssl_x509_from_zval(
                        zcertval,
                        &raw mut free_cert,
                        arg_num,
                        true_0 != 0,
                        option_name,
                    );
                    if php_zend_type_core::ptr_is_absent(cert.is_null()) {
                        current_block = 8780555277781410820;
                        break;
                    }
                    if !free_cert {
                        cert = X509_dup(cert);
                        if php_zend_type_core::ptr_is_absent(cert.is_null()) {
                            php_openssl_store_errors();
                            current_block = 8780555277781410820;
                            break;
                        }
                    }
                    if OPENSSL_sk_push(
                        ossl_check_X509_sk_type(sk),
                        ossl_check_X509_type(cert) as *const ::core::ffi::c_void,
                    ) <= 0 as ::core::ffi::c_int
                    {
                        X509_free(cert);
                        current_block = 13404974611651638714;
                        break;
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        } else {
            cert = php_openssl_x509_from_zval(
                zcerts,
                &raw mut free_cert,
                arg_num,
                false_0 != 0,
                option_name,
            );
            if php_zend_type_core::ptr_is_absent(cert.is_null()) {
                current_block = 8780555277781410820;
            } else {
                if !free_cert {
                    cert = X509_dup(cert);
                    if php_zend_type_core::ptr_is_absent(cert.is_null()) {
                        php_openssl_store_errors();
                        current_block = 8780555277781410820;
                    } else {
                        current_block = 11057878835866523405;
                    }
                } else {
                    current_block = 11057878835866523405;
                }
                match current_block {
                    8780555277781410820 => {}
                    _ => {
                        if OPENSSL_sk_push(
                            ossl_check_X509_sk_type(sk),
                            ossl_check_X509_type(cert) as *const ::core::ffi::c_void,
                        ) <= 0 as ::core::ffi::c_int
                        {
                            X509_free(cert);
                            current_block = 13404974611651638714;
                        } else {
                            current_block = 8780555277781410820;
                        }
                    }
                }
            }
        }
        match current_block {
            8780555277781410820 => {}
            _ => {
                php_openssl_store_errors();
                php_openssl_sk_X509_free(sk);
                sk = ::core::ptr::null_mut::<stack_st_X509>();
            }
        }
    }
    return sk;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_csr_add_subj_entry(
    mut item: *mut zval,
    mut subj: *mut X509_NAME,
    mut nid: ::core::ffi::c_int,
) -> zend_result {
    let mut str_item: *mut zend_string = zval_try_get_string(item as *mut zval);
    if php_zend_type_core::ptr_is_absent(str_item.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if X509_NAME_add_entry_by_NID(
        subj,
        nid,
        MBSTRING_UTF8,
        &raw mut (*str_item).val as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_uchar,
        -(1 as ::core::ffi::c_int),
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    ) == 0
    {
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"dn: add_entry_by_NID %d -> %s (failed; check error queue and value of string_mask OpenSSL option if illegal characters are reported)\0"
                as *const u8 as *const ::core::ffi::c_char,
            nid,
            &raw mut (*str_item).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(str_item as *mut zend_string);
        return FAILURE;
    }
    zend_string_release(str_item as *mut zend_string);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_csr_make(
    mut req: *mut php_x509_request,
    mut csr: *mut X509_REQ,
    mut dn: *mut zval,
    mut attribs: *mut zval,
) -> zend_result {
    let mut dn_sk: *mut stack_st_CONF_VALUE = ::core::ptr::null_mut::<
        stack_st_CONF_VALUE,
    >();
    let mut attr_sk: *mut stack_st_CONF_VALUE = ::core::ptr::null_mut::<
        stack_st_CONF_VALUE,
    >();
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dn_sect: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut attr_sect: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    dn_sect = NCONF_get_string(
        (*req).req_config,
        (*req).section_name,
        b"distinguished_name\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(dn_sect.is_null()) {
        php_openssl_store_errors();
        return FAILURE;
    }
    dn_sk = NCONF_get_section((*req).req_config, dn_sect);
    if php_zend_type_core::ptr_is_absent(dn_sk.is_null()) {
        php_openssl_store_errors();
        return FAILURE;
    }
    attr_sect = php_openssl_conf_get_string(
        (*req).req_config,
        (*req).section_name,
        b"attributes\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(attr_sect.is_null()) {
        attr_sk = ::core::ptr::null_mut::<stack_st_CONF_VALUE>();
    } else {
        attr_sk = NCONF_get_section((*req).req_config, attr_sect);
        if php_zend_type_core::ptr_is_absent(attr_sk.is_null()) {
            php_openssl_store_errors();
            return FAILURE;
        }
    }
    if X509_REQ_set_version(csr, 0 as ::core::ffi::c_long) != 0 {
        let mut i: ::core::ffi::c_int = 0;
        let mut nid: ::core::ffi::c_int = 0;
        let mut type_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut v: *mut CONF_VALUE = ::core::ptr::null_mut::<CONF_VALUE>();
        let mut subj: *mut X509_NAME = ::core::ptr::null_mut::<X509_NAME>();
        let mut item: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut subitem: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut strindex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        subj = X509_NAME_new();
        if php_zend_type_core::ptr_is_absent(subj.is_null()) {
            php_openssl_store_errors();
            return FAILURE;
        }
        let mut __ht: *const HashTable = (*dn).value.arr;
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
                strindex = __key;
                item = _z;
                if php_zend_type_core::ptr_is_present(strindex.is_null()) {
                    let mut nid_0: ::core::ffi::c_int = OBJ_txt2nid(
                        &raw mut (*strindex).val as *mut ::core::ffi::c_char,
                    );
                    if nid_0 != NID_undef {
                        if zval_get_type(item) as ::core::ffi::c_int == IS_ARRAY {
                            let mut __ht_0: *const HashTable = (*item).value.arr;
                            let mut __h_0: zend_ulong = 0;
                            let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<
                                zend_string,
                            >();
                            let mut _idx_0: uint32_t = 0 as uint32_t;
                            let mut _size_0: size_t = (::core::mem::size_of::<zval>()
                                as size_t)
                                .wrapping_add(
                                    ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                        as size_t)
                                        .wrapping_mul(
                                            (::core::mem::size_of::<Bucket>() as size_t)
                                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                                        ),
                                );
                            let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                                as *mut ::core::ffi::c_char)
                                .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
                                as *mut zval;
                            let mut _count_0: uint32_t = (*__ht_0)
                                .nNumUsed
                                .wrapping_sub(_idx_0);
                            while php_zend_type_core::value_is_positive(_count_0) {
                                let mut _z_0: *mut zval = __z_0;
                                if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t)
                                {
                                    __z_0 = __z_0.offset(1);
                                    __h_0 = _idx_0 as zend_ulong;
                                    _idx_0 = _idx_0.wrapping_add(1);
                                } else {
                                    let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
                                    __z_0 = &raw mut (*_p_0
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .val as *mut zval;
                                    __h_0 = (*_p_0).h;
                                    __key_0 = (*_p_0).key as *mut zend_string;
                                    if 0 as ::core::ffi::c_int != 0
                                        && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                                    {
                                        _z_0 = (*_z_0).value.zv as *mut zval;
                                    }
                                }
                                if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0)
                                {
                                    i = __h_0 as ::core::ffi::c_int;
                                    subitem = _z_0;
                                    if php_openssl_csr_add_subj_entry(subitem, subj, nid_0)
                                        as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                                    {
                                        X509_NAME_free(subj);
                                        return FAILURE;
                                    }
                                }
                                _count_0 = _count_0.wrapping_sub(1);
                            }
                        } else if php_openssl_csr_add_subj_entry(item, subj, nid_0)
                            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                        {
                            X509_NAME_free(subj);
                            return FAILURE;
                        }
                    } else {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"dn: %s is not a recognized name\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*strindex).val as *mut ::core::ffi::c_char,
                        );
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
        i = 0 as ::core::ffi::c_int;
        while i < OPENSSL_sk_num(ossl_check_const_CONF_VALUE_sk_type(dn_sk)) {
            let mut len: size_t = 0;
            let mut buffer: [::core::ffi::c_char; 201] = [0; 201];
            v = OPENSSL_sk_value(ossl_check_const_CONF_VALUE_sk_type(dn_sk), i)
                as *mut CONF_VALUE;
            type_0 = (*v).name;
            len = strlen(type_0);
            if !(len < ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize) {
                len = (len as ::core::ffi::c_ulong)
                    .wrapping_sub(
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
                if !(strcmp(
                    b"_default\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0.offset(len as isize),
                ) != 0 as ::core::ffi::c_int)
                {
                    if len > 200 as size_t {
                        len = 200 as size_t;
                    }
                    memcpy(
                        &raw mut buffer as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        type_0 as *const ::core::ffi::c_void,
                        len,
                    );
                    buffer[len as usize] = '\0' as i32 as ::core::ffi::c_char;
                    type_0 = &raw mut buffer as *mut ::core::ffi::c_char;
                    str = type_0;
                    while *str != 0 {
                        if *str as ::core::ffi::c_int == ':' as i32
                            || *str as ::core::ffi::c_int == ',' as i32
                            || *str as ::core::ffi::c_int == '.' as i32
                        {
                            str = str.offset(1);
                            if *str != 0 {
                                type_0 = str;
                            }
                            break;
                        } else {
                            str = str.offset(1);
                        }
                    }
                    nid = OBJ_txt2nid(type_0);
                    if !(X509_NAME_get_index_by_NID(
                        subj,
                        nid,
                        -(1 as ::core::ffi::c_int),
                    ) >= 0 as ::core::ffi::c_int)
                    {
                        if X509_NAME_add_entry_by_txt(
                            subj,
                            type_0,
                            MBSTRING_UTF8,
                            (*v).value as *mut ::core::ffi::c_uchar,
                            -(1 as ::core::ffi::c_int),
                            -(1 as ::core::ffi::c_int),
                            0 as ::core::ffi::c_int,
                        ) == 0
                        {
                            php_openssl_store_errors();
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"add_entry_by_txt %s -> %s (failed)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                type_0,
                                (*v).value,
                            );
                            X509_NAME_free(subj);
                            return FAILURE;
                        }
                        if X509_NAME_entry_count(subj) == 0 {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"No objects specified in config file\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            X509_NAME_free(subj);
                            return FAILURE;
                        }
                    }
                }
            }
            i += 1;
        }
        if X509_REQ_set_subject_name(csr, subj) == 0 {
            php_openssl_store_errors();
            X509_NAME_free(subj);
            return FAILURE;
        }
        X509_NAME_free(subj);
        if php_zend_type_core::ptr_is_present(attribs.is_null()) {
            let mut __ht_1: *const HashTable = (*attribs).value.arr;
            let mut __h_1: zend_ulong = 0;
            let mut __key_1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut _idx_1: uint32_t = 0 as uint32_t;
            let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut __z_1: *mut zval = ((*__ht_1).c2rust_unnamed.arPacked
                as *mut ::core::ffi::c_char)
                .offset((_idx_1 as size_t).wrapping_mul(_size_1) as isize) as *mut zval;
            let mut _count_1: uint32_t = (*__ht_1).nNumUsed.wrapping_sub(_idx_1);
            while php_zend_type_core::value_is_positive(_count_1) {
                let mut _z_1: *mut zval = __z_1;
                if php_zend_type_core::flags_any_set((*__ht_1).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    __z_1 = __z_1.offset(1);
                    __h_1 = _idx_1 as zend_ulong;
                    _idx_1 = _idx_1.wrapping_add(1);
                } else {
                    let mut _p_1: *mut Bucket = __z_1 as *mut Bucket;
                    __z_1 = &raw mut (*_p_1.offset(1 as ::core::ffi::c_int as isize)).val
                        as *mut zval;
                    __h_1 = (*_p_1).h;
                    __key_1 = (*_p_1).key as *mut zend_string;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_1 = (*_z_1).value.zv as *mut zval;
                    }
                }
                if !((zval_get_type(_z_1) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0)
                {
                    strindex = __key_1;
                    item = _z_1;
                    let mut nid_1: ::core::ffi::c_int = 0;
                    if php_zend_type_core::ptr_is_absent(strindex.is_null()) {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"attributes: numeric fild names are not supported\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        nid_1 = OBJ_txt2nid(
                            &raw mut (*strindex).val as *mut ::core::ffi::c_char,
                        );
                        if nid_1 != NID_undef {
                            let mut str_item: *mut zend_string = zval_try_get_string(
                                item as *mut zval,
                            );
                            if php_zend_type_core::ptr_is_absent(str_item.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                return FAILURE;
                            }
                            if X509_REQ_add1_attr_by_NID(
                                csr,
                                nid_1,
                                MBSTRING_UTF8,
                                &raw mut (*str_item).val as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_uchar,
                                (*str_item).len as ::core::ffi::c_int,
                            ) == 0
                            {
                                php_openssl_store_errors();
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"attributes: add_attr_by_NID %d -> %s (failed)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    nid_1,
                                    &raw mut (*str_item).val as *mut ::core::ffi::c_char,
                                );
                                zend_string_release(str_item as *mut zend_string);
                                return FAILURE;
                            }
                            zend_string_release(str_item as *mut zend_string);
                        } else {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"attributes: %s is not a recognized attribute name\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*strindex).val as *mut ::core::ffi::c_char,
                            );
                        }
                    }
                }
                _count_1 = _count_1.wrapping_sub(1);
            }
            i = 0 as ::core::ffi::c_int;
            while i < OPENSSL_sk_num(ossl_check_const_CONF_VALUE_sk_type(attr_sk)) {
                v = OPENSSL_sk_value(ossl_check_const_CONF_VALUE_sk_type(attr_sk), i)
                    as *mut CONF_VALUE;
                nid = OBJ_txt2nid((*v).name);
                if !(X509_REQ_get_attr_by_NID(csr, nid, -(1 as ::core::ffi::c_int))
                    >= 0 as ::core::ffi::c_int)
                {
                    if X509_REQ_add1_attr_by_txt(
                        csr,
                        (*v).name,
                        MBSTRING_UTF8,
                        (*v).value as *mut ::core::ffi::c_uchar,
                        -(1 as ::core::ffi::c_int),
                    ) == 0
                    {
                        php_openssl_store_errors();
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"add1_attr_by_txt %s -> %s (failed; check error queue and value of string_mask OpenSSL option if illegal characters are reported)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*v).name,
                            (*v).value,
                        );
                        return FAILURE;
                    }
                }
                i += 1;
            }
        }
        if X509_REQ_set_pubkey(csr, (*req).priv_key) == 0 {
            php_openssl_store_errors();
        }
    } else {
        php_openssl_store_errors();
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_csr_from_str(
    mut csr_str: *mut zend_string,
    mut arg_num: uint32_t,
) -> *mut X509_REQ {
    let mut csr: *mut X509_REQ = ::core::ptr::null_mut::<X509_REQ>();
    let mut file_path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut in_0: *mut BIO = ::core::ptr::null_mut::<BIO>();
    if (*csr_str).len > 7 as size_t
        && memcmp(
            &raw mut (*csr_str).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            b"file://\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0 as ::core::ffi::c_int
    {
        if !php_openssl_check_path_str(
            csr_str,
            &raw mut file_path as *mut ::core::ffi::c_char,
            arg_num,
        ) {
            return ::core::ptr::null_mut::<X509_REQ>();
        }
        in_0 = BIO_new_file(
            &raw mut file_path as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        in_0 = BIO_new_mem_buf(
            &raw mut (*csr_str).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (*csr_str).len as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_absent(in_0.is_null()) {
        php_openssl_store_errors();
        return ::core::ptr::null_mut::<X509_REQ>();
    }
    csr = php_openssl_pem_read_bio_x509_req(in_0);
    if php_zend_type_core::ptr_is_absent(csr.is_null()) {
        php_openssl_store_errors();
    }
    BIO_free(in_0);
    return csr;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_csr_from_param(
    mut csr_obj: *mut zend_object,
    mut csr_str: *mut zend_string,
    mut arg_num: uint32_t,
) -> *mut X509_REQ {
    if php_zend_type_core::ptr_is_present(csr_obj.is_null()) {
        return (*php_openssl_request_from_obj(csr_obj)).csr;
    }
    return php_openssl_csr_from_str(csr_str, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_extract_public_key(
    mut priv_key: *mut EVP_PKEY,
) -> *mut EVP_PKEY {
    let mut bio: *mut BIO = BIO_new(BIO_s_mem());
    if php_zend_type_core::ptr_is_absent(bio.is_null()) || PEM_write_bio_PUBKEY(bio, priv_key) == 0 {
        BIO_free(bio);
        return ::core::ptr::null_mut::<EVP_PKEY>();
    }
    let mut pub_key: *mut EVP_PKEY = php_openssl_pem_read_bio_public_key(bio);
    BIO_free(bio);
    return pub_key;
}
unsafe extern "C" fn php_openssl_pem_password_cb(
    mut buf: *mut ::core::ffi::c_char,
    mut size: ::core::ffi::c_int,
    mut rwflag: ::core::ffi::c_int,
    mut userdata: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut password: *mut php_openssl_pem_password = userdata
        as *mut php_openssl_pem_password;
    if php_zend_type_core::ptr_is_absent(password.is_null()) || php_zend_type_core::ptr_is_absent((*password).key.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    size = if (*password).len > size { size } else { (*password).len };
    memcpy(
        buf as *mut ::core::ffi::c_void,
        (*password).key as *const ::core::ffi::c_void,
        size as size_t,
    );
    return size;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_from_zval(
    mut val: *mut zval,
    mut public_key: ::core::ffi::c_int,
    mut passphrase: *mut ::core::ffi::c_char,
    mut passphrase_len: size_t,
    mut arg_num: uint32_t,
) -> *mut EVP_PKEY {
    let mut key: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut cert: *mut X509 = ::core::ptr::null_mut::<X509>();
    let mut free_cert: bool = false_0 != 0;
    let mut is_file: bool = false_0 != 0;
    let mut file_path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
        let mut zphrase: *mut zval = ::core::ptr::null_mut::<zval>();
        zphrase = zend_hash_index_find((*val).value.arr, 1 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_absent(zphrase.is_null()) {
            zend_value_error(
                b"Key array must be of the form array(0 => key, 1 => phrase)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<EVP_PKEY>();
        }
        if zval_get_type(zphrase) as ::core::ffi::c_int == IS_STRING {
            passphrase = &raw mut (*(*zphrase).value.str_0).val
                as *mut ::core::ffi::c_char;
            passphrase_len = (*(*zphrase).value.str_0).len;
        } else {
            let mut _z1: *mut zval = &raw mut tmp;
            let mut _z2: *const zval = zphrase;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            if !try_convert_to_string(&raw mut tmp) {
                zval_ptr_dtor(&raw mut tmp);
                return ::core::ptr::null_mut::<EVP_PKEY>();
            }
            passphrase = &raw mut (*tmp.value.str_0).val as *mut ::core::ffi::c_char;
            passphrase_len = (*tmp.value.str_0).len;
        }
        val = zend_hash_index_find((*val).value.arr, 0 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_absent(val.is_null()) {
            zend_value_error(
                b"Key array must be of the form array(0 => key, 1 => phrase)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                zval_ptr_dtor_str(&raw mut tmp);
            }
            return ::core::ptr::null_mut::<EVP_PKEY>();
        }
    }
    if php_openssl_is_pkey_ce(val) {
        let mut obj: *mut php_openssl_pkey_object = php_openssl_pkey_from_obj(
            (*val).value.obj as *mut zend_object,
        );
        key = (*obj).pkey;
        let mut is_priv: bool = (*obj).is_private;
        if php_zend_type_core::value_is_zero(public_key) && !is_priv {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Supplied key param is a public key\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                zval_ptr_dtor_str(&raw mut tmp);
            }
            return ::core::ptr::null_mut::<EVP_PKEY>();
        }
        if php_zend_type_core::value_is_nonzero(public_key) && php_zend_type_core::value_is_nonzero(is_priv as ::core::ffi::c_int) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Don't know how to get public key from this private key\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                zval_ptr_dtor_str(&raw mut tmp);
            }
            return ::core::ptr::null_mut::<EVP_PKEY>();
        } else {
            if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                zval_ptr_dtor_str(&raw mut tmp);
            }
            EVP_PKEY_up_ref(key);
            return key;
        }
    } else if php_openssl_is_certificate_ce(val) {
        cert = (*php_openssl_certificate_from_obj((*val).value.obj as *mut zend_object))
            .x509;
    } else {
        if !(zval_get_type(val) as ::core::ffi::c_int == IS_STRING
            || zval_get_type(val) as ::core::ffi::c_int == IS_OBJECT)
        {
            if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                zval_ptr_dtor_str(&raw mut tmp);
            }
            return ::core::ptr::null_mut::<EVP_PKEY>();
        }
        let mut val_str: *mut zend_string = zval_try_get_string(val as *mut zval);
        if php_zend_type_core::ptr_is_absent(val_str.is_null()) {
            if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                zval_ptr_dtor_str(&raw mut tmp);
            }
            return ::core::ptr::null_mut::<EVP_PKEY>();
        }
        if (*val_str).len > 7 as size_t
            && memcmp(
                &raw mut (*val_str).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                b"file://\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0 as ::core::ffi::c_int
        {
            if !php_openssl_check_path_str(
                val_str,
                &raw mut file_path as *mut ::core::ffi::c_char,
                arg_num,
            ) {
                zend_string_release_ex(val_str as *mut zend_string, false_0 != 0);
                if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                    zval_ptr_dtor_str(&raw mut tmp);
                }
                return ::core::ptr::null_mut::<EVP_PKEY>();
            }
            is_file = true_0 != 0;
        }
        if php_zend_type_core::value_is_nonzero(public_key) {
            php_openssl_errors_set_mark();
            cert = php_openssl_x509_from_str(
                val_str,
                arg_num,
                false_0 != 0,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(cert.is_null()) {
                free_cert = 1 as ::core::ffi::c_int != 0;
            } else {
                php_openssl_errors_restore_mark();
                let mut in_0: *mut BIO = ::core::ptr::null_mut::<BIO>();
                if is_file {
                    in_0 = BIO_new_file(
                        &raw mut file_path as *mut ::core::ffi::c_char,
                        b"r\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    in_0 = BIO_new_mem_buf(
                        &raw mut (*val_str).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (*val_str).len as ::core::ffi::c_int,
                    );
                }
                if php_zend_type_core::ptr_is_absent(in_0.is_null()) {
                    php_openssl_store_errors();
                    zend_string_release_ex(val_str as *mut zend_string, false_0 != 0);
                    if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                        zval_ptr_dtor_str(&raw mut tmp);
                    }
                    return ::core::ptr::null_mut::<EVP_PKEY>();
                }
                key = php_openssl_pem_read_bio_public_key(in_0);
                BIO_free(in_0);
            }
        } else {
            let mut in_1: *mut BIO = ::core::ptr::null_mut::<BIO>();
            if is_file {
                in_1 = BIO_new_file(
                    &raw mut file_path as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                in_1 = BIO_new_mem_buf(
                    &raw mut (*val_str).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (*val_str).len as ::core::ffi::c_int,
                );
            }
            if php_zend_type_core::ptr_is_absent(in_1.is_null()) {
                zend_string_release_ex(val_str as *mut zend_string, false_0 != 0);
                if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
                    zval_ptr_dtor_str(&raw mut tmp);
                }
                return ::core::ptr::null_mut::<EVP_PKEY>();
            }
            if php_zend_type_core::ptr_is_absent(passphrase.is_null()) {
                key = php_openssl_pem_read_bio_private_key(in_1, None, NULL_0);
            } else {
                let mut password: php_openssl_pem_password = php_openssl_pem_password {
                    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    len: 0,
                };
                password.key = passphrase;
                password.len = passphrase_len as ::core::ffi::c_int;
                key = php_openssl_pem_read_bio_private_key(
                    in_1,
                    Some(
                        php_openssl_pem_password_cb
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_char,
                                ::core::ffi::c_int,
                                ::core::ffi::c_int,
                                *mut ::core::ffi::c_void,
                            ) -> ::core::ffi::c_int,
                    ),
                    &raw mut password as *mut ::core::ffi::c_void,
                );
            }
            BIO_free(in_1);
        }
        zend_string_release_ex(val_str as *mut zend_string, false_0 != 0);
    }
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        php_openssl_store_errors();
        if php_zend_type_core::value_is_nonzero(public_key) && php_zend_type_core::ptr_is_present(cert.is_null()) {
            key = X509_get_pubkey(cert);
            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                php_openssl_store_errors();
            }
        }
    }
    if free_cert {
        X509_free(cert);
    }
    if zval_get_type(&raw mut tmp) as ::core::ffi::c_int == IS_STRING {
        zval_ptr_dtor_str(&raw mut tmp);
    }
    return key;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_derive(
    mut key: *mut EVP_PKEY,
    mut peer_key: *mut EVP_PKEY,
    mut requested_key_size: size_t,
) -> *mut zend_string {
    let mut key_size: size_t = requested_key_size;
    let mut ctx: *mut EVP_PKEY_CTX = EVP_PKEY_CTX_new(
        key,
        ::core::ptr::null_mut::<ENGINE>(),
    );
    if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if EVP_PKEY_derive_init(ctx) <= 0 as ::core::ffi::c_int
        || EVP_PKEY_derive_set_peer(ctx, peer_key) <= 0 as ::core::ffi::c_int
        || php_zend_type_core::value_is_zero(key_size)
            && EVP_PKEY_derive(
                ctx,
                ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
                &raw mut key_size,
            ) <= 0 as ::core::ffi::c_int
    {
        php_openssl_store_errors();
        EVP_PKEY_CTX_free(ctx);
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut result: *mut zend_string = zend_string_alloc(
        key_size,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    if EVP_PKEY_derive(
        ctx,
        &raw mut (*result).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        &raw mut key_size,
    ) <= 0 as ::core::ffi::c_int
    {
        php_openssl_store_errors();
        zend_string_release_ex(result as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        EVP_PKEY_CTX_free(ctx);
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*result).len = key_size;
    *(&raw mut (*result).val as *mut ::core::ffi::c_char).offset(key_size as isize) = 0
        as ::core::ffi::c_char;
    EVP_PKEY_CTX_free(ctx);
    return result;
}
unsafe extern "C" fn php_openssl_get_evp_pkey_type(
    mut key_type: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    match key_type {
        0 => return EVP_PKEY_RSA,
        1 => return EVP_PKEY_DSA,
        2 => return EVP_PKEY_DH,
        3 => return EVP_PKEY_EC,
        4 => return EVP_PKEY_X25519,
        5 => return EVP_PKEY_ED25519,
        6 => return EVP_PKEY_X448,
        7 => return EVP_PKEY_ED448,
        _ => return -(1 as ::core::ffi::c_int),
    };
}
unsafe extern "C" fn php_openssl_get_evp_pkey_name(
    mut key_type: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    match key_type {
        0 => return b"RSA\0" as *const u8 as *const ::core::ffi::c_char,
        1 => return b"DSA\0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"DH\0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"EC\0" as *const u8 as *const ::core::ffi::c_char,
        4 => return b"X25519\0" as *const u8 as *const ::core::ffi::c_char,
        5 => return b"ED25519\0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"X448\0" as *const u8 as *const ::core::ffi::c_char,
        7 => return b"ED448\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_generate_private_key(
    mut req: *mut php_x509_request,
) -> *mut EVP_PKEY {
    let mut current_block: u64;
    if ((*req).priv_key_type == OPENSSL_KEYTYPE_RSA as ::core::ffi::c_int
        || (*req).priv_key_type == OPENSSL_KEYTYPE_DH as ::core::ffi::c_int
        || (*req).priv_key_type == OPENSSL_KEYTYPE_DSA as ::core::ffi::c_int)
        && (*req).priv_key_bits < MIN_KEY_LENGTH
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Private key length must be at least %d bits, configured to %d\0"
                as *const u8 as *const ::core::ffi::c_char,
            MIN_KEY_LENGTH,
            (*req).priv_key_bits,
        );
        return ::core::ptr::null_mut::<EVP_PKEY>();
    }
    let mut type_0: ::core::ffi::c_int = php_openssl_get_evp_pkey_type(
        (*req).priv_key_type,
    );
    if type_0 < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unsupported private key type\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<EVP_PKEY>();
    }
    let mut name: *const ::core::ffi::c_char = php_openssl_get_evp_pkey_name(
        (*req).priv_key_type,
    );
    let mut egdsocket: ::core::ffi::c_int = 0;
    let mut seeded: ::core::ffi::c_int = 0;
    let mut randfile: *mut ::core::ffi::c_char = php_openssl_conf_get_string(
        (*req).req_config,
        (*req).section_name,
        b"RANDFILE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_openssl_load_rand_file(randfile, &raw mut egdsocket, &raw mut seeded);
    let mut key: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut params: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut ctx: *mut EVP_PKEY_CTX = php_openssl_pkey_new_from_name(name, type_0);
    if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
        php_openssl_store_errors();
    } else {
        if type_0 != EVP_PKEY_RSA {
            if EVP_PKEY_paramgen_init(ctx) <= 0 as ::core::ffi::c_int {
                php_openssl_store_errors();
                current_block = 5605951471612119617;
            } else {
                match type_0 {
                    EVP_PKEY_DSA => {
                        if EVP_PKEY_CTX_set_dsa_paramgen_bits(ctx, (*req).priv_key_bits)
                            <= 0 as ::core::ffi::c_int
                        {
                            php_openssl_store_errors();
                            current_block = 5605951471612119617;
                        } else {
                            current_block = 15345278821338558188;
                        }
                    }
                    EVP_PKEY_DH => {
                        if EVP_PKEY_CTX_set_dh_paramgen_prime_len(
                            ctx,
                            (*req).priv_key_bits,
                        ) <= 0 as ::core::ffi::c_int
                        {
                            php_openssl_store_errors();
                            current_block = 5605951471612119617;
                        } else {
                            current_block = 15345278821338558188;
                        }
                    }
                    EVP_PKEY_EC => {
                        if (*req).curve_name == NID_undef {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Missing configuration value: \"curve_name\" not set\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            current_block = 5605951471612119617;
                        } else if EVP_PKEY_CTX_set_ec_paramgen_curve_nid(
                            ctx,
                            (*req).curve_name,
                        ) <= 0 as ::core::ffi::c_int
                            || EVP_PKEY_CTX_set_ec_param_enc(ctx, OPENSSL_EC_NAMED_CURVE)
                                <= 0 as ::core::ffi::c_int
                        {
                            php_openssl_store_errors();
                            current_block = 5605951471612119617;
                        } else {
                            current_block = 15345278821338558188;
                        }
                    }
                    EVP_PKEY_X25519
                    | EVP_PKEY_ED25519
                    | EVP_PKEY_X448
                    | EVP_PKEY_ED448 => {
                        current_block = 15345278821338558188;
                    }
                    _ => {
                        unreachable!();
                    }
                }
                match current_block {
                    5605951471612119617 => {}
                    _ => {
                        if EVP_PKEY_paramgen(ctx, &raw mut params)
                            <= 0 as ::core::ffi::c_int
                        {
                            php_openssl_store_errors();
                            current_block = 5605951471612119617;
                        } else {
                            EVP_PKEY_CTX_free(ctx);
                            ctx = php_openssl_pkey_new_from_pkey(params);
                            if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
                                php_openssl_store_errors();
                                current_block = 5605951471612119617;
                            } else {
                                current_block = 14434620278749266018;
                            }
                        }
                    }
                }
            }
        } else {
            current_block = 14434620278749266018;
        }
        match current_block {
            5605951471612119617 => {}
            _ => {
                if EVP_PKEY_keygen_init(ctx) <= 0 as ::core::ffi::c_int {
                    php_openssl_store_errors();
                } else if type_0 == EVP_PKEY_RSA
                    && EVP_PKEY_CTX_set_rsa_keygen_bits(ctx, (*req).priv_key_bits)
                        <= 0 as ::core::ffi::c_int
                {
                    php_openssl_store_errors();
                } else if EVP_PKEY_keygen(ctx, &raw mut key) <= 0 as ::core::ffi::c_int {
                    php_openssl_store_errors();
                } else {
                    (*req).priv_key = key;
                }
            }
        }
    }
    php_openssl_write_rand_file(randfile, egdsocket, seeded);
    EVP_PKEY_free(params);
    EVP_PKEY_CTX_free(ctx);
    return key;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_add_bn_to_array(
    mut ary: *mut zval,
    mut bn: *const BIGNUM,
    mut name: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(bn.is_null()) {
        let mut len: ::core::ffi::c_int = (BN_num_bits(bn) + 7 as ::core::ffi::c_int)
            / 8 as ::core::ffi::c_int;
        let mut str: *mut zend_string = zend_string_alloc(
            len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        BN_bn2bin(
            bn,
            &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        );
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(len as isize) = 0
            as ::core::ffi::c_char;
        add_assoc_str(ary, name, str);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_dh_pub_from_priv(
    mut priv_key: *mut BIGNUM,
    mut g: *mut BIGNUM,
    mut p: *mut BIGNUM,
) -> *mut BIGNUM {
    let mut pub_key: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut priv_key_const_time: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut ctx: *mut BN_CTX = ::core::ptr::null_mut::<BN_CTX>();
    pub_key = BN_new();
    if php_zend_type_core::ptr_is_absent(pub_key.is_null()) {
        php_openssl_store_errors();
        return ::core::ptr::null_mut::<BIGNUM>();
    }
    priv_key_const_time = BN_new();
    if php_zend_type_core::ptr_is_absent(priv_key_const_time.is_null()) {
        BN_free(pub_key);
        php_openssl_store_errors();
        return ::core::ptr::null_mut::<BIGNUM>();
    }
    ctx = BN_CTX_new();
    if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
        BN_free(pub_key);
        BN_free(priv_key_const_time);
        php_openssl_store_errors();
        return ::core::ptr::null_mut::<BIGNUM>();
    }
    BN_with_flags(priv_key_const_time, priv_key, BN_FLG_CONSTTIME);
    if BN_mod_exp_mont(
        pub_key,
        g,
        priv_key_const_time,
        p,
        ctx,
        ::core::ptr::null_mut::<BN_MONT_CTX>(),
    ) == 0
    {
        BN_free(pub_key);
        php_openssl_store_errors();
        pub_key = ::core::ptr::null_mut::<BIGNUM>();
    }
    BN_free(priv_key_const_time);
    BN_CTX_free(ctx);
    return pub_key;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_bio_new_file(
    mut filename: *const ::core::ffi::c_char,
    mut filename_len: size_t,
    mut arg_num: uint32_t,
    mut mode: *const ::core::ffi::c_char,
) -> *mut BIO {
    let mut file_path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut bio: *mut BIO = ::core::ptr::null_mut::<BIO>();
    if !php_openssl_check_path(
        filename,
        filename_len,
        &raw mut file_path as *mut ::core::ffi::c_char,
        arg_num,
    ) {
        return ::core::ptr::null_mut::<BIO>();
    }
    bio = BIO_new_file(&raw mut file_path as *mut ::core::ffi::c_char, mode);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        php_openssl_store_errors();
        return ::core::ptr::null_mut::<BIO>();
    }
    return bio;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_add_method_or_alias(
    mut name: *const OBJ_NAME,
    mut arg: *mut ::core::ffi::c_void,
) {
    add_next_index_string(arg as *mut zval, (*name).name as *mut ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_add_method(
    mut name: *const OBJ_NAME,
    mut arg: *mut ::core::ffi::c_void,
) {
    if (*name).alias == 0 as ::core::ffi::c_int {
        add_next_index_string(
            arg as *mut zval,
            (*name).name as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_md_methods(
    mut return_value: *mut zval,
    mut aliases: bool,
) {
    let mut __arr: *mut zend_array = if 0 != 0 {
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
    OBJ_NAME_do_all_sorted(
        OBJ_NAME_TYPE_MD_METH,
        if php_zend_type_core::value_is_nonzero(aliases as ::core::ffi::c_int) {
            Some(
                php_openssl_add_method_or_alias
                    as unsafe extern "C" fn(
                        *const OBJ_NAME,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            )
        } else {
            Some(
                php_openssl_add_method
                    as unsafe extern "C" fn(
                        *const OBJ_NAME,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            )
        },
        return_value as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_load_cipher_mode(
    mut mode: *mut php_openssl_cipher_mode,
    mut cipher_type: *const EVP_CIPHER,
) {
    let mut cipher_mode: ::core::ffi::c_int = EVP_CIPHER_get_mode(cipher_type);
    memset(
        mode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_openssl_cipher_mode>() as size_t,
    );
    match cipher_mode {
        EVP_CIPH_GCM_MODE | EVP_CIPH_CCM_MODE | EVP_CIPH_OCB_MODE => {
            (*mode).set_tag_length_always = cipher_mode == EVP_CIPH_OCB_MODE;
            php_openssl_set_aead_flags(mode);
            (*mode).set_tag_length_when_encrypting = cipher_mode == EVP_CIPH_CCM_MODE;
            (*mode).is_single_run_aead = cipher_mode == EVP_CIPH_CCM_MODE;
        }
        _ => {
            if EVP_CIPHER_get_nid(cipher_type) == NID_chacha20_poly1305 {
                php_openssl_set_aead_flags(mode);
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_validate_iv(
    mut piv: *mut *const ::core::ffi::c_char,
    mut piv_len: *mut size_t,
    mut iv_required_len: size_t,
    mut free_iv: *mut bool,
    mut cipher_ctx: *mut EVP_CIPHER_CTX,
    mut mode: *mut php_openssl_cipher_mode,
) -> zend_result {
    let mut iv_new: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*mode).is_aead {
        if EVP_CIPHER_CTX_ctrl(
            cipher_ctx,
            (*mode).aead_ivlen_flag,
            *piv_len as ::core::ffi::c_int,
            NULL_0,
        ) <= 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Setting of IV length for AEAD mode failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        return SUCCESS;
    }
    if *piv_len == iv_required_len {
        return SUCCESS;
    }
    iv_new = _ecalloc(1 as size_t, iv_required_len.wrapping_add(1 as size_t))
        as *mut ::core::ffi::c_char;
    if *piv_len == 0 as size_t {
        *piv_len = iv_required_len;
        *piv = iv_new;
        *free_iv = 1 as ::core::ffi::c_int != 0;
        return SUCCESS;
    }
    if *piv_len < iv_required_len {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"IV passed is only %zd bytes long, cipher expects an IV of precisely %zd bytes, padding with \\0\0"
                as *const u8 as *const ::core::ffi::c_char,
            *piv_len,
            iv_required_len,
        );
        memcpy(
            iv_new as *mut ::core::ffi::c_void,
            *piv as *const ::core::ffi::c_void,
            *piv_len,
        );
        *piv_len = iv_required_len;
        *piv = iv_new;
        *free_iv = 1 as ::core::ffi::c_int != 0;
        return SUCCESS;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"IV passed is %zd bytes long which is longer than the %zd expected by selected cipher, truncating\0"
            as *const u8 as *const ::core::ffi::c_char,
        *piv_len,
        iv_required_len,
    );
    memcpy(
        iv_new as *mut ::core::ffi::c_void,
        *piv as *const ::core::ffi::c_void,
        iv_required_len,
    );
    *piv_len = iv_required_len;
    *piv = iv_new;
    *free_iv = 1 as ::core::ffi::c_int != 0;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_cipher_init(
    mut cipher_type: *const EVP_CIPHER,
    mut cipher_ctx: *mut EVP_CIPHER_CTX,
    mut mode: *mut php_openssl_cipher_mode,
    mut ppassword: *mut *const ::core::ffi::c_char,
    mut ppassword_len: *mut size_t,
    mut free_password: *mut bool,
    mut piv: *mut *const ::core::ffi::c_char,
    mut piv_len: *mut size_t,
    mut free_iv: *mut bool,
    mut tag: *const ::core::ffi::c_char,
    mut tag_len: ::core::ffi::c_int,
    mut options: zend_long,
    mut enc: ::core::ffi::c_int,
) -> zend_result {
    let mut key: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut key_len: ::core::ffi::c_int = 0;
    let mut password_len: ::core::ffi::c_int = 0;
    let mut max_iv_len: size_t = 0;
    *free_password = 0 as ::core::ffi::c_int != 0;
    max_iv_len = EVP_CIPHER_get_iv_length(cipher_type) as size_t;
    if php_zend_type_core::value_is_nonzero(enc) && *piv_len == 0 as size_t && php_zend_type_core::value_is_positive(max_iv_len)
        && !(*mode).is_aead
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Using an empty Initialization Vector (iv) is potentially insecure and not recommended\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if EVP_CipherInit_ex(
        cipher_ctx,
        cipher_type,
        ::core::ptr::null_mut::<ENGINE>(),
        ::core::ptr::null::<::core::ffi::c_uchar>(),
        ::core::ptr::null::<::core::ffi::c_uchar>(),
        enc,
    ) == 0
    {
        php_openssl_store_errors();
        return FAILURE;
    }
    if php_openssl_validate_iv(piv, piv_len, max_iv_len, free_iv, cipher_ctx, mode)
        as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero((*mode).set_tag_length_always as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(enc) && php_zend_type_core::value_is_nonzero((*mode).set_tag_length_when_encrypting as ::core::ffi::c_int)
    {
        if EVP_CIPHER_CTX_ctrl(cipher_ctx, (*mode).aead_set_tag_flag, tag_len, NULL_0)
            <= 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Setting tag length for AEAD cipher failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    if php_zend_type_core::value_is_zero(enc) && php_zend_type_core::ptr_is_present(tag.is_null()) && tag_len > 0 as ::core::ffi::c_int {
        if !(*mode).is_aead {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"The tag cannot be used because the cipher algorithm does not support AEAD\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else if EVP_CIPHER_CTX_ctrl(
            cipher_ctx,
            (*mode).aead_set_tag_flag,
            tag_len,
            tag as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ) <= 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Setting tag for AEAD cipher decryption failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    password_len = *ppassword_len as ::core::ffi::c_int;
    key_len = EVP_CIPHER_get_key_length(cipher_type);
    if key_len > password_len {
        if OPENSSL_DONT_ZERO_PAD_KEY as zend_long & options != 0
            && EVP_CIPHER_CTX_set_key_length(cipher_ctx, password_len) == 0
        {
            php_openssl_store_errors();
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Key length cannot be set for the cipher algorithm\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        key = (if 0 != 0 {
            if key_len <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if key_len <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if key_len <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if key_len <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if key_len <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if key_len <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if key_len <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if key_len <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if key_len <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if key_len <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if key_len <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if key_len <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if key_len <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if key_len <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if key_len <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if key_len <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if key_len <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if key_len <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if key_len <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if key_len <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if key_len <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if key_len <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if key_len <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if key_len <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if key_len <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if key_len <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if key_len <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if key_len <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if key_len <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if key_len <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if key_len as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(key_len as size_t)
            } else {
                _emalloc_huge(key_len as size_t)
            }
        } else {
            _emalloc(key_len as size_t)
        }) as *mut ::core::ffi::c_uchar;
        memset(
            key as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            key_len as size_t,
        );
        memcpy(
            key as *mut ::core::ffi::c_void,
            *ppassword as *const ::core::ffi::c_void,
            password_len as size_t,
        );
        *ppassword = key as *mut ::core::ffi::c_char;
        *ppassword_len = key_len as size_t;
        *free_password = 1 as ::core::ffi::c_int != 0;
    } else {
        if password_len > key_len
            && EVP_CIPHER_CTX_set_key_length(cipher_ctx, password_len) == 0
        {
            php_openssl_store_errors();
        }
        key = *ppassword as *mut ::core::ffi::c_uchar;
    }
    if EVP_CipherInit_ex(
        cipher_ctx,
        ::core::ptr::null::<EVP_CIPHER>(),
        ::core::ptr::null_mut::<ENGINE>(),
        key,
        *piv as *mut ::core::ffi::c_uchar,
        enc,
    ) == 0
    {
        php_openssl_store_errors();
        return FAILURE;
    }
    if php_zend_type_core::flags_any_set(options, OPENSSL_ZERO_PADDING as zend_long) {
        EVP_CIPHER_CTX_set_padding(cipher_ctx, 0 as ::core::ffi::c_int);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_cipher_update(
    mut cipher_type: *const EVP_CIPHER,
    mut cipher_ctx: *mut EVP_CIPHER_CTX,
    mut mode: *mut php_openssl_cipher_mode,
    mut poutbuf: *mut *mut zend_string,
    mut poutlen: *mut ::core::ffi::c_int,
    mut data: *const ::core::ffi::c_char,
    mut data_len: size_t,
    mut aad: *const ::core::ffi::c_char,
    mut aad_len: size_t,
    mut enc: ::core::ffi::c_int,
) -> zend_result {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outlen: size_t = data_len
        .wrapping_add(EVP_CIPHER_get_block_size(cipher_type) as size_t);
    if php_zend_type_core::value_is_nonzero((*mode).is_single_run_aead as ::core::ffi::c_int)
        && EVP_CipherUpdate(
            cipher_ctx,
            ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
            &raw mut i,
            ::core::ptr::null::<::core::ffi::c_uchar>(),
            data_len as ::core::ffi::c_int,
        ) == 0
    {
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Setting of data length failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero((*mode).is_aead as ::core::ffi::c_int)
        && EVP_CipherUpdate(
            cipher_ctx,
            ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
            &raw mut i,
            aad as *const ::core::ffi::c_uchar,
            aad_len as ::core::ffi::c_int,
        ) == 0
    {
        php_openssl_store_errors();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Setting of additional application data failed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if EVP_CIPHER_get_mode(cipher_type) == EVP_CIPH_WRAP_MODE {
        outlen = outlen.wrapping_add(EVP_CIPHER_get_block_size(cipher_type) as size_t);
    }
    *poutbuf = zend_string_alloc(outlen, false_0 != 0) as *mut zend_string;
    if EVP_CipherUpdate(
        cipher_ctx,
        &raw mut (**poutbuf).val as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_uchar,
        &raw mut i,
        data as *const ::core::ffi::c_uchar,
        data_len as ::core::ffi::c_int,
    ) == 0
    {
        php_openssl_store_errors();
        zend_string_release_ex(*poutbuf, 0 as ::core::ffi::c_int != 0);
        return FAILURE;
    }
    *poutlen = i;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_encrypt(
    mut data: *const ::core::ffi::c_char,
    mut data_len: size_t,
    mut method: *const ::core::ffi::c_char,
    mut method_len: size_t,
    mut password: *const ::core::ffi::c_char,
    mut password_len: size_t,
    mut options: zend_long,
    mut iv: *const ::core::ffi::c_char,
    mut iv_len: size_t,
    mut tag: *mut zval,
    mut tag_len: zend_long,
    mut aad: *const ::core::ffi::c_char,
    mut aad_len: size_t,
) -> *mut zend_string {
    let mut cipher_type: *const EVP_CIPHER = ::core::ptr::null::<EVP_CIPHER>();
    let mut cipher_ctx: *mut EVP_CIPHER_CTX = ::core::ptr::null_mut::<EVP_CIPHER_CTX>();
    let mut mode: php_openssl_cipher_mode = php_openssl_cipher_mode {
        is_aead: false,
        is_single_run_aead: false,
        set_tag_length_always: false,
        set_tag_length_when_encrypting: false,
        aead_get_tag_flag: 0,
        aead_set_tag_flag: 0,
        aead_ivlen_flag: 0,
    };
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outlen: ::core::ffi::c_int = 0;
    let mut free_iv: bool = 0 as ::core::ffi::c_int != 0;
    let mut free_password: bool = 0 as ::core::ffi::c_int != 0;
    let mut outbuf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (data_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"data is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (password_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"password is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (aad_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"aad is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if ((tag_len > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (tag_len
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"tag_len is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    cipher_type = php_openssl_get_evp_cipher_by_name(method);
    if php_zend_type_core::ptr_is_absent(cipher_type.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unknown cipher algorithm\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    cipher_ctx = EVP_CIPHER_CTX_new();
    if php_zend_type_core::ptr_is_absent(cipher_ctx.is_null()) {
        php_openssl_release_evp_cipher(cipher_type);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to create cipher context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    php_openssl_load_cipher_mode(&raw mut mode, cipher_type);
    if php_openssl_cipher_init(
        cipher_type,
        cipher_ctx,
        &raw mut mode,
        &raw mut password,
        &raw mut password_len,
        &raw mut free_password,
        &raw mut iv,
        &raw mut iv_len,
        &raw mut free_iv,
        ::core::ptr::null::<::core::ffi::c_char>(),
        tag_len as ::core::ffi::c_int,
        options,
        1 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || php_openssl_cipher_update(
            cipher_type,
            cipher_ctx,
            &raw mut mode,
            &raw mut outbuf,
            &raw mut outlen,
            data,
            data_len,
            aad,
            aad_len,
            1 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        outbuf = ::core::ptr::null_mut::<zend_string>();
    } else if EVP_EncryptFinal(
        cipher_ctx,
        (&raw mut (*outbuf).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
            .offset(outlen as isize),
        &raw mut i,
    ) != 0
    {
        outlen += i;
        if php_zend_type_core::flags_any_set(options, OPENSSL_RAW_DATA as zend_long) {
            *(&raw mut (*outbuf).val as *mut ::core::ffi::c_char)
                .offset(outlen as isize) = '\0' as i32 as ::core::ffi::c_char;
            (*outbuf).len = outlen as size_t;
        } else {
            let mut base64_str: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            base64_str = php_base64_encode(
                &raw mut (*outbuf).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_uchar,
                outlen as size_t,
            );
            zend_string_release_ex(
                outbuf as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            outbuf = base64_str;
        }
        if php_zend_type_core::value_is_nonzero(mode.is_aead as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(tag.is_null()) {
            let mut tag_str: *mut zend_string = zend_string_alloc(
                tag_len as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            if EVP_CIPHER_CTX_ctrl(
                cipher_ctx,
                mode.aead_get_tag_flag,
                tag_len as ::core::ffi::c_int,
                &raw mut (*tag_str).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
            ) > 0 as ::core::ffi::c_int
            {
                *(&raw mut (*tag_str).val as *mut ::core::ffi::c_char)
                    .offset(tag_len as isize) = '\0' as i32 as ::core::ffi::c_char;
                (*tag_str).len = tag_len as size_t;
                let mut current_block_56: u64;
                let mut _zv: *mut zval = tag;
                if 1 as ::core::ffi::c_int != 0
                    || (zval_get_type(_zv) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_try_assign_typed_ref_str(ref_0, tag_str);
                        current_block_56 = 17747245473264231573;
                    } else {
                        _zv = &raw mut (*ref_0).val as *mut zval;
                        current_block_56 = 12497913735442871383;
                    }
                } else {
                    current_block_56 = 12497913735442871383;
                }
                match current_block_56 {
                    12497913735442871383 => {
                        zval_ptr_safe_dtor(_zv as *mut zval);
                        let mut __z: *mut zval = _zv;
                        let mut __s: *mut zend_string = tag_str;
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                    _ => {}
                }
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Retrieving verification tag failed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                zend_string_release_ex(
                    tag_str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                zend_string_release_ex(
                    outbuf as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                outbuf = ::core::ptr::null_mut::<zend_string>();
            }
        } else if php_zend_type_core::ptr_is_present(tag.is_null()) {
            let mut current_block_74: u64;
            let mut _zv_0: *mut zval = tag;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_0) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_null(ref_1);
                    current_block_74 = 5684854171168229155;
                } else {
                    _zv_0 = &raw mut (*ref_1).val as *mut zval;
                    current_block_74 = 13660591889533726445;
                }
            } else {
                current_block_74 = 13660591889533726445;
            }
            match current_block_74 {
                13660591889533726445 => {
                    zval_ptr_safe_dtor(_zv_0 as *mut zval);
                    (*_zv_0).u1.type_info = IS_NULL as uint32_t;
                }
                _ => {}
            }
        } else if mode.is_aead {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"A tag should be provided when using AEAD mode\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            zend_string_release_ex(
                outbuf as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            outbuf = ::core::ptr::null_mut::<zend_string>();
        }
    } else {
        php_openssl_store_errors();
        zend_string_release_ex(outbuf as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        outbuf = ::core::ptr::null_mut::<zend_string>();
    }
    if free_password {
        _efree(password as *mut ::core::ffi::c_void);
    }
    if free_iv {
        _efree(iv as *mut ::core::ffi::c_void);
    }
    EVP_CIPHER_CTX_reset(cipher_ctx);
    EVP_CIPHER_CTX_free(cipher_ctx);
    php_openssl_release_evp_cipher(cipher_type);
    return outbuf;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_decrypt(
    mut data: *const ::core::ffi::c_char,
    mut data_len: size_t,
    mut method: *const ::core::ffi::c_char,
    mut method_len: size_t,
    mut password: *const ::core::ffi::c_char,
    mut password_len: size_t,
    mut options: zend_long,
    mut iv: *const ::core::ffi::c_char,
    mut iv_len: size_t,
    mut tag: *const ::core::ffi::c_char,
    mut tag_len: zend_long,
    mut aad: *const ::core::ffi::c_char,
    mut aad_len: size_t,
) -> *mut zend_string {
    let mut cipher_type: *const EVP_CIPHER = ::core::ptr::null::<EVP_CIPHER>();
    let mut cipher_ctx: *mut EVP_CIPHER_CTX = ::core::ptr::null_mut::<EVP_CIPHER_CTX>();
    let mut mode: php_openssl_cipher_mode = php_openssl_cipher_mode {
        is_aead: false,
        is_single_run_aead: false,
        set_tag_length_always: false,
        set_tag_length_when_encrypting: false,
        aead_get_tag_flag: 0,
        aead_set_tag_flag: 0,
        aead_ivlen_flag: 0,
    };
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outlen: ::core::ffi::c_int = 0;
    let mut base64_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut free_iv: bool = 0 as ::core::ffi::c_int != 0;
    let mut free_password: bool = 0 as ::core::ffi::c_int != 0;
    let mut outbuf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (data_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"data is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (password_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"password is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (aad_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"aad is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (tag_len as size_t > 2147483647 as ::core::ffi::c_int as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"tag is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    cipher_type = php_openssl_get_evp_cipher_by_name(method);
    if php_zend_type_core::ptr_is_absent(cipher_type.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unknown cipher algorithm\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    cipher_ctx = EVP_CIPHER_CTX_new();
    if php_zend_type_core::ptr_is_absent(cipher_ctx.is_null()) {
        php_openssl_release_evp_cipher(cipher_type);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to create cipher context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    php_openssl_load_cipher_mode(&raw mut mode, cipher_type);
    if php_zend_type_core::flags_are_clear(options, OPENSSL_RAW_DATA as zend_long) {
        base64_str = php_base64_decode(data as *mut ::core::ffi::c_uchar, data_len);
        if php_zend_type_core::ptr_is_absent(base64_str.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to base64 decode the input\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            EVP_CIPHER_CTX_free(cipher_ctx);
            return ::core::ptr::null_mut::<zend_string>();
        }
        data_len = (*base64_str).len;
        data = &raw mut (*base64_str).val as *mut ::core::ffi::c_char;
    }
    if php_openssl_cipher_init(
        cipher_type,
        cipher_ctx,
        &raw mut mode,
        &raw mut password,
        &raw mut password_len,
        &raw mut free_password,
        &raw mut iv,
        &raw mut iv_len,
        &raw mut free_iv,
        tag,
        tag_len as ::core::ffi::c_int,
        options,
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        || php_openssl_cipher_update(
            cipher_type,
            cipher_ctx,
            &raw mut mode,
            &raw mut outbuf,
            &raw mut outlen,
            data,
            data_len,
            aad,
            aad_len,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        outbuf = ::core::ptr::null_mut::<zend_string>();
    } else if php_zend_type_core::value_is_nonzero(mode.is_single_run_aead as ::core::ffi::c_int)
        || EVP_DecryptFinal(
            cipher_ctx,
            (&raw mut (*outbuf).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar)
                .offset(outlen as isize),
            &raw mut i,
        ) != 0
    {
        outlen += i;
        *(&raw mut (*outbuf).val as *mut ::core::ffi::c_char).offset(outlen as isize) = '\0'
            as i32 as ::core::ffi::c_char;
        (*outbuf).len = outlen as size_t;
    } else {
        php_openssl_store_errors();
        zend_string_release_ex(outbuf as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        outbuf = ::core::ptr::null_mut::<zend_string>();
    }
    if free_password {
        _efree(password as *mut ::core::ffi::c_void);
    }
    if free_iv {
        _efree(iv as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(base64_str.is_null()) {
        zend_string_release_ex(
            base64_str as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    EVP_CIPHER_CTX_reset(cipher_ctx);
    EVP_CIPHER_CTX_free(cipher_ctx);
    php_openssl_release_evp_cipher(cipher_type);
    return outbuf;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_evp_cipher_by_name_with_warning(
    mut method: *const ::core::ffi::c_char,
) -> *const EVP_CIPHER {
    let mut cipher_type: *const EVP_CIPHER = ::core::ptr::null::<EVP_CIPHER>();
    cipher_type = php_openssl_get_evp_cipher_by_name(method);
    if php_zend_type_core::ptr_is_absent(cipher_type.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unknown cipher algorithm\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<EVP_CIPHER>();
    }
    return cipher_type;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_cipher_iv_length(
    mut method: *const ::core::ffi::c_char,
) -> zend_long {
    let mut cipher_type: *const EVP_CIPHER = php_openssl_get_evp_cipher_by_name_with_warning(
        method,
    );
    if php_zend_type_core::ptr_is_absent(cipher_type.is_null()) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    let mut iv_length: ::core::ffi::c_int = EVP_CIPHER_get_iv_length(cipher_type);
    php_openssl_release_evp_cipher(cipher_type);
    return iv_length as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_cipher_key_length(
    mut method: *const ::core::ffi::c_char,
) -> zend_long {
    let mut cipher_type: *const EVP_CIPHER = php_openssl_get_evp_cipher_by_name_with_warning(
        method,
    );
    if php_zend_type_core::ptr_is_absent(cipher_type.is_null()) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    let mut key_length: ::core::ffi::c_int = EVP_CIPHER_get_key_length(cipher_type);
    php_openssl_release_evp_cipher(cipher_type);
    return key_length as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_random_pseudo_bytes(
    mut buffer_length: zend_long,
) -> *mut zend_string {
    let mut buffer: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::value_is_nonpositive(buffer_length) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (buffer_length > 2147483647 as ::core::ffi::c_int as zend_long)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be less than or equal to %d\0" as *const u8
                as *const ::core::ffi::c_char,
            INT_MAX,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    buffer = zend_string_alloc(buffer_length as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    if ((buffer_length > 2147483647 as ::core::ffi::c_int as zend_long)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (buffer_length
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_value_error(
            b"length is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if RAND_bytes(
        &raw mut (*buffer).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        buffer_length as ::core::ffi::c_int,
    ) <= 0 as ::core::ffi::c_int
    {
        php_openssl_store_errors();
        zend_string_release_ex(buffer as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zend_throw_exception(
            zend_ce_exception,
            b"Error reading from source device\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    return buffer;
}
pub const MIN_KEY_LENGTH: ::core::ffi::c_int = 384 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_openssl_set_aead_flags(mut mode: *mut php_openssl_cipher_mode) {
    (*mode).is_aead = true_0 != 0;
    (*mode).aead_get_tag_flag = EVP_CTRL_AEAD_GET_TAG;
    (*mode).aead_set_tag_flag = EVP_CTRL_AEAD_SET_TAG;
    (*mode).aead_ivlen_flag = EVP_CTRL_AEAD_SET_IVLEN;
}
#[inline]
unsafe extern "C" fn php_base64_encode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_encode_ex(str, len, 0 as zend_long);
}
#[inline]
unsafe extern "C" fn php_base64_decode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_decode_ex(str, len, 0 as ::core::ffi::c_int != 0);
}
pub const EVP_PKEY_RSA: ::core::ffi::c_int = NID_rsaEncryption;
pub const EVP_PKEY_DSA: ::core::ffi::c_int = NID_dsa;
pub const EVP_PKEY_DH: ::core::ffi::c_int = NID_dhKeyAgreement;
pub const EVP_PKEY_EC: ::core::ffi::c_int = NID_X9_62_id_ecPublicKey;
pub const EVP_PKEY_X25519: ::core::ffi::c_int = NID_X25519;
pub const EVP_PKEY_ED25519: ::core::ffi::c_int = NID_ED25519;
pub const EVP_PKEY_X448: ::core::ffi::c_int = NID_X448;
pub const EVP_PKEY_ED448: ::core::ffi::c_int = NID_ED448;
pub const EVP_CIPH_GCM_MODE: ::core::ffi::c_int = 6;
pub const EVP_CIPH_CCM_MODE: ::core::ffi::c_int = 0x7 as ::core::ffi::c_int;
pub const EVP_CIPH_WRAP_MODE: ::core::ffi::c_int = 0x10002 as ::core::ffi::c_int;
pub const EVP_CIPH_OCB_MODE: ::core::ffi::c_int = 0x10003 as ::core::ffi::c_int;
pub const EVP_CTRL_AEAD_SET_IVLEN: ::core::ffi::c_int = 0x9 as ::core::ffi::c_int;
pub const EVP_CTRL_AEAD_GET_TAG: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const EVP_CTRL_AEAD_SET_TAG: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const OBJ_NAME_TYPE_MD_METH: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const BN_FLG_CONSTTIME: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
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
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const NID_undef: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NID_dsa: ::core::ffi::c_int = 116 as ::core::ffi::c_int;
pub const NID_X9_62_id_ecPublicKey: ::core::ffi::c_int = 408 as ::core::ffi::c_int;
pub const NID_rsaEncryption: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const NID_dhKeyAgreement: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const NID_chacha20_poly1305: ::core::ffi::c_int = 1018 as ::core::ffi::c_int;
pub const NID_X25519: ::core::ffi::c_int = 1034 as ::core::ffi::c_int;
pub const NID_X448: ::core::ffi::c_int = 1035 as ::core::ffi::c_int;
pub const NID_ED25519: ::core::ffi::c_int = 1087 as ::core::ffi::c_int;
pub const NID_ED448: ::core::ffi::c_int = 1088 as ::core::ffi::c_int;
