use php_zend_helpers::sys::{free, malloc};

pub type size_t = usize;
pub type xdebug_llist_dtor = php_zend_layout::XdebugLlistDtor;
pub type _xdebug_llist_element = php_zend_layout::XdebugLlistElement;
pub type xdebug_llist_element = _xdebug_llist_element;
pub type _xdebug_llist = php_zend_layout::XdebugLlist<xdebug_llist_element>;
pub type xdebug_llist = _xdebug_llist;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();


pub fn xdebug_llist_alloc(
    mut dtor: xdebug_llist_dtor,
) -> *mut xdebug_llist {
    {
    let mut l: *mut xdebug_llist = ::core::ptr::null_mut::<xdebug_llist>();
    l = php_zend_helpers::c_malloc(::core::mem::size_of::<xdebug_llist>() as size_t) as *mut xdebug_llist;
    xdebug_llist_init(l, dtor);
    return l;
    }
}
pub fn xdebug_llist_init(
    mut l: *mut xdebug_llist,
    mut dtor: xdebug_llist_dtor,
) {
    php_zend_helpers::ptr_mut(l).size = 0 as size_t;
    php_zend_helpers::ptr_mut(l).dtor = dtor;
    php_zend_helpers::ptr_mut(l).head = ::core::ptr::null_mut::<xdebug_llist_element>();
    php_zend_helpers::ptr_mut(l).tail = ::core::ptr::null_mut::<xdebug_llist_element>();
    }
pub fn xdebug_llist_insert_next(
    mut l: *mut xdebug_llist,
    mut e: *mut xdebug_llist_element,
    mut p: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    unsafe {
    let mut ne: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    if php_zend_type_core::ptr_is_absent(e.is_null()) {
        e = (*l).tail;
    }
    ne = malloc(::core::mem::size_of::<xdebug_llist_element>() as size_t)
        as *mut xdebug_llist_element;
    (*ne).ptr = p as *mut ::core::ffi::c_void;
    if php_zend_type_core::value_is_zero((*l).size) {
        (*l).head = ne;
        (*(*l).head).prev = ::core::ptr::null_mut::<_xdebug_llist_element>();
        (*(*l).head).next = ::core::ptr::null_mut::<_xdebug_llist_element>();
        (*l).tail = ne;
    } else {
        (*ne).next = (*e).next;
        (*ne).prev = e as *mut _xdebug_llist_element;
        if php_zend_type_core::ptr_is_present((*e).next.is_null()) {
            (*(*e).next).prev = ne as *mut _xdebug_llist_element;
        } else {
            (*l).tail = ne;
        }
        (*e).next = ne as *mut _xdebug_llist_element;
    }
    (*l).size = (*l).size.wrapping_add(1);
    return 1 as ::core::ffi::c_int;
    }
}

pub fn xdebug_llist_remove(
    mut l: *mut xdebug_llist,
    mut e: *mut xdebug_llist_element,
    mut user: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    unsafe {
    if php_zend_type_core::ptr_is_absent(e.is_null()) || php_zend_type_core::value_is_zero((*l).size) {
        return 0 as ::core::ffi::c_int;
    }
    if e == (*l).head {
        (*l).head = (*e).next as *mut xdebug_llist_element;
        if php_zend_type_core::ptr_is_absent((*l).head.is_null()) {
            (*l).tail = ::core::ptr::null_mut::<xdebug_llist_element>();
        } else {
            (*(*e).next).prev = ::core::ptr::null_mut::<_xdebug_llist_element>();
        }
    } else {
        (*(*e).prev).next = (*e).next;
        if php_zend_type_core::ptr_is_absent((*e).next.is_null()) {
            (*l).tail = (*e).prev as *mut xdebug_llist_element;
        } else {
            (*(*e).next).prev = (*e).prev;
        }
    }
    if (*l).dtor.is_some() {
        (*l).dtor.expect("non-null function pointer")(user, (*e).ptr);
    }
    free(e as *mut ::core::ffi::c_void);
    (*l).size = (*l).size.wrapping_sub(1);
    return 0 as ::core::ffi::c_int;
    }
}



pub fn xdebug_llist_count(mut l: *mut xdebug_llist) -> size_t {
    return php_zend_helpers::ptr_ref(l).size;
}
pub fn xdebug_llist_empty(
    mut l: *mut xdebug_llist,
    mut user: *mut ::core::ffi::c_void,
) {
    while xdebug_llist_count(l) > 0 as size_t && php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_ref(l).tail.is_null()) {
        xdebug_llist_remove(l, php_zend_helpers::ptr_ref(l).tail, user);
    }
    }
pub fn xdebug_llist_destroy(
    mut l: *mut xdebug_llist,
    mut user: *mut ::core::ffi::c_void,
) {
    {
    xdebug_llist_empty(l, user);
    php_zend_helpers::c_free(l as *mut ::core::ffi::c_void);
    }
}
