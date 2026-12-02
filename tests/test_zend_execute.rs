//! Tests for the translated `Zend/zend_execute.c` (module `zend_execute`,
//! the CALL-kind VM).
//!
//! The executor only parses under clang with `-U__GNUC__` (see
//! `fixup-zend_execute.py`): without it clang pretends to be GCC 4.2,
//! the global-register VM path is disabled, but `ZEND_VM_KIND` still
//! selects HYBRID — an inconsistent configuration clang rejects. With
//! `-U__GNUC__` the kind falls through to CALL, the only VM kind
//! c2rust can translate (HYBRID needs computed goto, which Rust has no
//! equivalent for; the CALL dispatch is semantically identical).
//!
//! What is testable now: the VM kind, `zend_vm_init()` building the
//! 3,494-entry opcode-handler table, and `zend_vm_set_opcode_handler`
//! resolving a handler for an op. Actually EXECUTING code
//! (`zend_execute` / `execute_ex`) needs a compiled `zend_op_array`,
//! which needs the scanner (`zend_language_scanner.c`, not translated
//! yet) to produce — that is the next round's work, together with the
//! first end-to-end `.phpt`.

use php_c2rust::zend_execute as e;
use std::sync::Once;

static VM_INIT: Once = Once::new();
fn init_vm() {
    VM_INIT.call_once(|| unsafe { e::zend_vm_init() });
}

#[test]
fn zend_vm_kind_is_call() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert_eq!(e::zend_vm_kind(), e::ZEND_VM_KIND_CALL);
        assert_eq!(e::ZEND_VM_KIND, 1);
    }
}

#[test]
fn zend_vm_init_builds_handler_table() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        init_vm();
        // A zeroed op is opcode 0 (ZEND_NOP) with all operands UNUSED.
        let mut op: e::zend_op = std::mem::zeroed();
        assert!(e::zend_get_opcode_handler_func(&op).is_null());
        e::zend_vm_set_opcode_handler(&mut op);
        assert!(!e::zend_get_opcode_handler_func(&op).is_null());
        // ZEND_ADD (opcode 1) with UNUSED operands also resolves.
        let mut add: e::zend_op = std::mem::zeroed();
        add.opcode = 1;
        e::zend_vm_set_opcode_handler(&mut add);
        assert!(!e::zend_get_opcode_handler_func(&add).is_null());
    }
}

#[test]
fn halt_and_interrupt_ops_are_null_in_call_kind() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // C: zend_get_halt_op returns NULL unless HYBRID;
        // zend_get_interrupt_op returns NULL unless TAILCALL.
        assert!(e::zend_get_halt_op().is_null());
        assert!(e::zend_get_interrupt_op().is_null());
    }
}
