use php_lexbor_helpers::decl::{lexbor_calloc, lexbor_dobject_calloc, lexbor_dobject_free, lexbor_free};
use crate::ext_lexbor_dobject::lexbor_dobject_create;
use php_zend_helpers::sys::{memset};
use crate::ext_lexbor_dobject::lexbor_dobject_init;
use crate::ext_lexbor_dobject::lexbor_dobject_clean;
use crate::ext_lexbor_dobject::lexbor_dobject_destroy;

pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
pub type lexbor_mem_chunk = php_lexbor_layout::LexborMemChunk;
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
pub type lexbor_mem = php_lexbor_layout::LexborMem;
pub type lexbor_mem_t = lexbor_mem;
pub type lexbor_array_t = php_lexbor_layout::LexborArray;
pub type lexbor_dobject_t = php_lexbor_layout::LexborDobject;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_avl {
    pub nodes: *mut lexbor_dobject_t,
    pub last_right: *mut lexbor_avl_node_t,
}
pub type lexbor_avl_node_t = lexbor_avl_node;
pub type lexbor_avl_node = php_lexbor_layout::LexborAvlNode;
pub type lexbor_avl_t = lexbor_avl;
pub type lexbor_avl_node_f = php_zend_layout::OptRustFn4<*mut lexbor_avl_t, *mut *mut lexbor_avl_node_t, *mut lexbor_avl_node_t, *mut ::core::ffi::c_void, lxb_status_t>;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;




pub unsafe fn lexbor_avl_node_make(
    mut avl: *mut lexbor_avl_t,
    mut type_0: size_t,
    mut value: *mut ::core::ffi::c_void,
) -> *mut lexbor_avl_node_t {
    let mut node: *mut lexbor_avl_node_t = lexbor_dobject_calloc((*avl).nodes)
        as *mut lexbor_avl_node_t;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return ::core::ptr::null_mut::<lexbor_avl_node_t>();
    }
    (*node).type_0 = type_0;
    (*node).value = value;
    return node;
}


#[inline]
unsafe fn lexbor_avl_node_height(
    mut node: *mut lexbor_avl_node_t,
) -> ::core::ffi::c_short {
    return (if php_zend_type_core::ptr_is_present(node.is_null()) {
        (*node).height as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_short;
}
#[inline]
unsafe fn lexbor_avl_node_balance_factor(
    mut node: *mut lexbor_avl_node_t,
) -> ::core::ffi::c_short {
    return (lexbor_avl_node_height((*node).right) as ::core::ffi::c_int
        - lexbor_avl_node_height((*node).left) as ::core::ffi::c_int)
        as ::core::ffi::c_short;
}
#[inline]
unsafe fn lexbor_avl_node_set_height(mut node: *mut lexbor_avl_node_t) {
    let mut left_height: ::core::ffi::c_short = lexbor_avl_node_height((*node).left);
    let mut right_height: ::core::ffi::c_short = lexbor_avl_node_height((*node).right);
    (*node).height = ((if left_height as ::core::ffi::c_int
        > right_height as ::core::ffi::c_int
    {
        left_height as ::core::ffi::c_int
    } else {
        right_height as ::core::ffi::c_int
    }) + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
}
unsafe fn lexbor_avl_node_rotate_right(
    mut pos: *mut lexbor_avl_node_t,
) -> *mut lexbor_avl_node_t {
    let mut node: *mut lexbor_avl_node_t = (*pos).left;
    (*node).parent = (*pos).parent;
    if php_zend_type_core::ptr_is_present((*node).right.is_null()) {
        (*(*node).right).parent = pos;
    }
    (*pos).left = (*node).right;
    (*pos).parent = node;
    (*node).right = pos;
    lexbor_avl_node_set_height(pos);
    lexbor_avl_node_set_height(node);
    return node;
}
unsafe fn lexbor_avl_node_rotate_left(
    mut pos: *mut lexbor_avl_node_t,
) -> *mut lexbor_avl_node_t {
    let mut node: *mut lexbor_avl_node_t = (*pos).right;
    (*node).parent = (*pos).parent;
    if php_zend_type_core::ptr_is_present((*node).left.is_null()) {
        (*(*node).left).parent = pos;
    }
    (*pos).right = (*node).left;
    (*pos).parent = node;
    (*node).left = pos;
    lexbor_avl_node_set_height(pos);
    lexbor_avl_node_set_height(node);
    return node;
}
unsafe fn lexbor_avl_node_balance(
    mut node: *mut lexbor_avl_node_t,
    mut scope: *mut *mut lexbor_avl_node_t,
) -> *mut lexbor_avl_node_t {
    let mut parent: *mut lexbor_avl_node_t = ::core::ptr::null_mut::<
        lexbor_avl_node_t,
    >();
    let mut left_height: ::core::ffi::c_short = lexbor_avl_node_height((*node).left);
    let mut right_height: ::core::ffi::c_short = lexbor_avl_node_height((*node).right);
    (*node).height = ((if left_height as ::core::ffi::c_int
        > right_height as ::core::ffi::c_int
    {
        left_height as ::core::ffi::c_int
    } else {
        right_height as ::core::ffi::c_int
    }) + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    match right_height as ::core::ffi::c_int - left_height as ::core::ffi::c_int {
        2 => {
            if (lexbor_avl_node_balance_factor((*node).right) as ::core::ffi::c_int)
                < 0 as ::core::ffi::c_int
            {
                (*node).right = lexbor_avl_node_rotate_right((*node).right);
            }
            parent = (*node).parent;
            if php_zend_type_core::ptr_is_present(parent.is_null()) {
                if (*parent).right == node {
                    (*parent).right = lexbor_avl_node_rotate_left(node);
                    return (*parent).right;
                } else {
                    (*parent).left = lexbor_avl_node_rotate_left(node);
                    return (*parent).left;
                }
            }
            return lexbor_avl_node_rotate_left(node);
        }
        -2 => {
            if lexbor_avl_node_balance_factor((*node).left) as ::core::ffi::c_int
                > 0 as ::core::ffi::c_int
            {
                (*node).left = lexbor_avl_node_rotate_left((*node).left);
            }
            parent = (*node).parent;
            if php_zend_type_core::ptr_is_present(parent.is_null()) {
                if (*parent).right == node {
                    (*parent).right = lexbor_avl_node_rotate_right(node);
                    return (*parent).right;
                } else {
                    (*parent).left = lexbor_avl_node_rotate_right(node);
                    return (*parent).left;
                }
            }
            return lexbor_avl_node_rotate_right(node);
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_absent((*node).parent.is_null()) {
        *scope = node;
    }
    return (*node).parent;
}

#[inline]
unsafe fn lexbor_avl_find_min(
    mut node: *mut lexbor_avl_node_t,
) -> *mut lexbor_avl_node_t {
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return ::core::ptr::null_mut::<lexbor_avl_node_t>();
    }
    while php_zend_type_core::ptr_is_present((*node).right.is_null()) {
        node = (*node).right;
    }
    return node;
}
#[inline]
unsafe fn lexbor_avl_rotate_for_delete(
    mut delete_node: *mut lexbor_avl_node_t,
    mut node: *mut lexbor_avl_node_t,
    mut scope: *mut *mut lexbor_avl_node_t,
) {
    let mut balance_node: *mut lexbor_avl_node_t = ::core::ptr::null_mut::<
        lexbor_avl_node_t,
    >();
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*delete_node).left == node {
            balance_node = if php_zend_type_core::ptr_is_present((*node).left.is_null()) { (*node).left } else { node };
            (*node).parent = (*delete_node).parent;
            (*node).right = (*delete_node).right;
            if php_zend_type_core::ptr_is_present((*delete_node).right.is_null()) {
                (*(*delete_node).right).parent = node;
            }
        } else {
            balance_node = node;
            (*(*node).parent).right = ::core::ptr::null_mut::<lexbor_avl_node_t>();
            (*node).parent = (*delete_node).parent;
            (*node).right = (*delete_node).right;
            (*node).left = (*delete_node).left;
            if php_zend_type_core::ptr_is_present((*delete_node).left.is_null()) {
                (*(*delete_node).left).parent = node;
            }
            if php_zend_type_core::ptr_is_present((*delete_node).right.is_null()) {
                (*(*delete_node).right).parent = node;
            }
        }
        if php_zend_type_core::ptr_is_present((*delete_node).parent.is_null()) {
            if (*(*delete_node).parent).left == delete_node {
                (*(*delete_node).parent).left = node;
            } else {
                (*(*delete_node).parent).right = node;
            }
        } else {
            *scope = node;
        }
    } else {
        balance_node = (*delete_node).parent;
        if php_zend_type_core::ptr_is_present(balance_node.is_null()) {
            if (*balance_node).left == delete_node {
                (*balance_node).left = (*delete_node).right;
            } else {
                (*balance_node).right = (*delete_node).right;
            }
        } else {
            *scope = (*delete_node).right;
        }
        if php_zend_type_core::ptr_is_present((*delete_node).right.is_null()) {
            (*(*delete_node).right).parent = balance_node;
        }
    }
    while php_zend_type_core::ptr_is_present(balance_node.is_null()) {
        balance_node = lexbor_avl_node_balance(balance_node, scope);
    }
}




pub unsafe fn lexbor_avl_foreach_recursion(
    mut avl: *mut lexbor_avl_t,
    mut scope: *mut lexbor_avl_node_t,
    mut callback: lexbor_avl_node_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_absent(scope.is_null()) {
        return;
    }
    callback
        .expect(
            "non-null function pointer",
        )(avl, ::core::ptr::null_mut::<*mut lexbor_avl_node_t>(), scope, ctx);
    lexbor_avl_foreach_recursion(avl, (*scope).left, callback, ctx);
    lexbor_avl_foreach_recursion(avl, (*scope).right, callback, ctx);
}
