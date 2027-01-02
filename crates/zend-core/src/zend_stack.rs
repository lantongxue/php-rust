use php_zend_helpers::alloc::_efree;
use php_zend_helpers::core_api::{_safe_erealloc};
use php_zend_helpers::sys::{memcpy};

pub type size_t = usize;
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FAILURE: C2RustUnnamed = -1;
pub const SUCCESS: C2RustUnnamed = 0;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type zend_stack = _zend_stack;
pub type zend_stack_apply_direction = ::core::ffi::c_uint;
pub const ZEND_STACK_APPLY_BOTTOMUP: zend_stack_apply_direction = 1;
pub const ZEND_STACK_APPLY_TOPDOWN: zend_stack_apply_direction = 0;
pub const STACK_BLOCK_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub fn zend_stack_init(mut stack: *mut zend_stack, mut size: ::core::ffi::c_int) {
    php_zend_helpers::ptr_mut(stack).size = size;
    php_zend_helpers::ptr_mut(stack).top = 0 as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut(stack).max = 0 as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut(stack).elements = NULL;
    }
pub fn zend_stack_push(
    mut stack: *mut zend_stack,
    mut element: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    {
    if php_zend_helpers::ptr_mut_c(stack).top >= php_zend_helpers::ptr_mut_c(stack).max {
        php_zend_helpers::ptr_mut_c(stack).max += STACK_BLOCK_SIZE;
        php_zend_helpers::ptr_mut_c(stack).elements = _safe_erealloc(
            php_zend_helpers::ptr_mut_c(stack).elements,
            php_zend_helpers::ptr_mut_c(stack).size as size_t,
            php_zend_helpers::ptr_mut_c(stack).max as size_t,
            0 as size_t,
        );
    }
    php_zend_helpers::c_memcpy(
        (php_zend_helpers::ptr_mut_c(stack).elements as *mut ::core::ffi::c_char)
            .wrapping_offset((php_zend_helpers::ptr_mut_c(stack).size * php_zend_helpers::ptr_mut_c(stack).top) as isize) as *mut ::core::ffi::c_void,
        element,
        php_zend_helpers::ptr_mut_c(stack).size as size_t,
    );
    let fresh0 = php_zend_helpers::ptr_mut_c(stack).top;
    php_zend_helpers::ptr_mut_c(stack).top = php_zend_helpers::ptr_mut_c(stack).top + 1;
    return fresh0;
    }
}
pub fn zend_stack_top(mut stack: *const zend_stack) -> *mut ::core::ffi::c_void {
    {
    if php_zend_helpers::ptr_mut_c(stack).top > 0 as ::core::ffi::c_int {
        return (php_zend_helpers::ptr_mut_c(stack).elements as *mut ::core::ffi::c_char)
            .wrapping_offset((php_zend_helpers::ptr_mut_c(stack).size * (php_zend_helpers::ptr_mut_c(stack).top - 1 as ::core::ffi::c_int)) as isize)
            as *mut ::core::ffi::c_void;
    } else {
        return NULL;
    };
    }
}
pub fn zend_stack_del_top(mut stack: *mut zend_stack) {
    php_zend_helpers::ptr_mut(stack).top -= 1;
}
pub fn zend_stack_int_top(mut stack: *const zend_stack) -> ::core::ffi::c_int {
    let mut e: *mut ::core::ffi::c_int = zend_stack_top(stack) as *mut ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_present(e.is_null()) {
        return php_zend_helpers::ptr_read(e);
    } else {
        return FAILURE as ::core::ffi::c_int;
    };
    }
pub fn zend_stack_is_empty(mut stack: *const zend_stack) -> bool {
    return php_zend_helpers::ptr_ref(stack).top == 0 as ::core::ffi::c_int;
    }
pub fn zend_stack_destroy(mut stack: *mut zend_stack) {
    {
    if crate::zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(stack).elements.is_null()) {
        _efree(php_zend_helpers::ptr_mut_c(stack).elements);
        php_zend_helpers::ptr_mut_c(stack).elements = NULL;
    }
    }
}
pub fn zend_stack_base(mut stack: *const zend_stack) -> *mut ::core::ffi::c_void {
    return php_zend_helpers::ptr_ref(stack).elements;
}
pub fn zend_stack_count(mut stack: *const zend_stack) -> ::core::ffi::c_int {
    return php_zend_helpers::ptr_ref(stack).top;
}

pub fn zend_stack_apply_with_argument(
    mut stack: *mut zend_stack,
    mut type_0: zend_stack_apply_direction,
    mut apply_function: php_zend_layout::OptRustFn2<*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, ::core::ffi::c_int>,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut i: ::core::ffi::c_int = 0;
    match type_0 as ::core::ffi::c_uint {
        0 => {
            i = php_zend_helpers::ptr_mut(stack).top - 1 as ::core::ffi::c_int;
            while i >= 0 as ::core::ffi::c_int {
                if apply_function.expect("non-null function pointer")(
                    (php_zend_helpers::ptr_mut(stack).elements as *mut ::core::ffi::c_char)
                        .wrapping_offset((php_zend_helpers::ptr_mut(stack).size * i) as isize)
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
            while i < php_zend_helpers::ptr_mut(stack).top {
                if apply_function.expect("non-null function pointer")(
                    (php_zend_helpers::ptr_mut(stack).elements as *mut ::core::ffi::c_char)
                        .wrapping_offset((php_zend_helpers::ptr_mut(stack).size * i) as isize)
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
pub fn zend_stack_clean(
    mut stack: *mut zend_stack,
    mut func: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
    mut free_elements: bool,
) {
    unsafe {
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
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
