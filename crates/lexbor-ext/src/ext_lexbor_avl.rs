extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_dobject_create() -> *mut lexbor_dobject_t;
    fn lexbor_dobject_init(
        dobject: *mut lexbor_dobject_t,
        chunk_size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_dobject_clean(dobject: *mut lexbor_dobject_t);
    fn lexbor_dobject_destroy(
        dobject: *mut lexbor_dobject_t,
        destroy_self: bool,
    ) -> *mut lexbor_dobject_t;
    fn lexbor_dobject_calloc(dobject: *mut lexbor_dobject_t) -> *mut ::core::ffi::c_void;
    fn lexbor_dobject_free(
        dobject: *mut lexbor_dobject_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_avl {
    pub nodes: *mut lexbor_dobject_t,
    pub last_right: *mut lexbor_avl_node_t,
}
pub type lexbor_avl_node_t = lexbor_avl_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_avl_node {
    pub type_0: size_t,
    pub height: ::core::ffi::c_short,
    pub value: *mut ::core::ffi::c_void,
    pub left: *mut lexbor_avl_node_t,
    pub right: *mut lexbor_avl_node_t,
    pub parent: *mut lexbor_avl_node_t,
}
pub type lexbor_avl_t = lexbor_avl;
pub type lexbor_avl_node_f = Option<
    unsafe extern "C" fn(
        *mut lexbor_avl_t,
        *mut *mut lexbor_avl_node_t,
        *mut lexbor_avl_node_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_create() -> *mut lexbor_avl_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_avl_t>() as size_t)
        as *mut lexbor_avl_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_init(
    mut avl: *mut lexbor_avl_t,
    mut chunk_len: size_t,
    mut struct_size: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(avl.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::value_is_zero(chunk_len)
        || php_zend_type_core::value_is_nonzero(struct_size)
            && struct_size < ::core::mem::size_of::<lexbor_avl_node_t>() as usize
    {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::value_is_zero(struct_size) {
        struct_size = ::core::mem::size_of::<lexbor_avl_node_t>() as usize as size_t;
    }
    (*avl).last_right = ::core::ptr::null_mut::<lexbor_avl_node_t>();
    (*avl).nodes = lexbor_dobject_create();
    return lexbor_dobject_init((*avl).nodes, chunk_len, struct_size);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_clean(mut avl: *mut lexbor_avl_t) {
    (*avl).last_right = ::core::ptr::null_mut::<lexbor_avl_node_t>();
    lexbor_dobject_clean((*avl).nodes);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_destroy(
    mut avl: *mut lexbor_avl_t,
    mut self_destroy: bool,
) -> *mut lexbor_avl_t {
    if php_zend_type_core::ptr_is_absent(avl.is_null()) {
        return ::core::ptr::null_mut::<lexbor_avl_t>();
    }
    (*avl).nodes = lexbor_dobject_destroy((*avl).nodes, true_0 != 0);
    if self_destroy {
        return lexbor_free(avl as *mut ::core::ffi::c_void) as *mut lexbor_avl_t;
    }
    return avl;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_node_make(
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
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_node_clean(mut node: *mut lexbor_avl_node_t) {
    memset(
        node as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lexbor_avl_node_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_node_destroy(
    mut avl: *mut lexbor_avl_t,
    mut node: *mut lexbor_avl_node_t,
    mut self_destroy: bool,
) -> *mut lexbor_avl_node_t {
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return ::core::ptr::null_mut::<lexbor_avl_node_t>();
    }
    if self_destroy {
        return lexbor_dobject_free((*avl).nodes, node as *mut ::core::ffi::c_void)
            as *mut lexbor_avl_node_t;
    }
    return node;
}
#[inline]
unsafe extern "C" fn lexbor_avl_node_height(
    mut node: *mut lexbor_avl_node_t,
) -> ::core::ffi::c_short {
    return (if php_zend_type_core::ptr_is_present(node.is_null()) {
        (*node).height as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_short;
}
#[inline]
unsafe extern "C" fn lexbor_avl_node_balance_factor(
    mut node: *mut lexbor_avl_node_t,
) -> ::core::ffi::c_short {
    return (lexbor_avl_node_height((*node).right) as ::core::ffi::c_int
        - lexbor_avl_node_height((*node).left) as ::core::ffi::c_int)
        as ::core::ffi::c_short;
}
#[inline]
unsafe extern "C" fn lexbor_avl_node_set_height(mut node: *mut lexbor_avl_node_t) {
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
unsafe extern "C" fn lexbor_avl_node_rotate_right(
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
unsafe extern "C" fn lexbor_avl_node_rotate_left(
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
unsafe extern "C" fn lexbor_avl_node_balance(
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
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_insert(
    mut avl: *mut lexbor_avl_t,
    mut scope: *mut *mut lexbor_avl_node_t,
    mut type_0: size_t,
    mut value: *mut ::core::ffi::c_void,
) -> *mut lexbor_avl_node_t {
    let mut node: *mut lexbor_avl_node_t = ::core::ptr::null_mut::<lexbor_avl_node_t>();
    let mut new_node: *mut lexbor_avl_node_t = ::core::ptr::null_mut::<
        lexbor_avl_node_t,
    >();
    if php_zend_type_core::ptr_is_absent((*scope).is_null()) {
        *scope = lexbor_avl_node_make(avl, type_0, value);
        return *scope;
    }
    node = *scope;
    new_node = lexbor_dobject_calloc((*avl).nodes) as *mut lexbor_avl_node_t;
    loop {
        if type_0 == (*node).type_0 {
            (*node).value = value;
            return node;
        } else if type_0 < (*node).type_0 {
            if php_zend_type_core::ptr_is_absent((*node).left.is_null()) {
                (*node).left = new_node;
                (*new_node).parent = node;
                (*new_node).type_0 = type_0;
                (*new_node).value = value;
                node = new_node;
                break;
            } else {
                node = (*node).left;
            }
        } else if php_zend_type_core::ptr_is_absent((*node).right.is_null()) {
            (*node).right = new_node;
            (*new_node).parent = node;
            (*new_node).type_0 = type_0;
            (*new_node).value = value;
            node = new_node;
            break;
        } else {
            node = (*node).right;
        }
    }
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        node = lexbor_avl_node_balance(node, scope);
    }
    return new_node;
}
#[inline]
unsafe extern "C" fn lexbor_avl_find_min(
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
unsafe extern "C" fn lexbor_avl_rotate_for_delete(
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
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_remove(
    mut avl: *mut lexbor_avl_t,
    mut scope: *mut *mut lexbor_avl_node_t,
    mut type_0: size_t,
) -> *mut ::core::ffi::c_void {
    let mut value: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut node: *mut lexbor_avl_node_t = *scope;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if type_0 == (*node).type_0 {
            (*avl).last_right = lexbor_avl_find_min((*node).left);
            lexbor_avl_rotate_for_delete(node, (*avl).last_right, scope);
            value = (*node).value;
            lexbor_dobject_free((*avl).nodes, node as *mut ::core::ffi::c_void);
            return value;
        } else if type_0 < (*node).type_0 {
            node = (*node).left;
        } else {
            node = (*node).right;
        }
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_remove_by_node(
    mut avl: *mut lexbor_avl_t,
    mut root: *mut *mut lexbor_avl_node_t,
    mut node: *mut lexbor_avl_node_t,
) {
    (*avl).last_right = lexbor_avl_find_min((*node).left);
    lexbor_avl_rotate_for_delete(node, (*avl).last_right, root);
    lexbor_dobject_free((*avl).nodes, node as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_search(
    mut avl: *mut lexbor_avl_t,
    mut node: *mut lexbor_avl_node_t,
    mut type_0: size_t,
) -> *mut lexbor_avl_node_t {
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if type_0 == (*node).type_0 {
            return node
        } else if type_0 < (*node).type_0 {
            node = (*node).left;
        } else {
            node = (*node).right;
        }
    }
    return ::core::ptr::null_mut::<lexbor_avl_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_foreach(
    mut avl: *mut lexbor_avl_t,
    mut scope: *mut *mut lexbor_avl_node_t,
    mut cb: lexbor_avl_node_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut state: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut from_right: bool = false_0 != 0;
    let mut node: *mut lexbor_avl_node_t = ::core::ptr::null_mut::<lexbor_avl_node_t>();
    let mut parent: *mut lexbor_avl_node_t = ::core::ptr::null_mut::<
        lexbor_avl_node_t,
    >();
    let mut root: *mut lexbor_avl_node_t = ::core::ptr::null_mut::<lexbor_avl_node_t>();
    if php_zend_type_core::ptr_is_absent(scope.is_null()) || php_zend_type_core::ptr_is_absent((*scope).is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    node = *scope;
    root = node;
    while php_zend_type_core::ptr_is_present((*node).left.is_null()) {
        node = (*node).left;
    }
    loop {
        parent = (*node).parent;
        if !from_right {
            if node == root {
                state = 2 as ::core::ffi::c_int;
            } else {
                state = ((*parent).left == node) as ::core::ffi::c_int;
            }
            status = cb.expect("non-null function pointer")(avl, scope, node, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            if state == 2 as ::core::ffi::c_int {
                if *scope != root {
                    root = *scope;
                    if php_zend_type_core::ptr_is_absent(root.is_null()) {
                        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    } else if (*avl).last_right == root {
                        node = root;
                    } else {
                        node = root;
                        continue;
                    }
                }
            } else if (*parent).left != node && (*parent).right != node {
                if php_zend_type_core::value_is_nonzero(state) {
                    if php_zend_type_core::ptr_is_present((*parent).left.is_null()) && !(*(*parent).left).right.is_null() {
                        node = (*parent).left;
                    } else {
                        node = parent;
                        continue;
                    }
                } else if php_zend_type_core::ptr_is_present((*parent).right.is_null()) {
                    node = (*parent).right;
                    if node != (*avl).last_right {
                        continue;
                    }
                } else {
                    node = parent;
                }
            }
        }
        if php_zend_type_core::ptr_is_present((*node).right.is_null()) && !from_right {
            node = (*node).right;
            while php_zend_type_core::ptr_is_present((*node).left.is_null()) {
                node = (*node).left;
            }
        } else {
            if parent == (*root).parent {
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
            } else if node == (*parent).left {
                from_right = false_0 != 0;
            } else {
                from_right = true_0 != 0;
            }
            node = parent;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_avl_foreach_recursion(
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
