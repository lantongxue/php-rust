use core::{ffi::c_void, mem::MaybeUninit, ptr};
use php_c2rust::zend_ptr_stack::{
    zend_ptr_stack, zend_ptr_stack_destroy, zend_ptr_stack_init_ex,
    zend_ptr_stack_n_pop, zend_ptr_stack_n_push, zend_ptr_stack_num_elements,
};

#[test]
fn variadic_stack_preserves_pointer_order_past_register_arguments() {
    let mut values = [0u8; 8];
    let input = values.each_mut().map(|value| ptr::from_mut(value).cast::<c_void>());
    let mut output = [ptr::null_mut::<c_void>(); 8];
    let mut storage = MaybeUninit::<zend_ptr_stack>::uninit();
    let stack = storage.as_mut_ptr();
    // Persistent mode uses the process allocator, not a Zend request heap.
    unsafe {
        zend_ptr_stack_init_ex(stack, true);
        zend_ptr_stack_n_push(
            stack, 8, input[0], input[1], input[2], input[3], input[4], input[5], input[6], input[7],
        );
        let count = zend_ptr_stack_num_elements(stack);
        let out = output.each_mut().map(ptr::from_mut);
        zend_ptr_stack_n_pop(stack, 8, out[0], out[1], out[2], out[3], out[4], out[5], out[6], out[7]);
        let remaining = zend_ptr_stack_num_elements(stack);
        zend_ptr_stack_destroy(stack);
        assert_eq!(count, 8);
        assert_eq!(remaining, 0);
    }
    let mut expected = input;
    expected.reverse();
    assert_eq!(output, expected);
}
