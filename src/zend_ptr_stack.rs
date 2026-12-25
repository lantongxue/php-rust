extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ptr_stack {
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut *mut ::core::ffi::c_void,
    pub top_element: *mut *mut ::core::ffi::c_void,
    pub persistent: bool,
}
pub type zend_ptr_stack = _zend_ptr_stack;
pub const PTR_STACK_BLOCK_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_init_ex(
    mut stack: *mut zend_ptr_stack,
    mut persistent: bool,
) {
    (*stack).elements = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    (*stack).top_element = (*stack).elements;
    (*stack).max = 0 as ::core::ffi::c_int;
    (*stack).top = (*stack).max;
    (*stack).persistent = persistent;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_init(mut stack: *mut zend_ptr_stack) {
    zend_ptr_stack_init_ex(stack, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_n_push(
    mut stack: *mut zend_ptr_stack,
    mut count: ::core::ffi::c_int,
    mut args: ...
) {
    let mut ptr: ::core::ffi::VaList<'_>;
    let mut elem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if (*stack).top + count > (*stack).max {
        loop {
            (*stack).max += PTR_STACK_BLOCK_SIZE;
            if !((*stack).top + count > (*stack).max) {
                break;
            }
        }
        (*stack).elements = (if crate::zend_type_core::value_is_nonzero((*stack).persistent as ::core::ffi::c_int) {
            _safe_realloc(
                (*stack).elements as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                (*stack).max as size_t,
                0 as size_t,
            )
        } else {
            _safe_erealloc(
                (*stack).elements as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                (*stack).max as size_t,
                0 as size_t,
            )
        }) as *mut *mut ::core::ffi::c_void;
        (*stack).top_element = (*stack).elements.offset((*stack).top as isize);
    }
    ptr = args.clone();
    while count > 0 as ::core::ffi::c_int {
        elem = ptr.next_arg::<*mut ::core::ffi::c_void>();
        (*stack).top += 1;
        let fresh0 = (*stack).top_element;
        (*stack).top_element = (*stack).top_element.offset(1);
        *fresh0 = elem;
        count -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_n_pop(
    mut stack: *mut zend_ptr_stack,
    mut count: ::core::ffi::c_int,
    mut args: ...
) {
    let mut ptr: ::core::ffi::VaList<'_>;
    let mut elem: *mut *mut ::core::ffi::c_void =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    ptr = args.clone();
    while count > 0 as ::core::ffi::c_int {
        elem = ptr.next_arg::<*mut *mut ::core::ffi::c_void>();
        (*stack).top_element = (*stack).top_element.offset(-1);
        *elem = *(*stack).top_element;
        (*stack).top -= 1;
        count -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_destroy(mut stack: *mut zend_ptr_stack) {
    if !(*stack).elements.is_null() {
        if crate::zend_type_core::value_is_nonzero((*stack).persistent as ::core::ffi::c_int) {
            free((*stack).elements as *mut ::core::ffi::c_void);
        } else {
            _efree((*stack).elements as *mut ::core::ffi::c_void);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_apply(
    mut stack: *mut zend_ptr_stack,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
) {
    let mut i: ::core::ffi::c_int = (*stack).top;
    loop {
        i -= 1;
        if !(i >= 0 as ::core::ffi::c_int) {
            break;
        }
        func.expect("non-null function pointer")(*(*stack).elements.offset(i as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_reverse_apply(
    mut stack: *mut zend_ptr_stack,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < (*stack).top {
        let fresh1 = i;
        i = i + 1;
        func.expect("non-null function pointer")(*(*stack).elements.offset(fresh1 as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_clean(
    mut stack: *mut zend_ptr_stack,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    mut free_elements: bool,
) {
    zend_ptr_stack_apply(stack, func);
    if free_elements {
        let mut i: ::core::ffi::c_int = (*stack).top;
        loop {
            i -= 1;
            if !(i >= 0 as ::core::ffi::c_int) {
                break;
            }
            if crate::zend_type_core::value_is_nonzero((*stack).persistent as ::core::ffi::c_int) {
                free(*(*stack).elements.offset(i as isize));
            } else {
                _efree(*(*stack).elements.offset(i as isize));
            };
        }
    }
    (*stack).top = 0 as ::core::ffi::c_int;
    (*stack).top_element = (*stack).elements;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_num_elements(
    mut stack: *mut zend_ptr_stack,
) -> ::core::ffi::c_int {
    return (*stack).top;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------
