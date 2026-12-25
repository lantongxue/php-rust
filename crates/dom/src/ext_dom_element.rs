#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlDict {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlHashTable {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_libxml_ns_mapper {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
    _private: [u8; 0],
}
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_packed(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert_new(
        ht: *mut HashTable,
        pData: *mut zval,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_str_tolower_dup_ex(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn dom_get_strict_error(document: *mut php_libxml_ref_obj) -> bool;
    fn node_list_unlink(node: xmlNodePtr);
    fn dom_set_attribute_value(
        element: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn dom_check_qname(
        qname: *mut ::core::ffi::c_char,
        localname: *mut *mut ::core::ffi::c_char,
        prefix: *mut *mut ::core::ffi::c_char,
        uri_len: ::core::ffi::c_int,
        name_len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dom_get_ns(
        node: xmlNodePtr,
        uri: *mut ::core::ffi::c_char,
        errorcode: *mut ::core::ffi::c_int,
        prefix: *mut ::core::ffi::c_char,
    ) -> xmlNsPtr;
    fn dom_get_nsdecl(node: *mut xmlNode, localName: *mut xmlChar) -> xmlNsPtr;
    fn php_dom_create_fake_namespace_decl(
        nodep: xmlNodePtr,
        original: xmlNsPtr,
        return_value: *mut zval,
        parent_intern: *mut dom_object,
    ) -> xmlNodePtr;
    fn dom_node_concatenated_name_helper(
        name_len: size_t,
        name: *const ::core::ffi::c_char,
        prefix_len: size_t,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut zend_string;
    fn dom_node_get_node_name_attribute_or_element(
        nodep: *const xmlNode,
        uppercase: bool,
    ) -> *mut zend_string;
    fn php_dom_adopt_node(
        nodep: xmlNodePtr,
        dom_object_new_document: *mut dom_object,
        new_document: xmlDocPtr,
    ) -> bool;
    fn dom_get_ns_resolve_prefix_conflict(
        tree: xmlNodePtr,
        uri: *const ::core::ffi::c_char,
    ) -> xmlNsPtr;
    fn dom_validate_and_extract(
        namespace: *const zend_string,
        qname: *const zend_string,
        localName: *mut *mut xmlChar,
        prefix: *mut *mut xmlChar,
    ) -> ::core::ffi::c_int;
    fn php_dom_get_attribute_node(
        elem: xmlNodePtr,
        name: *const xmlChar,
        name_len: size_t,
    ) -> xmlAttrPtr;
    fn dom_attr_value_will_change(obj: *mut dom_object, attrp: xmlAttrPtr);
    fn dom_set_document_ref_pointers_attr(
        attr: xmlAttrPtr,
        document: *mut php_libxml_ref_obj,
    );
    fn dom_parent_node_prepend(
        context: *mut dom_object,
        nodes: *mut zval,
        nodesc: uint32_t,
    );
    fn dom_parent_node_append(
        context: *mut dom_object,
        nodes: *mut zval,
        nodesc: uint32_t,
    );
    fn dom_parent_node_after(
        context: *mut dom_object,
        nodes: *mut zval,
        nodesc: uint32_t,
    );
    fn dom_parent_node_before(
        context: *mut dom_object,
        nodes: *mut zval,
        nodesc: uint32_t,
    );
    fn dom_parent_node_replace_children(
        context: *mut dom_object,
        nodes: *mut zval,
        nodesc: uint32_t,
    );
    fn dom_child_node_remove(context: *mut dom_object);
    fn dom_child_replace_with(
        context: *mut dom_object,
        nodes: *mut zval,
        nodesc: uint32_t,
    );
    fn dom_remove_all_children(nodep: xmlNodePtr);
    fn php_dom_node_append(
        document: *mut php_libxml_ref_obj,
        node: xmlNodePtr,
        parent: xmlNodePtr,
    );
    fn php_dom_pre_insert(
        document: *mut php_libxml_ref_obj,
        node: xmlNodePtr,
        parent: xmlNodePtr,
        insertion_point: xmlNodePtr,
    ) -> bool;
    fn php_dom_pre_insert_is_valid_before_adopt(
        document: *mut php_libxml_ref_obj,
        node: xmlNodePtr,
        parent: xmlNodePtr,
        insertion_point: xmlNodePtr,
    ) -> bool;
    fn dom_parent_node_query_selector(
        thisp: xmlNodePtr,
        intern: *mut dom_object,
        return_value: *mut zval,
        selectors_str: *const zend_string,
    );
    fn dom_parent_node_query_selector_all(
        thisp: xmlNodePtr,
        intern: *mut dom_object,
        return_value: *mut zval,
        selectors_str: *const zend_string,
    );
    fn dom_element_matches(
        thisp: xmlNodePtr,
        intern: *mut dom_object,
        return_value: *mut zval,
        selectors_str: *const zend_string,
    );
    fn dom_element_closest(
        thisp: xmlNodePtr,
        intern: *mut dom_object,
        return_value: *mut zval,
        selectors_str: *const zend_string,
    );
    fn dom_parse_fragment(
        obj: *mut dom_object,
        context_node: xmlNodePtr,
        input: *const zend_string,
    ) -> xmlNodePtr;
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrndup(cur: *const xmlChar, len: ::core::ffi::c_int) -> *mut xmlChar;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlValidateName(
        value: *const xmlChar,
        space: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar;
    fn xmlSplitQName3(
        name: *const xmlChar,
        len: *mut ::core::ffi::c_int,
    ) -> *const xmlChar;
    fn xmlNewNs(
        node: xmlNodePtr,
        href: *const xmlChar,
        prefix: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlFreeProp(cur: xmlAttrPtr);
    fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocText(doc: *const xmlDoc, content: *const xmlChar) -> xmlNodePtr;
    fn xmlNewDocTextLen(
        doc: xmlDocPtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlFreeNode(cur: xmlNodePtr);
    fn xmlSearchNs(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        nameSpace: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlSearchNsByHref(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        href: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlSetNs(node: xmlNodePtr, ns: xmlNsPtr);
    fn xmlSetProp(
        node: xmlNodePtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlSetNsProp(
        node: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlGetNoNsProp(node: *const xmlNode, name: *const xmlChar) -> *mut xmlChar;
    fn xmlHasProp(node: *const xmlNode, name: *const xmlChar) -> xmlAttrPtr;
    fn xmlHasNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlGetNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> *mut xmlChar;
    fn xmlNodeListGetString(
        doc: xmlDocPtr,
        list: *const xmlNode,
        inLine: ::core::ffi::c_int,
    ) -> *mut xmlChar;
    fn xmlNodeSetContentLen(
        cur: xmlNodePtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    );
    fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar;
    fn xmlReconciliateNs(doc: xmlDocPtr, tree: xmlNodePtr) -> ::core::ffi::c_int;
    fn xmlDictLookup(
        dict: xmlDictPtr,
        name: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> *const xmlChar;
    fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlRemoveID(doc: xmlDocPtr, attr: xmlAttrPtr) -> ::core::ffi::c_int;
    static mut xmlFree: xmlFreeFunc;
    fn php_libxml_increment_node_ptr(
        object: *mut php_libxml_node_object,
        node: xmlNodePtr,
        private_data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_node_decrement_resource(object: *mut php_libxml_node_object);
    fn php_libxml_set_old_ns(doc: xmlDocPtr, ns: xmlNsPtr);
    fn php_dom_object_get_data(obj: xmlNodePtr) -> *mut dom_object;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    static mut dom_nodelist_class_entry: *mut zend_class_entry;
    static mut dom_html_collection_class_entry: *mut zend_class_entry;
    static mut dom_attr_class_entry: *mut zend_class_entry;
    static mut dom_modern_attr_class_entry: *mut zend_class_entry;
    static mut dom_element_class_entry: *mut zend_class_entry;
    static mut dom_modern_element_class_entry: *mut zend_class_entry;
    static mut dom_token_list_class_entry: *mut zend_class_entry;
    static mut dom_adjacent_position_class_entry: *mut zend_class_entry;
    static mut dom_namespace_info_class_entry: *mut zend_class_entry;
    fn php_dom_throw_error(error_code: dom_exception_code, strict_error: bool);
    fn php_dom_throw_error_with_message(
        error_code: dom_exception_code,
        error_message: *const ::core::ffi::c_char,
        strict_error: bool,
    );
    fn php_dom_create_obj_map(
        basenode: *mut dom_object,
        intern: *mut dom_object,
        ht: xmlHashTablePtr,
        local: *mut zend_string,
        ns: *mut zend_string,
        handler: *const php_dom_obj_map_handler,
    );
    static php_dom_obj_map_by_tag_name: php_dom_obj_map_handler;
    static php_dom_obj_map_by_class_name: php_dom_obj_map_handler;
    static php_dom_obj_map_noop: php_dom_obj_map_handler;
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xmlns_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_libxml_ns_mapper_ensure_html_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
        mapper: *mut php_dom_libxml_ns_mapper,
        prefix: *const xmlChar,
        prefix_len: size_t,
        uri: *mut zend_string,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
        mapper: *mut php_dom_libxml_ns_mapper,
        prefix: *const ::core::ffi::c_char,
        uri: *const ::core::ffi::c_char,
    ) -> xmlNsPtr;
    fn php_dom_get_ns_mapper(object: *mut dom_object) -> *mut php_dom_libxml_ns_mapper;
    fn php_dom_reconcile_attribute_namespace_after_insertion(attrp: xmlAttrPtr);
    fn php_dom_ns_is_fast(
        nodep: *const xmlNode,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
    fn php_dom_ns_is_fast_ex(
        ns: xmlNsPtr,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
    fn php_dom_ns_is_html_and_document_is_html(nodep: *const xmlNode) -> bool;
    fn dom_ordered_set_parser(
        token_set: *mut HashTable,
        position: *const ::core::ffi::c_char,
        to_lowercase: bool,
    );
    fn dom_token_list_ctor(
        intern: *mut dom_token_list_object,
        element_obj: *mut dom_object,
    );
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
pub type xmlChar = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDoc {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *mut ::core::ffi::c_char,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub compression: ::core::ffi::c_int,
    pub standalone: ::core::ffi::c_int,
    pub intSubset: *mut _xmlDtd,
    pub extSubset: *mut _xmlDtd,
    pub oldNs: *mut _xmlNs,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub ids: *mut ::core::ffi::c_void,
    pub refs: *mut ::core::ffi::c_void,
    pub URL: *const xmlChar,
    pub charset: ::core::ffi::c_int,
    pub dict: *mut _xmlDict,
    pub psvi: *mut ::core::ffi::c_void,
    pub parseFlags: ::core::ffi::c_int,
    pub properties: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNs {
    pub next: *mut _xmlNs,
    pub type_0: xmlNsType,
    pub href: *const xmlChar,
    pub prefix: *const xmlChar,
    pub _private: *mut ::core::ffi::c_void,
    pub context: *mut _xmlDoc,
}
pub type xmlElementType = xmlNsType;
pub type xmlNsType = ::core::ffi::c_uint;
pub const XML_DOCB_DOCUMENT_NODE: xmlNsType = 21;
pub const XML_XINCLUDE_END: xmlNsType = 20;
pub const XML_XINCLUDE_START: xmlNsType = 19;
pub const XML_NAMESPACE_DECL: xmlNsType = 18;
pub const XML_ENTITY_DECL: xmlNsType = 17;
pub const XML_ATTRIBUTE_DECL: xmlNsType = 16;
pub const XML_ELEMENT_DECL: xmlNsType = 15;
pub const XML_DTD_NODE: xmlNsType = 14;
pub const XML_HTML_DOCUMENT_NODE: xmlNsType = 13;
pub const XML_NOTATION_NODE: xmlNsType = 12;
pub const XML_DOCUMENT_FRAG_NODE: xmlNsType = 11;
pub const XML_DOCUMENT_TYPE_NODE: xmlNsType = 10;
pub const XML_DOCUMENT_NODE: xmlNsType = 9;
pub const XML_COMMENT_NODE: xmlNsType = 8;
pub const XML_PI_NODE: xmlNsType = 7;
pub const XML_ENTITY_NODE: xmlNsType = 6;
pub const XML_ENTITY_REF_NODE: xmlNsType = 5;
pub const XML_CDATA_SECTION_NODE: xmlNsType = 4;
pub const XML_TEXT_NODE: xmlNsType = 3;
pub const XML_ATTRIBUTE_NODE: xmlNsType = 2;
pub const XML_ELEMENT_NODE: xmlNsType = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDtd {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDoc,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub notations: *mut ::core::ffi::c_void,
    pub elements: *mut ::core::ffi::c_void,
    pub attributes: *mut ::core::ffi::c_void,
    pub entities: *mut ::core::ffi::c_void,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub pentities: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNode {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub content: *mut xmlChar,
    pub properties: *mut _xmlAttr,
    pub nsDef: *mut xmlNs,
    pub psvi: *mut ::core::ffi::c_void,
    pub line: ::core::ffi::c_ushort,
    pub extra: ::core::ffi::c_ushort,
}
pub type xmlNs = _xmlNs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlAttr {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlAttr,
    pub prev: *mut _xmlAttr,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub atype: xmlAttributeType,
    pub psvi: *mut ::core::ffi::c_void,
}
pub type xmlAttributeType = ::core::ffi::c_uint;
pub const XML_ATTRIBUTE_NOTATION: xmlAttributeType = 10;
pub const XML_ATTRIBUTE_ENUMERATION: xmlAttributeType = 9;
pub const XML_ATTRIBUTE_NMTOKENS: xmlAttributeType = 8;
pub const XML_ATTRIBUTE_NMTOKEN: xmlAttributeType = 7;
pub const XML_ATTRIBUTE_ENTITIES: xmlAttributeType = 6;
pub const XML_ATTRIBUTE_ENTITY: xmlAttributeType = 5;
pub const XML_ATTRIBUTE_IDREFS: xmlAttributeType = 4;
pub const XML_ATTRIBUTE_IDREF: xmlAttributeType = 3;
pub const XML_ATTRIBUTE_ID: xmlAttributeType = 2;
pub const XML_ATTRIBUTE_CDATA: xmlAttributeType = 1;
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlHashTable = _xmlHashTable;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlEnumerationPtr = *mut xmlEnumeration;
pub type xmlEnumeration = _xmlEnumeration;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlEnumeration {
    pub next: *mut _xmlEnumeration,
    pub name: *const xmlChar,
}
pub type xmlAttributeDefault = ::core::ffi::c_uint;
pub const XML_ATTRIBUTE_FIXED: xmlAttributeDefault = 4;
pub const XML_ATTRIBUTE_IMPLIED: xmlAttributeDefault = 3;
pub const XML_ATTRIBUTE_REQUIRED: xmlAttributeDefault = 2;
pub const XML_ATTRIBUTE_NONE: xmlAttributeDefault = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlAttribute {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDtd,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub nexth: *mut _xmlAttribute,
    pub atype: xmlAttributeType,
    pub def: xmlAttributeDefault,
    pub defaultValue: *const xmlChar,
    pub tree: xmlEnumerationPtr,
    pub prefix: *const xmlChar,
    pub elem: *const xmlChar,
}
pub type xmlAttribute = _xmlAttribute;
pub type xmlAttributePtr = *mut xmlAttribute;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _libxml_doc_props {
    pub classmap: *mut HashTable,
    pub formatoutput: bool,
    pub validateonparse: bool,
    pub resolveexternals: bool,
    pub preservewhitespace: bool,
    pub substituteentities: bool,
    pub stricterror: bool,
    pub recover: bool,
}
pub type libxml_doc_props = _libxml_doc_props;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_cache_tag {
    pub modification_nr: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_private_data_header {
    pub dtor: Option<unsafe extern "C" fn(*mut php_libxml_private_data_header) -> ()>,
    pub ns_hook: Option<
        unsafe extern "C" fn(*mut php_libxml_private_data_header, xmlNodePtr) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_document_handlers {
    pub dump_node_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_doc_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_node_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
    pub dump_doc_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
}
pub type _php_libxml_class_type = ::core::ffi::c_uint;
pub const PHP_LIBXML_CLASS_MODERN: _php_libxml_class_type = 2;
pub const PHP_LIBXML_CLASS_LEGACY: _php_libxml_class_type = 1;
pub const PHP_LIBXML_CLASS_UNSET: _php_libxml_class_type = 0;
pub type php_libxml_class_type = _php_libxml_class_type;
pub type php_libxml_quirks_mode = ::core::ffi::c_uint;
pub const PHP_LIBXML_LIMITED_QUIRKS: php_libxml_quirks_mode = 2;
pub const PHP_LIBXML_QUIRKS: php_libxml_quirks_mode = 1;
pub const PHP_LIBXML_NO_QUIRKS: php_libxml_quirks_mode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_ref_obj {
    pub ptr: *mut ::core::ffi::c_void,
    pub doc_props: *mut libxml_doc_props,
    pub cache_tag: php_libxml_cache_tag,
    pub private_data: *mut php_libxml_private_data_header,
    pub handlers: *const php_libxml_document_handlers,
    pub refcount: ::core::ffi::c_uint,
    pub class_type_quirks_mode: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
// Hand-written bitfield accessors (round 499): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_libxml_ref_obj {
    pub fn class_type(&self) -> php_libxml_class_type {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 0) & 255) as php_libxml_class_type
    }
    pub fn set_class_type(&mut self, value: php_libxml_class_type) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 0)) | ((value & 255) << 0);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
    pub fn quirks_mode(&self) -> php_libxml_quirks_mode {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 8) & 255) as php_libxml_quirks_mode
    }
    pub fn set_quirks_mode(&mut self, value: php_libxml_quirks_mode) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 8)) | ((value & 255) << 8);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
}
pub type php_libxml_ref_obj = _php_libxml_ref_obj;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_ptr {
    pub node: xmlNodePtr,
    pub refcount: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
}
pub type php_libxml_node_ptr = _php_libxml_node_ptr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_object {
    pub node: *mut php_libxml_node_ptr,
    pub document: *mut php_libxml_ref_obj,
    pub std: zend_object,
}
pub type php_libxml_node_object = _php_libxml_node_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _dom_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub document: *mut php_libxml_ref_obj,
    pub prop_handler: *mut HashTable,
    pub std: zend_object,
}
pub type dom_object = _dom_object;
pub type dom_exception_code = ::core::ffi::c_uint;
pub const VALIDATION_ERR: dom_exception_code = 16;
pub const INVALID_ACCESS_ERR: dom_exception_code = 15;
pub const NAMESPACE_ERR: dom_exception_code = 14;
pub const INVALID_MODIFICATION_ERR: dom_exception_code = 13;
pub const SYNTAX_ERR: dom_exception_code = 12;
pub const INVALID_STATE_ERR: dom_exception_code = 11;
pub const INUSE_ATTRIBUTE_ERR: dom_exception_code = 10;
pub const NOT_SUPPORTED_ERR: dom_exception_code = 9;
pub const NOT_FOUND_ERR: dom_exception_code = 8;
pub const NO_MODIFICATION_ALLOWED_ERR: dom_exception_code = 7;
pub const NO_DATA_ALLOWED_ERR: dom_exception_code = 6;
pub const INVALID_CHARACTER_ERR: dom_exception_code = 5;
pub const WRONG_DOCUMENT_ERR: dom_exception_code = 4;
pub const HIERARCHY_REQUEST_ERR: dom_exception_code = 3;
pub const DOMSTRING_SIZE_ERR: dom_exception_code = 2;
pub const INDEX_SIZE_ERR: dom_exception_code = 1;
pub const PHP_ERR: dom_exception_code = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_nnodemap_object {
    pub baseobj: *mut dom_object,
    pub cached_length: zend_long,
    pub c2rust_unnamed: C2RustUnnamed_15,
    pub cache_tag: php_libxml_cache_tag,
    pub cached_obj: *mut dom_object,
    pub cached_obj_index: zend_long,
    pub dict: xmlDictPtr,
    pub handler: *const php_dom_obj_map_handler,
    pub release_local: bool,
    pub release_ns: bool,
    pub release_array: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_obj_map_handler {
    pub length: Option<unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long>,
    pub get_item: Option<
        unsafe extern "C" fn(*mut dom_nnodemap_object, zend_long, *mut zval) -> (),
    >,
    pub get_ns_named_item: Option<
        unsafe extern "C" fn(
            *mut dom_nnodemap_object,
            *const zend_string,
            *const ::core::ffi::c_char,
        ) -> xmlNodePtr,
    >,
    pub has_ns_named_item: Option<
        unsafe extern "C" fn(
            *mut dom_nnodemap_object,
            *const zend_string,
            *const ::core::ffi::c_char,
        ) -> bool,
    >,
    pub collection_named_item_iter: Option<
        unsafe extern "C" fn(
            *mut dom_nnodemap_object,
            *mut php_dom_obj_map_collection_iter,
        ) -> (),
    >,
    pub use_cache: bool,
    pub nameless: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_obj_map_collection_iter {
    pub cur: zend_long,
    pub next: zend_long,
    pub candidate: xmlNodePtr,
    pub basep: xmlNodePtr,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub ht: *mut xmlHashTable,
    pub array: *mut HashTable,
    pub c2rust_unnamed: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub local: *mut xmlChar,
    pub local_lower: *mut zend_string,
    pub ns: *mut xmlChar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_token_list_object {
    pub token_set: HashTable,
    pub cached_string: *mut ::core::ffi::c_char,
    pub cache_tag: php_libxml_cache_tag,
    pub dom: dom_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_deep_ns_redef_item {
    pub current_node: xmlNodePtr,
    pub defined_ns: xmlNsPtr,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (php_zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_name(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_cache_tag(
    mut cache_tag: *mut php_libxml_cache_tag,
) {
    (*cache_tag).modification_nr = (*cache_tag).modification_nr.wrapping_add(1);
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_node_list_cache(
    mut doc_ptr: *mut php_libxml_ref_obj,
) {
    if php_zend_type_core::ptr_is_present(doc_ptr.is_null()) {
        php_libxml_invalidate_cache_tag(&raw mut (*doc_ptr).cache_tag);
    }
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_node_list_cache_from_doc(
    mut docp: xmlDocPtr,
) {
    if php_zend_type_core::ptr_is_present(docp.is_null()) && php_zend_type_core::ptr_is_present((*docp)._private.is_null()) {
        let mut node_private: *mut php_libxml_node_ptr = (*docp)._private
            as *mut php_libxml_node_ptr;
        let mut object_private: *mut php_libxml_node_object = (*node_private)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present(object_private.is_null()) {
            php_libxml_invalidate_node_list_cache((*object_private).document);
        }
    }
}
#[inline]
unsafe extern "C" fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
}
#[inline(always)]
unsafe extern "C" fn php_dom_next_in_tree_order(
    mut nodep: *const xmlNode,
    mut basep: *const xmlNode,
) -> xmlNodePtr {
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*nodep).children.is_null())
    {
        return (*nodep).children as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
        return (*nodep).next as xmlNodePtr
    } else {
        loop {
            nodep = (*nodep).parent;
            if nodep == basep {
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Current node in traversal is not in the document. Please report this as a bug in php-src.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
                break;
            }
        }
        return (*nodep).next as xmlNodePtr;
    };
}
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_doc_ref(
    mut document: *const php_libxml_ref_obj,
) -> bool {
    return php_zend_type_core::ptr_is_present(document.is_null())
        && (*document).class_type() as ::core::ffi::c_int
            == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_intern(mut intern: *const dom_object) -> bool {
    return php_dom_follow_spec_doc_ref((*intern).document);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut oldnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut localname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut errorcode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut name_len: size_t = 0;
    let mut value_len: size_t = 0 as size_t;
    let mut uri_len: size_t = 0 as size_t;
    let mut name_valid: ::core::ffi::c_int = 0;
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|s!s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut value,
        &raw mut value_len,
        &raw mut uri,
        &raw mut uri_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    name_valid = xmlValidateName(name as *mut xmlChar, 0 as ::core::ffi::c_int);
    if name_valid != 0 as ::core::ffi::c_int {
        php_dom_throw_error(INVALID_CHARACTER_ERR, true_0 != 0);
        return;
    }
    if php_zend_type_core::value_is_positive(uri_len) {
        errorcode = dom_check_qname(
            name,
            &raw mut localname,
            &raw mut prefix,
            uri_len as ::core::ffi::c_int,
            name_len as ::core::ffi::c_int,
        );
        if errorcode == 0 as ::core::ffi::c_int {
            nodep = xmlNewDocNode(
                ::core::ptr::null_mut::<xmlDoc>(),
                ::core::ptr::null_mut::<xmlNs>(),
                localname as *mut xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
            if php_zend_type_core::ptr_is_present(nodep.is_null()) && php_zend_type_core::ptr_is_present(uri.is_null()) {
                nsptr = dom_get_ns(nodep, uri, &raw mut errorcode, prefix);
                xmlSetNs(nodep, nsptr);
            }
        }
        xmlFree
            .expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(prefix.is_null()) {
            xmlFree
                .expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
        }
        if errorcode != 0 as ::core::ffi::c_int {
            if php_zend_type_core::ptr_is_present(nodep.is_null()) {
                xmlFreeNode(nodep);
            }
            php_dom_throw_error(errorcode as dom_exception_code, true_0 != 0);
            return;
        }
    } else {
        localname = xmlSplitQName2(
            name as *mut xmlChar,
            &raw mut prefix as *mut *mut xmlChar,
        ) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(prefix.is_null()) {
            xmlFree
                .expect(
                    "non-null function pointer",
                )(localname as *mut ::core::ffi::c_void);
            xmlFree
                .expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
            php_dom_throw_error(NAMESPACE_ERR, true_0 != 0);
            return;
        }
        nodep = xmlNewDocNode(
            ::core::ptr::null_mut::<xmlDoc>(),
            ::core::ptr::null_mut::<xmlNs>(),
            name as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
    }
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    if php_zend_type_core::value_is_positive(value_len) {
        xmlNodeSetContentLen(
            nodep,
            value as *mut xmlChar,
            value_len as ::core::ffi::c_int,
        );
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    oldnode = dom_object_get_node(intern);
    if php_zend_type_core::ptr_is_present(oldnode.is_null()) {
        php_libxml_node_decrement_resource(intern as *mut php_libxml_node_object);
    }
    php_libxml_increment_node_ptr(
        intern as *mut php_libxml_node_object,
        nodep,
        intern as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_tag_name_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut uppercase: bool = php_zend_type_core::value_is_nonzero(php_dom_follow_spec_intern(obj) as ::core::ffi::c_int)
        && php_dom_ns_is_html_and_document_is_html(nodep as *const xmlNode)
            as ::core::ffi::c_int != 0;
    let mut result: *mut zend_string = dom_node_get_node_name_attribute_or_element(
        nodep as *const xmlNode,
        uppercase,
    );
    let mut __z: *mut zval = retval;
    let mut __s: *mut zend_string = result;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn dom_element_reflected_attribute_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
    mut name: *const ::core::ffi::c_char,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut content: *mut xmlChar = xmlGetNoNsProp(
        nodep as *const xmlNode,
        name as *const xmlChar,
    );
    if php_zend_type_core::ptr_is_absent(content.is_null()) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return SUCCESS;
    }
    let mut _s: *const ::core::ffi::c_char = content as *const ::core::ffi::c_char;
    let mut __z_0: *mut zval = retval;
    let mut __s_0: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    xmlFree.expect("non-null function pointer")(content as *mut ::core::ffi::c_void);
    return SUCCESS;
}
unsafe extern "C" fn dom_element_reflected_attribute_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
    mut name: *const ::core::ffi::c_char,
) -> xmlAttrPtr {
    let mut nodep: *mut xmlNode = dom_object_get_node(obj) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return ::core::ptr::null_mut::<xmlAttr>();
    }
    php_libxml_invalidate_node_list_cache((*obj).document);
    return dom_set_attribute_value(
        nodep as xmlNodePtr,
        ::core::ptr::null_mut::<xmlNs>(),
        name as *const xmlChar,
        &raw mut (*(*newval).value.str_0).val as *mut ::core::ffi::c_char
            as *const xmlChar,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_class_name_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    return dom_element_reflected_attribute_read(
        obj,
        retval,
        b"class\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_class_name_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if !dom_element_reflected_attribute_write(
            obj,
            newval,
            b"class\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dom_get_prop_checked_offset(
    mut obj: *mut dom_object,
    mut offset: uint32_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut zval {
    return (&raw mut (*obj).std.properties_table as *mut zval).offset(offset as isize)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_class_list_zval(
    mut obj: *mut dom_object,
) -> *mut zval {
    return dom_get_prop_checked_offset(
        obj,
        1 as uint32_t,
        b"classList\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_class_list_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut cached_token_list: *mut zval = dom_element_class_list_zval(obj);
    if zval_get_type(cached_token_list) as ::core::ffi::c_int == IS_UNDEF {
        object_init_ex(cached_token_list, dom_token_list_class_entry);
        let mut intern: *mut dom_token_list_object = php_dom_token_list_from_obj(
            (*cached_token_list).value.obj as *mut zend_object,
        );
        dom_token_list_ctor(intern, obj);
    }
    let mut __z: *mut zval = retval;
    let mut __o: *mut zend_object = (*cached_token_list).value.obj as *mut zend_object;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_id_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    return dom_element_reflected_attribute_read(
        obj,
        retval,
        b"id\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_id_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut attr: xmlAttrPtr = dom_element_reflected_attribute_write(
        obj,
        newval,
        b"id\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        return FAILURE;
    }
    php_set_attribute_id(attr, true_0 != 0, (*obj).document);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_schema_type_info_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    (*retval).u1.type_info = IS_NULL as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn dom_get_attribute_or_nsdecl(
    mut intern: *mut dom_object,
    mut elem: xmlNodePtr,
    mut name: *const xmlChar,
    mut name_len: size_t,
) -> xmlNodePtr {
    if !php_dom_follow_spec_intern(intern) {
        let mut len: ::core::ffi::c_int = 0;
        let mut nqname: *const xmlChar = xmlSplitQName3(name, &raw mut len);
        if php_zend_type_core::ptr_is_present(nqname.is_null()) {
            let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            if strncmp(
                name as *const ::core::ffi::c_char,
                b"xmlns:\0" as *const u8 as *const ::core::ffi::c_char,
                (len + 1 as ::core::ffi::c_int) as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                ns = (*elem).nsDef as xmlNsPtr;
                while php_zend_type_core::ptr_is_present(ns.is_null()) {
                    if xmlStrEqual((*ns).prefix, nqname) != 0 {
                        break;
                    }
                    ns = (*ns).next as xmlNsPtr;
                }
                return ns as xmlNodePtr;
            }
            let mut prefix: *mut xmlChar = xmlStrndup(name, len);
            ns = xmlSearchNs((*elem).doc as xmlDocPtr, elem, prefix);
            if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(prefix as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(ns.is_null()) {
                return xmlHasNsProp(elem as *const xmlNode, nqname, (*ns).href)
                    as xmlNodePtr;
            }
        } else if xmlStrEqual(
            name,
            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            let mut nsPtr: xmlNsPtr = (*elem).nsDef as xmlNsPtr;
            while php_zend_type_core::ptr_is_present(nsPtr.is_null()) {
                if php_zend_type_core::ptr_is_absent((*nsPtr).prefix.is_null()) {
                    return nsPtr as xmlNodePtr;
                }
                nsPtr = (*nsPtr).next as xmlNsPtr;
            }
            return ::core::ptr::null_mut::<xmlNode>();
        }
        return xmlHasNsProp(elem as *const xmlNode, name, ::core::ptr::null::<xmlChar>())
            as xmlNodePtr;
    } else {
        return php_dom_get_attribute_node(elem, name, name_len) as xmlNodePtr
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_getAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut attr: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut name_len: size_t = 0;
    let mut should_free: bool = false_0 != 0;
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 10150597327160359210;
            } else {
                current_block_41 = 2668756484064249700;
            }
        } else {
            current_block_41 = 2668756484064249700;
        }
        match current_block_41 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut name,
                    &raw mut name_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    attr = dom_get_attribute_or_nsdecl(
        intern,
        nodep as xmlNodePtr,
        name as *mut xmlChar,
        name_len,
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        match (*attr).type_0 as ::core::ffi::c_uint {
            2 => {
                value = xmlNodeListGetString(
                    (*attr).doc as xmlDocPtr,
                    (*attr).children,
                    1 as ::core::ffi::c_int,
                );
                should_free = true_0 != 0;
            }
            18 => {
                value = (*(attr as xmlNsPtr)).href as *mut xmlChar;
                should_free = false_0 != 0;
            }
            _ => {
                value = (*(attr as xmlAttributePtr)).defaultValue as *mut xmlChar;
                should_free = false_0 != 0;
            }
        }
    }
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        if php_dom_follow_spec_intern(intern) {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        }
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = value as *mut ::core::ffi::c_char;
        let mut __z_1: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        if should_free {
            xmlFree
                .expect("non-null function pointer")(value as *mut ::core::ffi::c_void);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_getAttributeNames(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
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
    let mut ht: *mut HashTable = (*return_value).value.arr as *mut HashTable;
    zend_hash_real_init_packed(ht);
    if !php_dom_follow_spec_intern(intern) {
        let mut nsptr: xmlNsPtr = (*nodep).nsDef as xmlNsPtr;
        while php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            let mut prefix: *const ::core::ffi::c_char = (*nsptr).prefix
                as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
                let mut _s: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut __z_0: *mut zval = &raw mut tmp;
                let mut __s: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_0).value.str_0 = __s as *mut zend_string;
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                let mut __z_1: *mut zval = &raw mut tmp;
                let mut __s_0: *mut zend_string = dom_node_concatenated_name_helper(
                    strlen(prefix),
                    prefix,
                    strlen(b"xmlns\0" as *const u8 as *const ::core::ffi::c_char),
                    b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                );
                (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            }
            zend_hash_next_index_insert(ht, &raw mut tmp);
            nsptr = (*nsptr).next as xmlNsPtr;
        }
    }
    let mut attr: xmlAttrPtr = (*nodep).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        let mut __z_2: *mut zval = &raw mut tmp;
        let mut __s_1: *mut zend_string = dom_node_get_node_name_attribute_or_element(
            attr as *const xmlNode,
            0 as ::core::ffi::c_int != 0,
        );
        (*__z_2).value.str_0 = __s_1 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        zend_hash_next_index_insert(ht, &raw mut tmp);
        attr = (*attr).next as xmlAttrPtr;
    }
}
unsafe extern "C" fn dom_create_attribute(
    mut nodep: xmlNodePtr,
    mut name: *const ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
) -> xmlNodePtr {
    if xmlStrEqual(
        name as *mut xmlChar,
        b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return xmlNewNs(nodep, value as *mut xmlChar, ::core::ptr::null::<xmlChar>())
            as xmlNodePtr
    } else {
        return xmlSetProp(nodep, name as *mut xmlChar, value as *mut xmlChar)
            as xmlNodePtr
    };
}
unsafe extern "C" fn dom_check_register_attribute_id(
    mut attr: xmlAttrPtr,
    mut document: *mut php_libxml_ref_obj,
) {
    dom_mark_ids_modified(document);
    if (*attr).atype as ::core::ffi::c_uint
        != XML_ATTRIBUTE_ID as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(*attr).doc).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_absent((*attr).ns.is_null())
        && xmlStrEqual(
            (*attr).name,
            b"id\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        (*attr).atype = XML_ATTRIBUTE_ID;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_setAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut name_valid: ::core::ffi::c_int = 0;
    let mut name_len: size_t = 0;
    let mut value_len: size_t = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 3736434875406665187;
            } else {
                current_block_70 = 5601891728916014340;
            }
        } else {
            current_block_70 = 5601891728916014340;
        }
        match current_block_70 {
            3736434875406665187 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut name,
                    &raw mut name_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_70 = 3736434875406665187;
                        } else {
                            current_block_70 = 3689906465960840878;
                        }
                    } else {
                        current_block_70 = 3689906465960840878;
                    }
                    match current_block_70 {
                        3736434875406665187 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut value,
                                &raw mut value_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    name_valid = xmlValidateName(name as *mut xmlChar, 0 as ::core::ffi::c_int);
    if name_valid != 0 as ::core::ffi::c_int {
        php_dom_throw_error(INVALID_CHARACTER_ERR, true_0 != 0);
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    if php_dom_follow_spec_intern(intern) {
        let mut name_processed: *mut xmlChar = name as *mut xmlChar;
        if php_dom_ns_is_html_and_document_is_html(nodep) {
            let mut lowercase_copy: *mut ::core::ffi::c_char = zend_str_tolower_dup_ex(
                name,
                name_len,
            );
            if php_zend_type_core::ptr_is_present(lowercase_copy.is_null()) {
                name_processed = lowercase_copy as *mut xmlChar;
            }
        }
        let mut attr: xmlAttrPtr = php_dom_get_attribute_node(
            nodep as xmlNodePtr,
            name as *mut xmlChar,
            name_len,
        );
        if php_zend_type_core::ptr_is_present(attr.is_null()) {
            dom_attr_value_will_change(intern, attr);
            dom_remove_all_children(attr as xmlNodePtr);
            let mut node: xmlNodePtr = xmlNewDocText((*attr).doc, value as *mut xmlChar);
            xmlAddChild(attr as xmlNodePtr, node);
        } else {
            attr = xmlSetNsProp(
                nodep as xmlNodePtr,
                ::core::ptr::null_mut::<xmlNs>(),
                name_processed,
                value as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_present(attr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                dom_check_register_attribute_id(attr, (*intern).document);
            }
        }
        if name_processed != name as *mut xmlChar {
            _efree(name_processed as *mut ::core::ffi::c_void);
        }
    } else {
        let mut attr_0: xmlNodePtr = dom_get_attribute_or_nsdecl(
            intern,
            nodep as xmlNodePtr,
            name as *mut xmlChar,
            name_len,
        );
        if php_zend_type_core::ptr_is_present(attr_0.is_null()) {
            match (*attr_0).type_0 as ::core::ffi::c_uint {
                2 => {
                    dom_attr_value_will_change(intern, attr_0 as xmlAttrPtr);
                    node_list_unlink((*attr_0).children as xmlNodePtr);
                }
                18 => {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                16 => {}
                _ => {
                    unreachable!();
                }
            }
        }
        attr_0 = dom_create_attribute(nodep as xmlNodePtr, name, value);
        if php_zend_type_core::ptr_is_absent(attr_0.is_null()) {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be a valid XML attribute\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if (*attr_0).type_0 as ::core::ffi::c_uint
            == XML_NAMESPACE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        php_dom_create_object(attr_0, return_value, intern);
    };
}
unsafe extern "C" fn dom_deep_ns_redef(
    mut node: xmlNodePtr,
    mut ns_to_redefine: xmlNsPtr,
) {
    let mut worklist_capacity: size_t = 128 as size_t;
    let mut worklist: *mut dom_deep_ns_redef_item = (if 0 != 0 {
        if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<dom_deep_ns_redef_item>() as usize)
            .wrapping_mul(worklist_capacity as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<dom_deep_ns_redef_item>() as size_t)
                    .wrapping_mul(worklist_capacity),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<dom_deep_ns_redef_item>() as size_t)
                    .wrapping_mul(worklist_capacity),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<dom_deep_ns_redef_item>() as size_t)
                .wrapping_mul(worklist_capacity),
        )
    }) as *mut dom_deep_ns_redef_item;
    let ref mut fresh0 = (*worklist.offset(0 as ::core::ffi::c_int as isize))
        .current_node;
    *fresh0 = node;
    let ref mut fresh1 = (*worklist.offset(0 as ::core::ffi::c_int as isize)).defined_ns;
    *fresh1 = ::core::ptr::null_mut::<xmlNs>();
    let mut worklist_size: size_t = 1 as size_t;
    's_13: while php_zend_type_core::value_is_positive(worklist_size) {
        worklist_size = worklist_size.wrapping_sub(1);
        let mut current_worklist_item: *mut dom_deep_ns_redef_item = worklist
            .offset(worklist_size as isize) as *mut dom_deep_ns_redef_item;
        let mut defined_ns: xmlNsPtr = (*current_worklist_item).defined_ns;
        if (*(*current_worklist_item).current_node).ns == ns_to_redefine {
            if php_zend_type_core::ptr_is_absent(defined_ns.is_null()) {
                defined_ns = xmlNewNs(
                    (*current_worklist_item).current_node,
                    (*ns_to_redefine).href,
                    (*ns_to_redefine).prefix,
                );
            }
            (*(*current_worklist_item).current_node).ns = defined_ns as *mut xmlNs;
        }
        let mut attr: xmlAttrPtr = (*(*current_worklist_item).current_node).properties
            as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            if (*attr).ns == ns_to_redefine {
                if php_zend_type_core::ptr_is_absent(defined_ns.is_null()) {
                    defined_ns = xmlNewNs(
                        (*current_worklist_item).current_node,
                        (*ns_to_redefine).href,
                        (*ns_to_redefine).prefix,
                    );
                }
                (*attr).ns = defined_ns as *mut xmlNs;
            }
            attr = (*attr).next as xmlAttrPtr;
        }
        let mut child: xmlNodePtr = (*(*current_worklist_item).current_node).children
            as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            if !((*child).type_0 as ::core::ffi::c_uint
                != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                if worklist_size == worklist_capacity {
                    if (worklist_capacity
                        >= (18446744073709551615 as usize)
                            .wrapping_div(3 as usize)
                            .wrapping_mul(2 as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<dom_deep_ns_redef_item>() as usize,
                            )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        break 's_13;
                    }
                    worklist_capacity = worklist_capacity
                        .wrapping_mul(3 as size_t)
                        .wrapping_div(2 as size_t);
                    worklist = _erealloc(
                        worklist as *mut ::core::ffi::c_void,
                        (::core::mem::size_of::<dom_deep_ns_redef_item>() as size_t)
                            .wrapping_mul(worklist_capacity),
                    ) as *mut dom_deep_ns_redef_item;
                }
                let ref mut fresh2 = (*worklist.offset(worklist_size as isize))
                    .current_node;
                *fresh2 = child;
                let ref mut fresh3 = (*worklist.offset(worklist_size as isize))
                    .defined_ns;
                *fresh3 = defined_ns;
                worklist_size = worklist_size.wrapping_add(1);
            }
            child = (*child).next as xmlNodePtr;
        }
    }
    _efree(worklist as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn dom_remove_attribute(
    mut thisp: xmlNodePtr,
    mut attrp: xmlNodePtr,
    mut document: *mut php_libxml_ref_obj,
) -> bool {
    let mut current_block_21: u64;
    match (*attrp).type_0 as ::core::ffi::c_uint {
        2 => {
            if php_dom_object_get_data(attrp).is_null() {
                node_list_unlink((*attrp).children as xmlNodePtr);
                xmlUnlinkNode(attrp);
                xmlFreeProp(attrp as xmlAttrPtr);
            } else {
                xmlUnlinkNode(attrp);
            }
        }
        18 => {
            let mut ns: xmlNsPtr = attrp as xmlNsPtr;
            if (*thisp).nsDef == ns {
                (*thisp).nsDef = (*ns).next as *mut xmlNs;
                current_block_21 = 6057473163062296781;
            } else if php_zend_type_core::ptr_is_present((*thisp).nsDef.is_null()) {
                let mut prev: xmlNsPtr = (*thisp).nsDef as xmlNsPtr;
                let mut cur: xmlNsPtr = (*prev).next as xmlNsPtr;
                while php_zend_type_core::ptr_is_present(cur.is_null()) {
                    if cur == ns {
                        (*prev).next = (*cur).next;
                        break;
                    } else {
                        prev = cur;
                        cur = (*cur).next as xmlNsPtr;
                    }
                }
                current_block_21 = 6057473163062296781;
            } else {
                current_block_21 = 17478428563724192186;
            }
            match current_block_21 {
                17478428563724192186 => {}
                _ => {
                    (*ns).next = ::core::ptr::null_mut::<_xmlNs>();
                    php_libxml_set_old_ns((*thisp).doc as xmlDocPtr, ns);
                    dom_deep_ns_redef(thisp, ns);
                }
            }
        }
        16 => return false_0 != 0,
        _ => {
            unreachable!();
        }
    }
    php_libxml_invalidate_node_list_cache(document);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_removeAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    attrp = dom_get_attribute_or_nsdecl(intern, nodep, name as *mut xmlChar, name_len);
    if php_zend_type_core::ptr_is_absent(attrp.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if dom_remove_attribute(
        nodep,
        attrp,
        (*intern).document,
    ) as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_removeAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    attrp = dom_get_attribute_or_nsdecl(intern, nodep, name as *mut xmlChar, name_len);
    if php_zend_type_core::ptr_is_present(attrp.is_null()) {
        dom_remove_attribute(nodep, attrp, (*intern).document);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_getAttributeNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut name_len: size_t = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 1434579379687443766;
            } else {
                current_block_41 = 12147880666119273379;
            }
        } else {
            current_block_41 = 12147880666119273379;
        }
        match current_block_41 {
            1434579379687443766 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut name,
                    &raw mut name_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    attrp = dom_get_attribute_or_nsdecl(intern, nodep, name as *mut xmlChar, name_len);
    if php_zend_type_core::ptr_is_absent(attrp.is_null()) {
        if php_dom_follow_spec_intern(intern) {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*attrp).type_0 as ::core::ffi::c_uint
        == XML_NAMESPACE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut original: xmlNsPtr = attrp as xmlNsPtr;
        zend_gc_addref(&raw mut (*intern).std.gc);
        php_dom_create_fake_namespace_decl(nodep, original, return_value, intern);
    } else {
        php_dom_create_object(attrp, return_value, intern);
    };
}
unsafe extern "C" fn dom_element_set_attribute_node_common(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut use_ns: bool,
    mut modern: bool,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut nsp: *mut xmlNs = ::core::ptr::null_mut::<xmlNs>();
    let mut attrp: *mut xmlAttr = ::core::ptr::null_mut::<xmlAttr>();
    let mut existattrp: *mut xmlAttr = ::core::ptr::null_mut::<xmlAttr>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut attrobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut oldobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut node,
        dom_get_attr_ce(modern),
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    attrobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*attrobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*attrobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    attrp = (*((*attrobj).ptr as *mut php_libxml_node_ptr)).node as xmlAttrPtr
        as *mut xmlAttr;
    if modern {
        if php_zend_type_core::ptr_is_present((*attrp).parent.is_null()) && (*attrp).parent != nodep {
            php_dom_throw_error(INUSE_ATTRIBUTE_ERR, true_0 != 0);
            return;
        }
        if php_zend_type_core::ptr_is_present((*attrp).doc.is_null()) && (*attrp).doc != (*nodep).doc {
            php_dom_adopt_node(attrp as xmlNodePtr, intern, (*nodep).doc as xmlDocPtr);
        }
    } else if !(php_zend_type_core::ptr_is_absent((*attrp).doc.is_null()) || (*attrp).doc == (*nodep).doc) {
        php_dom_throw_error(
            WRONG_DOCUMENT_ERR,
            dom_get_strict_error((*intern).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    nsp = (*attrp).ns;
    if php_zend_type_core::value_is_nonzero(use_ns as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(nsp.is_null()) {
        existattrp = xmlHasNsProp(nodep, (*attrp).name, (*nsp).href) as *mut xmlAttr;
    } else if php_zend_type_core::ptr_is_absent(nsp.is_null()) {
        existattrp = xmlHasNsProp(nodep, (*attrp).name, ::core::ptr::null::<xmlChar>())
            as *mut xmlAttr;
    } else {
        existattrp = xmlHasProp(nodep, (*attrp).name) as *mut xmlAttr;
    }
    if php_zend_type_core::ptr_is_present(existattrp.is_null())
        && (*existattrp).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        existattrp = ::core::ptr::null_mut::<xmlAttr>();
    }
    if php_zend_type_core::ptr_is_present(existattrp.is_null()) {
        oldobj = php_dom_object_get_data(existattrp as xmlNodePtr);
        if php_zend_type_core::ptr_is_present(oldobj.is_null())
            && (*((*oldobj).ptr as *mut php_libxml_node_ptr)).node == attrp as xmlNodePtr
        {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        }
        xmlUnlinkNode(existattrp as xmlNodePtr);
    }
    if php_zend_type_core::ptr_is_present((*attrp).parent.is_null()) {
        xmlUnlinkNode(attrp as xmlNodePtr);
    }
    if php_zend_type_core::ptr_is_absent((*attrp).doc.is_null()) && php_zend_type_core::ptr_is_present((*nodep).doc.is_null()) && php_zend_type_core::ptr_is_present((*intern).document.is_null())
    {
        dom_set_document_ref_pointers_attr(attrp as xmlAttrPtr, (*intern).document);
    }
    xmlAddChild(nodep as xmlNodePtr, attrp as xmlNodePtr);
    if !modern {
        dom_mark_ids_modified((*intern).document);
        php_dom_reconcile_attribute_namespace_after_insertion(attrp as xmlAttrPtr);
    } else {
        dom_check_register_attribute_id(attrp as xmlAttrPtr, (*intern).document);
    }
    if php_zend_type_core::ptr_is_present(existattrp.is_null()) {
        php_dom_create_object(existattrp as xmlNodePtr, return_value, intern);
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_setAttributeNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_set_attribute_node_common(
        execute_data,
        return_value,
        false_0 != 0,
        false_0 != 0,
    );
}
unsafe extern "C" fn dom_element_remove_attribute_node(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut node_ce: *mut zend_class_entry,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: *mut xmlAttr = ::core::ptr::null_mut::<xmlAttr>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut attrobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 3689906465960840878;
            } else {
                current_block_43 = 12147880666119273379;
            }
        } else {
            current_block_43 = 12147880666119273379;
        }
        match current_block_43 {
            3689906465960840878 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node,
                    node_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(node_ce.is_null()) {
                        _error = &raw mut (*(*node_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    attrobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*attrobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*attrobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    attrp = (*((*attrobj).ptr as *mut php_libxml_node_ptr)).node as xmlAttrPtr
        as *mut xmlAttr;
    if (*attrp).parent != nodep {
        php_dom_throw_error(NOT_FOUND_ERR, dom_get_strict_error((*intern).document));
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_libxml_invalidate_node_list_cache((*intern).document);
    xmlUnlinkNode(attrp as xmlNodePtr);
    php_dom_create_object(attrp as xmlNodePtr, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_removeAttributeNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_remove_attribute_node(execute_data, return_value, dom_attr_class_entry);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_removeAttributeNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_remove_attribute_node(
        execute_data,
        return_value,
        dom_modern_attr_class_entry,
    );
}
unsafe extern "C" fn dom_element_get_elements_by_tag_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut iter_ce: *mut zend_class_entry,
) {
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut namednode: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if (*name).len > INT_MAX as size_t {
        zend_argument_value_error(
            1 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, iter_ce);
    namednode = php_dom_obj_from_obj((*return_value).value.obj as *mut zend_object);
    php_dom_create_obj_map(
        intern,
        namednode,
        ::core::ptr::null_mut::<xmlHashTable>(),
        name,
        ::core::ptr::null_mut::<zend_string>(),
        &raw const php_dom_obj_map_by_tag_name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_getElementsByTagName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_get_elements_by_tag_name(
        execute_data,
        return_value,
        dom_nodelist_class_entry,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_getElementsByTagName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_get_elements_by_tag_name(
        execute_data,
        return_value,
        dom_html_collection_class_entry,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_getElementsByClassName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut namednode: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut class_names: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut class_names,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if (*class_names).len > INT_MAX as size_t {
        zend_argument_value_error(
            1 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, dom_html_collection_class_entry);
    namednode = php_dom_obj_from_obj((*return_value).value.obj as *mut zend_object);
    let mut token_set: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    token_set = (if 0 != 0 {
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
    _zend_hash_init(token_set, 0 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    dom_ordered_set_parser(
        token_set,
        &raw mut (*class_names).val as *mut ::core::ffi::c_char,
        (*(*intern).document).quirks_mode() as ::core::ffi::c_int
            == PHP_LIBXML_QUIRKS as ::core::ffi::c_int,
    );
    if zend_hash_num_elements(token_set) == 0 as uint32_t {
        php_dom_create_obj_map(
            intern,
            namednode,
            ::core::ptr::null_mut::<xmlHashTable>(),
            ::core::ptr::null_mut::<zend_string>(),
            ::core::ptr::null_mut::<zend_string>(),
            &raw const php_dom_obj_map_noop,
        );
        zend_hash_destroy(token_set);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(token_set as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    token_set as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    token_set as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(token_set as *mut ::core::ffi::c_void);
        }
    } else {
        php_dom_create_obj_map(
            intern,
            namednode,
            ::core::ptr::null_mut::<xmlHashTable>(),
            ::core::ptr::null_mut::<zend_string>(),
            ::core::ptr::null_mut::<zend_string>(),
            &raw const php_dom_obj_map_by_class_name,
        );
        let mut map: *mut dom_nnodemap_object = (*namednode).ptr
            as *mut dom_nnodemap_object;
        (*map).c2rust_unnamed.array = token_set;
        (*map).release_array = true_0 != 0;
    };
}
unsafe extern "C" fn dom_get_attribute_ns(
    mut intern: *mut dom_object,
    mut elemp: xmlNodePtr,
    mut uri: *const ::core::ffi::c_char,
    mut uri_len: size_t,
    mut name: *const ::core::ffi::c_char,
    mut should_free_result: *mut bool,
) -> *const xmlChar {
    let mut follow_spec: bool = php_dom_follow_spec_intern(intern);
    if php_zend_type_core::value_is_nonzero(follow_spec as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(uri_len) {
        uri = ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut strattr: *mut xmlChar = xmlGetNsProp(
        elemp as *const xmlNode,
        name as *mut xmlChar,
        uri as *mut xmlChar,
    );
    if php_zend_type_core::ptr_is_present(strattr.is_null()) {
        *should_free_result = true_0 != 0;
        return strattr;
    } else if !follow_spec
        && xmlStrEqual(uri as *mut xmlChar, DOM_XMLNS_NS_URI.as_ptr() as *mut xmlChar)
            != 0
    {
        let mut nsptr: xmlNsPtr = dom_get_nsdecl(
            elemp as *mut xmlNode,
            name as *mut xmlChar,
        );
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            return (*nsptr).href
        } else {
            return ::core::ptr::null::<xmlChar>()
        }
    } else {
        return ::core::ptr::null::<xmlChar>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_getAttributeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut elemp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut uri_len: size_t = 0 as size_t;
    let mut name_len: size_t = 0 as size_t;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s!s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut uri_len,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    elemp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    let mut should_free_result: bool = false_0 != 0;
    let mut result: *const xmlChar = dom_get_attribute_ns(
        intern,
        elemp,
        uri,
        uri_len,
        name,
        &raw mut should_free_result,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        if php_dom_follow_spec_intern(intern) {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        }
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = result as *const ::core::ffi::c_char;
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        if should_free_result {
            xmlFree
                .expect(
                    "non-null function pointer",
                )(result as *mut xmlChar as *mut ::core::ffi::c_void);
        }
    };
}
unsafe extern "C" fn dom_set_attribute_ns_legacy(
    mut intern: *mut dom_object,
    mut elemp: xmlNodePtr,
    mut uri: *mut ::core::ffi::c_char,
    mut uri_len: size_t,
    mut name: *mut ::core::ffi::c_char,
    mut name_len: size_t,
    mut value: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(2 as uint32_t);
        return;
    }
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut attr: *mut xmlAttr = ::core::ptr::null_mut::<xmlAttr>();
    let mut localname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut is_xmlns: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut name_valid: ::core::ffi::c_int = 0;
    let mut stricterror: bool = dom_get_strict_error((*intern).document);
    let mut errorcode: ::core::ffi::c_int = dom_check_qname(
        name,
        &raw mut localname,
        &raw mut prefix,
        uri_len as ::core::ffi::c_int,
        name_len as ::core::ffi::c_int,
    );
    if errorcode == 0 as ::core::ffi::c_int {
        dom_mark_ids_modified((*intern).document);
        if php_zend_type_core::value_is_positive(uri_len) {
            nodep = xmlHasNsProp(
                elemp as *const xmlNode,
                localname as *mut xmlChar,
                uri as *mut xmlChar,
            ) as xmlNodePtr;
            if php_zend_type_core::ptr_is_present(nodep.is_null())
                && (*nodep).type_0 as ::core::ffi::c_uint
                    != XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                node_list_unlink((*nodep).children as xmlNodePtr);
            }
            if (xmlStrEqual(
                prefix as *mut xmlChar,
                b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ) != 0
                || php_zend_type_core::ptr_is_absent(prefix.is_null())
                    && xmlStrEqual(
                        localname as *mut xmlChar,
                        b"xmlns\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0)
                && xmlStrEqual(
                    uri as *mut xmlChar,
                    DOM_XMLNS_NS_URI.as_ptr() as *mut xmlChar,
                ) != 0
            {
                is_xmlns = 1 as ::core::ffi::c_int;
                if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
                    nsptr = dom_get_nsdecl(
                        elemp as *mut xmlNode,
                        ::core::ptr::null_mut::<xmlChar>(),
                    );
                } else {
                    nsptr = dom_get_nsdecl(
                        elemp as *mut xmlNode,
                        localname as *mut xmlChar,
                    );
                }
            } else {
                nsptr = xmlSearchNsByHref(
                    (*elemp).doc as xmlDocPtr,
                    elemp,
                    uri as *mut xmlChar,
                );
                if php_zend_type_core::ptr_is_present(nsptr.is_null()) && php_zend_type_core::ptr_is_absent((*nsptr).prefix.is_null()) {
                    let mut tmpnsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
                    tmpnsptr = (*nsptr).next as xmlNsPtr;
                    while php_zend_type_core::ptr_is_present(tmpnsptr.is_null()) {
                        if php_zend_type_core::ptr_is_present((*tmpnsptr).prefix.is_null()) && php_zend_type_core::ptr_is_present((*tmpnsptr).href.is_null())
                            && xmlStrEqual((*tmpnsptr).href, uri as *mut xmlChar) != 0
                        {
                            nsptr = tmpnsptr;
                            break;
                        } else {
                            tmpnsptr = (*tmpnsptr).next as xmlNsPtr;
                        }
                    }
                    if php_zend_type_core::ptr_is_absent(tmpnsptr.is_null()) {
                        nsptr = dom_get_ns_resolve_prefix_conflict(
                            elemp,
                            (*nsptr).href as *const ::core::ffi::c_char,
                        );
                    }
                }
            }
            if php_zend_type_core::ptr_is_absent(nsptr.is_null()) {
                if is_xmlns == 1 as ::core::ffi::c_int {
                    xmlNewNs(
                        elemp,
                        value as *mut xmlChar,
                        if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
                            ::core::ptr::null_mut::<xmlChar>()
                        } else {
                            localname as *mut xmlChar
                        },
                    );
                } else {
                    nsptr = dom_get_ns(elemp, uri, &raw mut errorcode, prefix);
                }
                xmlReconciliateNs((*elemp).doc as xmlDocPtr, elemp);
            } else if is_xmlns == 1 as ::core::ffi::c_int {
                if php_zend_type_core::ptr_is_present((*nsptr).href.is_null()) {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )((*nsptr).href as *mut xmlChar as *mut ::core::ffi::c_void);
                }
                (*nsptr).href = xmlStrdup(value as *mut xmlChar);
            }
            if errorcode == 0 as ::core::ffi::c_int
                && is_xmlns == 0 as ::core::ffi::c_int
            {
                xmlSetNsProp(
                    elemp,
                    nsptr,
                    localname as *mut xmlChar,
                    value as *mut xmlChar,
                );
            }
        } else {
            name_valid = xmlValidateName(
                localname as *mut xmlChar,
                0 as ::core::ffi::c_int,
            );
            if name_valid != 0 as ::core::ffi::c_int {
                errorcode = INVALID_CHARACTER_ERR as ::core::ffi::c_int;
                stricterror = 1 as ::core::ffi::c_int != 0;
            } else {
                attr = xmlHasProp(elemp as *const xmlNode, localname as *mut xmlChar)
                    as *mut xmlAttr;
                if php_zend_type_core::ptr_is_present(attr.is_null())
                    && (*attr).type_0 as ::core::ffi::c_uint
                        != XML_ATTRIBUTE_DECL as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                {
                    node_list_unlink((*attr).children as xmlNodePtr);
                }
                xmlSetProp(elemp, localname as *mut xmlChar, value as *mut xmlChar);
            }
        }
    }
    xmlFree.expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
    }
    if errorcode != 0 as ::core::ffi::c_int {
        php_dom_throw_error(errorcode as dom_exception_code, stricterror);
    }
}
unsafe extern "C" fn dom_set_attribute_ns_modern(
    mut intern: *mut dom_object,
    mut elemp: xmlNodePtr,
    mut uri: *mut zend_string,
    mut name: *const zend_string,
    mut value: *const ::core::ffi::c_char,
) {
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut errorcode: ::core::ffi::c_int = dom_validate_and_extract(
        uri,
        name,
        &raw mut localname,
        &raw mut prefix,
    );
    if errorcode == 0 as ::core::ffi::c_int {
        let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(intern);
        let mut ns: xmlNsPtr = php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
            ns_mapper,
            prefix,
            xmlStrlen(prefix) as size_t,
            uri,
        );
        let mut attr: xmlAttrPtr = dom_set_attribute_value(
            elemp,
            ns,
            localname,
            value as *mut xmlChar,
        );
        if php_zend_type_core::ptr_is_absent(attr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        } else {
            dom_check_register_attribute_id(attr, (*intern).document);
        }
    } else {
        php_dom_throw_error(errorcode as dom_exception_code, true_0 != 0);
    }
    xmlFree.expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_setAttributeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut elemp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut value_len: size_t = 0 as size_t;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut uri: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S!Ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut name,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    elemp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if php_dom_follow_spec_intern(intern) {
        dom_set_attribute_ns_modern(intern, elemp, uri, name, value);
    } else {
        dom_set_attribute_ns_legacy(
            intern,
            elemp,
            if php_zend_type_core::ptr_is_present(uri.is_null()) {
                &raw mut (*uri).val as *mut ::core::ffi::c_char
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_char>()
            },
            if php_zend_type_core::ptr_is_present(uri.is_null()) { (*uri).len } else { 0 as size_t },
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            value,
        );
    };
}
unsafe extern "C" fn dom_remove_eliminated_ns_single_element(
    mut node: xmlNodePtr,
    mut eliminatedNs: xmlNsPtr,
) {
    if (*node).ns == eliminatedNs {
        (*node).ns = ::core::ptr::null_mut::<xmlNs>();
    }
    let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if (*attr).ns == eliminatedNs {
            (*attr).ns = ::core::ptr::null_mut::<xmlNs>();
        }
        attr = (*attr).next as xmlAttrPtr;
    }
}
unsafe extern "C" fn dom_remove_eliminated_ns(
    mut node: xmlNodePtr,
    mut eliminatedNs: xmlNsPtr,
) {
    dom_remove_eliminated_ns_single_element(node, eliminatedNs);
    let mut base: xmlNodePtr = node;
    node = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            dom_remove_eliminated_ns_single_element(node, eliminatedNs);
        }
        node = php_dom_next_in_tree_order(
            node as *const xmlNode,
            base as *const xmlNode,
        );
    }
}
unsafe extern "C" fn dom_eliminate_ns(mut nodep: xmlNodePtr, mut nsptr: xmlNsPtr) {
    if php_zend_type_core::ptr_is_present((*nsptr).href.is_null()) {
        xmlFree
            .expect(
                "non-null function pointer",
            )((*nsptr).href as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        (*nsptr).href = ::core::ptr::null::<xmlChar>();
    }
    if php_zend_type_core::ptr_is_present((*nsptr).prefix.is_null()) {
        xmlFree
            .expect(
                "non-null function pointer",
            )((*nsptr).prefix as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        (*nsptr).prefix = ::core::ptr::null::<xmlChar>();
    }
    let mut current_ns: xmlNsPtr = (*nodep).nsDef as xmlNsPtr;
    if current_ns == nsptr {
        (*nodep).nsDef = (*nsptr).next as *mut xmlNs;
    } else {
        loop {
            if (*current_ns).next == nsptr {
                (*current_ns).next = (*nsptr).next;
                break;
            } else {
                current_ns = (*current_ns).next as xmlNsPtr;
                if php_zend_type_core::ptr_is_absent(current_ns.is_null()) {
                    break;
                }
            }
        }
    }
    (*nsptr).next = ::core::ptr::null_mut::<_xmlNs>();
    php_libxml_set_old_ns((*nodep).doc as xmlDocPtr, nsptr);
    dom_remove_eliminated_ns(nodep, nsptr);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_removeAttributeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: *mut xmlAttr = ::core::ptr::null_mut::<xmlAttr>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name_len: size_t = 0;
    let mut uri_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s!s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut uri_len,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    let mut follow_spec: bool = php_dom_follow_spec_intern(intern);
    if php_zend_type_core::value_is_nonzero(follow_spec as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(uri_len) {
        uri = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    attrp = xmlHasNsProp(nodep, name as *mut xmlChar, uri as *mut xmlChar)
        as *mut xmlAttr;
    if !follow_spec {
        nsptr = dom_get_nsdecl(nodep, name as *mut xmlChar);
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            if xmlStrEqual(uri as *mut xmlChar, (*nsptr).href) != 0 {
                dom_eliminate_ns(nodep as xmlNodePtr, nsptr);
                php_libxml_invalidate_node_list_cache((*intern).document);
            } else {
                return
            }
        }
    }
    if php_zend_type_core::ptr_is_present(attrp.is_null())
        && (*attrp).type_0 as ::core::ffi::c_uint
            != XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_dom_object_get_data(attrp as xmlNodePtr).is_null() {
            node_list_unlink((*attrp).children as xmlNodePtr);
            xmlUnlinkNode(attrp as xmlNodePtr);
            xmlFreeProp(attrp as xmlAttrPtr);
        } else {
            xmlUnlinkNode(attrp as xmlNodePtr);
        }
        php_libxml_invalidate_node_list_cache((*intern).document);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_getAttributeNodeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut elemp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut uri_len: size_t = 0;
    let mut name_len: size_t = 0;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s!s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut uri_len,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    elemp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    let mut follow_spec: bool = php_dom_follow_spec_intern(intern);
    if php_zend_type_core::value_is_nonzero(follow_spec as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(uri_len) {
        uri = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    attrp = xmlHasNsProp(
        elemp as *const xmlNode,
        name as *mut xmlChar,
        uri as *mut xmlChar,
    );
    if php_zend_type_core::ptr_is_absent(attrp.is_null()) {
        if !follow_spec
            && xmlStrEqual(
                uri as *mut xmlChar,
                DOM_XMLNS_NS_URI.as_ptr() as *mut xmlChar,
            ) != 0
        {
            let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            nsptr = dom_get_nsdecl(elemp as *mut xmlNode, name as *mut xmlChar);
            if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
                zend_gc_addref(&raw mut (*intern).std.gc);
                php_dom_create_fake_namespace_decl(elemp, nsptr, return_value, intern);
            } else {
                (*return_value).u1.type_info = IS_NULL as uint32_t;
                return;
            }
        } else {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        }
    } else {
        php_dom_create_object(attrp as xmlNodePtr, return_value, intern);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_setAttributeNodeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_set_attribute_node_common(
        execute_data,
        return_value,
        true_0 != 0,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_setAttributeNodeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_set_attribute_node_common(
        execute_data,
        return_value,
        true_0 != 0,
        true_0 != 0,
    );
}
unsafe extern "C" fn dom_element_get_elements_by_tag_name_ns(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut iter_ce: *mut zend_class_entry,
) {
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut namednode: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut uri: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P!P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        uri = zend_empty_string as *mut zend_string;
    }
    if (*uri).len > INT_MAX as size_t {
        zend_argument_value_error(
            1 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*name).len > INT_MAX as size_t {
        zend_argument_value_error(
            2 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, iter_ce);
    namednode = php_dom_obj_from_obj((*return_value).value.obj as *mut zend_object);
    php_dom_create_obj_map(
        intern,
        namednode,
        ::core::ptr::null_mut::<xmlHashTable>(),
        name,
        uri,
        &raw const php_dom_obj_map_by_tag_name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_getElementsByTagNameNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_get_elements_by_tag_name_ns(
        execute_data,
        return_value,
        dom_nodelist_class_entry,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_getElementsByTagNameNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_get_elements_by_tag_name_ns(
        execute_data,
        return_value,
        dom_html_collection_class_entry,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_hasAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut attr: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    attr = dom_get_attribute_or_nsdecl(
        intern,
        nodep as xmlNodePtr,
        name as *mut xmlChar,
        name_len,
    );
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_hasAttributeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut elemp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut uri_len: size_t = 0;
    let mut name_len: size_t = 0;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s!s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut uri_len,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    elemp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    let mut should_free_result: bool = false_0 != 0;
    let mut result: *const xmlChar = dom_get_attribute_ns(
        intern,
        elemp,
        uri,
        uri_len,
        name,
        &raw mut should_free_result,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        if should_free_result {
            xmlFree
                .expect(
                    "non-null function pointer",
                )(result as *mut xmlChar as *mut ::core::ffi::c_void);
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
unsafe extern "C" fn php_set_attribute_id(
    mut attrp: xmlAttrPtr,
    mut is_id: bool,
    mut document: *mut php_libxml_ref_obj,
) {
    if php_zend_type_core::value_is_nonzero(is_id as ::core::ffi::c_int)
        && (*attrp).atype as ::core::ffi::c_uint
            != XML_ATTRIBUTE_ID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*attrp).atype = XML_ATTRIBUTE_ID;
    } else if !is_id
        && (*attrp).atype as ::core::ffi::c_uint
            == XML_ATTRIBUTE_ID as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        xmlRemoveID((*attrp).doc as xmlDocPtr, attrp);
        (*attrp).atype = 0 as xmlAttributeType;
    }
    dom_mark_ids_modified(document);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_setIdAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut is_id: bool = false;
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut is_id,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    attrp = xmlHasNsProp(nodep, name as *mut xmlChar, ::core::ptr::null::<xmlChar>());
    if php_zend_type_core::ptr_is_absent(attrp.is_null())
        || (*attrp).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(NOT_FOUND_ERR, dom_get_strict_error((*intern).document));
    } else {
        php_set_attribute_id(attrp, is_id, (*intern).document);
    };
}
unsafe extern "C" fn dom_element_set_id_attribute_ns(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut elemp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut uri_len: size_t = 0;
    let mut name_len: size_t = 0;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut is_id: bool = false;
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        (if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
            b"s!sb\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"ssb\0" as *const u8 as *const ::core::ffi::c_char
        }),
        &raw mut uri,
        &raw mut uri_len,
        &raw mut name,
        &raw mut name_len,
        &raw mut is_id,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    elemp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(uri_len) {
        uri = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    attrp = xmlHasNsProp(
        elemp as *const xmlNode,
        name as *mut xmlChar,
        uri as *mut xmlChar,
    );
    if php_zend_type_core::ptr_is_absent(attrp.is_null())
        || (*attrp).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(NOT_FOUND_ERR, dom_get_strict_error((*intern).document));
    } else {
        php_set_attribute_id(attrp, is_id, (*intern).document);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_setIdAttributeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_set_id_attribute_ns(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_setIdAttributeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_set_id_attribute_ns(execute_data, return_value, true_0 != 0);
}
unsafe extern "C" fn dom_element_set_id_attribute_node(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut attr_ce: *mut zend_class_entry,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut attrobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut is_id: bool = false;
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ob\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut node,
        attr_ce,
        &raw mut is_id,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    attrobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*attrobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*attrobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    attrp = (*((*attrobj).ptr as *mut php_libxml_node_ptr)).node as xmlAttrPtr;
    if (*attrp).parent != nodep {
        php_dom_throw_error(NOT_FOUND_ERR, dom_get_strict_error((*intern).document));
    } else {
        php_set_attribute_id(attrp, is_id, (*intern).document);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_setIdAttributeNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_set_id_attribute_node(execute_data, return_value, dom_attr_class_entry);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_setIdAttributeNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_element_set_id_attribute_node(
        execute_data,
        return_value,
        dom_modern_attr_class_entry,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_remove(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    dom_child_node_remove(intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_after(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as uint32_t;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    dom_parent_node_after(intern, args, argc);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_before(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as uint32_t;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    dom_parent_node_before(intern, args, argc);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_append(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as uint32_t;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    dom_parent_node_append(intern, args, argc);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_prepend(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as uint32_t;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    dom_parent_node_prepend(intern, args, argc);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_replaceWith(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as uint32_t;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    dom_child_replace_with(intern, args, argc);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_replaceChildren(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as uint32_t;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    dom_parent_node_replace_children(intern, args, argc);
}
pub const INSERT_ADJACENT_RES_ADOPT_FAILED: *mut ::core::ffi::c_void = -(1
    as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
pub const INSERT_ADJACENT_RES_SYNTAX_FAILED: *mut ::core::ffi::c_void = INSERT_ADJACENT_RES_ADOPT_FAILED;
pub const INSERT_ADJACENT_RES_PRE_INSERT_FAILED: *mut ::core::ffi::c_void = -(2
    as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
unsafe extern "C" fn dom_insert_adjacent_adopt(
    mut otherp: xmlNodePtr,
    mut this_intern: *mut dom_object,
    mut thisp: xmlNodePtr,
    mut parent: xmlNodePtr,
    mut insertion_point: xmlNodePtr,
) -> bool {
    if (*otherp).doc == (*thisp).doc {
        php_libxml_invalidate_node_list_cache_from_doc((*otherp).doc as xmlDocPtr);
        return true_0 != 0;
    }
    if !php_dom_pre_insert_is_valid_before_adopt(
        (*this_intern).document,
        otherp,
        parent,
        insertion_point,
    ) {
        return false_0 != 0;
    }
    return php_dom_adopt_node(otherp, this_intern, (*thisp).doc as xmlDocPtr);
}
unsafe extern "C" fn dom_insert_adjacent(
    mut where_0: *const zend_string,
    mut thisp: xmlNodePtr,
    mut this_intern: *mut dom_object,
    mut otherp: xmlNodePtr,
) -> xmlNodePtr {
    if (*where_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw const (*where_0).val as *const ::core::ffi::c_char,
            (*where_0).len,
            b"beforebegin\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        if php_zend_type_core::ptr_is_absent((*thisp).parent.is_null()) {
            return ::core::ptr::null_mut::<xmlNode>();
        }
        if !dom_insert_adjacent_adopt(
            otherp,
            this_intern,
            thisp,
            (*thisp).parent as xmlNodePtr,
            thisp,
        ) {
            return INSERT_ADJACENT_RES_ADOPT_FAILED as xmlNodePtr;
        }
        if !php_dom_pre_insert(
            (*this_intern).document,
            otherp,
            (*thisp).parent as xmlNodePtr,
            thisp,
        ) {
            return INSERT_ADJACENT_RES_PRE_INSERT_FAILED as xmlNodePtr;
        }
    } else if (*where_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw const (*where_0).val as *const ::core::ffi::c_char,
            (*where_0).len,
            b"afterbegin\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        if !dom_insert_adjacent_adopt(
            otherp,
            this_intern,
            thisp,
            thisp,
            (*thisp).children as xmlNodePtr,
        ) {
            return INSERT_ADJACENT_RES_ADOPT_FAILED as xmlNodePtr;
        }
        if !php_dom_pre_insert(
            (*this_intern).document,
            otherp,
            thisp,
            (*thisp).children as xmlNodePtr,
        ) {
            return INSERT_ADJACENT_RES_PRE_INSERT_FAILED as xmlNodePtr;
        }
    } else if (*where_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw const (*where_0).val as *const ::core::ffi::c_char,
            (*where_0).len,
            b"beforeend\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        if !dom_insert_adjacent_adopt(
            otherp,
            this_intern,
            thisp,
            thisp,
            ::core::ptr::null_mut::<xmlNode>(),
        ) {
            return INSERT_ADJACENT_RES_ADOPT_FAILED as xmlNodePtr;
        }
        if !php_dom_pre_insert(
            (*this_intern).document,
            otherp,
            thisp,
            ::core::ptr::null_mut::<xmlNode>(),
        ) {
            return INSERT_ADJACENT_RES_PRE_INSERT_FAILED as xmlNodePtr;
        }
    } else if (*where_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw const (*where_0).val as *const ::core::ffi::c_char,
            (*where_0).len,
            b"afterend\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        if php_zend_type_core::ptr_is_absent((*thisp).parent.is_null()) {
            return ::core::ptr::null_mut::<xmlNode>();
        }
        if !dom_insert_adjacent_adopt(
            otherp,
            this_intern,
            thisp,
            (*thisp).parent as xmlNodePtr,
            (*thisp).next as xmlNodePtr,
        ) {
            return INSERT_ADJACENT_RES_ADOPT_FAILED as xmlNodePtr;
        }
        if !php_dom_pre_insert(
            (*this_intern).document,
            otherp,
            (*thisp).parent as xmlNodePtr,
            (*thisp).next as xmlNodePtr,
        ) {
            return INSERT_ADJACENT_RES_PRE_INSERT_FAILED as xmlNodePtr;
        }
    } else {
        php_dom_throw_error(SYNTAX_ERR, dom_get_strict_error((*this_intern).document));
        return INSERT_ADJACENT_RES_SYNTAX_FAILED as xmlNodePtr;
    }
    return otherp;
}
unsafe extern "C" fn dom_element_insert_adjacent_element(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut where_0: *const zend_string,
    mut element_zval: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut otherp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut this_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut other_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    this_intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*this_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*this_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*this_intern).ptr as *mut php_libxml_node_ptr)).node;
    other_intern = php_dom_obj_from_obj((*element_zval).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*other_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*other_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    otherp = (*((*other_intern).ptr as *mut php_libxml_node_ptr)).node;
    let mut result: xmlNodePtr = dom_insert_adjacent(
        where_0,
        thisp,
        this_intern,
        otherp,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    } else if result != INSERT_ADJACENT_RES_ADOPT_FAILED as xmlNodePtr
        && result != INSERT_ADJACENT_RES_PRE_INSERT_FAILED as xmlNodePtr
    {
        php_dom_create_object(otherp, return_value, other_intern);
    } else {
        return
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_insertAdjacentElement(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut where_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut element_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut where_0,
        &raw mut element_zval,
        dom_element_class_entry,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    dom_element_insert_adjacent_element(
        execute_data,
        return_value,
        where_0,
        element_zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_insertAdjacentElement(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut element_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut where_zv: *mut zval = ::core::ptr::null_mut::<zval>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 993425571616822999;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            993425571616822999 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut where_zv,
                    dom_adjacent_position_class_entry,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_adjacent_position_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_adjacent_position_class_entry).name)
                            .val as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 993425571616822999;
                        } else {
                            current_block_74 = 10095721787123848864;
                        }
                    } else {
                        current_block_74 = 10095721787123848864;
                    }
                    match current_block_74 {
                        993425571616822999 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_object(
                                _arg,
                                &raw mut element_zval,
                                dom_modern_element_class_entry,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                if php_zend_type_core::ptr_is_present(dom_modern_element_class_entry.is_null()) {
                                    _error = &raw mut (*(*dom_modern_element_class_entry).name)
                                        .val as *mut ::core::ffi::c_char;
                                    _error_code = if 0 as ::core::ffi::c_int != 0 {
                                        ZPP_ERROR_WRONG_CLASS_OR_NULL
                                    } else {
                                        ZPP_ERROR_WRONG_CLASS
                                    };
                                } else {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut where_0: *const zend_string = (*zend_enum_fetch_case_name(
        (*where_zv).value.obj as *mut zend_object,
    ))
        .value
        .str_0;
    dom_element_insert_adjacent_element(
        execute_data,
        return_value,
        where_0,
        element_zval,
    );
}
unsafe extern "C" fn dom_element_insert_adjacent_text(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut where_0: *const zend_string,
    mut data: *const zend_string,
) {
    let mut this_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    id = &raw mut (*execute_data).This;
    this_intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*this_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*this_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*this_intern).ptr as *mut php_libxml_node_ptr)).node;
    if (((*data).len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut otherp: xmlNodePtr = xmlNewDocTextLen(
        (*thisp).doc as xmlDocPtr,
        &raw const (*data).val as *const ::core::ffi::c_char as *const xmlChar,
        (*data).len as ::core::ffi::c_int,
    );
    let mut result: xmlNodePtr = dom_insert_adjacent(
        where_0,
        thisp,
        this_intern,
        otherp,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) || result == INSERT_ADJACENT_RES_ADOPT_FAILED as xmlNodePtr {
        xmlFreeNode(otherp);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_insertAdjacentText(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut where_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut data: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut where_0,
        &raw mut data,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    dom_element_insert_adjacent_text(execute_data, return_value, where_0, data);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_insertAdjacentText(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut where_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 5793491756164225964;
            } else {
                current_block_72 = 13797916685926291137;
            }
        } else {
            current_block_72 = 13797916685926291137;
        }
        match current_block_72 {
            5793491756164225964 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut where_zv,
                    dom_adjacent_position_class_entry,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_adjacent_position_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_adjacent_position_class_entry).name)
                            .val as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 5793491756164225964;
                        } else {
                            current_block_72 = 12556861819962772176;
                        }
                    } else {
                        current_block_72 = 12556861819962772176;
                    }
                    match current_block_72 {
                        5793491756164225964 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut data,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    let mut where_0: *const zend_string = (*zend_enum_fetch_case_name(
        (*where_zv).value.obj as *mut zend_object,
    ))
        .value
        .str_0;
    dom_element_insert_adjacent_text(execute_data, return_value, where_0, data);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_insertAdjacentHTML(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fragment: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut current_block: u64;
    let mut where_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut this_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut created_context: bool = false_0 != 0;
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 726525485109251713;
            } else {
                current_block_72 = 15089075282327824602;
            }
        } else {
            current_block_72 = 15089075282327824602;
        }
        match current_block_72 {
            726525485109251713 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut where_zv,
                    dom_adjacent_position_class_entry,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_adjacent_position_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_adjacent_position_class_entry).name)
                            .val as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 726525485109251713;
                        } else {
                            current_block_72 = 2290177392965769716;
                        }
                    } else {
                        current_block_72 = 2290177392965769716;
                    }
                    match current_block_72 {
                        726525485109251713 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut string,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    id = &raw mut (*execute_data).This;
    this_intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*this_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*this_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*this_intern).ptr as *mut php_libxml_node_ptr)).node;
    let mut where_0: *const zend_string = (*zend_enum_fetch_case_name(
        (*where_zv).value.obj as *mut zend_object,
    ))
        .value
        .str_0;
    let mut context: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    match (*where_0)
        .len
        .wrapping_add(
            *(&raw const (*where_0).val as *const ::core::ffi::c_char)
                .offset(2 as ::core::ffi::c_int as isize) as size_t,
        )
    {
        113 | 124 => {
            context = (*thisp).parent as xmlNodePtr;
            if php_zend_type_core::ptr_is_absent(context.is_null())
                || (*context).type_0 as ::core::ffi::c_uint
                    == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*context).type_0 as ::core::ffi::c_uint
                    == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
            {
                php_dom_throw_error(NO_MODIFICATION_ALLOWED_ERR, true_0 != 0);
                return;
            }
        }
        126 | 111 => {
            context = thisp;
        }
        _ => {
            unreachable!();
        }
    }
    if (*context).type_0 as ::core::ffi::c_uint
        != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || php_dom_ns_is_html_and_document_is_html(context as *const xmlNode)
            as ::core::ffi::c_int != 0
            && xmlStrEqual(
                (*context).name,
                b"html\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ) != 0
    {
        let mut html_ns: xmlNsPtr = php_dom_libxml_ns_mapper_ensure_html_ns(
            php_dom_get_ns_mapper(this_intern),
        );
        context = xmlNewDocNode(
            (*thisp).doc as xmlDocPtr,
            html_ns,
            b"body\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
        created_context = true_0 != 0;
        if php_zend_type_core::ptr_is_absent(context.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
            current_block = 13777284543029665567;
        } else {
            current_block = 12543410360505780601;
        }
    } else {
        current_block = 12543410360505780601;
    }
    match current_block {
        12543410360505780601 => {
            fragment = dom_parse_fragment(this_intern, context, string);
            if php_zend_type_core::ptr_is_present(fragment.is_null()) {
                php_libxml_invalidate_node_list_cache((*this_intern).document);
                match (*where_0)
                    .len
                    .wrapping_add(
                        *(&raw const (*where_0).val as *const ::core::ffi::c_char)
                            .offset(2 as ::core::ffi::c_int as isize) as size_t,
                    )
                {
                    113 => {
                        php_dom_pre_insert(
                            (*this_intern).document,
                            fragment,
                            (*thisp).parent as xmlNodePtr,
                            thisp,
                        );
                    }
                    124 => {
                        php_dom_pre_insert(
                            (*this_intern).document,
                            fragment,
                            (*thisp).parent as xmlNodePtr,
                            (*thisp).next as xmlNodePtr,
                        );
                    }
                    126 => {
                        php_dom_pre_insert(
                            (*this_intern).document,
                            fragment,
                            thisp,
                            (*thisp).children as xmlNodePtr,
                        );
                    }
                    111 => {
                        php_dom_node_append((*this_intern).document, fragment, thisp);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
        }
        _ => {}
    }
    if created_context {
        xmlFreeNode(context);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMElement_toggleAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut qname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut qname_tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut qname_length: size_t = 0;
    let mut force: bool = false;
    let mut force_is_null: bool = true_0 != 0;
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut retval: bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|b!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut qname,
        &raw mut qname_length,
        &raw mut force,
        &raw mut force_is_null,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if xmlValidateName(qname as *mut xmlChar, 0 as ::core::ffi::c_int)
        != 0 as ::core::ffi::c_int
    {
        php_dom_throw_error(INVALID_CHARACTER_ERR, true_0 != 0);
        return;
    }
    let mut follow_spec: bool = php_dom_follow_spec_intern(intern);
    if php_zend_type_core::ptr_is_present((*thisp).doc.is_null())
        && (*(*thisp).doc).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (!follow_spec && php_zend_type_core::ptr_is_absent((*thisp).ns.is_null())
            || php_zend_type_core::ptr_is_present((*thisp).ns.is_null())
                && xmlStrEqual(
                    (*(*thisp).ns).href,
                    DOM_XHTML_NS_URI.as_ptr() as *mut xmlChar,
                ) != 0)
    {
        qname_tmp = zend_str_tolower_dup_ex(qname, qname_length);
        if php_zend_type_core::ptr_is_present(qname_tmp.is_null()) {
            qname = qname_tmp;
        }
    }
    let mut attribute: xmlNodePtr = dom_get_attribute_or_nsdecl(
        intern,
        thisp,
        qname as *mut xmlChar,
        qname_length,
    );
    if php_zend_type_core::ptr_is_absent(attribute.is_null()) {
        if force_is_null as ::core::ffi::c_int != 0 || php_zend_type_core::value_is_nonzero(force as ::core::ffi::c_int) {
            if follow_spec {
                xmlSetNsProp(
                    thisp,
                    ::core::ptr::null_mut::<xmlNs>(),
                    qname as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
            } else {
                let mut len: ::core::ffi::c_int = 0;
                let mut split: *const xmlChar = xmlSplitQName3(
                    qname as *const xmlChar,
                    &raw mut len,
                );
                if php_zend_type_core::ptr_is_absent(split.is_null())
                    || strncmp(
                        qname,
                        b"xmlns:\0" as *const u8 as *const ::core::ffi::c_char,
                        (len + 1 as ::core::ffi::c_int) as size_t,
                    ) != 0 as ::core::ffi::c_int
                {
                    dom_create_attribute(
                        thisp,
                        qname,
                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    xmlNewNs(
                        thisp,
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                            as *const xmlChar,
                        qname
                            .offset(len as isize)
                            .offset(1 as ::core::ffi::c_int as isize) as *const xmlChar,
                    );
                }
            }
            retval = true_0 != 0;
        } else {
            retval = false_0 != 0;
        }
    } else if force_is_null as ::core::ffi::c_int != 0 || !force {
        retval = !dom_remove_attribute(thisp, attribute, (*intern).document);
    } else {
        retval = true_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(qname_tmp.is_null()) {
        _efree(qname_tmp as *mut ::core::ffi::c_void);
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(retval as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe extern "C" fn php_dom_dispatch_query_selector(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut all: bool,
) {
    let mut selectors_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
                    &raw mut selectors_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if all {
        dom_parent_node_query_selector_all(thisp, intern, return_value, selectors_str);
    } else {
        dom_parent_node_query_selector(thisp, intern, return_value, selectors_str);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_querySelector(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_dom_dispatch_query_selector(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_querySelectorAll(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_dom_dispatch_query_selector(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_matches(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut selectors_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
                    &raw mut selectors_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    dom_element_matches(thisp, intern, return_value, selectors_str);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_closest(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut selectors_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
                    &raw mut selectors_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    dom_element_closest(thisp, intern, return_value, selectors_str);
}
#[no_mangle]
pub unsafe extern "C" fn dom_modern_element_substituted_node_value_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut content: *mut xmlChar = xmlNodeGetContent(nodep as *const xmlNode);
    if php_zend_type_core::ptr_is_absent(content.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    } else {
        let mut _s: *const ::core::ffi::c_char = content as *const ::core::ffi::c_char;
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        xmlFree.expect("non-null function pointer")(content as *mut ::core::ffi::c_void);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_modern_element_substituted_node_value_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    php_libxml_invalidate_node_list_cache((*obj).document);
    dom_remove_all_children(nodep as xmlNodePtr);
    xmlNodeSetContentLen(
        nodep as xmlNodePtr,
        &raw mut (*(*newval).value.str_0).val as *mut ::core::ffi::c_char
            as *mut xmlChar,
        (*(*newval).value.str_0).len as ::core::ffi::c_int,
    );
    return SUCCESS;
}
unsafe extern "C" fn dom_element_get_in_scope_namespace_info(
    mut ns_mapper: *mut php_dom_libxml_ns_mapper,
    mut result: *mut HashTable,
    mut nodep: xmlNodePtr,
    mut intern: *mut dom_object,
) {
    let mut prefix_to_ns_table: HashTable = _zend_array {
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
            arHash: ::core::ptr::null_mut::<uint32_t>(),
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    };
    _zend_hash_init(
        &raw mut prefix_to_ns_table,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_real_init_mixed(&raw mut prefix_to_ns_table);
    let mut cur: *const xmlNode = nodep as *const xmlNode;
    while php_zend_type_core::ptr_is_present(cur.is_null()) {
        if (*cur).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut last: *const xmlAttr = ::core::ptr::null::<xmlAttr>();
            let mut attr: *const xmlAttr = (*cur).properties;
            while php_zend_type_core::ptr_is_present(attr.is_null()) {
                last = attr;
                attr = (*attr).next;
            }
            let mut attr_0: *const xmlAttr = last;
            while php_zend_type_core::ptr_is_present(attr_0.is_null()) {
                if php_zend_type_core::ptr_is_present((*attr_0).ns.is_null())
                    && php_dom_ns_is_fast_ex(
                        (*attr_0).ns as xmlNsPtr,
                        php_dom_ns_is_xmlns_magic_token,
                    ) as ::core::ffi::c_int != 0 && php_zend_type_core::ptr_is_present((*attr_0).children.is_null())
                    && !(*(*attr_0).children).content.is_null()
                {
                    let mut prefix: *const ::core::ffi::c_char = if (*(*attr_0).ns)
                        .prefix
                        .is_null()
                    {
                        ::core::ptr::null::<::core::ffi::c_char>()
                    } else {
                        (*attr_0).name as *const ::core::ffi::c_char
                    };
                    let mut key: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        prefix
                    };
                    let mut ns: xmlNsPtr = php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
                        ns_mapper,
                        prefix,
                        (*(*attr_0).children).content as *const ::core::ffi::c_char,
                    );
                    let mut zv: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    zv.value.ptr = ns as *mut ::core::ffi::c_void;
                    zv.u1.type_info = IS_PTR as uint32_t;
                    zend_hash_str_add(
                        &raw mut prefix_to_ns_table,
                        key,
                        strlen(key),
                        &raw mut zv,
                    );
                }
                attr_0 = (*attr_0).prev;
            }
        }
        cur = (*cur).parent;
    }
    let mut ns_0: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut prefix_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut __ht: *mut HashTable = &raw mut prefix_to_ns_table;
    let mut _idx: uint32_t = (*__ht).nNumUsed;
    let mut _p: *mut Bucket = (*__ht).c2rust_unnamed.arData.offset(_idx as isize);
    let mut _z: *mut zval = ::core::ptr::null_mut::<zval>();
    _idx = (*__ht).nNumUsed;
    while php_zend_type_core::value_is_positive(_idx) {
        _p = _p.offset(-1);
        _z = &raw mut (*_p).val as *mut zval;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            prefix_0 = (*_p).key as *mut zend_string;
            ns_0 = (*_z).value.ptr as xmlNsPtr;
            if !(php_zend_type_core::value_is_zero((*prefix_0).len)
                && (php_zend_type_core::ptr_is_absent(ns_0.is_null()) || php_zend_type_core::ptr_is_absent((*ns_0).href.is_null())
                    || *(*ns_0).href as ::core::ffi::c_int == '\0' as i32))
            {
                let mut zv_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                object_init_ex(&raw mut zv_0, dom_namespace_info_class_entry);
                let mut obj: *mut zend_object = zv_0.value.obj as *mut zend_object;
                if php_zend_type_core::value_is_nonzero((*prefix_0).len) {
                    let mut __z: *mut zval = (&raw mut (*obj).properties_table
                        as *mut zval)
                        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
                    let mut __s: *mut zend_string = prefix_0;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                    {
                        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    } else {
                        zend_gc_addref(&raw mut (*__s).gc);
                        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                } else {
                    (*(&raw mut (*obj).properties_table as *mut zval)
                        .offset(0 as ::core::ffi::c_int as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                }
                if php_zend_type_core::ptr_is_present(ns_0.is_null()) && php_zend_type_core::ptr_is_present((*ns_0).href.is_null())
                    && *(*ns_0).href as ::core::ffi::c_int != '\0' as i32
                {
                    let mut _s: *const ::core::ffi::c_char = (*ns_0).href
                        as *const ::core::ffi::c_char;
                    let mut __z_0: *mut zval = (&raw mut (*obj).properties_table
                        as *mut zval)
                        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                } else {
                    (*(&raw mut (*obj).properties_table as *mut zval)
                        .offset(1 as ::core::ffi::c_int as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                }
                php_dom_create_object(
                    nodep,
                    (&raw mut (*obj).properties_table as *mut zval)
                        .offset(2 as ::core::ffi::c_int as isize) as *mut zval,
                    intern,
                );
                zend_hash_next_index_insert_new(result, &raw mut zv_0);
            }
        }
        _idx = _idx.wrapping_sub(1);
    }
    zend_hash_destroy(&raw mut prefix_to_ns_table);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_getInScopeNamespaces(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(intern);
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
    let mut result: *mut HashTable = (*return_value).value.arr as *mut HashTable;
    dom_element_get_in_scope_namespace_info(
        ns_mapper,
        result,
        nodep as xmlNodePtr,
        intern,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_getDescendantNamespaces(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(intern);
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
    let mut result: *mut HashTable = (*return_value).value.arr as *mut HashTable;
    dom_element_get_in_scope_namespace_info(
        ns_mapper,
        result,
        nodep as xmlNodePtr,
        intern,
    );
    let mut cur: xmlNodePtr = (*nodep).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(cur.is_null()) {
        if (*cur).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            dom_element_get_in_scope_namespace_info(ns_mapper, result, cur, intern);
        }
        cur = php_dom_next_in_tree_order(cur as *const xmlNode, nodep);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Element_rename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = ::core::ptr::null_mut::<
        php_dom_libxml_ns_mapper,
    >();
    let mut copy: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut current_block: u64;
    let mut namespace_uri: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut qualified_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut namespace_uri,
                    1 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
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
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut qualified_name,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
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
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut errorcode: ::core::ffi::c_int = dom_validate_and_extract(
        namespace_uri,
        qualified_name,
        &raw mut localname,
        &raw mut prefix,
    );
    if (errorcode != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        php_dom_throw_error(errorcode as dom_exception_code, true_0 != 0);
    } else {
        if (*nodep).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut existing: xmlAttrPtr = xmlHasNsProp(
                (*nodep).parent,
                localname,
                if php_zend_type_core::ptr_is_present(namespace_uri.is_null())
                    && *(&raw mut (*namespace_uri).val as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        != '\0' as i32
                {
                    &raw mut (*namespace_uri).val as *mut ::core::ffi::c_char
                        as *mut xmlChar
                } else {
                    ::core::ptr::null_mut::<xmlChar>()
                },
            );
            if php_zend_type_core::ptr_is_present(existing.is_null()) && existing != nodep as xmlAttrPtr {
                php_dom_throw_error_with_message(
                    INVALID_MODIFICATION_ERR,
                    b"An attribute with the given name in the given namespace already exists\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
                current_block = 5336374915814157300;
            } else {
                current_block = 14483658890531361756;
            }
        } else {
            let mut is_currently_html_ns: bool = php_dom_ns_is_fast(
                nodep as *const xmlNode,
                php_dom_ns_is_html_magic_token,
            );
            let mut will_be_html_ns: bool = php_zend_type_core::ptr_is_present(namespace_uri.is_null())
                && zend_string_equals_cstr(
                    namespace_uri,
                    b"http://www.w3.org/1999/xhtml\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as ::core::ffi::c_int != 0;
            if is_currently_html_ns as ::core::ffi::c_int
                != will_be_html_ns as ::core::ffi::c_int
            {
                if is_currently_html_ns {
                    php_dom_throw_error_with_message(
                        INVALID_MODIFICATION_ERR,
                        b"It is not possible to move an element out of the HTML namespace because the HTML namespace is tied to the HTMLElement class\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        true_0 != 0,
                    );
                } else {
                    php_dom_throw_error_with_message(
                        INVALID_MODIFICATION_ERR,
                        b"It is not possible to move an element into the HTML namespace because the HTML namespace is tied to the HTMLElement class\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        true_0 != 0,
                    );
                }
                current_block = 5336374915814157300;
            } else if php_zend_type_core::value_is_nonzero(is_currently_html_ns as ::core::ffi::c_int)
                && xmlStrEqual(
                    (*nodep).name,
                    b"template\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut xmlChar,
                ) != 0
                && xmlStrEqual(
                    localname,
                    b"template\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut xmlChar,
                ) == 0
            {
                php_dom_throw_error_with_message(
                    INVALID_MODIFICATION_ERR,
                    b"It is not possible to rename the template element because it hosts a document fragment\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
                current_block = 5336374915814157300;
            } else {
                current_block = 14483658890531361756;
            }
        }
        match current_block {
            5336374915814157300 => {}
            _ => {
                php_libxml_invalidate_node_list_cache((*intern).document);
                ns_mapper = php_dom_get_ns_mapper(intern);
                (*nodep).ns = php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
                    ns_mapper,
                    prefix,
                    xmlStrlen(prefix) as size_t,
                    namespace_uri,
                ) as *mut xmlNs;
                if xmlDictOwns((*(*nodep).doc).dict as xmlDictPtr, (*nodep).name)
                    != 1 as ::core::ffi::c_int
                {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )((*nodep).name as *mut xmlChar as *mut ::core::ffi::c_void);
                }
                copy = xmlDictLookup(
                    (*(*nodep).doc).dict as xmlDictPtr,
                    localname,
                    -(1 as ::core::ffi::c_int),
                );
                if php_zend_type_core::ptr_is_present(copy.is_null()) {
                    (*nodep).name = copy;
                } else {
                    (*nodep).name = localname;
                    localname = ::core::ptr::null_mut::<xmlChar>();
                }
            }
        }
    }
    xmlFree.expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
}
pub const DOM_XHTML_NS_URI: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<
        [u8; 29],
        [::core::ffi::c_char; 29],
    >(*b"http://www.w3.org/1999/xhtml\0")
};
pub const DOM_XMLNS_NS_URI: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<
        [u8; 30],
        [::core::ffi::c_char; 30],
    >(*b"http://www.w3.org/2000/xmlns/\0")
};
#[inline(always)]
unsafe extern "C" fn dom_get_attr_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_attr_class_entry
    } else {
        dom_attr_class_entry
    };
}
#[inline(always)]
unsafe extern "C" fn dom_minimum_modification_nr_since_parsing(
    mut doc_ptr: *mut php_libxml_ref_obj,
) -> size_t {
    return (if (*doc_ptr).class_type() as ::core::ffi::c_int
        == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int
    {
        1 as ::core::ffi::c_int
    } else {
        2 as ::core::ffi::c_int
    }) as size_t;
}
#[inline(always)]
unsafe extern "C" fn dom_mark_document_cache_as_modified_since_parsing(
    mut doc_ptr: *mut php_libxml_ref_obj,
) {
    if php_zend_type_core::ptr_is_present(doc_ptr.is_null()) {
        (*doc_ptr).cache_tag.modification_nr = if dom_minimum_modification_nr_since_parsing(
                doc_ptr,
            )
            .wrapping_add(1 as size_t) > (*doc_ptr).cache_tag.modification_nr
        {
            dom_minimum_modification_nr_since_parsing(doc_ptr).wrapping_add(1 as size_t)
        } else {
            (*doc_ptr).cache_tag.modification_nr
        };
    }
}
#[inline(always)]
unsafe extern "C" fn dom_mark_ids_modified(mut doc_ptr: *mut php_libxml_ref_obj) {
    dom_mark_document_cache_as_modified_since_parsing(doc_ptr);
}
#[inline]
unsafe extern "C" fn php_dom_token_list_from_obj(
    mut obj: *mut zend_object,
) -> *mut dom_token_list_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(96 as ::core::ffi::c_ulong as isize)) as *mut dom_token_list_object;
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
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
