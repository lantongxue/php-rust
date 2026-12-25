extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_base64_encode(
        data: *mut ::core::ffi::c_uchar,
        data_len: size_t,
        new_len: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn xdebug_xmlize(
        s_string: *mut ::core::ffi::c_char,
        len: size_t,
        newlen: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_attribute {
    pub name: *mut ::core::ffi::c_char,
    pub name_len: ::core::ffi::c_int,
    pub value: *mut xdebug_str,
    pub next: *mut _xdebug_xml_attribute,
    pub free_name: ::core::ffi::c_int,
}
pub type xdebug_xml_attribute = _xdebug_xml_attribute;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_text_node {
    pub text: *mut ::core::ffi::c_char,
    pub free_value: ::core::ffi::c_int,
    pub encode: ::core::ffi::c_int,
    pub text_len: ::core::ffi::c_int,
}
pub type xdebug_xml_text_node = _xdebug_xml_text_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_node {
    pub tag: *mut ::core::ffi::c_char,
    pub text: *mut _xdebug_xml_text_node,
    pub attribute: *mut _xdebug_xml_attribute,
    pub child: *mut _xdebug_xml_node,
    pub next: *mut _xdebug_xml_node,
    pub free_tag: ::core::ffi::c_int,
}
pub type xdebug_xml_node = _xdebug_xml_node;
unsafe extern "C" fn xdebug_xml_return_attribute(
    mut attr: *mut xdebug_xml_attribute,
    mut output: *mut xdebug_str,
) {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newlen: size_t = 0;
    xdebug_str_addc(output, ' ' as i32 as ::core::ffi::c_char);
    tmp = xdebug_xmlize((*attr).name, (*attr).name_len as size_t, &raw mut newlen);
    xdebug_str_addl(output, tmp, newlen as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
    _efree(tmp as *mut ::core::ffi::c_void);
    xdebug_str_addl(
        output,
        b"=\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) {
        tmp = xdebug_xmlize((*(*attr).value).d, (*(*attr).value).l, &raw mut newlen);
        xdebug_str_add(output, tmp, 0 as ::core::ffi::c_int);
        _efree(tmp as *mut ::core::ffi::c_void);
    }
    xdebug_str_addc(output, '"' as i32 as ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present((*attr).next.is_null()) {
        xdebug_xml_return_attribute((*attr).next as *mut xdebug_xml_attribute, output);
    }
}
unsafe extern "C" fn xdebug_xml_return_text_node(
    mut node: *mut xdebug_xml_text_node,
    mut output: *mut xdebug_str,
) {
    xdebug_str_addl(
        output,
        b"<![CDATA[\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_nonzero((*node).encode) {
        let mut new_len: size_t = 0 as size_t;
        let mut encoded_text: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        encoded_text = xdebug_base64_encode(
            (*node).text as *mut ::core::ffi::c_uchar,
            (*node).text_len as size_t,
            &raw mut new_len,
        );
        xdebug_str_add(
            output,
            encoded_text as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        free(encoded_text as *mut ::core::ffi::c_void);
    } else {
        xdebug_str_add(output, (*node).text, 0 as ::core::ffi::c_int);
    }
    xdebug_str_addl(
        output,
        b"]]>\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_return_node(
    mut node: *mut xdebug_xml_node,
    mut output: *mut xdebug_str,
) {
    xdebug_str_addc(output as *mut xdebug_str, '<' as i32 as ::core::ffi::c_char);
    xdebug_str_add(output as *mut xdebug_str, (*node).tag, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present((*node).text.is_null()) && (*(*node).text).encode != 0 {
        let mut ta: *const ::core::ffi::c_char = b"encoding\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"base64\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            node,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_present((*node).attribute.is_null()) {
        xdebug_xml_return_attribute(
            (*node).attribute as *mut xdebug_xml_attribute,
            output as *mut xdebug_str,
        );
    }
    xdebug_str_addc(output as *mut xdebug_str, '>' as i32 as ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present((*node).child.is_null()) {
        xdebug_xml_return_node((*node).child as *mut xdebug_xml_node, output);
    }
    if php_zend_type_core::ptr_is_present((*node).text.is_null()) {
        xdebug_xml_return_text_node(
            (*node).text as *mut xdebug_xml_text_node,
            output as *mut xdebug_str,
        );
    }
    xdebug_str_addl(
        output as *mut xdebug_str,
        b"</\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_str_add(output as *mut xdebug_str, (*node).tag, 0 as ::core::ffi::c_int);
    xdebug_str_addc(output as *mut xdebug_str, '>' as i32 as ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present((*node).next.is_null()) {
        xdebug_xml_return_node((*node).next as *mut xdebug_xml_node, output);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_node_init_ex(
    mut tag: *const ::core::ffi::c_char,
    mut free_tag: ::core::ffi::c_int,
) -> *mut xdebug_xml_node {
    let mut xml: *mut xdebug_xml_node = malloc(
        ::core::mem::size_of::<xdebug_xml_node>() as size_t,
    ) as *mut xdebug_xml_node;
    (*xml).tag = tag as *mut ::core::ffi::c_char;
    (*xml).text = ::core::ptr::null_mut::<_xdebug_xml_text_node>();
    (*xml).child = ::core::ptr::null_mut::<_xdebug_xml_node>();
    (*xml).attribute = ::core::ptr::null_mut::<_xdebug_xml_attribute>();
    (*xml).next = ::core::ptr::null_mut::<_xdebug_xml_node>();
    (*xml).free_tag = free_tag;
    return xml;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_add_attribute_exl(
    mut xml: *mut xdebug_xml_node,
    mut attribute: *const ::core::ffi::c_char,
    mut attribute_len: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
    mut free_name: ::core::ffi::c_int,
    mut free_value: ::core::ffi::c_int,
) {
    let mut attr: *mut xdebug_xml_attribute = malloc(
        ::core::mem::size_of::<xdebug_xml_attribute>() as size_t,
    ) as *mut xdebug_xml_attribute;
    let mut ptr: *mut *mut xdebug_xml_attribute = ::core::ptr::null_mut::<
        *mut xdebug_xml_attribute,
    >();
    (*attr).name = attribute as *mut ::core::ffi::c_char;
    (*attr).name_len = attribute_len as ::core::ffi::c_int;
    (*attr).value = xdebug_str_create(value, value_len);
    (*attr).next = ::core::ptr::null_mut::<_xdebug_xml_attribute>();
    (*attr).free_name = free_name;
    if php_zend_type_core::value_is_nonzero(free_value) {
        free(value as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    }
    ptr = &raw mut (*xml).attribute as *mut *mut xdebug_xml_attribute;
    while php_zend_type_core::ptr_is_present((*ptr).is_null()) {
        ptr = &raw mut (**ptr).next as *mut *mut xdebug_xml_attribute;
    }
    *ptr = attr;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_get_attribute_value(
    mut xml: *mut xdebug_xml_node,
    mut attribute: *const ::core::ffi::c_char,
) -> *mut xdebug_str {
    let mut ptr: *mut *mut xdebug_xml_attribute = &raw mut (*xml).attribute;
    while php_zend_type_core::ptr_is_present((*ptr).is_null()) {
        if strcmp((**ptr).name, attribute) == 0 as ::core::ffi::c_int {
            return (**ptr).value;
        }
        ptr = &raw mut (**ptr).next as *mut *mut xdebug_xml_attribute;
    }
    return ::core::ptr::null_mut::<xdebug_str>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_add_child(
    mut xml: *mut xdebug_xml_node,
    mut child: *mut xdebug_xml_node,
) {
    let mut ptr: *mut *mut xdebug_xml_node = ::core::ptr::null_mut::<
        *mut xdebug_xml_node,
    >();
    ptr = &raw mut (*xml).child as *mut *mut xdebug_xml_node;
    while php_zend_type_core::ptr_is_present((*ptr).is_null()) {
        ptr = &raw mut (**ptr).next as *mut *mut xdebug_xml_node;
    }
    *ptr = child;
}
unsafe extern "C" fn xdebug_xml_text_node_dtor(mut node: *mut xdebug_xml_text_node) {
    if php_zend_type_core::value_is_nonzero((*node).free_value) && php_zend_type_core::ptr_is_present((*node).text.is_null()) {
        free((*node).text as *mut ::core::ffi::c_void);
    }
    free(node as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_add_text(
    mut xml: *mut xdebug_xml_node,
    mut text: *mut ::core::ffi::c_char,
) {
    xdebug_xml_add_text_ex(
        xml,
        text,
        strlen(text) as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_add_text_encode(
    mut xml: *mut xdebug_xml_node,
    mut text: *mut ::core::ffi::c_char,
) {
    xdebug_xml_add_text_ex(
        xml,
        text,
        strlen(text) as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_add_text_ex(
    mut xml: *mut xdebug_xml_node,
    mut text: *mut ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
    mut free_text: ::core::ffi::c_int,
    mut encode: ::core::ffi::c_int,
) {
    let mut node: *mut xdebug_xml_text_node = malloc(
        ::core::mem::size_of::<xdebug_xml_text_node>() as size_t,
    ) as *mut xdebug_xml_text_node;
    (*node).free_value = free_text;
    (*node).encode = encode;
    if php_zend_type_core::ptr_is_present((*xml).text.is_null()) {
        xdebug_xml_text_node_dtor((*xml).text as *mut xdebug_xml_text_node);
    }
    (*node).text = text;
    (*node).text_len = length;
    (*xml).text = node as *mut _xdebug_xml_text_node;
    if php_zend_type_core::value_is_zero(encode)
        && !strstr((*node).text, b"]]>\0" as *const u8 as *const ::core::ffi::c_char)
            .is_null()
    {
        (*node).encode = 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn xdebug_xml_attribute_dtor(mut attr: *mut xdebug_xml_attribute) {
    if php_zend_type_core::ptr_is_present((*attr).next.is_null()) {
        xdebug_xml_attribute_dtor((*attr).next as *mut xdebug_xml_attribute);
    }
    if php_zend_type_core::value_is_nonzero((*attr).free_name) {
        free((*attr).name as *mut ::core::ffi::c_void);
    }
    xdebug_str_free((*attr).value);
    free(attr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xml_node_dtor(mut xml: *mut xdebug_xml_node) {
    if php_zend_type_core::ptr_is_present((*xml).next.is_null()) {
        xdebug_xml_node_dtor((*xml).next as *mut xdebug_xml_node);
    }
    if php_zend_type_core::ptr_is_present((*xml).child.is_null()) {
        xdebug_xml_node_dtor((*xml).child as *mut xdebug_xml_node);
    }
    if php_zend_type_core::ptr_is_present((*xml).attribute.is_null()) {
        xdebug_xml_attribute_dtor((*xml).attribute as *mut xdebug_xml_attribute);
    }
    if php_zend_type_core::value_is_nonzero((*xml).free_tag) {
        free((*xml).tag as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*xml).text.is_null()) {
        xdebug_xml_text_node_dtor((*xml).text as *mut xdebug_xml_text_node);
    }
    free(xml as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
