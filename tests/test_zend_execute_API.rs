//! Tests for the translated `Zend/zend_execute_API.c` (module
//! `zend_execute_API`).
//!
//! Without a request there is no execute_data, so the execution-state
//! queries must report the no-request answers: nothing is executing, no
//! file, line 0, no scope. These read the zeroed `executor_globals`
//! storage; a real request (compiler + VM) is needed to exercise the
//! live paths.

use php_c2rust::zend_execute_API::*;
use std::ffi::CStr;

#[test]
fn no_request_state() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert!(!zend_is_executing());
        assert!(zend_get_executed_filename_ex().is_null());
        assert_eq!(
            CStr::from_ptr(zend_get_executed_filename())
                .to_str()
                .unwrap(),
            "[no active file]"
        );
        // lineno_override is 0 in the zeroed globals (the C default of
        // -1 is set by zend_init_executor_globals during startup, which
        // has not run); 0 is returned as-is.
        assert_eq!(zend_get_executed_lineno(), 0);
        assert!(zend_get_executed_scope().is_null());
    }
}
