use php_zend_helpers::core_api3::{_safe_realloc};
use php_zend_helpers::alloc::_efree;
use php_zend_helpers::core_api::{_safe_erealloc};
use php_zend_helpers::sys::{free};

pub type __builtin_va_list = [__va_list_tag; 1];
pub type __va_list_tag = php_zend_layout::VaListTag;
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type _zend_ptr_stack = php_zend_layout::ZendPtrStack;
pub type zend_ptr_stack = _zend_ptr_stack;
pub const PTR_STACK_BLOCK_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub fn zend_ptr_stack_init_ex(
    mut stack: *mut zend_ptr_stack,
    mut persistent: bool,
) {
    php_zend_helpers::ptr_mut(stack).elements = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    php_zend_helpers::ptr_mut(stack).top_element = php_zend_helpers::ptr_mut(stack).elements;
    php_zend_helpers::ptr_mut(stack).max = 0 as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut(stack).top = php_zend_helpers::ptr_mut(stack).max;
    php_zend_helpers::ptr_mut(stack).persistent = persistent;
    }
pub fn zend_ptr_stack_init(mut stack: *mut zend_ptr_stack) {
    zend_ptr_stack_init_ex(stack, false);
    }


pub fn zend_ptr_stack_destroy(mut stack: *mut zend_ptr_stack) {
    {
    if !php_zend_helpers::ptr_mut_c(stack).elements.is_null() {
        if crate::zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut_c(stack).persistent as ::core::ffi::c_int) {
            php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(stack).elements as *mut ::core::ffi::c_void);
        } else {
            _efree(php_zend_helpers::ptr_mut_c(stack).elements as *mut ::core::ffi::c_void);
        };
    }
    }
}
pub fn zend_ptr_stack_apply(
    mut stack: *mut zend_ptr_stack,
    mut func: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
) {
    unsafe {
    let mut i: ::core::ffi::c_int = (*stack).top;
    loop {
        i -= 1;
        if !(i >= 0 as ::core::ffi::c_int) {
            break;
        }
        func.expect("non-null function pointer")(*(*stack).elements.offset(i as isize));
    }
    }
}
pub fn zend_ptr_stack_reverse_apply(
    mut stack: *mut zend_ptr_stack,
    mut func: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
) {
    unsafe {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < (*stack).top {
        let fresh1 = i;
        i = i + 1;
        func.expect("non-null function pointer")(*(*stack).elements.offset(fresh1 as isize));
    }
    }
}
pub fn zend_ptr_stack_clean(
    mut stack: *mut zend_ptr_stack,
    mut func: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
    mut free_elements: bool,
) {
    unsafe {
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
}
pub fn zend_ptr_stack_num_elements(
    mut stack: *mut zend_ptr_stack,
) -> ::core::ffi::c_int {
    return php_zend_helpers::ptr_ref(stack).top;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------
