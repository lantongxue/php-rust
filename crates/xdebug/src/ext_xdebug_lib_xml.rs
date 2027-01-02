use php_zend_core::zend_alloc::_efree;
use crate::ext_xdebug_lib_compat::xdebug_base64_encode;

use crate::ext_xdebug_lib_str::xdebug_str_free;
use php_zend_helpers::sys::{free, malloc, strcmp, strlen, strstr};
use crate::ext_xdebug_lib_str::xdebug_str_add;
use crate::ext_xdebug_lib_str::xdebug_str_addl;
use crate::ext_xdebug_lib_str::xdebug_str_addc;
use crate::ext_xdebug_lib_str::xdebug_str_create;
use crate::ext_xdebug_lib_var::xdebug_xmlize;

pub type size_t = usize;
pub type xdebug_str = php_zend_layout::XdebugStr;
pub type _xdebug_xml_attribute = php_zend_layout::XdebugXmlAttribute;
pub type xdebug_xml_attribute = _xdebug_xml_attribute;
pub type _xdebug_xml_text_node = php_zend_layout::XdebugXmlTextNode;
pub type xdebug_xml_text_node = _xdebug_xml_text_node;
pub type _xdebug_xml_node = php_zend_layout::XdebugXmlNode<_xdebug_xml_text_node, _xdebug_xml_attribute>;
pub type xdebug_xml_node = _xdebug_xml_node;
fn xdebug_xml_return_attribute(
    mut attr: *mut xdebug_xml_attribute,
    mut output: *mut xdebug_str,
) {
    unsafe {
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
}
fn xdebug_xml_return_text_node(
    mut node: *mut xdebug_xml_text_node,
    mut output: *mut xdebug_str,
) {
    {
    xdebug_str_addl(
        output,
        b"<![CDATA[\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut_c(node).encode) {
        let mut new_len: size_t = 0 as size_t;
        let mut encoded_text: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        encoded_text = xdebug_base64_encode(
            php_zend_helpers::ptr_mut_c(node).text as *mut ::core::ffi::c_uchar,
            php_zend_helpers::ptr_mut_c(node).text_len as size_t,
            &raw mut new_len,
        );
        xdebug_str_add(
            output,
            encoded_text as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        php_zend_helpers::c_free(encoded_text as *mut ::core::ffi::c_void);
    } else {
        xdebug_str_add(output, php_zend_helpers::ptr_mut_c(node).text, 0 as ::core::ffi::c_int);
    }
    xdebug_str_addl(
        output,
        b"]]>\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    }
}
pub fn xdebug_xml_return_node(
    mut node: *mut xdebug_xml_node,
    mut output: *mut xdebug_str,
) {
    {
    xdebug_str_addc(output as *mut xdebug_str, '<' as i32 as ::core::ffi::c_char);
    xdebug_str_add(output as *mut xdebug_str, php_zend_helpers::ptr_mut_c(node).tag, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(node).text.is_null()) && php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(node).text).encode != 0 {
        let mut ta: *const ::core::ffi::c_char = b"encoding\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"base64\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            node,
            ta,
            php_zend_helpers::c_strlen(ta),
            tv,
            php_zend_helpers::c_strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(node).attribute.is_null()) {
        xdebug_xml_return_attribute(
            php_zend_helpers::ptr_mut_c(node).attribute as *mut xdebug_xml_attribute,
            output as *mut xdebug_str,
        );
    }
    xdebug_str_addc(output as *mut xdebug_str, '>' as i32 as ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(node).child.is_null()) {
        xdebug_xml_return_node(php_zend_helpers::ptr_mut_c(node).child as *mut xdebug_xml_node, output);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(node).text.is_null()) {
        xdebug_xml_return_text_node(
            php_zend_helpers::ptr_mut_c(node).text as *mut xdebug_xml_text_node,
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
    xdebug_str_add(output as *mut xdebug_str, php_zend_helpers::ptr_mut_c(node).tag, 0 as ::core::ffi::c_int);
    xdebug_str_addc(output as *mut xdebug_str, '>' as i32 as ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(node).next.is_null()) {
        xdebug_xml_return_node(php_zend_helpers::ptr_mut_c(node).next as *mut xdebug_xml_node, output);
    }
    }
}
#[no_mangle]
pub extern "C" fn xdebug_xml_node_init_ex(
    mut tag: *const ::core::ffi::c_char,
    mut free_tag: ::core::ffi::c_int,
) -> *mut xdebug_xml_node {
    {
    let mut xml: *mut xdebug_xml_node = php_zend_helpers::c_malloc(
        ::core::mem::size_of::<xdebug_xml_node>() as size_t,
    ) as *mut xdebug_xml_node;
    php_zend_helpers::ptr_mut_c(xml).tag = tag as *mut ::core::ffi::c_char;
    php_zend_helpers::ptr_mut_c(xml).text = ::core::ptr::null_mut::<_xdebug_xml_text_node>();
    php_zend_helpers::ptr_mut_c(xml).child = ::core::ptr::null_mut::<_xdebug_xml_node>();
    php_zend_helpers::ptr_mut_c(xml).attribute = ::core::ptr::null_mut::<_xdebug_xml_attribute>();
    php_zend_helpers::ptr_mut_c(xml).next = ::core::ptr::null_mut::<_xdebug_xml_node>();
    php_zend_helpers::ptr_mut_c(xml).free_tag = free_tag;
    return xml;
    }
}
pub fn xdebug_xml_add_attribute_exl(
    mut xml: *mut xdebug_xml_node,
    mut attribute: *const ::core::ffi::c_char,
    mut attribute_len: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
    mut free_name: ::core::ffi::c_int,
    mut free_value: ::core::ffi::c_int,
) {
    unsafe {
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
}
pub fn xdebug_xml_get_attribute_value(
    mut xml: *mut xdebug_xml_node,
    mut attribute: *const ::core::ffi::c_char,
) -> *mut xdebug_str {
    unsafe {
    let mut ptr: *mut *mut xdebug_xml_attribute = &raw mut (*xml).attribute;
    while php_zend_type_core::ptr_is_present((*ptr).is_null()) {
        if strcmp((**ptr).name, attribute) == 0 as ::core::ffi::c_int {
            return (**ptr).value;
        }
        ptr = &raw mut (**ptr).next as *mut *mut xdebug_xml_attribute;
    }
    return ::core::ptr::null_mut::<xdebug_str>();
    }
}
#[no_mangle]
pub extern "C" fn xdebug_xml_add_child(
    mut xml: *mut xdebug_xml_node,
    mut child: *mut xdebug_xml_node,
) {
    unsafe {
    let mut ptr: *mut *mut xdebug_xml_node = ::core::ptr::null_mut::<
        *mut xdebug_xml_node,
    >();
    ptr = &raw mut (*xml).child as *mut *mut xdebug_xml_node;
    while php_zend_type_core::ptr_is_present((*ptr).is_null()) {
        ptr = &raw mut (**ptr).next as *mut *mut xdebug_xml_node;
    }
    *ptr = child;
    }
}
fn xdebug_xml_text_node_dtor(mut node: *mut xdebug_xml_text_node) {
    {
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut_c(node).free_value) && php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(node).text.is_null()) {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(node).text as *mut ::core::ffi::c_void);
    }
    php_zend_helpers::c_free(node as *mut ::core::ffi::c_void);
    }
}
pub fn xdebug_xml_add_text(
    mut xml: *mut xdebug_xml_node,
    mut text: *mut ::core::ffi::c_char,
) {
    {
    xdebug_xml_add_text_ex(
        xml,
        text,
        php_zend_helpers::c_strlen(text) as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    }
}

#[no_mangle]
pub extern "C" fn xdebug_xml_add_text_ex(
    mut xml: *mut xdebug_xml_node,
    mut text: *mut ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
    mut free_text: ::core::ffi::c_int,
    mut encode: ::core::ffi::c_int,
) {
    {
    let mut node: *mut xdebug_xml_text_node = php_zend_helpers::c_malloc(
        ::core::mem::size_of::<xdebug_xml_text_node>() as size_t,
    ) as *mut xdebug_xml_text_node;
    php_zend_helpers::ptr_mut_c(node).free_value = free_text;
    php_zend_helpers::ptr_mut_c(node).encode = encode;
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(xml).text.is_null()) {
        xdebug_xml_text_node_dtor(php_zend_helpers::ptr_mut_c(xml).text as *mut xdebug_xml_text_node);
    }
    php_zend_helpers::ptr_mut_c(node).text = text;
    php_zend_helpers::ptr_mut_c(node).text_len = length;
    php_zend_helpers::ptr_mut_c(xml).text = node as *mut _xdebug_xml_text_node;
    if php_zend_type_core::value_is_zero(encode)
        && !php_zend_helpers::c_strstr(php_zend_helpers::ptr_mut_c(node).text, b"]]>\0" as *const u8 as *const ::core::ffi::c_char)
            .is_null()
    {
        php_zend_helpers::ptr_mut_c(node).encode = 1 as ::core::ffi::c_int;
    }
    }
}
fn xdebug_xml_attribute_dtor(mut attr: *mut xdebug_xml_attribute) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*attr).next.is_null()) {
        xdebug_xml_attribute_dtor((*attr).next as *mut xdebug_xml_attribute);
    }
    if php_zend_type_core::value_is_nonzero((*attr).free_name) {
        free((*attr).name as *mut ::core::ffi::c_void);
    }
    xdebug_str_free((*attr).value);
    free(attr as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub extern "C" fn xdebug_xml_node_dtor(mut xml: *mut xdebug_xml_node) {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(xml).next.is_null()) {
        xdebug_xml_node_dtor(php_zend_helpers::ptr_mut_c(xml).next as *mut xdebug_xml_node);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(xml).child.is_null()) {
        xdebug_xml_node_dtor(php_zend_helpers::ptr_mut_c(xml).child as *mut xdebug_xml_node);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(xml).attribute.is_null()) {
        xdebug_xml_attribute_dtor(php_zend_helpers::ptr_mut_c(xml).attribute as *mut xdebug_xml_attribute);
    }
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut_c(xml).free_tag) {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(xml).tag as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(xml).text.is_null()) {
        xdebug_xml_text_node_dtor(php_zend_helpers::ptr_mut_c(xml).text as *mut xdebug_xml_text_node);
    }
    php_zend_helpers::c_free(xml as *mut ::core::ffi::c_void);
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
