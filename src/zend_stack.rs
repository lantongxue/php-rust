extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FAILURE: C2RustUnnamed = -1;
pub const SUCCESS: C2RustUnnamed = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_stack = _zend_stack;
pub type zend_stack_apply_direction = ::core::ffi::c_uint;
pub const ZEND_STACK_APPLY_BOTTOMUP: zend_stack_apply_direction = 1;
pub const ZEND_STACK_APPLY_TOPDOWN: zend_stack_apply_direction = 0;
pub const STACK_BLOCK_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_stack_init(mut stack: *mut zend_stack, mut size: ::core::ffi::c_int) {
    (*stack).size = size;
    (*stack).top = 0 as ::core::ffi::c_int;
    (*stack).max = 0 as ::core::ffi::c_int;
    (*stack).elements = NULL;
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_push(
    mut stack: *mut zend_stack,
    mut element: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if (*stack).top >= (*stack).max {
        (*stack).max += STACK_BLOCK_SIZE;
        (*stack).elements = _safe_erealloc(
            (*stack).elements,
            (*stack).size as size_t,
            (*stack).max as size_t,
            0 as size_t,
        );
    }
    memcpy(
        ((*stack).elements as *mut ::core::ffi::c_char)
            .offset(((*stack).size * (*stack).top) as isize) as *mut ::core::ffi::c_void,
        element,
        (*stack).size as size_t,
    );
    let fresh0 = (*stack).top;
    (*stack).top = (*stack).top + 1;
    return fresh0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_top(mut stack: *const zend_stack) -> *mut ::core::ffi::c_void {
    if (*stack).top > 0 as ::core::ffi::c_int {
        return ((*stack).elements as *mut ::core::ffi::c_char)
            .offset(((*stack).size * ((*stack).top - 1 as ::core::ffi::c_int)) as isize)
            as *mut ::core::ffi::c_void;
    } else {
        return NULL;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_del_top(mut stack: *mut zend_stack) {
    (*stack).top -= 1;
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_int_top(mut stack: *const zend_stack) -> ::core::ffi::c_int {
    let mut e: *mut ::core::ffi::c_int = zend_stack_top(stack) as *mut ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_present(e.is_null()) {
        return *e;
    } else {
        return FAILURE as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_is_empty(mut stack: *const zend_stack) -> bool {
    return (*stack).top == 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_destroy(mut stack: *mut zend_stack) {
    if crate::zend_type_core::ptr_is_present((*stack).elements.is_null()) {
        _efree((*stack).elements);
        (*stack).elements = NULL;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_base(mut stack: *const zend_stack) -> *mut ::core::ffi::c_void {
    return (*stack).elements;
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_count(mut stack: *const zend_stack) -> ::core::ffi::c_int {
    return (*stack).top;
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_apply(
    mut stack: *mut zend_stack,
    mut type_0: ::core::ffi::c_int,
    mut apply_function: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
) {
    let mut i: ::core::ffi::c_int = 0;
    match type_0 {
        0 => {
            i = (*stack).top - 1 as ::core::ffi::c_int;
            while i >= 0 as ::core::ffi::c_int {
                if apply_function.expect("non-null function pointer")(
                    ((*stack).elements as *mut ::core::ffi::c_char)
                        .offset(((*stack).size * i) as isize)
                        as *mut ::core::ffi::c_void,
                ) != 0
                {
                    break;
                }
                i -= 1;
            }
        }
        1 => {
            i = 0 as ::core::ffi::c_int;
            while i < (*stack).top {
                if apply_function.expect("non-null function pointer")(
                    ((*stack).elements as *mut ::core::ffi::c_char)
                        .offset(((*stack).size * i) as isize)
                        as *mut ::core::ffi::c_void,
                ) != 0
                {
                    break;
                }
                i += 1;
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_apply_with_argument(
    mut stack: *mut zend_stack,
    mut type_0: zend_stack_apply_direction,
    mut apply_function: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut i: ::core::ffi::c_int = 0;
    match type_0 as ::core::ffi::c_uint {
        0 => {
            i = (*stack).top - 1 as ::core::ffi::c_int;
            while i >= 0 as ::core::ffi::c_int {
                if apply_function.expect("non-null function pointer")(
                    ((*stack).elements as *mut ::core::ffi::c_char)
                        .offset(((*stack).size * i) as isize)
                        as *mut ::core::ffi::c_void,
                    arg,
                ) != 0
                {
                    break;
                }
                i -= 1;
            }
        }
        1 => {
            i = 0 as ::core::ffi::c_int;
            while i < (*stack).top {
                if apply_function.expect("non-null function pointer")(
                    ((*stack).elements as *mut ::core::ffi::c_char)
                        .offset(((*stack).size * i) as isize)
                        as *mut ::core::ffi::c_void,
                    arg,
                ) != 0
                {
                    break;
                }
                i += 1;
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_stack_clean(
    mut stack: *mut zend_stack,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    mut free_elements: bool,
) {
    let mut i: ::core::ffi::c_int = 0;
    if func.is_some() {
        i = 0 as ::core::ffi::c_int;
        while i < (*stack).top {
            func.expect("non-null function pointer")(
                ((*stack).elements as *mut ::core::ffi::c_char).offset(((*stack).size * i) as isize)
                    as *mut ::core::ffi::c_void,
            );
            i += 1;
        }
    }
    if free_elements {
        if crate::zend_type_core::ptr_is_present((*stack).elements.is_null()) {
            _efree((*stack).elements);
            (*stack).elements = NULL;
        }
        (*stack).max = 0 as ::core::ffi::c_int;
        (*stack).top = (*stack).max;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
