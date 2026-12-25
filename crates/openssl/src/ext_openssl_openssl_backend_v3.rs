#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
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
pub struct bignum_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bignum_ctx {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evp_cipher_st {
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
pub struct X509_req_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ossl_lib_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ossl_init_settings_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct engine_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ossl_param_bld_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_X509_ALGOR {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ec_group_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ec_point_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_X509 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_X509_CRL {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_X509_INFO {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_PKCS7_SIGNER_INFO {
    _private: [u8; 0],
}
#[repr(C)]
pub struct stack_st_PKCS7_RECIP_INFO {
    _private: [u8; 0],
}
#[repr(C)]
pub struct CMS_ContentInfo_st {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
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
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: compare_func_t,
        swp: swap_func_t,
    );
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: sort_func_t,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn string_compare_function(op1: *mut zval, op2: *mut zval) -> ::core::ffi::c_int;
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_openssl_store_errors();
    fn php_openssl_pkey_object_init(
        zv: *mut zval,
        pkey: *mut EVP_PKEY,
        is_private: bool,
    );
    fn ASN1_OBJECT_free(a: *mut ASN1_OBJECT);
    fn X509_REQ_free(a: *mut X509_REQ);
    fn X509_REQ_new_ex(
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
    ) -> *mut X509_REQ;
    fn d2i_X509(
        a: *mut *mut X509,
        in_0: *mut *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_long,
    ) -> *mut X509;
    fn X509_free(a: *mut X509);
    fn X509_new_ex(
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
    ) -> *mut X509;
    fn NCONF_new_ex(libctx: *mut OSSL_LIB_CTX, meth: *mut CONF_METHOD) -> *mut CONF;
    fn CONF_modules_load_file_ex(
        libctx: *mut OSSL_LIB_CTX,
        filename: *const ::core::ffi::c_char,
        appname: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
    fn CRYPTO_free(
        ptr: *mut ::core::ffi::c_void,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );
    fn OSSL_LIB_CTX_new() -> *mut OSSL_LIB_CTX;
    fn OSSL_LIB_CTX_free(_: *mut OSSL_LIB_CTX);
    fn OSSL_LIB_CTX_get0_global_default() -> *mut OSSL_LIB_CTX;
    fn PKCS7_free(a: *mut PKCS7);
    fn PKCS7_new_ex(
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
    ) -> *mut PKCS7;
    fn PEM_ASN1_read_bio(
        d2i: Option<d2i_of_void>,
        name: *const ::core::ffi::c_char,
        bp: *mut BIO,
        x: *mut *mut ::core::ffi::c_void,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn PEM_X509_INFO_read_bio_ex(
        bp: *mut BIO,
        sk: *mut stack_st_X509_INFO,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
    ) -> *mut stack_st_X509_INFO;
    fn PEM_read_bio_X509(
        out: *mut BIO,
        x: *mut *mut X509,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut X509;
    fn PEM_read_bio_X509_REQ(
        out: *mut BIO,
        x: *mut *mut X509_REQ,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut X509_REQ;
    fn PEM_read_bio_PKCS7(
        out: *mut BIO,
        x: *mut *mut PKCS7,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut PKCS7;
    fn PEM_read_bio_PrivateKey_ex(
        out: *mut BIO,
        x: *mut *mut EVP_PKEY,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
    ) -> *mut EVP_PKEY;
    fn PEM_read_bio_PUBKEY_ex(
        out: *mut BIO,
        x: *mut *mut EVP_PKEY,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
    ) -> *mut EVP_PKEY;
    fn OPENSSL_init_ssl(
        opts: uint64_t,
        settings: *const OPENSSL_INIT_SETTINGS,
    ) -> ::core::ffi::c_int;
    fn php_openssl_pkey_derive(
        key: *mut EVP_PKEY,
        peer_key: *mut EVP_PKEY,
        requested_key_size: size_t,
    ) -> *mut zend_string;
    fn php_openssl_backend_init_common();
    fn php_openssl_add_bn_to_array(
        ary: *mut zval,
        bn: *const BIGNUM,
        name: *const ::core::ffi::c_char,
    );
    fn php_openssl_dh_pub_from_priv(
        priv_key: *mut BIGNUM,
        g: *mut BIGNUM,
        p: *mut BIGNUM,
    ) -> *mut BIGNUM;
    fn CMS_ContentInfo_free(a: *mut CMS_ContentInfo);
    fn CMS_ContentInfo_new_ex(
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
    ) -> *mut CMS_ContentInfo;
    fn PEM_read_bio_CMS(
        out: *mut BIO,
        x: *mut *mut CMS_ContentInfo,
        cb: Option<pem_password_cb>,
        u: *mut ::core::ffi::c_void,
    ) -> *mut CMS_ContentInfo;
    fn d2i_CMS_bio(bp: *mut BIO, cms: *mut *mut CMS_ContentInfo) -> *mut CMS_ContentInfo;
    fn SMIME_read_CMS_ex(
        bio: *mut BIO,
        flags: ::core::ffi::c_int,
        bcont: *mut *mut BIO,
        ci: *mut *mut CMS_ContentInfo,
    ) -> *mut CMS_ContentInfo;
    static mut openssl_globals: zend_openssl_globals;
    fn OSSL_PARAM_BLD_new() -> *mut OSSL_PARAM_BLD;
    fn OSSL_PARAM_BLD_to_param(bld: *mut OSSL_PARAM_BLD) -> *mut OSSL_PARAM;
    fn OSSL_PARAM_BLD_free(bld: *mut OSSL_PARAM_BLD);
    fn OSSL_PARAM_BLD_push_BN(
        bld: *mut OSSL_PARAM_BLD,
        key: *const ::core::ffi::c_char,
        bn: *const BIGNUM,
    ) -> ::core::ffi::c_int;
    fn OSSL_PARAM_BLD_push_utf8_string(
        bld: *mut OSSL_PARAM_BLD,
        key: *const ::core::ffi::c_char,
        buf: *const ::core::ffi::c_char,
        bsize: size_t,
    ) -> ::core::ffi::c_int;
    fn OSSL_PARAM_BLD_push_octet_string(
        bld: *mut OSSL_PARAM_BLD,
        key: *const ::core::ffi::c_char,
        buf: *const ::core::ffi::c_void,
        bsize: size_t,
    ) -> ::core::ffi::c_int;
    fn EC_GROUP_free(group: *mut EC_GROUP);
    fn EC_GROUP_set_generator(
        group: *mut EC_GROUP,
        generator: *const EC_POINT,
        order: *const BIGNUM,
        cofactor: *const BIGNUM,
    ) -> ::core::ffi::c_int;
    fn EC_GROUP_set_seed(
        _: *mut EC_GROUP,
        _: *const ::core::ffi::c_uchar,
        len: size_t,
    ) -> size_t;
    fn EC_GROUP_new_curve_GFp(
        p: *const BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        ctx: *mut BN_CTX,
    ) -> *mut EC_GROUP;
    fn EC_GROUP_new_by_curve_name_ex(
        libctx: *mut OSSL_LIB_CTX,
        propq: *const ::core::ffi::c_char,
        nid: ::core::ffi::c_int,
    ) -> *mut EC_GROUP;
    fn EC_GROUP_check_named_curve(
        group: *const EC_GROUP,
        nist_only: ::core::ffi::c_int,
        ctx: *mut BN_CTX,
    ) -> ::core::ffi::c_int;
    fn EC_POINT_new(group: *const EC_GROUP) -> *mut EC_POINT;
    fn EC_POINT_free(point: *mut EC_POINT);
    fn EC_POINT_set_affine_coordinates(
        group: *const EC_GROUP,
        p: *mut EC_POINT,
        x: *const BIGNUM,
        y: *const BIGNUM,
        ctx: *mut BN_CTX,
    ) -> ::core::ffi::c_int;
    fn EC_POINT_oct2point(
        group: *const EC_GROUP,
        p: *mut EC_POINT,
        buf: *const ::core::ffi::c_uchar,
        len: size_t,
        ctx: *mut BN_CTX,
    ) -> ::core::ffi::c_int;
    fn EC_POINT_point2buf(
        group: *const EC_GROUP,
        point: *const EC_POINT,
        form: point_conversion_form_t,
        pbuf: *mut *mut ::core::ffi::c_uchar,
        ctx: *mut BN_CTX,
    ) -> size_t;
    fn EC_POINT_mul(
        group: *const EC_GROUP,
        r: *mut EC_POINT,
        n: *const BIGNUM,
        q: *const EC_POINT,
        m: *const BIGNUM,
        ctx: *mut BN_CTX,
    ) -> ::core::ffi::c_int;
    fn EVP_CIPHER_get0_name(cipher: *const EVP_CIPHER) -> *const ::core::ffi::c_char;
    fn EVP_CIPHER_names_do_all(
        cipher: *const EVP_CIPHER,
        fn_0: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut ::core::ffi::c_void,
            ) -> (),
        >,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn EVP_CIPHER_fetch(
        ctx: *mut OSSL_LIB_CTX,
        algorithm: *const ::core::ffi::c_char,
        properties: *const ::core::ffi::c_char,
    ) -> *mut EVP_CIPHER;
    fn EVP_CIPHER_free(cipher: *mut EVP_CIPHER);
    fn EVP_MD_fetch(
        ctx: *mut OSSL_LIB_CTX,
        algorithm: *const ::core::ffi::c_char,
        properties: *const ::core::ffi::c_char,
    ) -> *mut EVP_MD;
    fn EVP_MD_free(md: *mut EVP_MD);
    fn EVP_CIPHER_do_all_provided(
        libctx: *mut OSSL_LIB_CTX,
        fn_0: Option<
            unsafe extern "C" fn(*mut EVP_CIPHER, *mut ::core::ffi::c_void) -> (),
        >,
        arg: *mut ::core::ffi::c_void,
    );
    fn EVP_PKEY_type(type_0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn EVP_PKEY_get_id(pkey: *const EVP_PKEY) -> ::core::ffi::c_int;
    fn EVP_PKEY_get_base_id(pkey: *const EVP_PKEY) -> ::core::ffi::c_int;
    fn EVP_PKEY_new() -> *mut EVP_PKEY;
    fn EVP_PKEY_up_ref(pkey: *mut EVP_PKEY) -> ::core::ffi::c_int;
    fn EVP_PKEY_free(pkey: *mut EVP_PKEY);
    fn EVP_PKEY_copy_parameters(
        to: *mut EVP_PKEY,
        from: *const EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_set1_encoded_public_key(
        pkey: *mut EVP_PKEY,
        pub_0: *const ::core::ffi::c_uchar,
        publen: size_t,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_get0_type_name(key: *const EVP_PKEY) -> *const ::core::ffi::c_char;
    fn EVP_PKEY_CTX_new(pkey: *mut EVP_PKEY, e: *mut ENGINE) -> *mut EVP_PKEY_CTX;
    fn EVP_PKEY_CTX_new_from_name(
        libctx: *mut OSSL_LIB_CTX,
        name: *const ::core::ffi::c_char,
        propquery: *const ::core::ffi::c_char,
    ) -> *mut EVP_PKEY_CTX;
    fn EVP_PKEY_CTX_new_from_pkey(
        libctx: *mut OSSL_LIB_CTX,
        pkey: *mut EVP_PKEY,
        propquery: *const ::core::ffi::c_char,
    ) -> *mut EVP_PKEY_CTX;
    fn EVP_PKEY_CTX_free(ctx: *mut EVP_PKEY_CTX);
    fn EVP_PKEY_CTX_set_params(
        ctx: *mut EVP_PKEY_CTX,
        params: *const OSSL_PARAM,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_fromdata_init(ctx: *mut EVP_PKEY_CTX) -> ::core::ffi::c_int;
    fn EVP_PKEY_fromdata(
        ctx: *mut EVP_PKEY_CTX,
        ppkey: *mut *mut EVP_PKEY,
        selection: ::core::ffi::c_int,
        param: *mut OSSL_PARAM,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_get_bn_param(
        pkey: *const EVP_PKEY,
        key_name: *const ::core::ffi::c_char,
        bn: *mut *mut BIGNUM,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_get_utf8_string_param(
        pkey: *const EVP_PKEY,
        key_name: *const ::core::ffi::c_char,
        str: *mut ::core::ffi::c_char,
        max_buf_sz: size_t,
        out_sz: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_get_octet_string_param(
        pkey: *const EVP_PKEY,
        key_name: *const ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_uchar,
        max_buf_sz: size_t,
        out_sz: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_keygen_init(ctx: *mut EVP_PKEY_CTX) -> ::core::ffi::c_int;
    fn EVP_PKEY_keygen(
        ctx: *mut EVP_PKEY_CTX,
        ppkey: *mut *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_generate(
        ctx: *mut EVP_PKEY_CTX,
        ppkey: *mut *mut EVP_PKEY,
    ) -> ::core::ffi::c_int;
    fn EVP_PKEY_check(ctx: *mut EVP_PKEY_CTX) -> ::core::ffi::c_int;
    fn EVP_PKEY_public_check_quick(ctx: *mut EVP_PKEY_CTX) -> ::core::ffi::c_int;
    fn BN_CTX_new() -> *mut BN_CTX;
    fn BN_CTX_free(c: *mut BN_CTX);
    fn BN_bin2bn(
        s: *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_int,
        ret: *mut BIGNUM,
    ) -> *mut BIGNUM;
    fn BN_free(a: *mut BIGNUM);
    fn OBJ_NAME_get(
        name: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn OBJ_nid2obj(n: ::core::ffi::c_int) -> *mut ASN1_OBJECT;
    fn OBJ_obj2txt(
        buf: *mut ::core::ffi::c_char,
        buf_len: ::core::ffi::c_int,
        a: *const ASN1_OBJECT,
        no_name: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OBJ_txt2nid(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn OBJ_sn2nid(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn OSSL_PARAM_free(p: *mut OSSL_PARAM);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
pub type sort_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
        compare_func_t,
        swap_func_t,
    ) -> (),
>;
pub type bucket_compare_func_t = Option<
    unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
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
pub type BIO = bio_st;
pub type BIGNUM = bignum_st;
pub type BN_CTX = bignum_ctx;
pub type EVP_CIPHER = evp_cipher_st;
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
pub type X509_REQ = X509_req_st;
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
pub type OPENSSL_INIT_SETTINGS = ossl_init_settings_st;
pub type ENGINE = engine_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ossl_param_st {
    pub key: *const ::core::ffi::c_char,
    pub data_type: ::core::ffi::c_uint,
    pub data: *mut ::core::ffi::c_void,
    pub data_size: size_t,
    pub return_size: size_t,
}
pub type OSSL_PARAM = ossl_param_st;
pub type OSSL_PARAM_BLD = ossl_param_bld_st;
pub type pem_password_cb = unsafe extern "C" fn(
    *mut ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_openssl_errors {
    pub buffer: [::core::ffi::c_int; 16],
    pub top: ::core::ffi::c_int,
    pub bottom: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_openssl_libctx {
    pub libctx: *mut OSSL_LIB_CTX,
    pub default_libctx: *mut OSSL_LIB_CTX,
    pub custom_libctx: *mut OSSL_LIB_CTX,
    pub propq: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_openssl_globals {
    pub errors: *mut php_openssl_errors,
    pub errors_mark: *mut php_openssl_errors,
    pub ctx: php_openssl_libctx,
}
pub type zend_openssl_globals = _zend_openssl_globals;
pub type d2i_of_void = unsafe extern "C" fn(
    *mut *mut ::core::ffi::c_void,
    *mut *const ::core::ffi::c_uchar,
    ::core::ffi::c_long,
) -> *mut ::core::ffi::c_void;
pub type point_conversion_form_t = ::core::ffi::c_uint;
pub const POINT_CONVERSION_HYBRID: point_conversion_form_t = 6;
pub const POINT_CONVERSION_UNCOMPRESSED: point_conversion_form_t = 4;
pub const POINT_CONVERSION_COMPRESSED: point_conversion_form_t = 2;
pub type EC_GROUP = ec_group_st;
pub type EC_POINT = ec_point_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PKCS7_CTX_st {
    pub libctx: *mut OSSL_LIB_CTX,
    pub propq: *mut ::core::ffi::c_char,
}
pub type PKCS7_CTX = PKCS7_CTX_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pkcs7_signed_st {
    pub version: *mut ASN1_INTEGER,
    pub md_algs: *mut stack_st_X509_ALGOR,
    pub cert: *mut stack_st_X509,
    pub crl: *mut stack_st_X509_CRL,
    pub signer_info: *mut stack_st_PKCS7_SIGNER_INFO,
    pub contents: *mut pkcs7_st,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pkcs7_st {
    pub asn1: *mut ::core::ffi::c_uchar,
    pub length: ::core::ffi::c_long,
    pub state: ::core::ffi::c_int,
    pub detached: ::core::ffi::c_int,
    pub type_0: *mut ASN1_OBJECT,
    pub d: C2RustUnnamed_16,
    pub ctx: PKCS7_CTX,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub ptr: *mut ::core::ffi::c_char,
    pub data: *mut ASN1_OCTET_STRING,
    pub sign: *mut PKCS7_SIGNED,
    pub enveloped: *mut PKCS7_ENVELOPE,
    pub signed_and_enveloped: *mut PKCS7_SIGN_ENVELOPE,
    pub digest: *mut PKCS7_DIGEST,
    pub encrypted: *mut PKCS7_ENCRYPT,
    pub other: *mut ASN1_TYPE,
}
pub type PKCS7_ENCRYPT = pkcs7_encrypted_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pkcs7_encrypted_st {
    pub version: *mut ASN1_INTEGER,
    pub enc_data: *mut PKCS7_ENC_CONTENT,
}
pub type PKCS7_ENC_CONTENT = pkcs7_enc_content_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pkcs7_enc_content_st {
    pub content_type: *mut ASN1_OBJECT,
    pub algorithm: *mut X509_ALGOR,
    pub enc_data: *mut ASN1_OCTET_STRING,
    pub cipher: *const EVP_CIPHER,
    pub ctx: *const PKCS7_CTX,
}
pub type PKCS7_DIGEST = pkcs7_digest_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pkcs7_digest_st {
    pub version: *mut ASN1_INTEGER,
    pub md: *mut X509_ALGOR,
    pub contents: *mut pkcs7_st,
    pub digest: *mut ASN1_OCTET_STRING,
}
pub type PKCS7_SIGN_ENVELOPE = pkcs7_signedandenveloped_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pkcs7_signedandenveloped_st {
    pub version: *mut ASN1_INTEGER,
    pub md_algs: *mut stack_st_X509_ALGOR,
    pub cert: *mut stack_st_X509,
    pub crl: *mut stack_st_X509_CRL,
    pub signer_info: *mut stack_st_PKCS7_SIGNER_INFO,
    pub enc_data: *mut PKCS7_ENC_CONTENT,
    pub recipientinfo: *mut stack_st_PKCS7_RECIP_INFO,
}
pub type PKCS7_ENVELOPE = pkcs7_enveloped_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pkcs7_enveloped_st {
    pub version: *mut ASN1_INTEGER,
    pub recipientinfo: *mut stack_st_PKCS7_RECIP_INFO,
    pub enc_data: *mut PKCS7_ENC_CONTENT,
}
pub type PKCS7_SIGNED = pkcs7_signed_st;
pub type PKCS7 = pkcs7_st;
pub type CMS_ContentInfo = CMS_ContentInfo_st;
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
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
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
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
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
unsafe extern "C" fn zend_hash_sort(
    mut ht: *mut HashTable,
    mut compare_func: bucket_compare_func_t,
    mut renumber: bool,
) {
    zend_hash_sort_ex(
        ht,
        Some(
            zend_sort
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                    compare_func_t,
                    swap_func_t,
                ) -> (),
        ),
        compare_func,
        renumber,
    );
}
pub const CONF_MFLAGS_IGNORE_RETURN_CODES: ::core::ffi::c_int = 0x2
    as ::core::ffi::c_int;
pub const CONF_MFLAGS_IGNORE_MISSING_FILE: ::core::ffi::c_int = 0x10
    as ::core::ffi::c_int;
pub const CONF_MFLAGS_DEFAULT_SECTION: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const OPENSSL_INIT_LOAD_CONFIG: ::core::ffi::c_long = 0x40 as ::core::ffi::c_long;
pub const PEM_STRING_X509: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"CERTIFICATE\0")
};
pub const OSSL_KEYMGMT_SELECT_PRIVATE_KEY: ::core::ffi::c_int = 0x1
    as ::core::ffi::c_int;
pub const OSSL_KEYMGMT_SELECT_PUBLIC_KEY: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const OSSL_KEYMGMT_SELECT_DOMAIN_PARAMETERS: ::core::ffi::c_int = 0x4
    as ::core::ffi::c_int;
pub const OSSL_KEYMGMT_SELECT_OTHER_PARAMETERS: ::core::ffi::c_int = 0x80
    as ::core::ffi::c_int;
pub const OSSL_KEYMGMT_SELECT_ALL_PARAMETERS: ::core::ffi::c_int = OSSL_KEYMGMT_SELECT_DOMAIN_PARAMETERS
    | OSSL_KEYMGMT_SELECT_OTHER_PARAMETERS;
#[no_mangle]
pub unsafe extern "C" fn php_openssl_backend_init() {
    OPENSSL_init_ssl(
        OPENSSL_INIT_LOAD_CONFIG as uint64_t,
        ::core::ptr::null::<OPENSSL_INIT_SETTINGS>(),
    );
    php_openssl_backend_init_common();
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_backend_shutdown() {}
pub const PHP_OPENSSL_DEFAULT_CONF_MFLAGS: ::core::ffi::c_int = CONF_MFLAGS_DEFAULT_SECTION
    | CONF_MFLAGS_IGNORE_MISSING_FILE | CONF_MFLAGS_IGNORE_RETURN_CODES;
#[no_mangle]
pub unsafe extern "C" fn php_openssl_backend_init_libctx(
    mut ctx: *mut php_openssl_libctx,
) {
    (*ctx).default_libctx = OSSL_LIB_CTX_get0_global_default();
    (*ctx).custom_libctx = OSSL_LIB_CTX_new();
    if php_zend_type_core::ptr_is_present((*ctx).custom_libctx.is_null()) {
        CONF_modules_load_file_ex(
            (*ctx).custom_libctx,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            PHP_OPENSSL_DEFAULT_CONF_MFLAGS as ::core::ffi::c_ulong,
        );
        (*ctx).libctx = (*ctx).custom_libctx;
    } else {
        (*ctx).libctx = (*ctx).default_libctx;
    }
    (*ctx).propq = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_backend_destroy_libctx(
    mut ctx: *mut php_openssl_libctx,
) {
    if php_zend_type_core::ptr_is_present((*ctx).custom_libctx.is_null()) {
        OSSL_LIB_CTX_free((*ctx).custom_libctx);
    }
    if php_zend_type_core::ptr_is_present((*ctx).propq.is_null()) {
        free((*ctx).propq as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_new_from_name(
    mut name: *const ::core::ffi::c_char,
    mut id: ::core::ffi::c_int,
) -> *mut EVP_PKEY_CTX {
    return EVP_PKEY_CTX_new_from_name(
        openssl_globals.ctx.libctx,
        name,
        openssl_globals.ctx.propq,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_new_from_pkey(
    mut pkey: *mut EVP_PKEY,
) -> *mut EVP_PKEY_CTX {
    return EVP_PKEY_CTX_new_from_pkey(
        openssl_globals.ctx.libctx,
        pkey,
        openssl_globals.ctx.propq,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_init_rsa(
    mut data: *mut zval,
) -> *mut EVP_PKEY {
    let mut n: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut e: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut d: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut p: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut q: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut dmp1: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut dmq1: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut iqmp: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut pkey: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut ctx: *mut EVP_PKEY_CTX = php_openssl_pkey_new_from_name(
        b"RSA\0" as *const u8 as *const ::core::ffi::c_char,
        EVP_PKEY_RSA,
    );
    let mut params: *mut OSSL_PARAM = ::core::ptr::null_mut::<OSSL_PARAM>();
    let mut bld: *mut OSSL_PARAM_BLD = OSSL_PARAM_BLD_new();
    let mut bn: *mut zval = ::core::ptr::null_mut::<zval>();
    bn = zend_hash_str_find(
        (*data).value.arr,
        b"n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn.is_null()) && zval_get_type(bn) as ::core::ffi::c_int == IS_STRING {
        n = BN_bin2bn(
            &raw mut (*(*bn).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        n = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_0: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_0 = zend_hash_str_find(
        (*data).value.arr,
        b"e\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_0.is_null()) && zval_get_type(bn_0) as ::core::ffi::c_int == IS_STRING {
        e = BN_bin2bn(
            &raw mut (*(*bn_0).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_0).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        e = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_1: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_1 = zend_hash_str_find(
        (*data).value.arr,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_1.is_null()) && zval_get_type(bn_1) as ::core::ffi::c_int == IS_STRING {
        d = BN_bin2bn(
            &raw mut (*(*bn_1).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_1).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        d = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_2: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_2 = zend_hash_str_find(
        (*data).value.arr,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_2.is_null()) && zval_get_type(bn_2) as ::core::ffi::c_int == IS_STRING {
        p = BN_bin2bn(
            &raw mut (*(*bn_2).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_2).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        p = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_3: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_3 = zend_hash_str_find(
        (*data).value.arr,
        b"q\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_3.is_null()) && zval_get_type(bn_3) as ::core::ffi::c_int == IS_STRING {
        q = BN_bin2bn(
            &raw mut (*(*bn_3).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_3).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        q = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_4: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_4 = zend_hash_str_find(
        (*data).value.arr,
        b"dmp1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_4.is_null()) && zval_get_type(bn_4) as ::core::ffi::c_int == IS_STRING {
        dmp1 = BN_bin2bn(
            &raw mut (*(*bn_4).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_4).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        dmp1 = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_5: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_5 = zend_hash_str_find(
        (*data).value.arr,
        b"dmq1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_5.is_null()) && zval_get_type(bn_5) as ::core::ffi::c_int == IS_STRING {
        dmq1 = BN_bin2bn(
            &raw mut (*(*bn_5).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_5).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        dmq1 = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_6: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_6 = zend_hash_str_find(
        (*data).value.arr,
        b"iqmp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_6.is_null()) && zval_get_type(bn_6) as ::core::ffi::c_int == IS_STRING {
        iqmp = BN_bin2bn(
            &raw mut (*(*bn_6).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_6).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        iqmp = ::core::ptr::null_mut::<BIGNUM>();
    }
    if !(php_zend_type_core::ptr_is_absent(ctx.is_null()) || php_zend_type_core::ptr_is_absent(bld.is_null()) || php_zend_type_core::ptr_is_absent(n.is_null()) || php_zend_type_core::ptr_is_absent(d.is_null())) {
        OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_RSA_N.as_ptr(), n);
        OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_RSA_D.as_ptr(), d);
        if php_zend_type_core::ptr_is_present(e.is_null()) {
            OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_RSA_E.as_ptr(), e);
        }
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            OSSL_PARAM_BLD_push_BN(
                bld,
                b"rsa-factor1\0" as *const u8 as *const ::core::ffi::c_char,
                p,
            );
        }
        if php_zend_type_core::ptr_is_present(q.is_null()) {
            OSSL_PARAM_BLD_push_BN(
                bld,
                b"rsa-factor2\0" as *const u8 as *const ::core::ffi::c_char,
                q,
            );
        }
        if php_zend_type_core::ptr_is_present(dmp1.is_null()) {
            OSSL_PARAM_BLD_push_BN(
                bld,
                b"rsa-exponent1\0" as *const u8 as *const ::core::ffi::c_char,
                dmp1,
            );
        }
        if php_zend_type_core::ptr_is_present(dmq1.is_null()) {
            OSSL_PARAM_BLD_push_BN(
                bld,
                b"rsa-exponent2\0" as *const u8 as *const ::core::ffi::c_char,
                dmq1,
            );
        }
        if php_zend_type_core::ptr_is_present(iqmp.is_null()) {
            OSSL_PARAM_BLD_push_BN(
                bld,
                b"rsa-coefficient1\0" as *const u8 as *const ::core::ffi::c_char,
                iqmp,
            );
        }
        params = OSSL_PARAM_BLD_to_param(bld);
        if php_zend_type_core::ptr_is_present(params.is_null()) {
            EVP_PKEY_fromdata_init(ctx) <= 0 as ::core::ffi::c_int
                || EVP_PKEY_fromdata(
                    ctx,
                    &raw mut pkey,
                    EVP_PKEY_KEYPAIR,
                    params as *mut OSSL_PARAM,
                ) <= 0 as ::core::ffi::c_int;
        }
    }
    php_openssl_store_errors();
    EVP_PKEY_CTX_free(ctx);
    OSSL_PARAM_free(params);
    OSSL_PARAM_BLD_free(bld);
    BN_free(n);
    BN_free(e);
    BN_free(d);
    BN_free(p);
    BN_free(q);
    BN_free(dmp1);
    BN_free(dmq1);
    BN_free(iqmp);
    return pkey;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_init_dsa(
    mut data: *mut zval,
    mut is_private: *mut bool,
) -> *mut EVP_PKEY {
    let mut p: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut q: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut g: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut priv_key: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut pub_key: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut param_key: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut pkey: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut ctx: *mut EVP_PKEY_CTX = php_openssl_pkey_new_from_name(
        b"DSA\0" as *const u8 as *const ::core::ffi::c_char,
        EVP_PKEY_DSA,
    );
    let mut params: *mut OSSL_PARAM = ::core::ptr::null_mut::<OSSL_PARAM>();
    let mut bld: *mut OSSL_PARAM_BLD = OSSL_PARAM_BLD_new();
    let mut bn: *mut zval = ::core::ptr::null_mut::<zval>();
    bn = zend_hash_str_find(
        (*data).value.arr,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn.is_null()) && zval_get_type(bn) as ::core::ffi::c_int == IS_STRING {
        p = BN_bin2bn(
            &raw mut (*(*bn).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        p = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_0: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_0 = zend_hash_str_find(
        (*data).value.arr,
        b"q\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_0.is_null()) && zval_get_type(bn_0) as ::core::ffi::c_int == IS_STRING {
        q = BN_bin2bn(
            &raw mut (*(*bn_0).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_0).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        q = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_1: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_1 = zend_hash_str_find(
        (*data).value.arr,
        b"g\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_1.is_null()) && zval_get_type(bn_1) as ::core::ffi::c_int == IS_STRING {
        g = BN_bin2bn(
            &raw mut (*(*bn_1).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_1).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        g = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_2: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_2 = zend_hash_str_find(
        (*data).value.arr,
        b"priv_key\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_2.is_null()) && zval_get_type(bn_2) as ::core::ffi::c_int == IS_STRING {
        priv_key = BN_bin2bn(
            &raw mut (*(*bn_2).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_2).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        priv_key = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_3: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_3 = zend_hash_str_find(
        (*data).value.arr,
        b"pub_key\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_3.is_null()) && zval_get_type(bn_3) as ::core::ffi::c_int == IS_STRING {
        pub_key = BN_bin2bn(
            &raw mut (*(*bn_3).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_3).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        pub_key = ::core::ptr::null_mut::<BIGNUM>();
    }
    *is_private = false_0 != 0;
    if !(php_zend_type_core::ptr_is_absent(ctx.is_null()) || php_zend_type_core::ptr_is_absent(bld.is_null()) || php_zend_type_core::ptr_is_absent(p.is_null()) || php_zend_type_core::ptr_is_absent(q.is_null()) || php_zend_type_core::ptr_is_absent(g.is_null())) {
        OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_FFC_P.as_ptr(), p);
        OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_FFC_Q.as_ptr(), q);
        OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_FFC_G.as_ptr(), g);
        if php_zend_type_core::ptr_is_present(pub_key.is_null()) {
            OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_PUB_KEY.as_ptr(), pub_key);
            if php_zend_type_core::ptr_is_present(priv_key.is_null()) {
                OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(), priv_key);
            }
        }
        params = OSSL_PARAM_BLD_to_param(bld);
        if php_zend_type_core::ptr_is_present(params.is_null()) {
            if !(EVP_PKEY_fromdata_init(ctx) <= 0 as ::core::ffi::c_int
                || EVP_PKEY_fromdata(
                    ctx,
                    &raw mut param_key,
                    EVP_PKEY_KEYPAIR,
                    params as *mut OSSL_PARAM,
                ) <= 0 as ::core::ffi::c_int)
            {
                if php_zend_type_core::ptr_is_present(pub_key.is_null()) {
                    *is_private = php_zend_type_core::ptr_is_present(priv_key.is_null());
                    EVP_PKEY_up_ref(param_key);
                    pkey = param_key;
                } else {
                    *is_private = true_0 != 0;
                    EVP_PKEY_CTX_free(ctx);
                    ctx = php_openssl_pkey_new_from_pkey(param_key);
                    EVP_PKEY_keygen_init(ctx) <= 0 as ::core::ffi::c_int
                        || EVP_PKEY_keygen(ctx, &raw mut pkey)
                            <= 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    php_openssl_store_errors();
    EVP_PKEY_free(param_key);
    EVP_PKEY_CTX_free(ctx);
    OSSL_PARAM_free(params);
    OSSL_PARAM_BLD_free(bld);
    BN_free(p);
    BN_free(q);
    BN_free(g);
    BN_free(priv_key);
    BN_free(pub_key);
    return pkey;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_init_dh(
    mut data: *mut zval,
    mut is_private: *mut bool,
) -> *mut EVP_PKEY {
    let mut current_block: u64;
    let mut p: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut q: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut g: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut priv_key: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut pub_key: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut param_key: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut pkey: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut ctx: *mut EVP_PKEY_CTX = php_openssl_pkey_new_from_name(
        b"DH\0" as *const u8 as *const ::core::ffi::c_char,
        EVP_PKEY_DH,
    );
    let mut params: *mut OSSL_PARAM = ::core::ptr::null_mut::<OSSL_PARAM>();
    let mut bld: *mut OSSL_PARAM_BLD = OSSL_PARAM_BLD_new();
    let mut bn: *mut zval = ::core::ptr::null_mut::<zval>();
    bn = zend_hash_str_find(
        (*data).value.arr,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn.is_null()) && zval_get_type(bn) as ::core::ffi::c_int == IS_STRING {
        p = BN_bin2bn(
            &raw mut (*(*bn).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        p = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_0: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_0 = zend_hash_str_find(
        (*data).value.arr,
        b"q\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_0.is_null()) && zval_get_type(bn_0) as ::core::ffi::c_int == IS_STRING {
        q = BN_bin2bn(
            &raw mut (*(*bn_0).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_0).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        q = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_1: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_1 = zend_hash_str_find(
        (*data).value.arr,
        b"g\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_1.is_null()) && zval_get_type(bn_1) as ::core::ffi::c_int == IS_STRING {
        g = BN_bin2bn(
            &raw mut (*(*bn_1).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_1).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        g = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_2: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_2 = zend_hash_str_find(
        (*data).value.arr,
        b"priv_key\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_2.is_null()) && zval_get_type(bn_2) as ::core::ffi::c_int == IS_STRING {
        priv_key = BN_bin2bn(
            &raw mut (*(*bn_2).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_2).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        priv_key = ::core::ptr::null_mut::<BIGNUM>();
    }
    let mut bn_3: *mut zval = ::core::ptr::null_mut::<zval>();
    bn_3 = zend_hash_str_find(
        (*data).value.arr,
        b"pub_key\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(bn_3.is_null()) && zval_get_type(bn_3) as ::core::ffi::c_int == IS_STRING {
        pub_key = BN_bin2bn(
            &raw mut (*(*bn_3).value.str_0).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_uchar,
            (*(*bn_3).value.str_0).len as ::core::ffi::c_int,
            ::core::ptr::null_mut::<BIGNUM>(),
        );
    } else {
        pub_key = ::core::ptr::null_mut::<BIGNUM>();
    }
    *is_private = false_0 != 0;
    if !(php_zend_type_core::ptr_is_absent(ctx.is_null()) || php_zend_type_core::ptr_is_absent(bld.is_null()) || php_zend_type_core::ptr_is_absent(p.is_null()) || php_zend_type_core::ptr_is_absent(g.is_null())) {
        OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_FFC_P.as_ptr(), p);
        OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_FFC_G.as_ptr(), g);
        if php_zend_type_core::ptr_is_present(q.is_null()) {
            OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_FFC_Q.as_ptr(), q);
        }
        if php_zend_type_core::ptr_is_present(priv_key.is_null()) {
            OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(), priv_key);
            if php_zend_type_core::ptr_is_absent(pub_key.is_null()) {
                pub_key = php_openssl_dh_pub_from_priv(priv_key, g, p);
                if php_zend_type_core::ptr_is_absent(pub_key.is_null()) {
                    current_block = 6202151395136934386;
                } else {
                    current_block = 313581471991351815;
                }
            } else {
                current_block = 313581471991351815;
            }
        } else {
            current_block = 313581471991351815;
        }
        match current_block {
            6202151395136934386 => {}
            _ => {
                if php_zend_type_core::ptr_is_present(pub_key.is_null()) {
                    OSSL_PARAM_BLD_push_BN(
                        bld,
                        OSSL_PKEY_PARAM_PUB_KEY.as_ptr(),
                        pub_key,
                    );
                }
                params = OSSL_PARAM_BLD_to_param(bld);
                if php_zend_type_core::ptr_is_present(params.is_null()) {
                    if !(EVP_PKEY_fromdata_init(ctx) <= 0 as ::core::ffi::c_int
                        || EVP_PKEY_fromdata(
                            ctx,
                            &raw mut param_key,
                            EVP_PKEY_KEYPAIR,
                            params as *mut OSSL_PARAM,
                        ) <= 0 as ::core::ffi::c_int)
                    {
                        if php_zend_type_core::ptr_is_present(pub_key.is_null()) || php_zend_type_core::ptr_is_present(priv_key.is_null()) {
                            *is_private = php_zend_type_core::ptr_is_present(priv_key.is_null());
                            EVP_PKEY_up_ref(param_key);
                            pkey = param_key;
                        } else {
                            *is_private = true_0 != 0;
                            EVP_PKEY_CTX_free(ctx);
                            ctx = php_openssl_pkey_new_from_pkey(param_key);
                            EVP_PKEY_keygen_init(ctx) <= 0 as ::core::ffi::c_int
                                || EVP_PKEY_keygen(ctx, &raw mut pkey)
                                    <= 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
    }
    php_openssl_store_errors();
    EVP_PKEY_free(param_key);
    EVP_PKEY_CTX_free(ctx);
    OSSL_PARAM_free(params);
    OSSL_PARAM_BLD_free(bld);
    BN_free(p);
    BN_free(q);
    BN_free(g);
    BN_free(priv_key);
    BN_free(pub_key);
    return pkey;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_init_ec(
    mut data: *mut zval,
    mut is_private: *mut bool,
) -> *mut EVP_PKEY {
    let mut curve_name_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current_block: u64;
    let mut nid: ::core::ffi::c_int = NID_undef;
    let mut p: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut a: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut b: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut order: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut g_x: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut g_y: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut cofactor: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut x: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut y: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut d: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    let mut point_g: *mut EC_POINT = ::core::ptr::null_mut::<EC_POINT>();
    let mut point_q: *mut EC_POINT = ::core::ptr::null_mut::<EC_POINT>();
    let mut point_g_buf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut point_q_buf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut group: *mut EC_GROUP = ::core::ptr::null_mut::<EC_GROUP>();
    let mut param_key: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut pkey: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut ctx: *mut EVP_PKEY_CTX = php_openssl_pkey_new_from_name(
        b"EC\0" as *const u8 as *const ::core::ffi::c_char,
        EVP_PKEY_EC,
    );
    let mut bctx: *mut BN_CTX = BN_CTX_new();
    let mut params: *mut OSSL_PARAM = ::core::ptr::null_mut::<OSSL_PARAM>();
    let mut bld: *mut OSSL_PARAM_BLD = OSSL_PARAM_BLD_new();
    *is_private = false_0 != 0;
    if !(php_zend_type_core::ptr_is_absent(ctx.is_null()) || php_zend_type_core::ptr_is_absent(bld.is_null()) || php_zend_type_core::ptr_is_absent(bctx.is_null())) {
        curve_name_zv = zend_hash_str_find(
            (*data).value.arr,
            b"curve_name\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(curve_name_zv.is_null())
            && zval_get_type(curve_name_zv) as ::core::ffi::c_int == IS_STRING
            && (*(*curve_name_zv).value.str_0).len > 0 as size_t
        {
            nid = OBJ_sn2nid(
                &raw mut (*(*curve_name_zv).value.str_0).val as *mut ::core::ffi::c_char,
            );
            if nid == NID_undef {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unknown elliptic curve (short) name %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*curve_name_zv).value.str_0).val
                        as *mut ::core::ffi::c_char,
                );
                current_block = 14720080586974304022;
            } else {
                group = EC_GROUP_new_by_curve_name_ex(
                    openssl_globals.ctx.libctx,
                    openssl_globals.ctx.propq,
                    nid,
                );
                if php_zend_type_core::ptr_is_absent(group.is_null()) {
                    current_block = 14720080586974304022;
                } else if OSSL_PARAM_BLD_push_utf8_string(
                    bld,
                    OSSL_PKEY_PARAM_GROUP_NAME.as_ptr(),
                    &raw mut (*(*curve_name_zv).value.str_0).val
                        as *mut ::core::ffi::c_char,
                    (*(*curve_name_zv).value.str_0).len,
                ) == 0
                {
                    current_block = 14720080586974304022;
                } else {
                    current_block = 10261677128829721533;
                }
            }
        } else {
            let mut bn: *mut zval = ::core::ptr::null_mut::<zval>();
            bn = zend_hash_str_find(
                (*data).value.arr,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(bn.is_null()) && zval_get_type(bn) as ::core::ffi::c_int == IS_STRING {
                p = BN_bin2bn(
                    &raw mut (*(*bn).value.str_0).val as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_uchar,
                    (*(*bn).value.str_0).len as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<BIGNUM>(),
                );
            } else {
                p = ::core::ptr::null_mut::<BIGNUM>();
            }
            let mut bn_0: *mut zval = ::core::ptr::null_mut::<zval>();
            bn_0 = zend_hash_str_find(
                (*data).value.arr,
                b"a\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(bn_0.is_null()) && zval_get_type(bn_0) as ::core::ffi::c_int == IS_STRING
            {
                a = BN_bin2bn(
                    &raw mut (*(*bn_0).value.str_0).val as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_uchar,
                    (*(*bn_0).value.str_0).len as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<BIGNUM>(),
                );
            } else {
                a = ::core::ptr::null_mut::<BIGNUM>();
            }
            let mut bn_1: *mut zval = ::core::ptr::null_mut::<zval>();
            bn_1 = zend_hash_str_find(
                (*data).value.arr,
                b"b\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(bn_1.is_null()) && zval_get_type(bn_1) as ::core::ffi::c_int == IS_STRING
            {
                b = BN_bin2bn(
                    &raw mut (*(*bn_1).value.str_0).val as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_uchar,
                    (*(*bn_1).value.str_0).len as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<BIGNUM>(),
                );
            } else {
                b = ::core::ptr::null_mut::<BIGNUM>();
            }
            let mut bn_2: *mut zval = ::core::ptr::null_mut::<zval>();
            bn_2 = zend_hash_str_find(
                (*data).value.arr,
                b"order\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(bn_2.is_null()) && zval_get_type(bn_2) as ::core::ffi::c_int == IS_STRING
            {
                order = BN_bin2bn(
                    &raw mut (*(*bn_2).value.str_0).val as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_uchar,
                    (*(*bn_2).value.str_0).len as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<BIGNUM>(),
                );
            } else {
                order = ::core::ptr::null_mut::<BIGNUM>();
            }
            if !(php_zend_type_core::ptr_is_present(p.is_null()) && php_zend_type_core::ptr_is_present(a.is_null()) && php_zend_type_core::ptr_is_present(b.is_null()) && php_zend_type_core::ptr_is_present(order.is_null())) {
                if php_zend_type_core::ptr_is_absent(p.is_null()) && php_zend_type_core::ptr_is_absent(a.is_null()) && php_zend_type_core::ptr_is_absent(b.is_null()) && php_zend_type_core::ptr_is_absent(order.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Missing params: curve_name\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Missing params: curve_name or p, a, b, order\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                current_block = 14720080586974304022;
            } else if OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_EC_P.as_ptr(), p) == 0
                || OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_EC_A.as_ptr(), a) == 0
                || OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_EC_B.as_ptr(), b) == 0
                || OSSL_PARAM_BLD_push_BN(bld, OSSL_PKEY_PARAM_EC_ORDER.as_ptr(), order)
                    == 0
                || OSSL_PARAM_BLD_push_utf8_string(
                    bld,
                    OSSL_PKEY_PARAM_EC_FIELD_TYPE.as_ptr(),
                    SN_X9_62_prime_field.as_ptr(),
                    0 as size_t,
                ) == 0
            {
                current_block = 14720080586974304022;
            } else {
                group = EC_GROUP_new_curve_GFp(p, a, b, bctx);
                if php_zend_type_core::ptr_is_absent(group.is_null()) {
                    current_block = 14720080586974304022;
                } else {
                    point_g = EC_POINT_new(group);
                    if php_zend_type_core::ptr_is_absent(point_g.is_null()) {
                        current_block = 14720080586974304022;
                    } else {
                        let mut generator_zv: *mut zval = zend_hash_str_find(
                            (*data).value.arr,
                            b"generator\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_present(generator_zv.is_null())
                            && zval_get_type(generator_zv) as ::core::ffi::c_int
                                == IS_STRING
                            && (*(*generator_zv).value.str_0).len > 0 as size_t
                        {
                            if EC_POINT_oct2point(
                                group,
                                point_g,
                                &raw mut (*(*generator_zv).value.str_0).val
                                    as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                                (*(*generator_zv).value.str_0).len,
                                bctx,
                            ) == 0
                                || OSSL_PARAM_BLD_push_octet_string(
                                    bld,
                                    OSSL_PKEY_PARAM_EC_GENERATOR.as_ptr(),
                                    &raw mut (*(*generator_zv).value.str_0).val
                                        as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                                    (*(*generator_zv).value.str_0).len,
                                ) == 0
                            {
                                current_block = 14720080586974304022;
                            } else {
                                current_block = 17441561948628420366;
                            }
                        } else {
                            let mut bn_3: *mut zval = ::core::ptr::null_mut::<zval>();
                            bn_3 = zend_hash_str_find(
                                (*data).value.arr,
                                b"g_x\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(bn_3.is_null())
                                && zval_get_type(bn_3) as ::core::ffi::c_int == IS_STRING
                            {
                                g_x = BN_bin2bn(
                                    &raw mut (*(*bn_3).value.str_0).val
                                        as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                                    (*(*bn_3).value.str_0).len as ::core::ffi::c_int,
                                    ::core::ptr::null_mut::<BIGNUM>(),
                                );
                            } else {
                                g_x = ::core::ptr::null_mut::<BIGNUM>();
                            }
                            let mut bn_4: *mut zval = ::core::ptr::null_mut::<zval>();
                            bn_4 = zend_hash_str_find(
                                (*data).value.arr,
                                b"g_y\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(bn_4.is_null())
                                && zval_get_type(bn_4) as ::core::ffi::c_int == IS_STRING
                            {
                                g_y = BN_bin2bn(
                                    &raw mut (*(*bn_4).value.str_0).val
                                        as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                                    (*(*bn_4).value.str_0).len as ::core::ffi::c_int,
                                    ::core::ptr::null_mut::<BIGNUM>(),
                                );
                            } else {
                                g_y = ::core::ptr::null_mut::<BIGNUM>();
                            }
                            if php_zend_type_core::ptr_is_absent(g_x.is_null()) || php_zend_type_core::ptr_is_absent(g_y.is_null()) {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Missing params: generator or g_x and g_y\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                current_block = 14720080586974304022;
                            } else if EC_POINT_set_affine_coordinates(
                                group,
                                point_g,
                                g_x,
                                g_y,
                                bctx,
                            ) == 0
                            {
                                current_block = 14720080586974304022;
                            } else {
                                let mut point_g_buf_len: size_t = EC_POINT_point2buf(
                                    group,
                                    point_g,
                                    POINT_CONVERSION_COMPRESSED,
                                    &raw mut point_g_buf,
                                    bctx,
                                );
                                if php_zend_type_core::value_is_zero(point_g_buf_len) {
                                    current_block = 14720080586974304022;
                                } else if OSSL_PARAM_BLD_push_octet_string(
                                    bld,
                                    OSSL_PKEY_PARAM_EC_GENERATOR.as_ptr(),
                                    point_g_buf as *const ::core::ffi::c_void,
                                    point_g_buf_len,
                                ) == 0
                                {
                                    current_block = 14720080586974304022;
                                } else {
                                    current_block = 17441561948628420366;
                                }
                            }
                        }
                        match current_block {
                            14720080586974304022 => {}
                            _ => {
                                let mut seed_zv: *mut zval = zend_hash_str_find(
                                    (*data).value.arr,
                                    b"seed\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) as *mut zval;
                                if php_zend_type_core::ptr_is_present(seed_zv.is_null())
                                    && zval_get_type(seed_zv) as ::core::ffi::c_int == IS_STRING
                                    && (*(*seed_zv).value.str_0).len > 0 as size_t
                                {
                                    if EC_GROUP_set_seed(
                                        group,
                                        &raw mut (*(*seed_zv).value.str_0).val
                                            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                                        (*(*seed_zv).value.str_0).len,
                                    ) == 0
                                        || OSSL_PARAM_BLD_push_octet_string(
                                            bld,
                                            OSSL_PKEY_PARAM_EC_SEED.as_ptr(),
                                            &raw mut (*(*seed_zv).value.str_0).val
                                                as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                                            (*(*seed_zv).value.str_0).len,
                                        ) == 0
                                    {
                                        current_block = 14720080586974304022;
                                    } else {
                                        current_block = 16108440464692313034;
                                    }
                                } else {
                                    current_block = 16108440464692313034;
                                }
                                match current_block {
                                    14720080586974304022 => {}
                                    _ => {
                                        let mut bn_5: *mut zval = ::core::ptr::null_mut::<zval>();
                                        bn_5 = zend_hash_str_find(
                                            (*data).value.arr,
                                            b"cofactor\0" as *const u8 as *const ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t),
                                        ) as *mut zval;
                                        if php_zend_type_core::ptr_is_present(bn_5.is_null())
                                            && zval_get_type(bn_5) as ::core::ffi::c_int == IS_STRING
                                        {
                                            cofactor = BN_bin2bn(
                                                &raw mut (*(*bn_5).value.str_0).val
                                                    as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                                                (*(*bn_5).value.str_0).len as ::core::ffi::c_int,
                                                ::core::ptr::null_mut::<BIGNUM>(),
                                            );
                                        } else {
                                            cofactor = ::core::ptr::null_mut::<BIGNUM>();
                                        }
                                        if php_zend_type_core::ptr_is_present(cofactor.is_null())
                                            && OSSL_PARAM_BLD_push_BN(
                                                bld,
                                                OSSL_PKEY_PARAM_EC_COFACTOR.as_ptr(),
                                                cofactor,
                                            ) == 0
                                            || EC_GROUP_set_generator(group, point_g, order, cofactor)
                                                == 0
                                        {
                                            current_block = 14720080586974304022;
                                        } else {
                                            nid = EC_GROUP_check_named_curve(
                                                group,
                                                0 as ::core::ffi::c_int,
                                                bctx,
                                            );
                                            current_block = 10261677128829721533;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        match current_block {
            14720080586974304022 => {}
            _ => {
                if nid != NID_sm2 {
                    let mut bn_6: *mut zval = ::core::ptr::null_mut::<zval>();
                    bn_6 = zend_hash_str_find(
                        (*data).value.arr,
                        b"d\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(bn_6.is_null())
                        && zval_get_type(bn_6) as ::core::ffi::c_int == IS_STRING
                    {
                        d = BN_bin2bn(
                            &raw mut (*(*bn_6).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                            (*(*bn_6).value.str_0).len as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<BIGNUM>(),
                        );
                    } else {
                        d = ::core::ptr::null_mut::<BIGNUM>();
                    }
                    let mut bn_7: *mut zval = ::core::ptr::null_mut::<zval>();
                    bn_7 = zend_hash_str_find(
                        (*data).value.arr,
                        b"x\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(bn_7.is_null())
                        && zval_get_type(bn_7) as ::core::ffi::c_int == IS_STRING
                    {
                        x = BN_bin2bn(
                            &raw mut (*(*bn_7).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                            (*(*bn_7).value.str_0).len as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<BIGNUM>(),
                        );
                    } else {
                        x = ::core::ptr::null_mut::<BIGNUM>();
                    }
                    let mut bn_8: *mut zval = ::core::ptr::null_mut::<zval>();
                    bn_8 = zend_hash_str_find(
                        (*data).value.arr,
                        b"y\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(bn_8.is_null())
                        && zval_get_type(bn_8) as ::core::ffi::c_int == IS_STRING
                    {
                        y = BN_bin2bn(
                            &raw mut (*(*bn_8).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
                            (*(*bn_8).value.str_0).len as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<BIGNUM>(),
                        );
                    } else {
                        y = ::core::ptr::null_mut::<BIGNUM>();
                    }
                    if php_zend_type_core::ptr_is_present(d.is_null()) {
                        point_q = EC_POINT_new(group);
                        if php_zend_type_core::ptr_is_absent(point_q.is_null())
                            || EC_POINT_mul(
                                group,
                                point_q,
                                d,
                                ::core::ptr::null::<EC_POINT>(),
                                ::core::ptr::null::<BIGNUM>(),
                                bctx,
                            ) == 0
                            || OSSL_PARAM_BLD_push_BN(
                                bld,
                                OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(),
                                d,
                            ) == 0
                        {
                            current_block = 14720080586974304022;
                        } else {
                            current_block = 3951782611973701285;
                        }
                    } else if php_zend_type_core::ptr_is_present(x.is_null()) && php_zend_type_core::ptr_is_present(y.is_null()) {
                        point_q = EC_POINT_new(group);
                        if php_zend_type_core::ptr_is_absent(point_q.is_null())
                            || EC_POINT_set_affine_coordinates(
                                group,
                                point_q,
                                x,
                                y,
                                bctx,
                            ) == 0
                        {
                            current_block = 14720080586974304022;
                        } else {
                            current_block = 3951782611973701285;
                        }
                    } else {
                        current_block = 3951782611973701285;
                    }
                    match current_block {
                        14720080586974304022 => {}
                        _ => {
                            if php_zend_type_core::ptr_is_present(point_q.is_null()) {
                                let mut point_q_buf_len: size_t = EC_POINT_point2buf(
                                    group,
                                    point_q,
                                    POINT_CONVERSION_COMPRESSED,
                                    &raw mut point_q_buf,
                                    bctx,
                                );
                                if php_zend_type_core::value_is_zero(point_q_buf_len)
                                    || OSSL_PARAM_BLD_push_octet_string(
                                        bld,
                                        OSSL_PKEY_PARAM_PUB_KEY.as_ptr(),
                                        point_q_buf as *const ::core::ffi::c_void,
                                        point_q_buf_len,
                                    ) == 0
                                {
                                    current_block = 14720080586974304022;
                                } else {
                                    current_block = 16314074004867283505;
                                }
                            } else {
                                current_block = 16314074004867283505;
                            }
                        }
                    }
                } else {
                    current_block = 16314074004867283505;
                }
                match current_block {
                    14720080586974304022 => {}
                    _ => {
                        params = OSSL_PARAM_BLD_to_param(bld);
                        if php_zend_type_core::ptr_is_present(params.is_null()) {
                            if php_zend_type_core::ptr_is_present(d.is_null()) || php_zend_type_core::ptr_is_present(x.is_null()) && php_zend_type_core::ptr_is_present(y.is_null()) {
                                if EVP_PKEY_fromdata_init(ctx) <= 0 as ::core::ffi::c_int
                                    || EVP_PKEY_fromdata(
                                        ctx,
                                        &raw mut param_key,
                                        EVP_PKEY_KEYPAIR,
                                        params as *mut OSSL_PARAM,
                                    ) <= 0 as ::core::ffi::c_int
                                {
                                    current_block = 14720080586974304022;
                                } else {
                                    EVP_PKEY_CTX_free(ctx);
                                    ctx = EVP_PKEY_CTX_new(
                                        param_key,
                                        ::core::ptr::null_mut::<ENGINE>(),
                                    );
                                    if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
                                        current_block = 14720080586974304022;
                                    } else {
                                        current_block = 10468276026569382870;
                                    }
                                }
                            } else {
                                current_block = 10468276026569382870;
                            }
                            match current_block {
                                14720080586974304022 => {}
                                _ => {
                                    if EVP_PKEY_check(ctx) != 0
                                        || EVP_PKEY_public_check_quick(ctx) != 0
                                    {
                                        *is_private = php_zend_type_core::ptr_is_present(d.is_null());
                                        EVP_PKEY_up_ref(param_key);
                                        pkey = param_key;
                                    } else {
                                        *is_private = true_0 != 0;
                                        EVP_PKEY_keygen_init(ctx) != 1 as ::core::ffi::c_int
                                            || EVP_PKEY_CTX_set_params(ctx, params)
                                                != 1 as ::core::ffi::c_int
                                            || EVP_PKEY_generate(ctx, &raw mut pkey)
                                                != 1 as ::core::ffi::c_int;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    php_openssl_store_errors();
    EVP_PKEY_free(param_key);
    EVP_PKEY_CTX_free(ctx);
    BN_CTX_free(bctx);
    OSSL_PARAM_free(params);
    OSSL_PARAM_BLD_free(bld);
    EC_GROUP_free(group);
    EC_POINT_free(point_g);
    EC_POINT_free(point_q);
    CRYPTO_free(
        point_g_buf as *mut ::core::ffi::c_void,
        b"/home/hatch/workspace/php-src/ext/openssl/openssl_backend_v3.c\0" as *const u8
            as *const ::core::ffi::c_char,
        485 as ::core::ffi::c_int,
    );
    CRYPTO_free(
        point_q_buf as *mut ::core::ffi::c_void,
        b"/home/hatch/workspace/php-src/ext/openssl/openssl_backend_v3.c\0" as *const u8
            as *const ::core::ffi::c_char,
        486 as ::core::ffi::c_int,
    );
    BN_free(p);
    BN_free(a);
    BN_free(b);
    BN_free(order);
    BN_free(g_x);
    BN_free(g_y);
    BN_free(cofactor);
    BN_free(d);
    BN_free(x);
    BN_free(y);
    return pkey;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_object_curve_25519_448(
    mut return_value: *mut zval,
    mut name: *const ::core::ffi::c_char,
    mut data: *mut zval,
) {
    let mut priv_key: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pub_key: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current_block: u64;
    let mut pkey: *mut EVP_PKEY = ::core::ptr::null_mut::<EVP_PKEY>();
    let mut ctx: *mut EVP_PKEY_CTX = ::core::ptr::null_mut::<EVP_PKEY_CTX>();
    let mut params: *mut OSSL_PARAM = ::core::ptr::null_mut::<OSSL_PARAM>();
    let mut bld: *mut OSSL_PARAM_BLD = OSSL_PARAM_BLD_new();
    let mut is_private: bool = false;
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
    if php_zend_type_core::ptr_is_present(bld.is_null()) {
        priv_key = zend_hash_str_find(
            (*data).value.arr,
            b"priv_key\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(priv_key.is_null())
            && zval_get_type(priv_key) as ::core::ffi::c_int == IS_STRING
            && (*(*priv_key).value.str_0).len > 0 as size_t
        {
            if OSSL_PARAM_BLD_push_octet_string(
                bld,
                OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(),
                &raw mut (*(*priv_key).value.str_0).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*(*priv_key).value.str_0).len,
            ) == 0
            {
                current_block = 5250491360288418137;
            } else {
                current_block = 5720623009719927633;
            }
        } else {
            current_block = 5720623009719927633;
        }
        match current_block {
            5250491360288418137 => {}
            _ => {
                pub_key = zend_hash_str_find(
                    (*data).value.arr,
                    b"pub_key\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(pub_key.is_null())
                    && zval_get_type(pub_key) as ::core::ffi::c_int == IS_STRING
                    && (*(*pub_key).value.str_0).len > 0 as size_t
                {
                    if OSSL_PARAM_BLD_push_octet_string(
                        bld,
                        OSSL_PKEY_PARAM_PUB_KEY.as_ptr(),
                        &raw mut (*(*pub_key).value.str_0).val
                            as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        (*(*pub_key).value.str_0).len,
                    ) == 0
                    {
                        current_block = 5250491360288418137;
                    } else {
                        current_block = 5399440093318478209;
                    }
                } else {
                    current_block = 5399440093318478209;
                }
                match current_block {
                    5250491360288418137 => {}
                    _ => {
                        params = OSSL_PARAM_BLD_to_param(bld);
                        ctx = php_openssl_pkey_new_from_name(
                            name,
                            0 as ::core::ffi::c_int,
                        );
                        if !(php_zend_type_core::ptr_is_absent(params.is_null()) || php_zend_type_core::ptr_is_absent(ctx.is_null())) {
                            if php_zend_type_core::ptr_is_present(pub_key.is_null()) || php_zend_type_core::ptr_is_present(priv_key.is_null()) {
                                if EVP_PKEY_fromdata_init(ctx) <= 0 as ::core::ffi::c_int
                                    || EVP_PKEY_fromdata(
                                        ctx,
                                        &raw mut pkey,
                                        EVP_PKEY_KEYPAIR,
                                        params as *mut OSSL_PARAM,
                                    ) <= 0 as ::core::ffi::c_int
                                {
                                    current_block = 5250491360288418137;
                                } else {
                                    is_private = php_zend_type_core::ptr_is_present(priv_key.is_null());
                                    current_block = 224731115979188411;
                                }
                            } else {
                                is_private = true_0 != 0;
                                if EVP_PKEY_keygen_init(ctx) <= 0 as ::core::ffi::c_int
                                    || EVP_PKEY_keygen(ctx, &raw mut pkey)
                                        <= 0 as ::core::ffi::c_int
                                {
                                    current_block = 5250491360288418137;
                                } else {
                                    current_block = 224731115979188411;
                                }
                            }
                            match current_block {
                                5250491360288418137 => {}
                                _ => {
                                    if php_zend_type_core::ptr_is_present(pkey.is_null()) {
                                        php_openssl_pkey_object_init(
                                            return_value,
                                            pkey,
                                            is_private,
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
    php_openssl_store_errors();
    EVP_PKEY_CTX_free(ctx);
    OSSL_PARAM_free(params);
    OSSL_PARAM_BLD_free(bld);
}
unsafe extern "C" fn php_openssl_copy_bn_param(
    mut ary: *mut zval,
    mut pkey: *mut EVP_PKEY,
    mut param: *const ::core::ffi::c_char,
    mut name: *const ::core::ffi::c_char,
) {
    let mut bn: *mut BIGNUM = ::core::ptr::null_mut::<BIGNUM>();
    if EVP_PKEY_get_bn_param(pkey, param, &raw mut bn) > 0 as ::core::ffi::c_int {
        php_openssl_add_bn_to_array(ary, bn, name);
        BN_free(bn);
    }
}
unsafe extern "C" fn php_openssl_get_utf8_param(
    mut pkey: *mut EVP_PKEY,
    mut param: *const ::core::ffi::c_char,
    mut name: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut buf: [::core::ffi::c_char; 64] = [0; 64];
    let mut len: size_t = 0;
    if EVP_PKEY_get_utf8_string_param(
        pkey,
        param,
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
        &raw mut len,
    ) > 0 as ::core::ffi::c_int
    {
        let mut str: *mut zend_string = zend_string_alloc(
            len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            len,
        );
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0'
            as i32 as ::core::ffi::c_char;
        return str;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
unsafe extern "C" fn php_openssl_copy_octet_string_param(
    mut ary: *mut zval,
    mut pkey: *mut EVP_PKEY,
    mut param: *const ::core::ffi::c_char,
    mut name: *const ::core::ffi::c_char,
) {
    let mut buf: [::core::ffi::c_uchar; 64] = [0; 64];
    let mut len: size_t = 0;
    if EVP_PKEY_get_octet_string_param(
        pkey,
        param,
        &raw mut buf as *mut ::core::ffi::c_uchar,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as size_t,
        &raw mut len,
    ) > 0 as ::core::ffi::c_int
    {
        let mut str: *mut zend_string = zend_string_alloc(
            len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            len,
        );
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0'
            as i32 as ::core::ffi::c_char;
        add_assoc_str(ary, name, str);
    }
}
unsafe extern "C" fn php_openssl_copy_curve_25519_448_params(
    mut return_value: *mut zval,
    mut assoc_name: *const ::core::ffi::c_char,
    mut pkey: *mut EVP_PKEY,
) {
    let mut ary: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut ary;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_zval(return_value, assoc_name, &raw mut ary);
    php_openssl_copy_octet_string_param(
        &raw mut ary,
        pkey,
        OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(),
        b"priv_key\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_openssl_copy_octet_string_param(
        &raw mut ary,
        pkey,
        OSSL_PKEY_PARAM_PUB_KEY.as_ptr(),
        b"pub_key\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pkey_get_details(
    mut return_value: *mut zval,
    mut pkey: *mut EVP_PKEY,
) -> zend_long {
    let mut ary: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut base_id: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ktype: zend_long = 0;
    if EVP_PKEY_get_id(pkey) != EVP_PKEY_KEYMGMT {
        base_id = EVP_PKEY_get_base_id(pkey);
    } else {
        let mut type_name: *const ::core::ffi::c_char = EVP_PKEY_get0_type_name(pkey);
        if php_zend_type_core::ptr_is_present(type_name.is_null()) {
            let mut nid: ::core::ffi::c_int = OBJ_txt2nid(type_name);
            if nid != NID_undef {
                base_id = EVP_PKEY_type(nid);
            }
        }
    }
    match base_id {
        EVP_PKEY_RSA => {
            ktype = OPENSSL_KEYTYPE_RSA as ::core::ffi::c_int as zend_long;
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval = &raw mut ary;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_zval(
                return_value,
                b"rsa\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ary,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_RSA_N.as_ptr(),
                b"n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_RSA_E.as_ptr(),
                b"e\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_RSA_D.as_ptr(),
                b"d\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                b"rsa-factor1\0" as *const u8 as *const ::core::ffi::c_char,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                b"rsa-factor2\0" as *const u8 as *const ::core::ffi::c_char,
                b"q\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                b"rsa-exponent1\0" as *const u8 as *const ::core::ffi::c_char,
                b"dmp1\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                b"rsa-exponent2\0" as *const u8 as *const ::core::ffi::c_char,
                b"dmq1\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                b"rsa-coefficient1\0" as *const u8 as *const ::core::ffi::c_char,
                b"iqmp\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        EVP_PKEY_DSA => {
            ktype = OPENSSL_KEYTYPE_DSA as ::core::ffi::c_int as zend_long;
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = &raw mut ary;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_zval(
                return_value,
                b"dsa\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ary,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_FFC_P.as_ptr(),
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_FFC_Q.as_ptr(),
                b"q\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_FFC_G.as_ptr(),
                b"g\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(),
                b"priv_key\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_PUB_KEY.as_ptr(),
                b"pub_key\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        EVP_PKEY_DH => {
            ktype = OPENSSL_KEYTYPE_DH as ::core::ffi::c_int as zend_long;
            let mut __arr_1: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_1: *mut zval = &raw mut ary;
            (*__z_1).value.arr = __arr_1 as *mut zend_array;
            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_zval(
                return_value,
                b"dh\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ary,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_FFC_P.as_ptr(),
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_FFC_G.as_ptr(),
                b"g\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(),
                b"priv_key\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_PUB_KEY.as_ptr(),
                b"pub_key\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        EVP_PKEY_EC => {
            ktype = OPENSSL_KEYTYPE_EC as ::core::ffi::c_int as zend_long;
            let mut __arr_2: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_2: *mut zval = &raw mut ary;
            (*__z_2).value.arr = __arr_2 as *mut zend_array;
            (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_zval(
                return_value,
                b"ec\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ary,
            );
            let mut curve_name: *mut zend_string = php_openssl_get_utf8_param(
                pkey,
                OSSL_PKEY_PARAM_GROUP_NAME.as_ptr(),
                b"curve_name\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(curve_name.is_null()) {
                add_assoc_str(
                    &raw mut ary,
                    b"curve_name\0" as *const u8 as *const ::core::ffi::c_char,
                    curve_name,
                );
                let mut nid_0: ::core::ffi::c_int = OBJ_sn2nid(
                    &raw mut (*curve_name).val as *mut ::core::ffi::c_char,
                );
                if nid_0 != NID_undef {
                    let mut obj: *mut ASN1_OBJECT = OBJ_nid2obj(nid_0);
                    if php_zend_type_core::ptr_is_present(obj.is_null()) {
                        let mut oir_buf: [::core::ffi::c_char; 80] = [0; 80];
                        let mut oir_len: ::core::ffi::c_int = OBJ_obj2txt(
                            &raw mut oir_buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 80]>()
                                as ::core::ffi::c_int,
                            obj,
                            1 as ::core::ffi::c_int,
                        );
                        add_assoc_stringl(
                            &raw mut ary,
                            b"curve_oid\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut oir_buf as *mut ::core::ffi::c_char,
                            oir_len as size_t,
                        );
                        ASN1_OBJECT_free(obj);
                    }
                }
            }
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_EC_PUB_X.as_ptr(),
                b"x\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_EC_PUB_Y.as_ptr(),
                b"y\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_openssl_copy_bn_param(
                &raw mut ary,
                pkey,
                OSSL_PKEY_PARAM_PRIV_KEY.as_ptr(),
                b"d\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        EVP_PKEY_X25519 => {
            ktype = OPENSSL_KEYTYPE_X25519 as ::core::ffi::c_int as zend_long;
            php_openssl_copy_curve_25519_448_params(
                return_value,
                b"x25519\0" as *const u8 as *const ::core::ffi::c_char,
                pkey,
            );
        }
        EVP_PKEY_ED25519 => {
            ktype = OPENSSL_KEYTYPE_ED25519 as ::core::ffi::c_int as zend_long;
            php_openssl_copy_curve_25519_448_params(
                return_value,
                b"ed25519\0" as *const u8 as *const ::core::ffi::c_char,
                pkey,
            );
        }
        EVP_PKEY_X448 => {
            ktype = OPENSSL_KEYTYPE_X448 as ::core::ffi::c_int as zend_long;
            php_openssl_copy_curve_25519_448_params(
                return_value,
                b"x448\0" as *const u8 as *const ::core::ffi::c_char,
                pkey,
            );
        }
        EVP_PKEY_ED448 => {
            ktype = OPENSSL_KEYTYPE_ED448 as ::core::ffi::c_int as zend_long;
            php_openssl_copy_curve_25519_448_params(
                return_value,
                b"ed448\0" as *const u8 as *const ::core::ffi::c_char,
                pkey,
            );
        }
        _ => {
            ktype = -(1 as ::core::ffi::c_int) as zend_long;
        }
    }
    return ktype;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_dh_compute_key(
    mut pkey: *mut EVP_PKEY,
    mut pub_str: *mut ::core::ffi::c_char,
    mut pub_len: size_t,
) -> *mut zend_string {
    let mut peer_key: *mut EVP_PKEY = EVP_PKEY_new();
    if php_zend_type_core::ptr_is_absent(peer_key.is_null())
        || EVP_PKEY_copy_parameters(peer_key, pkey) <= 0 as ::core::ffi::c_int
        || EVP_PKEY_set1_encoded_public_key(
            peer_key,
            pub_str as *mut ::core::ffi::c_uchar,
            pub_len,
        ) <= 0 as ::core::ffi::c_int
    {
        php_openssl_store_errors();
        EVP_PKEY_free(peer_key);
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut result: *mut zend_string = php_openssl_pkey_derive(
        pkey,
        peer_key,
        0 as size_t,
    );
    EVP_PKEY_free(peer_key);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_evp_md_by_name(
    mut name: *const ::core::ffi::c_char,
) -> *const EVP_MD {
    let mut dp: *const EVP_MD = OBJ_NAME_get(name, OBJ_NAME_TYPE_MD_METH)
        as *const EVP_MD;
    if php_zend_type_core::ptr_is_present(dp.is_null()) {
        return dp;
    }
    return EVP_MD_fetch(openssl_globals.ctx.libctx, name, openssl_globals.ctx.propq);
}
static mut php_openssl_digest_names: [*const ::core::ffi::c_char; 11] = [
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"SHA1\0" as *const u8 as *const ::core::ffi::c_char,
    b"MD5\0" as *const u8 as *const ::core::ffi::c_char,
    b"MD4\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"SHA224\0" as *const u8 as *const ::core::ffi::c_char,
    b"SHA256\0" as *const u8 as *const ::core::ffi::c_char,
    b"SHA384\0" as *const u8 as *const ::core::ffi::c_char,
    b"SHA512\0" as *const u8 as *const ::core::ffi::c_char,
    b"RIPEMD160\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_evp_md_from_algo(
    mut algo: zend_long,
) -> *const EVP_MD {
    if php_zend_type_core::value_is_negative(algo)
        || algo
            >= (::core::mem::size_of::<[*const ::core::ffi::c_char; 11]>() as usize)
                .wrapping_div(
                    ::core::mem::size_of::<*const ::core::ffi::c_char>() as usize,
                ) as zend_long
    {
        return ::core::ptr::null::<EVP_MD>();
    }
    let mut name: *const ::core::ffi::c_char = php_openssl_digest_names[algo as usize];
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        return ::core::ptr::null::<EVP_MD>();
    }
    return php_openssl_get_evp_md_by_name(name);
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_release_evp_md(mut md: *const EVP_MD) {
    if php_zend_type_core::ptr_is_present(md.is_null()) {
        EVP_MD_free(md as *mut EVP_MD);
    }
}
static mut php_openssl_cipher_names: [*const ::core::ffi::c_char; 8] = [
    b"RC2-40-CBC\0" as *const u8 as *const ::core::ffi::c_char,
    b"RC2-CBC\0" as *const u8 as *const ::core::ffi::c_char,
    b"RC2-64-CBC\0" as *const u8 as *const ::core::ffi::c_char,
    b"DES-CBC\0" as *const u8 as *const ::core::ffi::c_char,
    b"DES-EDE3-CBC\0" as *const u8 as *const ::core::ffi::c_char,
    b"AES-128-CBC\0" as *const u8 as *const ::core::ffi::c_char,
    b"AES-192-CBC\0" as *const u8 as *const ::core::ffi::c_char,
    b"AES-256-CBC\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_evp_cipher_by_name(
    mut name: *const ::core::ffi::c_char,
) -> *const EVP_CIPHER {
    let mut cp: *const EVP_CIPHER = OBJ_NAME_get(name, OBJ_NAME_TYPE_CIPHER_METH)
        as *const EVP_CIPHER;
    if php_zend_type_core::ptr_is_present(cp.is_null()) {
        return cp;
    }
    return EVP_CIPHER_fetch(openssl_globals.ctx.libctx, name, openssl_globals.ctx.propq);
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_evp_cipher_from_algo(
    mut algo: zend_long,
) -> *const EVP_CIPHER {
    if php_zend_type_core::value_is_negative(algo)
        || algo
            >= (::core::mem::size_of::<[*const ::core::ffi::c_char; 8]>() as usize)
                .wrapping_div(
                    ::core::mem::size_of::<*const ::core::ffi::c_char>() as usize,
                ) as zend_long
    {
        return ::core::ptr::null::<EVP_CIPHER>();
    }
    let mut name: *const ::core::ffi::c_char = php_openssl_cipher_names[algo as usize];
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        return ::core::ptr::null::<EVP_CIPHER>();
    }
    return php_openssl_get_evp_cipher_by_name(name);
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_release_evp_cipher(mut cipher: *const EVP_CIPHER) {
    if php_zend_type_core::ptr_is_present(cipher.is_null()) {
        EVP_CIPHER_free(cipher as *mut EVP_CIPHER);
    }
}
unsafe extern "C" fn php_openssl_add_cipher_name(
    mut name: *const ::core::ffi::c_char,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut len: size_t = strlen(name);
    let mut str: *mut zend_string = zend_string_alloc(len, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    zend_str_tolower_copy(&raw mut (*str).val as *mut ::core::ffi::c_char, name, len);
    add_next_index_str(arg as *mut zval, str);
}
unsafe extern "C" fn php_openssl_add_cipher_or_alias(
    mut cipher: *mut EVP_CIPHER,
    mut arg: *mut ::core::ffi::c_void,
) {
    EVP_CIPHER_names_do_all(
        cipher,
        Some(
            php_openssl_add_cipher_name
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        arg,
    );
}
unsafe extern "C" fn php_openssl_add_cipher(
    mut cipher: *mut EVP_CIPHER,
    mut arg: *mut ::core::ffi::c_void,
) {
    php_openssl_add_cipher_name(EVP_CIPHER_get0_name(cipher), arg);
}
unsafe extern "C" fn php_openssl_compare_func(
    mut a: *mut Bucket,
    mut b: *mut Bucket,
) -> ::core::ffi::c_int {
    return string_compare_function(&raw mut (*a).val, &raw mut (*b).val);
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_get_cipher_methods(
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
    EVP_CIPHER_do_all_provided(
        openssl_globals.ctx.libctx,
        if php_zend_type_core::value_is_nonzero(aliases as ::core::ffi::c_int) {
            Some(
                php_openssl_add_cipher_or_alias
                    as unsafe extern "C" fn(
                        *mut EVP_CIPHER,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            )
        } else {
            Some(
                php_openssl_add_cipher
                    as unsafe extern "C" fn(
                        *mut EVP_CIPHER,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            )
        },
        return_value as *mut ::core::ffi::c_void,
    );
    zend_hash_sort(
        (*return_value).value.arr as *mut HashTable,
        Some(
            php_openssl_compare_func
                as unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
        ),
        1 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_nconf_new() -> *mut CONF {
    return NCONF_new_ex(
        openssl_globals.ctx.libctx,
        ::core::ptr::null_mut::<CONF_METHOD>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_asn1_bio_x509(
    mut in_0: *mut BIO,
) -> *mut X509 {
    let mut x: *mut X509 = X509_new_ex(
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
    if php_zend_type_core::ptr_is_absent(x.is_null()) {
        return ::core::ptr::null_mut::<X509>();
    }
    if PEM_ASN1_read_bio(
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut *mut X509,
                        *mut *const ::core::ffi::c_uchar,
                        ::core::ffi::c_long,
                    ) -> *mut X509,
                >,
                Option<d2i_of_void>,
            >(
                Some(
                    d2i_X509
                        as unsafe extern "C" fn(
                            *mut *mut X509,
                            *mut *const ::core::ffi::c_uchar,
                            ::core::ffi::c_long,
                        ) -> *mut X509,
                ),
            ),
            PEM_STRING_X509.as_ptr(),
            in_0,
            &raw mut x as *mut *mut ::core::ffi::c_void,
            None,
            NULL,
        )
        .is_null()
    {
        X509_free(x);
        return ::core::ptr::null_mut::<X509>();
    }
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_bio_x509(mut in_0: *mut BIO) -> *mut X509 {
    let mut x: *mut X509 = X509_new_ex(
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
    if php_zend_type_core::ptr_is_absent(x.is_null()) {
        return ::core::ptr::null_mut::<X509>();
    }
    if PEM_read_bio_X509(in_0, &raw mut x, None, NULL).is_null() {
        X509_free(x);
        return ::core::ptr::null_mut::<X509>();
    }
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_bio_x509_req(
    mut in_0: *mut BIO,
) -> *mut X509_REQ {
    let mut xr: *mut X509_REQ = X509_REQ_new_ex(
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
    if php_zend_type_core::ptr_is_absent(xr.is_null()) {
        return ::core::ptr::null_mut::<X509_REQ>();
    }
    if PEM_read_bio_X509_REQ(in_0, &raw mut xr, None, NULL).is_null() {
        X509_REQ_free(xr);
        return ::core::ptr::null_mut::<X509_REQ>();
    }
    return xr;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_bio_x509_info(
    mut in_0: *mut BIO,
) -> *mut stack_st_X509_INFO {
    return PEM_X509_INFO_read_bio_ex(
        in_0,
        ::core::ptr::null_mut::<stack_st_X509_INFO>(),
        None,
        NULL,
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_bio_public_key(
    mut in_0: *mut BIO,
) -> *mut EVP_PKEY {
    return PEM_read_bio_PUBKEY_ex(
        in_0,
        ::core::ptr::null_mut::<*mut EVP_PKEY>(),
        None,
        NULL,
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_bio_private_key(
    mut in_0: *mut BIO,
    mut cb: Option<pem_password_cb>,
    mut u: *mut ::core::ffi::c_void,
) -> *mut EVP_PKEY {
    return PEM_read_bio_PrivateKey_ex(
        in_0,
        ::core::ptr::null_mut::<*mut EVP_PKEY>(),
        cb,
        u,
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_bio_pkcs7(
    mut in_0: *mut BIO,
) -> *mut PKCS7 {
    let mut p: *mut PKCS7 = PKCS7_new_ex(
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        return ::core::ptr::null_mut::<PKCS7>();
    }
    if PEM_read_bio_PKCS7(in_0, &raw mut p, None, NULL).is_null() {
        PKCS7_free(p);
        return ::core::ptr::null_mut::<PKCS7>();
    }
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_pem_read_bio_cms(
    mut in_0: *mut BIO,
) -> *mut CMS_ContentInfo {
    let mut ci: *mut CMS_ContentInfo = CMS_ContentInfo_new_ex(
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
    if php_zend_type_core::ptr_is_absent(ci.is_null()) {
        return ::core::ptr::null_mut::<CMS_ContentInfo>();
    }
    if PEM_read_bio_CMS(in_0, &raw mut ci, None, NULL).is_null() {
        CMS_ContentInfo_free(ci);
        return ::core::ptr::null_mut::<CMS_ContentInfo>();
    }
    return ci;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_d2i_bio_cms(
    mut in_0: *mut BIO,
) -> *mut CMS_ContentInfo {
    let mut ci: *mut CMS_ContentInfo = CMS_ContentInfo_new_ex(
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
    if php_zend_type_core::ptr_is_absent(ci.is_null()) {
        return ::core::ptr::null_mut::<CMS_ContentInfo>();
    }
    if d2i_CMS_bio(in_0, &raw mut ci).is_null() {
        CMS_ContentInfo_free(ci);
        return ::core::ptr::null_mut::<CMS_ContentInfo>();
    }
    return ci;
}
#[no_mangle]
pub unsafe extern "C" fn php_openssl_smime_read_cms(
    mut bio: *mut BIO,
    mut bcont: *mut *mut BIO,
) -> *mut CMS_ContentInfo {
    let mut ci: *mut CMS_ContentInfo = CMS_ContentInfo_new_ex(
        openssl_globals.ctx.libctx,
        openssl_globals.ctx.propq,
    );
    if php_zend_type_core::ptr_is_absent(ci.is_null()) {
        return ::core::ptr::null_mut::<CMS_ContentInfo>();
    }
    if SMIME_read_CMS_ex(bio, 0 as ::core::ffi::c_int, bcont, &raw mut ci).is_null() {
        CMS_ContentInfo_free(ci);
        return ::core::ptr::null_mut::<CMS_ContentInfo>();
    }
    return ci;
}
pub const EVP_PKEY_RSA: ::core::ffi::c_int = NID_rsaEncryption;
pub const EVP_PKEY_DSA: ::core::ffi::c_int = NID_dsa;
pub const EVP_PKEY_DH: ::core::ffi::c_int = NID_dhKeyAgreement;
pub const EVP_PKEY_EC: ::core::ffi::c_int = NID_X9_62_id_ecPublicKey;
pub const EVP_PKEY_X25519: ::core::ffi::c_int = NID_X25519;
pub const EVP_PKEY_ED25519: ::core::ffi::c_int = NID_ED25519;
pub const EVP_PKEY_X448: ::core::ffi::c_int = NID_X448;
pub const EVP_PKEY_ED448: ::core::ffi::c_int = NID_ED448;
pub const EVP_PKEY_KEYMGMT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const EVP_PKEY_KEY_PARAMETERS: ::core::ffi::c_int = OSSL_KEYMGMT_SELECT_DOMAIN_PARAMETERS
    | OSSL_KEYMGMT_SELECT_OTHER_PARAMETERS;
pub const EVP_PKEY_PUBLIC_KEY: ::core::ffi::c_int = EVP_PKEY_KEY_PARAMETERS
    | OSSL_KEYMGMT_SELECT_PUBLIC_KEY;
pub const EVP_PKEY_KEYPAIR: ::core::ffi::c_int = EVP_PKEY_PUBLIC_KEY
    | OSSL_KEYMGMT_SELECT_PRIVATE_KEY;
pub const OBJ_NAME_TYPE_MD_METH: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const OBJ_NAME_TYPE_CIPHER_METH: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const NID_undef: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NID_dsa: ::core::ffi::c_int = 116 as ::core::ffi::c_int;
pub const SN_X9_62_prime_field: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"prime-field\0")
};
pub const NID_X9_62_id_ecPublicKey: ::core::ffi::c_int = 408 as ::core::ffi::c_int;
pub const NID_rsaEncryption: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const NID_dhKeyAgreement: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const NID_sm2: ::core::ffi::c_int = 1172 as ::core::ffi::c_int;
pub const NID_X25519: ::core::ffi::c_int = 1034;
pub const NID_X448: ::core::ffi::c_int = 1035;
pub const NID_ED25519: ::core::ffi::c_int = 1087;
pub const NID_ED448: ::core::ffi::c_int = 1088;
pub const OSSL_PKEY_PARAM_GROUP_NAME: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"group\0")
};
pub const OSSL_PKEY_PARAM_PUB_KEY: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"pub\0")
};
pub const OSSL_PKEY_PARAM_PRIV_KEY: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"priv\0")
};
pub const OSSL_PKEY_PARAM_FFC_P: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"p\0")
};
pub const OSSL_PKEY_PARAM_FFC_G: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"g\0")
};
pub const OSSL_PKEY_PARAM_FFC_Q: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"q\0")
};
pub const OSSL_PKEY_PARAM_EC_PUB_X: [::core::ffi::c_char; 3] = unsafe {
    ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"qx\0")
};
pub const OSSL_PKEY_PARAM_EC_PUB_Y: [::core::ffi::c_char; 3] = unsafe {
    ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"qy\0")
};
pub const OSSL_PKEY_PARAM_EC_FIELD_TYPE: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"field-type\0")
};
pub const OSSL_PKEY_PARAM_EC_P: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"p\0")
};
pub const OSSL_PKEY_PARAM_EC_A: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"a\0")
};
pub const OSSL_PKEY_PARAM_EC_B: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"b\0")
};
pub const OSSL_PKEY_PARAM_EC_GENERATOR: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"generator\0")
};
pub const OSSL_PKEY_PARAM_EC_ORDER: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"order\0")
};
pub const OSSL_PKEY_PARAM_EC_COFACTOR: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"cofactor\0")
};
pub const OSSL_PKEY_PARAM_EC_SEED: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"seed\0")
};
pub const OSSL_PKEY_PARAM_RSA_N: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"n\0")
};
pub const OSSL_PKEY_PARAM_RSA_E: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"e\0")
};
pub const OSSL_PKEY_PARAM_RSA_D: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"d\0")
};
