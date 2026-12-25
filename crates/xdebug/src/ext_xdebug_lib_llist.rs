extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
}
pub type size_t = usize;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub prev: *mut _xdebug_llist_element,
    pub next: *mut _xdebug_llist_element,
}
pub type xdebug_llist_element = _xdebug_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist {
    pub head: *mut xdebug_llist_element,
    pub tail: *mut xdebug_llist_element,
    pub dtor: xdebug_llist_dtor,
    pub size: size_t,
}
pub type xdebug_llist = _xdebug_llist;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LIST_HEAD: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LIST_TAIL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_alloc(
    mut dtor: xdebug_llist_dtor,
) -> *mut xdebug_llist {
    let mut l: *mut xdebug_llist = ::core::ptr::null_mut::<xdebug_llist>();
    l = malloc(::core::mem::size_of::<xdebug_llist>() as size_t) as *mut xdebug_llist;
    xdebug_llist_init(l, dtor);
    return l;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_init(
    mut l: *mut xdebug_llist,
    mut dtor: xdebug_llist_dtor,
) {
    (*l).size = 0 as size_t;
    (*l).dtor = dtor;
    (*l).head = ::core::ptr::null_mut::<xdebug_llist_element>();
    (*l).tail = ::core::ptr::null_mut::<xdebug_llist_element>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_insert_next(
    mut l: *mut xdebug_llist,
    mut e: *mut xdebug_llist_element,
    mut p: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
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
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_insert_prev(
    mut l: *mut xdebug_llist,
    mut e: *mut xdebug_llist_element,
    mut p: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ne: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    if php_zend_type_core::ptr_is_absent(e.is_null()) {
        e = (*l).head;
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
        (*ne).next = e as *mut _xdebug_llist_element;
        (*ne).prev = (*e).prev;
        if php_zend_type_core::ptr_is_present((*e).prev.is_null()) {
            (*(*e).prev).next = ne as *mut _xdebug_llist_element;
        } else {
            (*l).head = ne;
        }
        (*e).prev = ne as *mut _xdebug_llist_element;
    }
    (*l).size = (*l).size.wrapping_add(1);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_remove(
    mut l: *mut xdebug_llist,
    mut e: *mut xdebug_llist_element,
    mut user: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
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
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_remove_next(
    mut l: *mut xdebug_llist,
    mut e: *mut xdebug_llist_element,
    mut user: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return xdebug_llist_remove(l, (*e).next as *mut xdebug_llist_element, user);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_remove_prev(
    mut l: *mut xdebug_llist,
    mut e: *mut xdebug_llist_element,
    mut user: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return xdebug_llist_remove(l, (*e).prev as *mut xdebug_llist_element, user);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_jump(
    mut l: *mut xdebug_llist,
    mut where_0: ::core::ffi::c_int,
    mut pos: ::core::ffi::c_int,
) -> *mut xdebug_llist_element {
    let mut e: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut i: ::core::ffi::c_int = 0;
    if where_0 == LIST_HEAD {
        e = (*l).head;
        i = 0 as ::core::ffi::c_int;
        while i < pos {
            e = (*e).next as *mut xdebug_llist_element;
            i += 1;
        }
    } else if where_0 == LIST_TAIL {
        e = (*l).tail;
        i = 0 as ::core::ffi::c_int;
        while i < pos {
            e = (*e).prev as *mut xdebug_llist_element;
            i += 1;
        }
    }
    return e;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_count(mut l: *mut xdebug_llist) -> size_t {
    return (*l).size;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_empty(
    mut l: *mut xdebug_llist,
    mut user: *mut ::core::ffi::c_void,
) {
    while xdebug_llist_count(l) > 0 as size_t && php_zend_type_core::ptr_is_present((*l).tail.is_null()) {
        xdebug_llist_remove(l, (*l).tail, user);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_llist_destroy(
    mut l: *mut xdebug_llist,
    mut user: *mut ::core::ffi::c_void,
) {
    xdebug_llist_empty(l, user);
    free(l as *mut ::core::ffi::c_void);
}
