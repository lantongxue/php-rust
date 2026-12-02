#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn zend_register_iterator_wrapper();
    fn zend_register_fiber_ce();
    fn zend_register_attribute_ce();
    fn zend_register_interfaces();
    fn zend_register_default_exception();
    fn zend_register_enum_ce();
    fn zend_register_generator_ce();
    fn zend_register_closure_ce();
    fn zend_register_weakref_ce();
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_default_classes() {
    zend_register_interfaces();
    zend_register_default_exception();
    zend_register_iterator_wrapper();
    zend_register_closure_ce();
    zend_register_generator_ce();
    zend_register_weakref_ce();
    zend_register_attribute_ce();
    zend_register_enum_ce();
    zend_register_fiber_ce();
}
