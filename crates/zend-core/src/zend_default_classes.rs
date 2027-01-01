#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
use crate::zend_attributes::zend_register_attribute_ce;
use crate::zend_closures::zend_register_closure_ce;
use crate::zend_enum::zend_register_enum_ce;
use crate::zend_exceptions::zend_register_default_exception;
use crate::zend_fibers::zend_register_fiber_ce;
use crate::zend_generators::zend_register_generator_ce;
use crate::zend_interfaces::zend_register_interfaces;
use crate::zend_iterators::zend_register_iterator_wrapper;
use crate::zend_weakrefs::zend_register_weakref_ce;
extern "C" {
}
pub fn zend_register_default_classes() {
    unsafe {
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
}
