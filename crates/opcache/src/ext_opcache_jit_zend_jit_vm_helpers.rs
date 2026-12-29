//! Round 601 (JIT): zend_jit_vm_helpers.c
//! (1,427 lines, its own upstream TU) translated
//! into this module; zend_jit.c / zend_jit_ir.c /
//! zend_jit_trace.c live in
//! ext_opcache_jit_zend_jit_ir.rs, whose types,
//! measured offsets and constants this module
//! imports. JIT stays degraded-disabled behind
//! the shim gate; nothing here enables it, entry
//! points stay unwired, check_support SUCCESS
//! waits for the genuine-enable round.
//!
//! Translated (x86_64, non-ZTS, ZEND_VM_KIND=
//! HYBRID, HAVE_GCC_GLOBAL_REGS=1, as built):
//! leave_nested/leave_top/leave_func helpers,
//! copy_extra_args family, deprecated/nodiscard
//! family, undefined_long/string_key family,
//! _zend_quick_get_constant + get/check_constant
//! (1-356, 403-462); TRACE_RECORD* macros, the
//! seven trace-recording statics and the Trace
//! Linking Rules comment (536-724);
//! zend_jit_trace_execute real body replacing
//! the round-598 loud abort stub in
//! zend_alloc_shim.rs (725-1427).
//!
//! Not translated (not compiled in this build,
//! exactly as upstream): the register-variable
//! block (34-47), zend_jit_leave_func_helper_
//! tailcall (50-101, TAILCALL only), and the
//! seven counter/trace helper definitions
//! (six exported plus the static
//! trace_counter): profile/func_counter/
//! loop_counter/trace_counter/func_trace/
//! ret_trace/loop_trace (357-535,
//! #if CALL||TAILCALL; init_handlers' HYBRID
//! arm uses the hybrid stub handlers, the
//! extern declarations in the IR module stay
//! definition-less as in the C build).
//!
//! ABI: with GCC global registers the upstream
//! helpers take no execute_data/opline arguments
//! (r14/r15 carry them) and the landed IR call
//! sites call them that way, relying on in-place
//! FP/IP updates. Each exported helper is
//! therefore a #[unsafe(naked)] trampoline with
//! the upstream ABI moving r14/r15 into argument
//! registers, calling a *_impl with explicit
//! (execute_data, opline) and writing the
//! returned VmRegs pair back to r14/r15.
//! zend_jit_trace_execute instead follows the
//! Rust VM handler convention
//! fn(execute_data, opline) -> *const zend_op
//! with ZEND_VM_ENTER_BIT=1 (the C #else branch),
//! because Rust call_handler slots hold exactly
//! those pointers; see its section header.

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use ::core::ffi::{c_char, c_int, c_void};

use crate::ext_opcache_jit_zend_jit_ir::{
    executor_globals, func_fn_flags, func_scope, func_type, jit_globals, op_array_fn_flags,
    op_array_function_name, z_lval_p, z_type_p, zend_func_info,
    zend_func_info_of, zend_hash_find, zend_hash_index_find, zend_jit_halt_op,
    zend_jit_may_be_polymorphic_call, EG_CURRENT_EXECUTE_DATA_OFFSET, EG_EXCEPTION_OFFSET,
    EG_OPLINE_BEFORE_EXCEPTION_OFFSET, EG_VM_STACK_END_OFFSET, EG_VM_STACK_TOP_OFFSET,
    EG_ZEND_CONSTANTS_OFFSET, EX_CALL_OFFSET, EX_EXTRA_NAMED_PARAMS_OFFSET, EX_FUNC_OFFSET,
    EX_OPLINE_OFFSET, EX_PREV_EXECUTE_DATA_OFFSET, EX_RUN_TIME_CACHE_OFFSET,
    EX_THIS_NUM_ARGS_OFFSET, EX_THIS_OFFSET, EX_THIS_TYPE_INFO_OFFSET, FUNC_FN_FLAGS_OFFSET,
    GC_FLAGS_SHIFT, GC_INFO_MASK, GC_NOT_COLLECTABLE, GC_REFERENCE,
    HASH_FLAG_PACKED, HASH_TABLE_N_NUM_OF_ELEMENTS_OFFSET, HASH_TABLE_U_FLAGS_OFFSET,
    IS_ARRAY, IS_CONST, IS_CV, IS_NULL, IS_INDIRECT, IS_LONG, IS_OBJECT, IS_REFERENCE, IS_STRING,
    IS_TMP_VAR, IS_TRACE_INDIRECT, IS_TRACE_PACKED, IS_TRACE_REFERENCE, IS_TYPE_COLLECTABLE,
    IS_TYPE_REFCOUNTED, IS_UNDEF, IS_UNKNOWN, IS_UNUSED, IS_VAR,
    OP_ARRAY_LAST_VAR_OFFSET, OP_ARRAY_NUM_ARGS_OFFSET, OP_ARRAY_T_OFFSET,
    SIZEOF_ZEND_OBJECT, TRACE_EXTENSION_OP_ARRAY_OFFSET, TRACE_REC_FUNC_OFFSET,
    TRACE_REC_INFO_OFFSET, TRACE_REC_LEVEL_OFFSET, TRACE_REC_OP1_TYPE_OFFSET,
    TRACE_REC_OP2_TYPE_OFFSET, TRACE_REC_OP3_TYPE_OFFSET, TRACE_REC_OP_OFFSET, TRACE_REC_SIZE,
    TRACE_REC_START_OFFSET, TRACE_REC_STOP_OFFSET, ZEND_ACC_CALL_VIA_TRAMPOLINE,
    ZEND_ACC_CLOSURE, ZEND_ACC_DEPRECATED, ZEND_ACC_FAKE_CLOSURE, ZEND_ACC_HAS_TYPE_HINTS,
    ZEND_ACC_NODISCARD, ZEND_ACC_STATIC, ZEND_ASSIGN_DIM, ZEND_ASSIGN_DIM_OP, ZEND_ASSIGN_OBJ,
    ZEND_ASSIGN_OBJ_OP, ZEND_ASSIGN_OBJ_REF, ZEND_ASSIGN_STATIC_PROP,
    ZEND_ASSIGN_STATIC_PROP_OP, ZEND_ASSIGN_STATIC_PROP_REF, ZEND_CALL_ALLOCATED,
    ZEND_CALL_CLOSURE, ZEND_CALL_DYNAMIC, ZEND_CALL_FREE_EXTRA_ARGS,
    ZEND_CALL_HAS_EXTRA_NAMED_PARAMS, ZEND_CALL_HAS_SYMBOL_TABLE, ZEND_CALL_RELEASE_THIS,
    ZEND_CALL_TOP, ZEND_CALLABLE_CONVERT, ZEND_DO_FCALL, ZEND_DO_FCALL_BY_NAME, ZEND_DO_ICALL,
    ZEND_DO_UCALL, ZEND_FE_FETCH_R, ZEND_FE_FETCH_RW, ZEND_FETCH_DIM_FUNC_ARG, ZEND_FETCH_DIM_IS,
    ZEND_FETCH_DIM_R, ZEND_FETCH_DIM_RW, ZEND_FETCH_DIM_UNSET, ZEND_FETCH_DIM_W,
    ZEND_FETCH_LIST_R, ZEND_FETCH_LIST_W, ZEND_FETCH_OBJ_FUNC_ARG, ZEND_FETCH_OBJ_IS,
    ZEND_FETCH_OBJ_R, ZEND_FETCH_OBJ_W, ZEND_FETCH_REF, ZEND_FETCH_STATIC_PROP_FUNC_ARG,
    ZEND_FETCH_STATIC_PROP_IS, ZEND_FETCH_STATIC_PROP_R, ZEND_FETCH_STATIC_PROP_RW,
    ZEND_FETCH_STATIC_PROP_UNSET, ZEND_FETCH_STATIC_PROP_W, ZEND_FUNC_JIT_ON_HOT_TRACE,
    ZEND_HANDLE_EXCEPTION, ZEND_INCLUDE_OR_EVAL, ZEND_INIT_STATIC_METHOD_CALL,
    ZEND_INSTANCEOF, ZEND_INTERNAL_FUNCTION, ZEND_ISSET_ISEMPTY_DIM_OBJ,
    ZEND_ISSET_ISEMPTY_PROP_OBJ, ZEND_ISSET_ISEMPTY_STATIC_PROP, ZEND_JIT_EXIT_CLOSURE_CALL,
    ZEND_JIT_EXIT_METHOD_CALL, ZEND_JIT_EXIT_POLYMORPHISM, ZEND_JIT_TRACE_BACK,
    ZEND_JIT_TRACE_BAD_ROOT_SLOTS, ZEND_JIT_TRACE_BLACKLISTED, ZEND_JIT_TRACE_DO_ICALL,
    ZEND_JIT_TRACE_END, ZEND_JIT_TRACE_ENTER, ZEND_JIT_TRACE_FAKE_INIT_CALL,
    ZEND_JIT_TRACE_INIT_CALL, ZEND_JIT_TRACE_JITED, ZEND_JIT_TRACE_MAX_RET_DEPTH,
    ZEND_JIT_TRACE_OP1_TYPE, ZEND_JIT_TRACE_OP2_TYPE, ZEND_JIT_TRACE_RETURN_VALUE_USED,
    ZEND_JIT_TRACE_START, ZEND_JIT_TRACE_START_ENTER, ZEND_JIT_TRACE_START_LOOP,
    ZEND_JIT_TRACE_START_REC_SIZE, ZEND_JIT_TRACE_START_RETURN, ZEND_JIT_TRACE_START_SIDE,
    ZEND_JIT_TRACE_UNSUPPORTED, ZEND_JIT_TRACE_VAL_INFO, ZEND_JIT_TRACE_VM, ZEND_NEW,
    ZEND_POST_DEC_OBJ, ZEND_POST_INC_OBJ, ZEND_PRE_DEC_OBJ, ZEND_PRE_INC_OBJ, ZEND_ROPE_ADD,
    ZEND_ROPE_END, ZEND_USER_FUNCTION, ZEND_YIELD, ZEND_YIELD_FROM, HashTable,
    zend_class_entry, zend_constant, zend_execute_data, zend_function,
    zend_jit_op_array_trace_extension, zend_jit_trace_rec, zend_jit_trace_stop, zend_long,
    zend_op, zend_op_array, zend_op_trace_info, zend_property_info, zend_string, zend_ulong,
    znode_op, zval,
};

// ===== part A: zend_jit_vm_helpers.c:1-356 + 403-462 =====

// ---- new constants (measured 2026-12-25 against the
// ---- php-src headers; probe tmp/r601/probe_offsets.c)

// E_WARNING (zend_errors.h:24): (1<<1).
pub const E_WARNING: c_int = 1 << 1;
// CONST_DEPRECATED / CONST_RECURSIVE
// (zend_constants.h:28,31).
pub const CONST_DEPRECATED: u32 = 1 << 2;
pub const CONST_RECURSIVE: u32 = 1 << 4;
// IS_CONSTANT_UNQUALIFIED_IN_NAMESPACE
// (zend_compile.h:1141).
pub const IS_CONSTANT_UNQUALIFIED_IN_NAMESPACE: u32 = 0x800;
// Z_TYPE_FLAGS_SHIFT (zend_types.h:737).
pub const Z_TYPE_FLAGS_SHIFT: u32 = 8;
// offsetof(zend_execute_data, symbol_table).
pub const EX_SYMBOL_TABLE_OFFSET: usize = 56;
// offsetof(zend_executor_globals, vm_stack).
pub const EG_VM_STACK_OFFSET: usize = 496;

extern "C" {
    fn zend_clean_and_cache_symbol_table(symbol_table: *mut HashTable);
    fn zend_free_extra_named_params(extra_named_params: *mut HashTable);
    fn zend_throw_exception_internal(exception: *mut c_void);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_deprecated_function(fbc: *const zend_function);
    fn zend_nodiscard_function(fbc: *const zend_function);
    fn zend_deprecated_constant(c: *const zend_constant, constant_name: *const zend_string);
    fn zend_error(level: c_int, format: *const c_char, ...);
    fn zend_throw_error(exception_ce: *mut c_void, format: *const c_char, ...);
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn _zend_handle_numeric_str_ex(
        key: *const c_char,
        length: usize,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zend_objects_store_del(obj: *mut c_void);
    fn gc_possible_root(p: *mut c_void);
    fn rc_dtor_func(p: *mut c_void);
    fn _efree(ptr: *mut c_void);
}

/// The (execute_data, opline) pair the GCC global
/// registers carry across a helper call. Inner impls
/// return it; naked trampolines write it back to
/// r14/r15. SysV returns it in rax:rdx.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VmRegs {
    pub execute_data: *mut zend_execute_data,
    pub opline: *const zend_op,
}

// ---- raw field access at measured offsets ----

pub(crate) unsafe fn eg_read_ptr(offset: usize) -> *mut c_void {
    *((&raw const executor_globals as *const u8).add(offset) as *const *mut c_void)
}
pub(crate) unsafe fn eg_write_ptr(offset: usize, value: *mut c_void) {
    *((&raw mut executor_globals as *mut u8).add(offset) as *mut *mut c_void) = value;
}
pub(crate) unsafe fn ex_read_ptr(execute_data: *mut zend_execute_data, offset: usize) -> *mut c_void {
    *((execute_data as *const u8).add(offset) as *const *mut c_void)
}
unsafe fn ex_read_u32(execute_data: *mut zend_execute_data, offset: usize) -> u32 {
    *((execute_data as *const u8).add(offset) as *const u32)
}

/// EX(opline) read.
unsafe fn ex_opline(execute_data: *mut zend_execute_data) -> *const zend_op {
    ex_read_ptr(execute_data, EX_OPLINE_OFFSET) as *const zend_op
}

/// EX_VAR(n) (zend_compile.h:735): (zval*)((char*)ex + n).
pub(crate) unsafe fn ex_var(execute_data: *mut zend_execute_data, n: u32) -> *mut zval {
    (execute_data as *mut u8).offset(n as i32 as isize) as *mut zval
}

/// EX_VAR_NUM(n) (zend_compile.h:736):
/// ((zval*)ex) + (ZEND_CALL_FRAME_SLOT + n), slot = 5
/// (sizeof(zend_execute_data) 80 / sizeof(zval) 16).
/// n is int upstream; copy_extra_args passes
/// first_extra_arg - 1, which is -1 when num_args is 0.
unsafe fn ex_var_num(execute_data: *mut zend_execute_data, n: i32) -> *mut zval {
    (execute_data as *mut zval).offset(5 + n as isize)
}

/// RT_CONSTANT(opline, node) (zend_compile.h:820,
/// non-abs form): (zval*)((char*)opline +
/// (int32_t)node.constant).
pub(crate) unsafe fn rt_constant(opline: *const zend_op, node: znode_op) -> *mut zval {
    (opline as *const u8).offset(node.constant as i32 as isize) as *mut zval
}

/// ZVAL_UNDEF(z) / ZVAL_NULL(z): Z_TYPE_INFO_P(z) = type
/// (zend_types.h:1099-1106). The value word is left
/// untouched, exactly as upstream.
pub(crate) unsafe fn zval_set_type_info(z: *mut zval, type_info: u32) {
    (*z).u1.type_info = type_info;
}

// ---- static-inline expansions (no upstream symbol) ----

/// GC_DELREF(obj) (zend_types.h:743,1401-1405):
/// --refcount, return the new value.
pub(crate) unsafe fn gc_delref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    debug_assert!(*refcount > 0);
    *refcount -= 1;
    *refcount
}

/// GC_MAY_LEAK(ref) (zend_gc.h:84-86):
/// (GC_TYPE_INFO(ref) & (GC_INFO_MASK |
/// (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT))) == 0,
/// GC_TYPE_INFO at gc.u.type_info, offset 4.
unsafe fn gc_may_leak(p: *mut c_void) -> bool {
    let type_info = *((p as *const u8).add(4) as *const u32);
    type_info & (GC_INFO_MASK | (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT)) == 0
}

/// OBJ_RELEASE(obj) = zend_object_release
/// (zend_objects_API.h:45,74-81).
unsafe fn obj_release(obj: *mut c_void) {
    if gc_delref(obj) == 0 {
        zend_objects_store_del(obj);
    } else if gc_may_leak(obj) {
        gc_possible_root(obj);
    }
}

/// gc_check_possible_root (zend_gc.h:88-102).
/// zend_reference.val is at offset 8 (measured).
unsafe fn gc_check_possible_root(mut ref_: *mut c_void) {
    let type_info = *((ref_ as *const u8).add(4) as *const u32);
    if type_info == GC_REFERENCE {
        let zv = (ref_ as *mut u8).add(8) as *mut zval;
        // Z_COLLECTABLE_P(zv): type_flags &
        // IS_TYPE_COLLECTABLE.
        if php_zend_type_core::flags_are_clear((*zv).u1.v.type_flags, IS_TYPE_COLLECTABLE) {
            return;
        }
        ref_ = (*zv).value.ptr;
    }
    if gc_may_leak(ref_) {
        gc_possible_root(ref_);
    }
}

/// i_zval_ptr_dtor (zend_variables.h:40-50).
/// Z_REFCOUNTED_P is php_zend_type_core::value_is_nonzero(type_flags) (zend_types.h:972,
/// the #if 1 form), not just the refcounted bit.
unsafe fn i_zval_ptr_dtor(zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags) {
        let ref_ = (*zval_ptr).value.ptr;
        if gc_delref(ref_) == 0 {
            rc_dtor_func(ref_);
        } else {
            gc_check_possible_root(ref_);
        }
    }
}

/// zval_ptr_dtor_nogc (zend_variables.h:33-38).
unsafe fn zval_ptr_dtor_nogc(zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags) && gc_delref((*zval_ptr).value.ptr) == 0 {
        rc_dtor_func((*zval_ptr).value.ptr);
    }
}

/// zend_vm_stack_free_extra_args_ex
/// (zend_execute.h:380-391). count is uint32_t
/// upstream; the do-while runs at least once when the
/// flag is set, as in C.
unsafe fn zend_vm_stack_free_extra_args_ex(call_info: u32, call: *mut zend_execute_data) {
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_FREE_EXTRA_ARGS) {
        let func = ex_read_ptr(call, EX_FUNC_OFFSET) as *const zend_op_array;
        let mut count: u32 = ex_read_u32(call, EX_THIS_NUM_ARGS_OFFSET)
            .wrapping_sub(*((func as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET) as *const u32));
        // ZEND_CALL_VAR_NUM(call, last_var + T): last_var
        // is int, T is uint32_t; the sum is uint32_t in C
        // and converts back to int for the macro.
        let last_var = *((func as *const u8).add(OP_ARRAY_LAST_VAR_OFFSET) as *const i32);
        let t = *((func as *const u8).add(OP_ARRAY_T_OFFSET) as *const u32);
        let mut p = ex_var_num(call, (last_var as u32).wrapping_add(t) as i32);
        loop {
            i_zval_ptr_dtor(p);
            p = p.add(1);
            count = count.wrapping_sub(1);
            if php_zend_type_core::value_is_zero(count) {
                break;
            }
        }
    }
}

/// zend_vm_stack_free_args (zend_execute.h:397-409).
unsafe fn zend_vm_stack_free_args(call: *mut zend_execute_data) {
    let mut num_args: u32 = ex_read_u32(call, EX_THIS_NUM_ARGS_OFFSET);
    if php_zend_type_core::value_is_positive(num_args) {
        // ZEND_CALL_ARG(call, 1) == EX_VAR_NUM(call, 0).
        let mut p = ex_var_num(call, 0);
        loop {
            zval_ptr_dtor_nogc(p);
            p = p.add(1);
            num_args -= 1;
            if php_zend_type_core::value_is_zero(num_args) {
                break;
            }
        }
    }
}

/// zend_vm_stack_free_call_frame_ex
/// (zend_execute.h:411-429). zend_vm_stack fields:
/// top@0, end@8, prev@16 (measured).
/// ZEND_ASSERT_VM_STACK_GLOBAL is a debug-only stack
/// consistency assert upstream; not reproduced (it has
/// no release-build effect and the IR module likewise
/// omits it).
unsafe fn zend_vm_stack_free_call_frame_ex(call_info: u32, call: *mut zend_execute_data) {
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_ALLOCATED) {
        let p = eg_read_ptr(EG_VM_STACK_OFFSET);
        let prev = *((p as *const u8).add(16) as *const *mut c_void);
        eg_write_ptr(
            EG_VM_STACK_TOP_OFFSET,
            *((prev as *const u8).add(0) as *const *mut c_void),
        );
        eg_write_ptr(
            EG_VM_STACK_END_OFFSET,
            *((prev as *const u8).add(8) as *const *mut c_void),
        );
        eg_write_ptr(EG_VM_STACK_OFFSET, prev);
        _efree(p);
    } else {
        eg_write_ptr(EG_VM_STACK_TOP_OFFSET, call as *mut c_void);
    }
}

/// zend_vm_stack_free_call_frame (zend_execute.h:
/// 431-434): ZEND_CALL_INFO(call) is This.u1.type_info.
unsafe fn zend_vm_stack_free_call_frame(call: *mut zend_execute_data) {
    zend_vm_stack_free_call_frame_ex(ex_read_u32(call, EX_THIS_TYPE_INFO_OFFSET), call);
}

/// ZEND_CLOSURE_OBJECT(func) (zend_closures.h:28-29):
/// (zend_object*)((char*)func - sizeof(zend_object)).
unsafe fn closure_object(func: *mut c_void) -> *mut c_void {
    (func as *mut u8).sub(SIZEOF_ZEND_OBJECT) as *mut c_void
}

// ============================================================
// zend_jit_leave_nested_func_helper (103-144)
// ============================================================

pub unsafe extern "C" fn zend_jit_leave_nested_func_helper_impl(
    mut execute_data: *mut zend_execute_data,
    mut opline: *const zend_op,
    call_info: u32,
) -> VmRegs {
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_HAS_SYMBOL_TABLE) {
        zend_clean_and_cache_symbol_table(
            ex_read_ptr(execute_data, EX_SYMBOL_TABLE_OFFSET) as *mut HashTable,
        );
    }

    zend_vm_stack_free_extra_args_ex(call_info, execute_data);
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_RELEASE_THIS) {
        // OBJ_RELEASE(Z_OBJ(execute_data->This))
        obj_release(ex_read_ptr(execute_data, EX_THIS_OFFSET));
    } else if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_CLOSURE) {
        obj_release(closure_object(ex_read_ptr(
            execute_data,
            EX_FUNC_OFFSET,
        )));
    }
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS) {
        zend_free_extra_named_params(
            ex_read_ptr(execute_data, EX_EXTRA_NAMED_PARAMS_OFFSET) as *mut HashTable,
        );
    }

    let old_execute_data = execute_data;
    execute_data = ex_read_ptr(execute_data, EX_PREV_EXECUTE_DATA_OFFSET)
        as *mut zend_execute_data;
    zend_vm_stack_free_call_frame_ex(call_info, old_execute_data);

    if !eg_read_ptr(EG_EXCEPTION_OFFSET).is_null() {
        let old_opline = ex_opline(execute_data);
        zend_throw_exception_internal(::core::ptr::null_mut());
        if (*old_opline).result_type != IS_UNDEF {
            zval_ptr_dtor(ex_var(execute_data, (*old_opline).result.var));
        }
        // HAVE_GCC_GLOBAL_REGS arm: no return value and
        // opline is left as the caller set it (upstream
        // quirk; the tailcall variant at 85 reloads it
        // from EG(current_execute_data), this one does
        // not).
    } else {
        // EX(opline)++; opline = EX(opline);
        let next = ex_opline(execute_data).add(1);
        *((execute_data as *mut u8).add(EX_OPLINE_OFFSET) as *mut *const zend_op) = next;
        opline = next;
    }
    VmRegs {
        execute_data,
        opline,
    }
}

/// Upstream ABI: void (uint32_t call_info), with
/// execute_data/opline in r14/r15.
#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_leave_nested_func_helper(_call_info: u32) {
    ::core::arch::naked_asm!(
        "mov edx, edi",
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "mov r14, rax",
        "mov r15, rdx",
        "ret",
        impl_ = sym zend_jit_leave_nested_func_helper_impl,
    );
}

// ============================================================
// zend_jit_leave_top_func_helper (146-166)
// ============================================================

pub unsafe extern "C" fn zend_jit_leave_top_func_helper_impl(
    execute_data: *mut zend_execute_data,
    _opline: *const zend_op,
    call_info: u32,
) -> VmRegs {
    if call_info & (ZEND_CALL_HAS_SYMBOL_TABLE | ZEND_CALL_FREE_EXTRA_ARGS) != 0 {
        if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_HAS_SYMBOL_TABLE) {
            zend_clean_and_cache_symbol_table(
                ex_read_ptr(execute_data, EX_SYMBOL_TABLE_OFFSET) as *mut HashTable,
            );
        }
        zend_vm_stack_free_extra_args_ex(call_info, execute_data);
    }
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS) {
        zend_free_extra_named_params(
            ex_read_ptr(execute_data, EX_EXTRA_NAMED_PARAMS_OFFSET) as *mut HashTable,
        );
    }
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_CLOSURE) {
        obj_release(closure_object(ex_read_ptr(
            execute_data,
            EX_FUNC_OFFSET,
        )));
    }
    // No ZEND_CALL_RELEASE_THIS arm here, unlike the
    // nested variant (upstream asymmetry, kept).
    // HAVE_GCC_GLOBAL_REGS arm:
    // execute_data = EG(current_execute_data);
    // opline = zend_jit_halt_op;
    VmRegs {
        execute_data: eg_read_ptr(EG_CURRENT_EXECUTE_DATA_OFFSET) as *mut zend_execute_data,
        opline: zend_jit_halt_op,
    }
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_leave_top_func_helper(_call_info: u32) {
    ::core::arch::naked_asm!(
        "mov edx, edi",
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "mov r14, rax",
        "mov r15, rdx",
        "ret",
        impl_ = sym zend_jit_leave_top_func_helper_impl,
    );
}

// ============================================================
// zend_jit_leave_func_helper (168-177)
// ============================================================

pub unsafe extern "C" fn zend_jit_leave_func_helper_impl(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) -> VmRegs {
    // EX_CALL_INFO(): This.u1.type_info.
    let call_info: u32 = ex_read_u32(execute_data, EX_THIS_TYPE_INFO_OFFSET);
    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_TOP) {
        zend_jit_leave_top_func_helper_impl(execute_data, opline, call_info)
    } else {
        zend_jit_leave_nested_func_helper_impl(execute_data, opline, call_info)
    }
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_leave_func_helper() {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "mov r14, rax",
        "mov r15, rdx",
        "ret",
        impl_ = sym zend_jit_leave_func_helper_impl,
    );
}

// ============================================================
// zend_jit_copy_extra_args_helper_ex (179-223, static)
// zend_jit_copy_extra_args_helper (225-228)
// zend_jit_copy_extra_args_helper_no_skip_recv (230-233)
// ============================================================

pub unsafe extern "C" fn zend_jit_copy_extra_args_helper_ex_impl(
    execute_data: *mut zend_execute_data,
    mut opline: *const zend_op,
    skip_recv: bool,
) -> VmRegs {
    // zend_op_array *op_array = &EX(func)->op_array
    // (op_array is at offset 0 of zend_function).
    let op_array = ex_read_ptr(execute_data, EX_FUNC_OFFSET) as *const zend_op_array;
    let fn_flags = *((op_array as *const u8).add(FUNC_FN_FLAGS_OFFSET) as *const u32);

    if php_zend_type_core::flags_are_clear(fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE) {
        let first_extra_arg: u32 =
            *((op_array as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET) as *const u32);
        // EX_NUM_ARGS(): This.u2.num_args.
        let num_args: u32 = ex_read_u32(execute_data, EX_THIS_NUM_ARGS_OFFSET);
        let mut type_flags: u32 = 0;

        if skip_recv && php_zend_type_core::flags_are_clear(fn_flags, ZEND_ACC_HAS_TYPE_HINTS) {
            // Skip useless ZEND_RECV and ZEND_RECV_INIT
            // opcodes. Only the global opline advances;
            // EX(opline) is not updated (upstream).
            opline = opline.add(first_extra_arg as usize);
        }

        // Move extra args into separate array after all
        // CV and TMP vars. Pointer arithmetic is signed
        // in C once the uint32_t differences convert;
        // keep the same values via i64 offsets. The
        // do-while loops assume at least one extra arg,
        // exactly as upstream (callers guarantee
        // num_args > first_extra_arg).
        let end = ex_var_num(execute_data, first_extra_arg.wrapping_sub(1) as i32);
        let mut src = end.offset(num_args.wrapping_sub(first_extra_arg) as i32 as isize);
        let last_var = *((op_array as *const u8).add(OP_ARRAY_LAST_VAR_OFFSET) as *const i32);
        let t = *((op_array as *const u8).add(OP_ARRAY_T_OFFSET) as *const u32);
        let mut dst = src.offset(
            (last_var as i64 + t as i64 - first_extra_arg as i64) as isize,
        );
        if src != dst {
            loop {
                type_flags |= (*src).u1.type_info;
                // ZVAL_COPY_VALUE(dst, src): value word +
                // type_info, u2 not copied
                // (zend_types.h:1459-1467, 64-bit form).
                (*dst).value.ptr = (*src).value.ptr;
                (*dst).u1.type_info = (*src).u1.type_info;
                zval_set_type_info(src, IS_UNDEF as u32);
                src = src.sub(1);
                dst = dst.sub(1);
                if src == end {
                    break;
                }
            }
            if type_flags & ((IS_TYPE_REFCOUNTED as u32) << Z_TYPE_FLAGS_SHIFT) != 0 {
                // ZEND_ADD_CALL_FLAG(execute_data,
                // ZEND_CALL_FREE_EXTRA_ARGS)
                let slot = (execute_data as *mut u8).add(EX_THIS_TYPE_INFO_OFFSET) as *mut u32;
                *slot |= ZEND_CALL_FREE_EXTRA_ARGS;
            }
        } else {
            loop {
                if php_zend_type_core::value_is_nonzero((*src).u1.v.type_flags) {
                    let slot =
                        (execute_data as *mut u8).add(EX_THIS_TYPE_INFO_OFFSET) as *mut u32;
                    *slot |= ZEND_CALL_FREE_EXTRA_ARGS;
                    break;
                }
                src = src.sub(1);
                if src == end {
                    break;
                }
            }
        }
    }

    VmRegs {
        execute_data,
        opline,
    }
}

pub unsafe extern "C" fn zend_jit_copy_extra_args_helper_impl(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) -> VmRegs {
    zend_jit_copy_extra_args_helper_ex_impl(execute_data, opline, true)
}

pub unsafe extern "C" fn zend_jit_copy_extra_args_helper_no_skip_recv_impl(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) -> VmRegs {
    zend_jit_copy_extra_args_helper_ex_impl(execute_data, opline, false)
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_copy_extra_args_helper() {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "mov r14, rax",
        "mov r15, rdx",
        "ret",
        impl_ = sym zend_jit_copy_extra_args_helper_impl,
    );
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_copy_extra_args_helper_no_skip_recv() {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "mov r14, rax",
        "mov r15, rdx",
        "ret",
        impl_ = sym zend_jit_copy_extra_args_helper_no_skip_recv_impl,
    );
}

// ============================================================
// zend_jit_deprecated_helper (235-261)
// zend_jit_nodiscard_helper (263-289)
// zend_jit_deprecated_nodiscard_helper (291-309)
// OPLINE_D is void under GCC global regs: the call
// frame pointer travels in opline (r15), execute_data
// (r14) is the caller frame EX_VAR is relative to.
// ============================================================

/// Shared body shape of the deprecated/nodiscard
/// helpers; upstream duplicates it, the only difference
/// is which zend_*_function is called. Kept as one
/// local fn with the callee passed in; observable
/// behavior is identical.
unsafe fn deprecated_nodiscard_common(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
    check: unsafe extern "C" fn(*const zend_function),
) -> bool {
    let call = opline as *mut zend_execute_data;
    let fbc = ex_read_ptr(call, EX_FUNC_OFFSET) as *const zend_function;

    check(fbc);

    if !eg_read_ptr(EG_EXCEPTION_OFFSET).is_null() {
        let opline = eg_read_ptr(EG_OPLINE_BEFORE_EXCEPTION_OFFSET) as *const zend_op;
        // RETURN_VALUE_USED(opline): result_type !=
        // IS_UNUSED.
        if php_zend_type_core::ptr_is_present(opline.is_null()) && (*opline).result_type != IS_UNUSED {
            zval_set_type_info(ex_var(execute_data, (*opline).result.var), IS_UNDEF as u32);
        }

        zend_vm_stack_free_args(call);

        if php_zend_type_core::flags_any_set(ex_read_u32(call, EX_THIS_TYPE_INFO_OFFSET), ZEND_CALL_RELEASE_THIS) {
            obj_release(ex_read_ptr(call, EX_THIS_OFFSET));
        }

        zend_vm_stack_free_call_frame(call);
        return false;
    }
    true
}

pub unsafe extern "C" fn zend_jit_deprecated_helper_impl(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) -> bool {
    deprecated_nodiscard_common(execute_data, opline, zend_deprecated_function)
}

pub unsafe extern "C" fn zend_jit_nodiscard_helper_impl(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) -> bool {
    deprecated_nodiscard_common(execute_data, opline, zend_nodiscard_function)
}

pub unsafe extern "C" fn zend_jit_deprecated_nodiscard_helper_impl(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) -> bool {
    let call = opline as *mut zend_execute_data;
    let fbc = ex_read_ptr(call, EX_FUNC_OFFSET) as *const zend_function;

    // fn_flags is re-read for the second test, as in C
    // (the first helper may have run user error
    // handlers; if it returned false the frame is gone
    // and we have already returned).
    if *((fbc as *const u8).add(FUNC_FN_FLAGS_OFFSET) as *const u32) & ZEND_ACC_DEPRECATED != 0
    {
        if !zend_jit_deprecated_helper_impl(execute_data, opline) {
            return false;
        }
    }

    if *((fbc as *const u8).add(FUNC_FN_FLAGS_OFFSET) as *const u32) & ZEND_ACC_NODISCARD != 0
    {
        if !zend_jit_nodiscard_helper_impl(execute_data, opline) {
            return false;
        }
    }

    true
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_deprecated_helper() -> bool {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_deprecated_helper_impl,
    );
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_nodiscard_helper() -> bool {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_nodiscard_helper_impl,
    );
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_deprecated_nodiscard_helper() -> bool {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "mov rsi, r15",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_deprecated_nodiscard_helper_impl,
    );
}

// ============================================================
// zend_jit_undefined_long_key (311-325)
// zend_jit_undefined_long_key_ex (327-334)
// zend_jit_undefined_string_key (336-355)
// EXECUTE_DATA_D is void: execute_data is r14,
// opline comes from EX(opline).
// ZEND_LONG_FMT is "%ld" (zend_long.h:58, PRId64).
// ============================================================

pub unsafe extern "C" fn zend_jit_undefined_long_key_impl(execute_data: *mut zend_execute_data) {
    let opline = ex_opline(execute_data);
    let result = ex_var(execute_data, (*opline).result.var);
    let dim: *mut zval = if (*opline).op2_type == IS_CONST {
        rt_constant(opline, (*opline).op2)
    } else {
        ex_var(execute_data, (*opline).op2.var)
    };
    debug_assert!((*dim).u1.v.type_ == IS_LONG);
    zend_error(
        E_WARNING,
        c"Undefined array key %ld".as_ptr(),
        (*dim).value.lval,
    );
    zval_set_type_info(result, IS_NULL as u32);
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_undefined_long_key() {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_undefined_long_key_impl,
    );
}

pub unsafe extern "C" fn zend_jit_undefined_long_key_ex_impl(
    key: zend_long,
    execute_data: *mut zend_execute_data,
) {
    let opline = ex_opline(execute_data);
    let result = ex_var(execute_data, (*opline).result.var);

    zend_error(E_WARNING, c"Undefined array key %ld".as_ptr(), key);
    zval_set_type_info(result, IS_NULL as u32);
}

/// Upstream ABI: void (zend_long key); execute_data in
/// r14 becomes the impl's second argument.
#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_undefined_long_key_ex(_key: zend_long) {
    ::core::arch::naked_asm!(
        "mov rsi, r14",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_undefined_long_key_ex_impl,
    );
}

/// _zend_handle_numeric_str (zend_hash.h:436-451,
/// static inline) around the exported _ex.
unsafe fn zend_handle_numeric_str(
    key: *const c_char,
    length: usize,
    idx: *mut zend_ulong,
) -> bool {
    let mut tmp = key;
    if *tmp as u8 > b'9' {
        return false;
    } else if (*tmp as u8) < b'0' {
        if *tmp as u8 != b'-' {
            return false;
        }
        tmp = tmp.add(1);
        if *tmp as u8 > b'9' || (*tmp as u8) < b'0' {
            return false;
        }
    }
    _zend_handle_numeric_str_ex(key, length, idx)
}

pub unsafe extern "C" fn zend_jit_undefined_string_key_impl(execute_data: *mut zend_execute_data) {
    let opline = ex_opline(execute_data);
    let result = ex_var(execute_data, (*opline).result.var);
    let dim: *mut zval = if (*opline).op2_type == IS_CONST {
        rt_constant(opline, (*opline).op2)
    } else {
        ex_var(execute_data, (*opline).op2.var)
    };
    debug_assert!((*dim).u1.v.type_ == IS_STRING);
    // Z_STR_P(dim); zend_string len@16, val@24
    // (measured).
    let str_ = (*dim).value.ptr as *const zend_string;
    let mut lval: zend_ulong = 0;
    // ZEND_HANDLE_NUMERIC(Z_STR_P(dim), lval)
    if zend_handle_numeric_str(
        (str_ as *const u8).add(24) as *const c_char,
        *((str_ as *const u8).add(16) as *const usize),
        &raw mut lval,
    ) {
        zend_error(
            E_WARNING,
            c"Undefined array key %ld".as_ptr(),
            lval as zend_long,
        );
    } else {
        zend_error(
            E_WARNING,
            c"Undefined array key \"%s\"".as_ptr(),
            (str_ as *const u8).add(24) as *const c_char,
        );
    }
    zval_set_type_info(result, IS_NULL as u32);
}

#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_undefined_string_key() {
    ::core::arch::naked_asm!(
        "mov rdi, r14",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_undefined_string_key_impl,
    );
}

// ============================================================
// _zend_quick_get_constant (403-451, static inline)
// zend_jit_get_constant (453-456)
// zend_jit_check_constant (458-461)
// execute_data is the r14 global in C (the
// EG(current_execute_data) declaration is the
// non-global-regs arm); the trampolines pass r14 in.
// ============================================================

pub unsafe extern "C" fn zend_quick_get_constant_impl(
    execute_data: *mut zend_execute_data,
    mut key: *const zval,
    flags: u32,
    check_defined_only: c_int,
) -> *mut zend_constant {
    let opline = ex_opline(execute_data);
    let mut c: *mut zend_constant = ::core::ptr::null_mut();

    // Null/true/false are resolved during compilation,
    // so don't check for them here. (upstream comment)
    // EG(zend_constants) is the HashTable* at
    // executor_globals + 472; Z_STR_P(key) is
    // key->value.ptr.
    let zend_constants = eg_read_ptr(EG_ZEND_CONSTANTS_OFFSET) as *const HashTable;
    let mut zv = zend_hash_find_known_hash(zend_constants, (*key).value.ptr as *const zend_string);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        c = (*zv).value.ptr as *mut zend_constant;
    } else if php_zend_type_core::flags_any_set(flags, IS_CONSTANT_UNQUALIFIED_IN_NAMESPACE) {
        key = key.add(1);
        zv = zend_hash_find_known_hash(zend_constants, (*key).value.ptr as *const zend_string);
        if php_zend_type_core::ptr_is_present(zv.is_null()) {
            c = (*zv).value.ptr as *mut zend_constant;
        }
    }

    // CACHE_PTR(opline->extended_value, ptr)
    // (zend_execute.h:530-533):
    // ((void**)((char*)EX(run_time_cache) + num))[0] = ptr
    // The slot address is recomputed at each store, as
    // in C, not hoisted across the possible throw /
    // deprecation handler below.
    unsafe fn cache_ptr(
        execute_data: *mut zend_execute_data,
        opline: *const zend_op,
        ptr: *mut c_void,
    ) {
        let slot = (ex_read_ptr(execute_data, EX_RUN_TIME_CACHE_OFFSET) as *mut u8)
            .add((*opline).extended_value as usize) as *mut *mut c_void;
        *slot = ptr;
    }

    if php_zend_type_core::ptr_is_absent(c.is_null()) {
        if php_zend_type_core::value_is_zero(check_defined_only) {
            // Z_STRVAL_P(RT_CONSTANT(opline, opline->op2)):
            // zend_string val@24.
            let name_zv = rt_constant(opline, (*opline).op2);
            zend_throw_error(
                ::core::ptr::null_mut(),
                c"Undefined constant \"%s\"".as_ptr(),
                ((*name_zv).value.ptr as *const u8).add(24) as *const c_char,
            );
            zval_set_type_info(
                ex_var(execute_data, (*opline).result.var),
                IS_UNDEF as u32,
            );
        }
        // ENCODE_SPECIAL_CACHE_NUM(zend_hash_num_elements(
        // EG(zend_constants))): ((num << 1) | CACHE_SPECIAL);
        // zend_hash_num_elements is ht->nNumOfElements
        // (static inline, zend_hash.h), read at +28. The
        // count is re-read here, after the possible
        // throw, as in C.
        let num = *((zend_constants as *const u8).add(HASH_TABLE_N_NUM_OF_ELEMENTS_OFFSET)
            as *const u32);
        cache_ptr(execute_data, opline, (((num as usize) << 1) | 1) as *mut c_void);
        return ::core::ptr::null_mut();
    }

    if php_zend_type_core::value_is_zero(check_defined_only) {
        // ZEND_CONSTANT_FLAGS(c) is
        // c->value.u2.constant_flags & 0xff
        // (zend_constants.h:51-52); the u2 word is at
        // offset 12 in the constant's value zval.
        let constant_flags = (c as *mut u8).add(12) as *mut u32;
        if php_zend_type_core::flags_any_set(*constant_flags & 0xff, CONST_DEPRECATED) {
            // CONST_IS_RECURSIVE(c): unmasked flags &
            // CONST_RECURSIVE.
            if php_zend_type_core::flags_are_clear(*constant_flags, CONST_RECURSIVE) {
                *constant_flags |= CONST_RECURSIVE; // CONST_PROTECT_RECURSION
                // c->name at offset 16 (measured).
                zend_deprecated_constant(
                    c,
                    *((c as *const u8).add(16) as *const *const zend_string),
                );
                *constant_flags &= !CONST_RECURSIVE; // CONST_UNPROTECT_RECURSION
                if !eg_read_ptr(EG_EXCEPTION_OFFSET).is_null() {
                    zval_set_type_info(
                        ex_var(execute_data, (*opline).result.var),
                        IS_UNDEF as u32,
                    );
                    return ::core::ptr::null_mut();
                }
            }
            // Deprecated constants are returned WITHOUT
            // caching, recursive or not (upstream quirk,
            // kept).
            return c;
        }
    }

    cache_ptr(execute_data, opline, c as *mut c_void);
    c
}

pub unsafe extern "C" fn zend_jit_get_constant_impl(
    execute_data: *mut zend_execute_data,
    key: *const zval,
    flags: u32,
) -> *mut zend_constant {
    zend_quick_get_constant_impl(execute_data, key, flags, 0)
}

pub unsafe extern "C" fn zend_jit_check_constant_impl(
    execute_data: *mut zend_execute_data,
    key: *const zval,
) -> *mut zend_constant {
    zend_quick_get_constant_impl(execute_data, key, 0, 1)
}

/// Upstream ABI: zend_constant* (const zval *key,
/// uint32_t flags); execute_data in r14.
#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_get_constant(
    _key: *const zval,
    _flags: u32,
) -> *mut zend_constant {
    ::core::arch::naked_asm!(
        "mov edx, esi",
        "mov rsi, rdi",
        "mov rdi, r14",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_get_constant_impl,
    );
}

/// Upstream ABI: zend_constant* (const zval *key);
/// execute_data in r14.
#[no_mangle]
#[unsafe(naked)]
pub extern "C" fn zend_jit_check_constant(_key: *const zval) -> *mut zend_constant {
    ::core::arch::naked_asm!(
        "mov rsi, rdi",
        "mov rdi, r14",
        "sub rsp, 8",
        "call {impl_}",
        "add rsp, 8",
        "ret",
        impl_ = sym zend_jit_check_constant_impl,
    );
}

// ===== part B: zend_jit_vm_helpers.c:536-724 =====

// New constants (probed, see header).
pub const ZEND_ACC_NEVER_CACHE: u32 = 1 << 19;
pub const ZEND_CALL_JIT_RESERVED: u32 = 1 << 29;
// #define ZEND_CALL_MEGAMORPHIC ZEND_CALL_JIT_RESERVED
// (zend_jit_vm_helpers.c:629)
pub const ZEND_CALL_MEGAMORPHIC: u32 = ZEND_CALL_JIT_RESERVED;
pub const ZEND_JIT_TRACE_FAKE_LEVEL_SHIFT: u32 = 16;
// offsetof(zend_function, common.prop_info) (probed).
pub const FUNC_PROP_INFO_OFFSET: usize = 80;

// trace_buffer[idx] as a byte pointer: 16-byte record
// stride (TRACE_REC_SIZE), never trace_buffer.add(idx) --
// the zend_jit_trace_rec view is 32 bytes, the real record
// is 16. idx is c_int; the offset is computed in isize so
// a negative idx addresses before the buffer as in C.
unsafe fn vmh_trace_rec_at(
    trace_buffer: *mut zend_jit_trace_rec,
    idx: c_int,
) -> *mut u8 {
    (trace_buffer as *mut u8).offset(idx as isize * TRACE_REC_SIZE as isize)
}

// &trace_buffer[idx].ptr (the ptr/func/op_array/opline
// union member at TRACE_REC_FUNC_OFFSET).
unsafe fn vmh_trace_rec_ptr_slot(
    trace_buffer: *mut zend_jit_trace_rec,
    idx: c_int,
) -> *mut *const c_void {
    vmh_trace_rec_at(trace_buffer, idx).add(TRACE_REC_FUNC_OFFSET)
        as *mut *const c_void
}

// EX(func) / EX(opline) / EX(prev_execute_data) raw reads
// at the existing measured offsets.
pub(crate) unsafe fn vmh_ex_func(
    execute_data: *mut zend_execute_data,
) -> *mut zend_function {
    *((execute_data as *const u8).add(EX_FUNC_OFFSET) as *const *mut zend_function)
}
pub(crate) unsafe fn vmh_ex_opline(
    execute_data: *mut zend_execute_data,
) -> *const zend_op {
    *((execute_data as *const u8).add(EX_OPLINE_OFFSET) as *const *const zend_op)
}
unsafe fn vmh_ex_prev_execute_data(
    execute_data: *mut zend_execute_data,
) -> *mut zend_execute_data {
    *((execute_data as *const u8).add(EX_PREV_EXECUTE_DATA_OFFSET)
        as *const *mut zend_execute_data)
}

// ZEND_CALL_INFO(call) is Z_TYPE_INFO(call->This), the u32
// at EX_THIS_TYPE_INFO_OFFSET; ZEND_ADD_CALL_FLAG ORs into
// the same word (zend_compile.h:666-686).
unsafe fn vmh_call_info(call: *mut zend_execute_data) -> u32 {
    *((call as *const u8).add(EX_THIS_TYPE_INFO_OFFSET) as *const u32)
}
unsafe fn vmh_add_call_flag(call: *mut zend_execute_data, flag: u32) {
    *((call as *mut u8).add(EX_THIS_TYPE_INFO_OFFSET) as *mut u32) |= flag;
}

// #define TRACE_RECORD(_op, _info, _ptr)
// (zend_jit_vm_helpers.c:536-543). idx is c_int and
// JIT_G(max_trace_length) is zend_long, so the too-long
// test converts idx to zend_long, as in C.
macro_rules! trace_record {
    ($label:lifetime, $trace_buffer:ident, $idx:ident,
     $stop:ident, $op:expr, $info:expr, $ptr:expr) => {{
        // trace_buffer[idx].info = _op | (_info)
        *(vmh_trace_rec_at($trace_buffer, $idx).add(TRACE_REC_INFO_OFFSET)
            as *mut u32) = ($op as u32) | ($info);
        // trace_buffer[idx].ptr = _ptr
        *vmh_trace_rec_ptr_slot($trace_buffer, $idx) = $ptr;
        $idx += 1;
        if $idx as i64 >= jit_globals.max_trace_length - 2 {
            $stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_TOO_LONG;
            break $label;
        }
    }};
}

// #define TRACE_RECORD_VM(_op, _ptr, _op1_type, _op2_type,
// _op3_type) (zend_jit_vm_helpers.c:545-555).
macro_rules! trace_record_vm {
    ($label:lifetime, $trace_buffer:ident, $idx:ident,
     $stop:ident, $op:expr, $ptr:expr,
     $op1_type:expr, $op2_type:expr, $op3_type:expr) => {{
        let rec = vmh_trace_rec_at($trace_buffer, $idx);
        *rec.add(TRACE_REC_OP_OFFSET) = $op;
        *rec.add(TRACE_REC_OP1_TYPE_OFFSET) = $op1_type;
        *rec.add(TRACE_REC_OP2_TYPE_OFFSET) = $op2_type;
        *rec.add(TRACE_REC_OP3_TYPE_OFFSET) = $op3_type;
        // trace_buffer[idx].ptr = _ptr
        *vmh_trace_rec_ptr_slot($trace_buffer, $idx) = $ptr;
        $idx += 1;
        if $idx as i64 >= jit_globals.max_trace_length - 2 {
            $stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_TOO_LONG;
            break $label;
        }
    }};
}

// #define TRACE_START(_op, _start, _ptr1, _ptr2)
// (zend_jit_vm_helpers.c:557-564).
macro_rules! trace_start {
    ($trace_buffer:ident, $idx:ident,
     $op:expr, $start:expr, $ptr1:expr, $ptr2:expr) => {{
        let rec0 = vmh_trace_rec_at($trace_buffer, 0);
        *rec0.add(TRACE_REC_OP_OFFSET) = $op;
        *rec0.add(TRACE_REC_START_OFFSET) = $start;
        *rec0.add(TRACE_REC_LEVEL_OFFSET) = 0;
        // trace_buffer[0].ptr = _ptr1
        *vmh_trace_rec_ptr_slot($trace_buffer, 0) = $ptr1;
        // trace_buffer[1].last = 0 (u32 at offset 0)
        *(vmh_trace_rec_at($trace_buffer, 1).add(TRACE_REC_INFO_OFFSET)
            as *mut u32) = 0;
        // trace_buffer[1].ptr = _ptr2
        *vmh_trace_rec_ptr_slot($trace_buffer, 1) = $ptr2;
        $idx = ZEND_JIT_TRACE_START_REC_SIZE as c_int;
    }};
}

// #define TRACE_END(_op, _stop, _ptr)
// (zend_jit_vm_helpers.c:566-572). The start byte
// self-assignment is upstream's, preserved verbatim.
macro_rules! trace_end {
    ($trace_buffer:ident, $idx:ident, $ret_level:ident,
     $op:expr, $stop:expr, $ptr:expr) => {{
        // trace_buffer[1].last = idx
        *(vmh_trace_rec_at($trace_buffer, 1).add(TRACE_REC_INFO_OFFSET)
            as *mut u32) = $idx as u32;
        let rec = vmh_trace_rec_at($trace_buffer, $idx);
        *rec.add(TRACE_REC_OP_OFFSET) = $op;
        // trace_buffer[idx].start = trace_buffer[idx].start
        *rec.add(TRACE_REC_START_OFFSET) = *rec.add(TRACE_REC_START_OFFSET);
        // trace_buffer[idx].stop = trace_buffer[0].stop = _stop
        let stop_byte: u8 = $stop as u8;
        *vmh_trace_rec_at($trace_buffer, 0).add(TRACE_REC_STOP_OFFSET) =
            stop_byte;
        *rec.add(TRACE_REC_STOP_OFFSET) = stop_byte;
        // trace_buffer[idx].level = trace_buffer[0].level =
        //   ret_level ? ret_level + 1 : 0 (uint8_t truncation)
        let level_byte: u8 = if php_zend_type_core::value_is_nonzero($ret_level) {
            ($ret_level + 1) as u8
        } else {
            0
        };
        *vmh_trace_rec_at($trace_buffer, 0).add(TRACE_REC_LEVEL_OFFSET) =
            level_byte;
        *rec.add(TRACE_REC_LEVEL_OFFSET) = level_byte;
        // trace_buffer[idx].ptr = _ptr
        *vmh_trace_rec_ptr_slot($trace_buffer, $idx) = $ptr;
    }};
}

// zend_jit_vm_helpers.c:574-583 (static upstream).
pub(crate) unsafe fn zend_jit_trace_recursive_call_count(
    op_array: *const zend_op_array,
    unrolled_calls: *const *const zend_op_array,
    ret_level: c_int,
    level: c_int,
) -> c_int {
    let mut i: c_int;
    let mut count: c_int = 0;

    i = ret_level;
    while i < level {
        count += (*unrolled_calls.offset(i as isize) == op_array) as c_int;
        i += 1;
    }
    count
}

// zend_jit_vm_helpers.c:585-594 (static upstream).
pub(crate) unsafe fn zend_jit_trace_recursive_ret_count(
    op_array: *const zend_op_array,
    unrolled_calls: *const *const zend_op_array,
    ret_level: c_int,
) -> c_int {
    let mut i: c_int;
    let mut count: c_int = 0;

    i = 0;
    while i < ret_level {
        count += (*unrolled_calls.offset(i as isize) == op_array) as c_int;
        i += 1;
    }
    count
}

// zend_jit_vm_helpers.c:596-606 (static upstream).
pub(crate) unsafe fn zend_jit_trace_has_recursive_ret(
    mut ex: *mut zend_execute_data,
    orig_op_array: *const zend_op_array,
    orig_opline: *const zend_op,
    mut ret_level: c_int,
) -> c_int {
    while php_zend_type_core::ptr_is_present(ex.is_null())
        && !vmh_ex_func(ex).is_null()
        && ret_level < ZEND_JIT_TRACE_MAX_RET_DEPTH
    {
        // &ex->func->op_array is ex->func itself (op_array@0)
        if vmh_ex_func(ex) as *const zend_op_array == orig_op_array
            && vmh_ex_opline(ex).add(1) == orig_opline
        {
            return 1;
        }
        ex = vmh_ex_prev_execute_data(ex);
        ret_level += 1;
    }
    0
}

// zend_jit_vm_helpers.c:608-627 (static upstream).
pub(crate) unsafe fn zend_jit_trace_bad_stop_event(
    opline: *const zend_op,
    mut count: c_int,
) -> u8 {
    // const zend_op **cache_opline =
    //   JIT_G(bad_root_cache_opline) (array decays)
    let cache_opline: *const *const zend_op =
        &raw const jit_globals.bad_root_cache_opline as *const *const zend_op;
    let cache_count: *const u8 =
        &raw const jit_globals.bad_root_cache_count as *const u8;
    let cache_stop: *const u8 =
        &raw const jit_globals.bad_root_cache_stop as *const u8;
    let mut i: u32;

    if php_zend_type_core::value_is_negative(count) {
        count = 0;
    }
    i = 0;
    while i < ZEND_JIT_TRACE_BAD_ROOT_SLOTS {
        if *cache_opline.add(i as usize) == opline {
            // cache_count[i] is uint8_t, count is int: the
            // comparison promotes the byte to int, so a
            // count above 255 never matches, as in C.
            if *cache_count.add(i as usize) as c_int >= count {
                return *cache_stop.add(i as usize);
            }
            break;
        }
        i += 1;
    }
    0
}

// zend_jit_vm_helpers.c:631-678 (static upstream). The
// do { ... } while (0) is the 'do_while loop below, so
// TRACE_RECORD's break leaves it and the (too large) idx
// is returned, exactly as upstream; stop is written by
// the macro and never read (ZEND_ATTRIBUTE_UNUSED in C).
#[allow(unused_assignments)]
pub(crate) unsafe fn zend_jit_trace_record_fake_init_call_ex(
    call: *mut zend_execute_data,
    trace_buffer: *mut zend_jit_trace_rec,
    mut idx: c_int,
    is_megamorphic: u32,
    init_level: u32,
) -> c_int {
    let mut stop: zend_jit_trace_stop =
        zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_ERROR;

    'do_while: loop {
        let mut func: *mut zend_function;
        let jit_extension: *mut c_void;

        if !vmh_ex_prev_execute_data(call).is_null() {
            idx = zend_jit_trace_record_fake_init_call_ex(
                vmh_ex_prev_execute_data(call),
                trace_buffer,
                idx,
                is_megamorphic,
                init_level + 1,
            );
            if php_zend_type_core::value_is_negative(idx) {
                return idx;
            }
        }

        func = vmh_ex_func(call);
        if func_type(func) == ZEND_INTERNAL_FUNCTION
            && func_fn_flags(func)
                & (ZEND_ACC_CLOSURE | ZEND_ACC_FAKE_CLOSURE)
                != 0
        {
            func = ::core::ptr::null_mut();
        } else if func_type(func) == ZEND_USER_FUNCTION {
            // jit_extension = (zend_jit_op_array_trace_
            //   extension*)ZEND_FUNC_INFO(&func->op_array)
            // (&func->op_array is func itself, op_array@0)
            jit_extension =
                zend_func_info_of(func as *const zend_op_array) as *mut c_void;
            if (php_zend_type_core::ptr_is_absent(jit_extension.is_null())
                && php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CLOSURE))
                || (php_zend_type_core::ptr_is_present(jit_extension.is_null())
                    && (*(jit_extension as *mut zend_func_info)).flags & ZEND_FUNC_JIT_ON_HOT_TRACE == 0)
                || php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_FAKE_CLOSURE)
            {
                func = ::core::ptr::null_mut();
            } else if php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CLOSURE) {
                // func = (zend_function*)jit_extension->op_array
                func = *((jit_extension as *const u8)
                    .add(TRACE_EXTENSION_OP_ARRAY_OFFSET)
                    as *const *mut zend_function);
            }
        }

        if php_zend_type_core::ptr_is_absent(func.is_null())
            || php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CALL_VIA_TRAMPOLINE)
            || php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_NEVER_CACHE)
            || !(*((func as *const u8).add(FUNC_PROP_INFO_OFFSET)
                as *const *const c_void))
                .is_null()
        {
            /* continue recording */
            func = ::core::ptr::null_mut();
        } else if is_megamorphic == ZEND_JIT_EXIT_POLYMORPHISM
            /* TODO: use more accurate check ??? */
            && (php_zend_type_core::flags_any_set(vmh_call_info(call), ZEND_CALL_DYNAMIC)
                || !func_scope(func).is_null())
        {
            func = ::core::ptr::null_mut();
            vmh_add_call_flag(call, ZEND_CALL_MEGAMORPHIC);
        }
        // TRACE_RECORD(ZEND_JIT_TRACE_INIT_CALL,
        //   ZEND_JIT_TRACE_FAKE_INFO(init_level), func)
        // FAKE_INFO(level) is
        //   (level << ZEND_JIT_TRACE_FAKE_LEVEL_SHIFT) |
        //   ZEND_JIT_TRACE_FAKE_INIT_CALL.
        trace_record!(
            'do_while,
            trace_buffer,
            idx,
            stop,
            ZEND_JIT_TRACE_INIT_CALL as u32,
            (init_level << ZEND_JIT_TRACE_FAKE_LEVEL_SHIFT)
                | ZEND_JIT_TRACE_FAKE_INIT_CALL,
            func as *const c_void
        );
        break 'do_while;
    }
    // stop is ZEND_ATTRIBUTE_UNUSED upstream.
    let _ = stop;
    idx
}

// zend_jit_vm_helpers.c:680-683 (static upstream).
pub(crate) unsafe fn zend_jit_trace_record_fake_init_call(
    call: *mut zend_execute_data,
    trace_buffer: *mut zend_jit_trace_rec,
    idx: c_int,
    is_megamorphic: u32,
) -> c_int {
    zend_jit_trace_record_fake_init_call_ex(
        call,
        trace_buffer,
        idx,
        is_megamorphic,
        0,
    )
}

// zend_jit_vm_helpers.c:685-692 (static upstream).
pub(crate) unsafe fn zend_jit_trace_subtrace(
    trace_buffer: *mut zend_jit_trace_rec,
    start: c_int,
    end: c_int,
    event: u8,
    op_array: *const zend_op_array,
    opline: *const zend_op,
) -> c_int {
    // int idx; assigned by TRACE_START below.
    let idx: c_int;

    // TRACE_START(ZEND_JIT_TRACE_START, event, op_array,
    //   opline); sets idx = ZEND_JIT_TRACE_START_REC_SIZE.
    trace_start!(
        trace_buffer,
        idx,
        ZEND_JIT_TRACE_START,
        event,
        op_array as *const c_void,
        opline as *const c_void
    );
    // memmove(trace_buffer + idx, trace_buffer + start,
    //   (end - start) * sizeof(zend_jit_trace_rec));
    // ptr::copy on bytes is memmove (overlap-safe). The
    // length is the C int product converted to size_t.
    ::core::ptr::copy(
        vmh_trace_rec_at(trace_buffer, start),
        vmh_trace_rec_at(trace_buffer, idx),
        ((end - start) as isize * TRACE_REC_SIZE as isize) as usize,
    );
    idx + (end - start)
}

/*
 *  Trace Linking Rules
 *  ===================
 *
 *                                          flags
 *          +----------+----------+----------++----------+----------+----------+
 *          |                                ||              JIT               |
 *          +----------+----------+----------++----------+----------+----------+
 *   start  |   LOOP   |  ENTER   |  RETURN  ||   LOOP   |  ENTER   |  RETURN  |
 * +========+==========+==========+==========++==========+==========+==========+
 * | LOOP   |   loop   |          | loop-ret || COMPILED |   LINK   |   LINK   |
 * +--------+----------+----------+----------++----------+----------+----------+
 * | ENTER  |INNER_LOOP| rec-call |  return  ||   LINK   |   LINK   |   LINK   |
 * +--------+----------+----------+----------++----------+----------+----------+
 * | RETURN |INNER_LOOP|          |  rec-ret ||   LINK   |          |   LINK   |
 * +--------+----------+----------+----------++----------+----------+----------+
 * | SIDE   |  unroll  |          | side-ret ||   LINK   |   LINK   |   LINK   |
 * +--------+----------+----------+----------++----------+----------+----------+
 *
 * loop:       LOOP if "cycle" and php_zend_type_core::value_is_zero(level), otherwise INNER_LOOP
 * INNER_LOOP: abort recording and start new one (wait for loop)
 * COMPILED:   abort recording (wait while side exit creates outer loop)
 * unroll:     continue recording while unroll limit reached
 * rec-call:   RECURSIVE_CALL if "cycle" and level > N, otherwise continue
 * loop-ret:   LOOP_EXIT if php_zend_type_core::value_is_zero(level), otherwise continue (wait for loop)
 * return:     RETURN if level == 0
 * rec_ret:    RECURSIVE_RET if "cycle" and ret_level > N, otherwise continue
 * side_ret:   RETURN if php_zend_type_core::value_is_zero(level) && ret_level == ret_depth, otherwise continue
 *
 */

// ===== part C: zend_jit_vm_helpers.c:725-1427 =====

// New constants (probed, see header).
pub const ZEND_FETCH_CLASS_CONSTANT: u8 = 181;
pub const ZEND_FETCH_OBJ_RW: u8 = 88;
pub const ZEND_FETCH_OBJ_UNSET: u8 = 97;
pub const ZEND_UNSET_DIM: u8 = 75;
pub const ZEND_UNSET_OBJ: u8 = 76;
pub const ZEND_UNSET_STATIC_PROP: u8 = 179;
pub const ZEND_PRE_INC_STATIC_PROP: u8 = 38;
pub const ZEND_PRE_DEC_STATIC_PROP: u8 = 39;
pub const ZEND_POST_INC_STATIC_PROP: u8 = 40;
pub const ZEND_POST_DEC_STATIC_PROP: u8 = 41;
pub const IS_TRACE_TYPE_MASK: u8 = 0xf;
pub const ZEND_JIT_TRACE_MAX_CALL_DEPTH: c_int = 10;
pub const ZEND_PROPERTY_HOOK_SIMPLE_GET_BIT: usize = 8;
pub const ZEND_VM_OP_MASK: u32 = 0xf0;
pub const ZEND_VM_OP_THIS: u32 = 0x50;
// The Rust VM's enter bit (see header; NOT the
// ir module's ZEND_VM_ENTER_BIT, which is 0).
pub const VMH_VM_ENTER_BIT: usize = 1;
// offsetof(zend_execute_data, return_value).
pub const EX_RETURN_VALUE_OFFSET: usize = 16;
// offsetof(zend_object, ce / handlers).
pub const OBJ_CE_OFFSET: usize = 16;
pub const OBJ_HANDLERS_OFFSET: usize = 24;

extern "C" {
    // Zend/zend_vm_opcodes.h:120 (ZEND_API).
    fn zend_get_opcode_flags(opcode: u8) -> u32;
    // Zend/zend_object_handlers.h:256 (ZEND_API).
    fn zend_get_property_info(
        ce: *const zend_class_entry,
        member: *mut zend_string,
        silent: c_int,
    ) -> *mut zend_property_info;
    // Address only (compared against
    // obj->handlers); zero-sized declaration.
    static std_object_handlers: [u8; 0];
}

// ---- Raw field accesses (EX()/EG()/Z_* shapes
// ---- at the measured offsets, module style;
// ---- vmh_ prefix so nothing collides with a
// ---- part-A/B helper of the same shape).

unsafe fn vmh_set_ex_opline(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) {
    *((execute_data as *mut u8).add(EX_OPLINE_OFFSET)
        as *mut *const zend_op) = opline;
}
pub(crate) unsafe fn vmh_ex_call(
    execute_data: *mut zend_execute_data,
) -> *mut zend_execute_data {
    *((execute_data as *const u8).add(EX_CALL_OFFSET)
        as *const *mut zend_execute_data)
}
unsafe fn vmh_ex_return_value(
    execute_data: *mut zend_execute_data,
) -> *mut zval {
    *((execute_data as *const u8)
        .add(EX_RETURN_VALUE_OFFSET) as *const *mut zval)
}
// &EX(This)
unsafe fn vmh_ex_this(
    execute_data: *mut zend_execute_data,
) -> *mut zval {
    (execute_data as *mut u8).add(EX_THIS_OFFSET)
        as *mut zval
}
// EX_VAR(var): var is a byte offset into the
// frame (ZEND_CALL_VAR).
unsafe fn vmh_ex_var(
    execute_data: *mut zend_execute_data,
    var: u32,
) -> *mut zval {
    (execute_data as *mut u8).add(var as usize)
        as *mut zval
}
// EX(run_time_cache)
unsafe fn vmh_ex_run_time_cache(
    execute_data: *mut zend_execute_data,
) -> *mut *mut c_void {
    *((execute_data as *const u8)
        .add(EX_RUN_TIME_CACHE_OFFSET)
        as *const *mut *mut c_void)
}
// EG(current_execute_data)
unsafe fn vmh_eg_current_execute_data(
) -> *mut zend_execute_data {
    *((&raw const executor_globals as *const u8)
        .add(EG_CURRENT_EXECUTE_DATA_OFFSET)
        as *const *mut zend_execute_data)
}
// ZEND_CALL_INFO(call): Z_TYPE_INFO(call->This),
// the u32 at This+8 (EX_THIS_OFFSET+8 == 40).
// ZEND_ADD_CALL_FLAG(call, flag)
// ZEND_CALL_NUM_ARGS(call): call->This.u2.num_args,
// the u32 at This+12 (EX_THIS_OFFSET+12 == 44).
unsafe fn vmh_call_num_args(
    call: *mut zend_execute_data,
) -> u32 {
    *((call as *const u8).add(EX_THIS_OFFSET + 12)
        as *const u32)
}
// func->common.prop_info / op_array->prop_info
// (same slot, offset 80; only null-checked).
unsafe fn vmh_func_prop_info(
    func: *const zend_function,
) -> *mut c_void {
    *((func as *const u8).add(FUNC_PROP_INFO_OFFSET)
        as *const *mut c_void)
}
unsafe fn vmh_op_array_prop_info(
    op_array: *const zend_op_array,
) -> *mut c_void {
    *((op_array as *const u8)
        .add(FUNC_PROP_INFO_OFFSET)
        as *const *mut c_void)
}
// jit_extension->op_array (offset 152) and
// jit_extension->func_info.flags (flags@4 of
// the zend_func_info at offset 0).
unsafe fn vmh_trace_extension_op_array(
    jit_extension: *const zend_jit_op_array_trace_extension,
) -> *const zend_op_array {
    *((jit_extension as *const u8)
        .add(TRACE_EXTENSION_OP_ARRAY_OFFSET)
        as *const *const zend_op_array)
}
unsafe fn vmh_func_info_flags(
    jit_extension: *const zend_jit_op_array_trace_extension,
) -> u32 {
    *((jit_extension as *const u8).add(4) as *const u32)
}
// ZEND_OP_TRACE_INFO(opline, offset)
// (zend_jit_internal.h:360-361).
pub(crate) unsafe fn vmh_op_trace_info(
    opline: *const zend_op,
    offset: usize,
) -> *mut zend_op_trace_info {
    (opline as *const u8).add(offset)
        as *mut zend_op_trace_info
}
// Z_OBJCE_P(zv): zv->value.obj->ce (ce@16).
unsafe fn vmh_z_objce_p(zv: *const zval) -> *mut zend_class_entry {
    *(((*zv).value.ptr as *const u8).add(OBJ_CE_OFFSET)
        as *const *mut zend_class_entry)
}
// HT_IS_PACKED(ht): (ht->u.flags & HASH_FLAG_PACKED)
pub(crate) unsafe fn vmh_ht_is_packed(ht: *const HashTable) -> bool {
    *((ht as *const u8).add(HASH_TABLE_U_FLAGS_OFFSET)
        as *const u32) & HASH_FLAG_PACKED != 0
}
// Z_INDIRECT_P(zv) / Z_REFVAL_P(zv)
// (zend_reference.val@8, module-measured).
unsafe fn vmh_z_indirect_p(mut zv: *const zval) -> *mut zval {
    (*zv).value.zv
}
unsafe fn vmh_z_refval_p(zv: *const zval) -> *mut zval {
    ((*zv).value.ptr as *mut u8).add(8) as *mut zval
}
// zend_symtable_find (zend_hash.h:577-585),
// static inline upstream, verbatim over the
// real zend_hash_index_find / zend_hash_find.
// ZSTR_VAL(key) is key+24, ZSTR_LEN(key) the
// size_t at key+16 (both probed).
unsafe fn vmh_symtable_find(
    ht: *const HashTable,
    key: *mut zend_string,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if zend_handle_numeric_str(
        (key as *const u8).add(24) as *const c_char,
        *((key as *const u8).add(16) as *const usize),
        &raw mut idx,
    ) {
        zend_hash_index_find(ht as *mut HashTable, idx)
    } else {
        zend_hash_find(ht, key)
    }
}

// The Rust VM handler shape (see header):
// ZEND_OPCODE_HANDLER_ARGS / _RET in the
// non-global-regs form.
type vmh_opcode_handler = unsafe extern "C" fn(
    *mut zend_execute_data,
    *const zend_op,
) -> *const zend_op;

// call_handler slots hold HYBRID trampolines (r14 =
// execute_data, r15 = opline, updated in place), so
// trace recording calls them with that convention
// and reads the updated pair back.
::core::arch::global_asm!(
    ".globl php_rust_call_hybrid_handler",
    ".type php_rust_call_hybrid_handler, @function",
    "php_rust_call_hybrid_handler:",
    "push rbx",
    "push rbp",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "push rcx",
    "push r8",
    // Same red-zone frame as php_rust_vm_loop (see
    // zend_execute.rs): rsp = JIT red zone base, handler
    // entered by JMP so no return address sits in JIT
    // spill slot 0; trampoline/halt exits jump to the
    // continue address below. Saved rcx/r8 (out pointers)
    // are at [rsp+96]/[rsp+88] above the 88-byte frame.
    "sub rsp, 88",
    "mov r14, rsi",
    "mov r15, rdx",
    "mov qword ptr [rsp + 48], r15",
    "mov qword ptr [rsp + 56], r14",
    "lea rax, [rip + php_rust_call_hybrid_continue]",
    "mov qword ptr [rsp + 64], rax",
    "mov rax, 0x5048525553544d47",
    "mov qword ptr [rsp + 72], rax",
    "jmp rdi",
    ".globl php_rust_call_hybrid_continue",
    "php_rust_call_hybrid_continue:",
    "mov rcx, qword ptr [rsp + 96]",
    "mov r8, qword ptr [rsp + 88]",
    "add rsp, 88",
    "mov qword ptr [rcx], r14",
    "mov qword ptr [r8], r15",
    "pop r8",
    "pop rcx",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbp",
    "pop rbx",
    "ret",
    ".size php_rust_call_hybrid_handler, .-php_rust_call_hybrid_handler",
);
extern "C" {
    fn php_rust_call_hybrid_handler(
        handler: *const c_void,
        execute_data: *mut zend_execute_data,
        opline: *const zend_op,
        out_execute_data: *mut *mut zend_execute_data,
        out_opline: *mut *const zend_op,
    );
}


// The FETCH_OBJ group body (C:1000-1024),
// shared by the FETCH_OBJ_R fallthrough and
// the FETCH_OBJ_W/.../POST_DEC_OBJ cases.
// A macro, not a function, so its
// break 'op_switch (the C switch break at
// C:1006) and its trace_record_vm! TOO_LONG
// break keep their exact targets; label and
// locals are macro parameters because Rust
// macro hygiene does not let a macro break
// or name caller locals (module precedent:
// check_op_trace_type!).
macro_rules! vmh_fetch_obj_val_info {
    ($label:lifetime, $execute_data:ident,
     $opline:ident, $trace_buffer:ident,
     $idx:ident, $stop:ident) => {{
        if (*$opline).op1_type != IS_CONST
            && (*$opline).op2_type == IS_CONST
            && z_type_p(rt_constant(
                $opline,
                (*$opline).op2,
            )) == IS_STRING
            // Z_STRVAL_P(RT_CONSTANT(opline,
            // op2))[0] != '\0'; val@24.
            && *(((*rt_constant($opline, (*$opline).op2))
                .value
                .ptr as *const u8)
                .add(24))
                != 0
        {
            let obj: *mut zval;
            let val: *mut zval;
            // prop_name = Z_STR_P(RT_CONSTANT(
            //   opline, opline->op2))
            let prop_name: *mut zend_string =
                (*rt_constant($opline, (*$opline).op2))
                    .value
                    .ptr as *mut zend_string;
            let prop_info: *mut zend_property_info;

            if (*$opline).op1_type == IS_UNUSED {
                obj = vmh_ex_this($execute_data);
            } else {
                obj = vmh_ex_var(
                    $execute_data,
                    (*$opline).op1.var,
                );
            }
            if z_type_p(obj) != IS_OBJECT
                || *(((*obj).value.ptr as *const u8)
                    .add(OBJ_HANDLERS_OFFSET)
                    as *const *const c_void)
                    != &raw const std_object_handlers
                        as *const c_void
            {
                break $label;
            }
            prop_info = zend_get_property_info(
                vmh_z_objce_p(obj),
                prop_name,
                1,
            );
            if php_zend_type_core::ptr_is_present(prop_info.is_null())
                // prop_info !=
                // ZEND_WRONG_PROPERTY_INFO (-1)
                && php_zend_type_core::value_is_not_minus_one(prop_info as isize)
                && php_zend_type_core::ptr_is_absent((*prop_info).hooks.is_null())
                && php_zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_STATIC)
            {
                // val = OBJ_PROP(Z_OBJ_P(obj),
                //   prop_info->offset)
                val = ((*obj).value.ptr as *mut u8)
                    .add((*prop_info).offset as usize)
                    as *mut zval;
                trace_record_vm!(
                    $label,
                    $trace_buffer,
                    $idx,
                    $stop,
                    ZEND_JIT_TRACE_VAL_INFO,
                    ::core::ptr::null::<c_void>(),
                    z_type_p(val),
                    0u8,
                    0u8
                );
            }
        }
    }};
}

// zend_jit_vm_helpers.c:725-1427.
// ZEND_FASTCALL is a no-op on x86_64 SysV.
// Signature matches the extern declaration at
// module line 59069 (parameter names are the
// C ex/op renamed to the header's
// execute_data/opline; the locals below
// shadow them exactly as the C #else branch
// declares its own execute_data/opline).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_trace_execute(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
    trace_buffer: *mut zend_jit_trace_rec,
    mut start: u8,
    is_megamorphic: u32,
    ret_depth: c_int,
) -> zend_jit_trace_stop {
    // No save_execute_data/save_opline: there
    // are no global registers to save (header).
    let orig_opline: *const zend_op;
    let mut end_opline: *const zend_op;
    let mut stop: zend_jit_trace_stop =
        zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_ERROR;
    // halt = 0 in C. 0 is STOP_LOOP's value and
    // halt is only ever OR-ed into the return /
    // tested for zero, so the zero is carried
    // as that variant and read back as u32.
    let mut halt: zend_jit_trace_stop =
        zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LOOP;
    let mut level: c_int = 0;
    let mut ret_level: c_int = 0;
    let mut handler: *const c_void;
    let mut op_array: *const zend_op_array;
    let mut jit_extension: *mut zend_jit_op_array_trace_extension;
    let mut offset: usize;
    let mut idx: c_int;
    let mut count: c_int;
    let mut trace_flags: u8;
    let mut op1_type: u8;
    let mut op2_type: u8;
    let mut op3_type: u8;
    let mut ce1: *mut zend_class_entry;
    let mut ce2: *mut zend_class_entry;
    let mut link_to_enter_opline: *const zend_op =
        ::core::ptr::null();
    let mut backtrack_link_to_enter: c_int = -1;
    let mut backtrack_recursion: c_int = -1;
    let mut backtrack_ret_recursion: c_int = -1;
    let mut backtrack_ret_recursion_level: c_int = 0;
    let mut loop_unroll_limit: c_int = 0;
    let mut last_loop: c_int = -1;
    let mut last_loop_level: c_int = -1;
    let mut last_loop_opline: *const zend_op =
        ::core::ptr::null();
    // unrolled_calls[ZEND_JIT_TRACE_MAX_CALL_DEPTH
    // + ZEND_JIT_TRACE_MAX_RET_DEPTH] (10 + 4);
    // uninitialised in C, null here (header).
    let mut unrolled_calls: [*const zend_op_array;
        (ZEND_JIT_TRACE_MAX_CALL_DEPTH
            + ZEND_JIT_TRACE_MAX_RET_DEPTH)
            as usize] =
        [::core::ptr::null();
            (ZEND_JIT_TRACE_MAX_CALL_DEPTH
                + ZEND_JIT_TRACE_MAX_RET_DEPTH)
                as usize];
    let mut prev_execute_data: *mut zend_execute_data =
        execute_data;
    // #else branch: zend_execute_data
    // *execute_data = ex; const zend_op *opline
    // = EX(opline) = op;
    let mut execute_data: *mut zend_execute_data =
        execute_data;
    vmh_set_ex_opline(execute_data, opline);
    let mut opline: *const zend_op = opline;
    let mut prev_call: *mut zend_execute_data =
        vmh_ex_call(execute_data);

    orig_opline = opline;

    // op_array = &EX(func)->op_array (the union
    // member at offset 0).
    op_array = vmh_ex_func(execute_data)
        as *const zend_op_array;
    jit_extension = zend_func_info_of(op_array)
        as *mut zend_jit_op_array_trace_extension;
    offset = (*jit_extension).offset;
    if op_array_function_name(op_array).is_null()
        || php_zend_type_core::flags_any_set(op_array_fn_flags(op_array), ZEND_ACC_CLOSURE)
    {
        op_array =
            vmh_trace_extension_op_array(jit_extension);
    }

    trace_start!(
        trace_buffer,
        idx,
        ZEND_JIT_TRACE_START,
        start,
        op_array as *const c_void,
        opline as *const c_void
    );

    if (*opline).opcode == ZEND_HANDLE_EXCEPTION {
        // Abort trace because of exception.
        // (UNEXPECTED in C; no branch hint here.)
        trace_end!(
            trace_buffer,
            idx,
            ret_level,
            ZEND_JIT_TRACE_END,
            zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_EXCEPTION,
            opline as *const c_void
        );
        return zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_EXCEPTION;
    }

    trace_flags =
        (*vmh_op_trace_info(opline, offset)).trace_flags;
    if php_zend_type_core::flags_any_set(trace_flags, ZEND_JIT_TRACE_UNSUPPORTED) {
        trace_end!(
            trace_buffer,
            idx,
            ret_level,
            ZEND_JIT_TRACE_END,
            zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_NOT_SUPPORTED,
            opline as *const c_void
        );
        return zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_NOT_SUPPORTED;
    }

    if php_zend_type_core::ptr_is_present(prev_call.is_null()) {
        let ret = zend_jit_trace_record_fake_init_call(
            prev_call,
            trace_buffer,
            idx,
            is_megamorphic,
        );
        if php_zend_type_core::value_is_negative(ret) {
            trace_end!(
                trace_buffer,
                idx,
                ret_level,
                ZEND_JIT_TRACE_END,
                zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_BAD_FUNC,
                opline as *const c_void
            );
            return zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_BAD_FUNC;
        }
        idx = ret;
    }

    'trace_loop: loop {
        if ((*opline).opcode == ZEND_FE_FETCH_R
            || (*opline).opcode == ZEND_FE_FETCH_RW)
            // The taken branch of a FE_FETCH_R[W]
            // trace with two identical branches
            // is unidentifiable.
            // ZEND_OFFSET_TO_OPLINE(opline,
            // extended_value) == opline + 1
            && (opline as *const u8).offset(
                (*opline).extended_value as c_int as isize,
            ) as *const zend_op
                == opline.add(1)
        {
            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER;
            break 'trace_loop;
        }
        ce1 = ::core::ptr::null_mut();
        ce2 = ::core::ptr::null_mut();
        op1_type = IS_UNKNOWN;
        op2_type = IS_UNKNOWN;
        op3_type = IS_UNKNOWN;
        if (*opline).op1_type
            & (IS_TMP_VAR | IS_VAR | IS_CV)
            != 0
            && (*opline).opcode != ZEND_ROPE_ADD
            && (*opline).opcode != ZEND_ROPE_END
            && (*opline).opcode != ZEND_NEW
            && (*opline).opcode
                != ZEND_FETCH_CLASS_CONSTANT
            && (*opline).opcode
                != ZEND_INIT_STATIC_METHOD_CALL
        {
            let mut zv: *mut zval =
                vmh_ex_var(execute_data, (*opline).op1.var);
            op1_type = z_type_p(zv);
            let mut flags: u8 = 0;

            if op1_type == IS_INDIRECT {
                zv = vmh_z_indirect_p(zv);
                op1_type = z_type_p(zv);
                flags |= IS_TRACE_INDIRECT;
            }
            if op1_type == IS_REFERENCE {
                zv = vmh_z_refval_p(zv);
                op1_type = z_type_p(zv);
                flags |= IS_TRACE_REFERENCE;
            }
            if z_type_p(zv) == IS_OBJECT {
                ce1 = vmh_z_objce_p(zv);
            } else if z_type_p(zv) == IS_ARRAY {
                if vmh_ht_is_packed(
                    (*zv).value.ptr as *const HashTable,
                ) {
                    flags |= IS_TRACE_PACKED;
                }
            }
            op1_type |= flags;
        } else if (*opline).op1_type == IS_UNUSED
            && php_zend_type_core::flags_any_set(op_array_fn_flags(op_array), ZEND_ACC_CLOSURE)
        {
            // ZEND_VM_OP1_FLAGS(flags) is flags
            // & 0xff.
            let op1_flags: u32 =
                zend_get_opcode_flags((*opline).opcode)
                    & 0xff;
            if op1_flags & ZEND_VM_OP_MASK
                == ZEND_VM_OP_THIS
            {
                op1_type = IS_OBJECT;
                // ce1 = Z_OBJCE(EX(This))
                ce1 = vmh_z_objce_p(vmh_ex_this(
                    execute_data,
                ));
            }
        }
        if (*opline).op2_type
            & (IS_TMP_VAR | IS_VAR | IS_CV)
            != 0
            && (*opline).opcode != ZEND_INSTANCEOF
            && (*opline).opcode
                != ZEND_UNSET_STATIC_PROP
            && (*opline).opcode
                != ZEND_ISSET_ISEMPTY_STATIC_PROP
            && (*opline).opcode
                != ZEND_ASSIGN_STATIC_PROP
            && (*opline).opcode
                != ZEND_ASSIGN_STATIC_PROP_REF
            && (*opline).opcode
                != ZEND_ASSIGN_STATIC_PROP_OP
            && (*opline).opcode
                != ZEND_PRE_INC_STATIC_PROP
            && (*opline).opcode
                != ZEND_POST_INC_STATIC_PROP
            && (*opline).opcode
                != ZEND_PRE_DEC_STATIC_PROP
            && (*opline).opcode
                != ZEND_POST_DEC_STATIC_PROP
            && (*opline).opcode
                != ZEND_FETCH_STATIC_PROP_R
            && (*opline).opcode
                != ZEND_FETCH_STATIC_PROP_W
            && (*opline).opcode
                != ZEND_FETCH_STATIC_PROP_RW
            && (*opline).opcode
                != ZEND_FETCH_STATIC_PROP_IS
            && (*opline).opcode
                != ZEND_FETCH_STATIC_PROP_FUNC_ARG
            && (*opline).opcode
                != ZEND_FETCH_STATIC_PROP_UNSET
            && ((*opline).op2_type == IS_CV
                || ((*opline).opcode != ZEND_FE_FETCH_R
                    && (*opline).opcode
                        != ZEND_FE_FETCH_RW))
        {
            let mut zv: *mut zval =
                vmh_ex_var(execute_data, (*opline).op2.var);
            let mut flags: u8 = 0;

            op2_type = z_type_p(zv);
            if op2_type == IS_INDIRECT {
                zv = vmh_z_indirect_p(zv);
                op2_type = z_type_p(zv);
                flags |= IS_TRACE_INDIRECT;
            }
            if op2_type == IS_REFERENCE {
                zv = vmh_z_refval_p(zv);
                op2_type = z_type_p(zv);
                flags |= IS_TRACE_REFERENCE;
            }
            if z_type_p(zv) == IS_OBJECT {
                ce2 = vmh_z_objce_p(zv);
            }
            op2_type |= flags;
        }
        if (*opline).opcode == ZEND_ASSIGN_DIM
            || (*opline).opcode == ZEND_ASSIGN_OBJ
            || (*opline).opcode
                == ZEND_ASSIGN_STATIC_PROP
            || (*opline).opcode == ZEND_ASSIGN_DIM_OP
            || (*opline).opcode == ZEND_ASSIGN_OBJ_OP
            || (*opline).opcode
                == ZEND_ASSIGN_STATIC_PROP_OP
            || (*opline).opcode == ZEND_ASSIGN_OBJ_REF
            || (*opline).opcode
                == ZEND_ASSIGN_STATIC_PROP_REF
        {
            // (opline+1)->op1, unchecked exactly
            // as upstream (the op_data opline).
            if (*opline.add(1)).op1_type
                & (IS_TMP_VAR | IS_VAR | IS_CV)
                != 0
            {
                let mut zv: *mut zval = vmh_ex_var(
                    execute_data,
                    (*opline.add(1)).op1.var,
                );
                let mut flags: u8 = 0;

                op3_type = z_type_p(zv);
                if op3_type == IS_INDIRECT {
                    zv = vmh_z_indirect_p(zv);
                    op3_type = z_type_p(zv);
                    flags |= IS_TRACE_INDIRECT;
                }
                if op3_type == IS_REFERENCE {
                    zv = vmh_z_refval_p(zv);
                    op3_type = z_type_p(zv);
                    flags |= IS_TRACE_REFERENCE;
                }
                op3_type |= flags;
            }
        }

        trace_record_vm!(
            'trace_loop,
            trace_buffer,
            idx,
            stop,
            ZEND_JIT_TRACE_VM,
            opline as *const c_void,
            op1_type,
            op2_type,
            op3_type
        );

        if php_zend_type_core::ptr_is_present(ce1.is_null()) {
            trace_record!(
                'trace_loop,
                trace_buffer,
                idx,
                stop,
                ZEND_JIT_TRACE_OP1_TYPE,
                0u32,
                ce1 as *const c_void
            );
        }

        if php_zend_type_core::ptr_is_present(ce2.is_null()) {
            trace_record!(
                'trace_loop,
                trace_buffer,
                idx,
                stop,
                ZEND_JIT_TRACE_OP2_TYPE,
                0u32,
                ce2 as *const c_void
            );
        }

        // switch (opline->opcode); the labelled
        // block is the switch for break purposes
        // (header).
        'op_switch: {
            match (*opline).opcode {
                ZEND_FETCH_DIM_R
                | ZEND_FETCH_DIM_W
                | ZEND_FETCH_DIM_RW
                | ZEND_FETCH_DIM_IS
                | ZEND_FETCH_DIM_FUNC_ARG
                | ZEND_FETCH_DIM_UNSET
                | ZEND_FETCH_LIST_R
                | ZEND_FETCH_LIST_W
                | ZEND_ASSIGN_DIM
                | ZEND_ASSIGN_DIM_OP
                | ZEND_UNSET_DIM
                | ZEND_ISSET_ISEMPTY_DIM_OBJ => {
                    if (*opline).op1_type == IS_CONST {
                        let arr: *const zval =
                            rt_constant(opline, (*opline).op1);
                        // Overwrites the recorded
                        // op1_type local (quirk,
                        // header).
                        op1_type = z_type_p(arr);
                    }
                    if op1_type & IS_TRACE_TYPE_MASK
                        == IS_ARRAY
                        && (*opline).op2_type != IS_UNDEF
                    {
                        let arr: *mut zval;
                        let dim: *const zval;
                        let val: *mut zval;
                        let mut val_type: u8 = IS_UNDEF;

                        if (*opline).op2_type == IS_CONST {
                            dim = rt_constant(
                                opline,
                                (*opline).op2,
                            );
                        } else {
                            dim = vmh_ex_var(
                                execute_data,
                                (*opline).op2.var,
                            );
                        }

                        if z_type_p(dim) == IS_LONG
                            || z_type_p(dim) == IS_STRING
                        {
                            if (*opline).op1_type
                                == IS_CONST
                            {
                                arr = rt_constant(
                                    opline,
                                    (*opline).op1,
                                ) as *mut zval;
                            } else {
                                arr = vmh_ex_var(
                                    execute_data,
                                    (*opline).op1.var,
                                );
                            }
                            let mut arr = arr;
                            if z_type_p(arr) == IS_INDIRECT {
                                arr = vmh_z_indirect_p(arr);
                            }
                            if z_type_p(arr) == IS_REFERENCE {
                                arr = vmh_z_refval_p(arr);
                            }
                            debug_assert!(
                                z_type_p(arr) == IS_ARRAY
                            );
                            if z_type_p(dim) == IS_LONG {
                                val = zend_hash_index_find(
                                    (*arr).value.ptr
                                        as *mut HashTable,
                                    // Z_LVAL_P(dim)
                                    // converted to
                                    // zend_ulong, as
                                    // the C parameter
                                    // does.
                                    z_lval_p(dim)
                                        as zend_ulong,
                                );
                            } else {
                                // Z_TYPE_P(dim) ==
                                // IS_STRING
                                val = vmh_symtable_find(
                                    (*arr).value.ptr
                                        as *const HashTable,
                                    (*dim).value.ptr
                                        as *mut zend_string,
                                );
                            }
                            if php_zend_type_core::ptr_is_present(val.is_null()) {
                                val_type = z_type_p(val);
                            }
                            trace_record_vm!(
                                'op_switch,
                                trace_buffer,
                                idx,
                                stop,
                                ZEND_JIT_TRACE_VAL_INFO,
                                ::core::ptr::null::<c_void>(),
                                val_type,
                                0u8,
                                0u8
                            );
                        }
                    }
                }
                ZEND_FETCH_OBJ_R => {
                    if (*opline).op2_type == IS_CONST {
                        // Remove the SIMPLE_GET flag
                        // to avoid inlining hooks.
                        // cache_slot = CACHE_ADDR(
                        //   extended_value &
                        //   ~ZEND_FETCH_REF)
                        let cache_slot: *mut *mut c_void =
                            (vmh_ex_run_time_cache(
                                execute_data,
                            ) as *mut u8)
                                .add(
                                    ((*opline)
                                        .extended_value
                                        & !ZEND_FETCH_REF)
                                        as usize,
                                )
                                as *mut *mut c_void;
                        // prop_offset =
                        //   (uintptr_t)CACHED_PTR_EX(
                        //     cache_slot + 1)
                        let prop_offset: usize =
                            *cache_slot.add(1) as usize;
                        // IS_HOOKED_PROPERTY_OFFSET:
                        // 0 < (intptr)off < 16.
                        if php_zend_type_core::value_is_positive(prop_offset as isize)
                            && (prop_offset as isize) < 16
                        {
                            // CACHE_PTR_EX(
                            //   cache_slot + 1,
                            //   (void*)((uintptr_t)
                            //     CACHED_PTR_EX(
                            //       cache_slot + 1)
                            //     & ~ZEND_PROPERTY_HOOK_
                            //         SIMPLE_GET_BIT))
                            // The slot is re-read, as
                            // in C. (Upstream has a
                            // stray backslash at the
                            // end of this line,
                            // C:996; harmless.)
                            *cache_slot.add(1) =
                                (*cache_slot.add(1)
                                    as usize
                                    & !ZEND_PROPERTY_HOOK_SIMPLE_GET_BIT)
                                    as *mut c_void;
                        }
                    }
                    // ZEND_FALLTHROUGH into the
                    // FETCH_OBJ group below.
                    vmh_fetch_obj_val_info!('op_switch, execute_data, opline, trace_buffer, idx, stop);
                }
                ZEND_FETCH_OBJ_W
                | ZEND_FETCH_OBJ_RW
                | ZEND_FETCH_OBJ_IS
                | ZEND_FETCH_OBJ_FUNC_ARG
                | ZEND_FETCH_OBJ_UNSET
                | ZEND_ASSIGN_OBJ
                | ZEND_ASSIGN_OBJ_OP
                | ZEND_ASSIGN_OBJ_REF
                | ZEND_UNSET_OBJ
                | ZEND_ISSET_ISEMPTY_PROP_OBJ
                | ZEND_PRE_INC_OBJ
                | ZEND_PRE_DEC_OBJ
                | ZEND_POST_INC_OBJ
                | ZEND_POST_DEC_OBJ => {
                    vmh_fetch_obj_val_info!('op_switch, execute_data, opline, trace_buffer, idx, stop);
                }
                _ => {}
            }
        }

        if (*opline).opcode == ZEND_DO_FCALL
            || (*opline).opcode == ZEND_DO_ICALL
            || (*opline).opcode == ZEND_DO_UCALL
            || (*opline).opcode
                == ZEND_DO_FCALL_BY_NAME
        {
            if php_zend_type_core::flags_any_set(vmh_call_info(vmh_ex_call(execute_data)), ZEND_CALL_MEGAMORPHIC)
            {
                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER;
                break 'trace_loop;
            }
            if func_type(vmh_ex_func(vmh_ex_call(
                execute_data,
            ))) == ZEND_INTERNAL_FUNCTION
            {
                let mut func: *mut zend_function =
                    vmh_ex_func(vmh_ex_call(execute_data));

                if php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CALL_VIA_TRAMPOLINE)
                    || php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_NEVER_CACHE)
                    || !vmh_func_prop_info(func).is_null()
                {
                    // continue recording
                    func = ::core::ptr::null_mut();
                } else if func_fn_flags(func)
                    & (ZEND_ACC_CLOSURE
                        | ZEND_ACC_FAKE_CLOSURE)
                    != 0
                {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_BAD_FUNC;
                    break 'trace_loop;
                }
                trace_record!(
                    'trace_loop,
                    trace_buffer,
                    idx,
                    stop,
                    ZEND_JIT_TRACE_DO_ICALL,
                    0u32,
                    func as *const c_void
                );
            }
        } else if (*opline).opcode
            == ZEND_INCLUDE_OR_EVAL
            || (*opline).opcode
                == ZEND_CALLABLE_CONVERT
        {
            // TODO: Support tracing JIT for
            // ZEND_CALLABLE_CONVERT.
            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER;
            break 'trace_loop;
        }

        let prev_opline: *const zend_op = opline;
        handler =
            (*vmh_op_trace_info(opline, offset)).call_handler;
        // #else branch (header):
        // opline = handler(
        //   ZEND_OPCODE_HANDLER_ARGS_PASSTHRU);
        // The TAILCALL interrupt loop between
        // here and the halt test is not compiled
        // (HYBRID, and the Rust VM handles
        // interrupts inside its handlers).
        {
            let mut new_execute_data = execute_data;
            let mut new_opline = opline;
            php_rust_call_hybrid_handler(
                handler,
                execute_data,
                opline,
                &raw mut new_execute_data,
                &raw mut new_opline,
            );
            execute_data = new_execute_data;
            opline = new_opline;
        }
        // HAVE_GCC_GLOBAL_REGS arm upstream:
        // if (UNEXPECTED(opline == zend_jit_halt_op))
        // (HYBRID ZEND_VM_RETURN sets opline to the halt
        // op, not NULL; NULL kept for the halt handler
        // itself entered through call_handler).
        if opline == zend_jit_halt_op || opline.is_null() {
            if (*prev_opline).opcode == ZEND_YIELD
                || (*prev_opline).opcode
                    == ZEND_YIELD_FROM
            {
                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER;
            } else {
                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RETURN;
            }
            opline = ::core::ptr::null();
            halt = zend_jit_trace_stop::ZEND_JIT_TRACE_HALT;
            break 'trace_loop;
        }
        if php_zend_type_core::flags_any_set(opline as usize, VMH_VM_ENTER_BIT) {
            opline = (opline as usize
                & !VMH_VM_ENTER_BIT)
                as *const zend_op;
            execute_data = vmh_eg_current_execute_data();
        }
        if execute_data != prev_execute_data {
            // op_array = &EX(func)->op_array
            op_array = vmh_ex_func(execute_data)
                as *const zend_op_array;
            jit_extension = zend_func_info_of(op_array)
                as *mut zend_jit_op_array_trace_extension;
            if php_zend_type_core::ptr_is_absent(jit_extension.is_null())
                || php_zend_type_core::flags_are_clear(vmh_func_info_flags(jit_extension), ZEND_FUNC_JIT_ON_HOT_TRACE)
            {
                if vmh_ex_prev_execute_data(execute_data)
                    != prev_execute_data
                {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RETURN;
                } else {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER;
                }
                break 'trace_loop;
            }
            offset = (*jit_extension).offset;
            if op_array_function_name(op_array).is_null()
                || php_zend_type_core::flags_any_set(op_array_fn_flags(op_array), ZEND_ACC_CLOSURE)
            {
                op_array = vmh_trace_extension_op_array(
                    jit_extension,
                );
            }

            if vmh_ex_prev_execute_data(execute_data)
                == prev_execute_data
            {
                // Enter into function
                prev_call = ::core::ptr::null_mut();
                if level
                    > ZEND_JIT_TRACE_MAX_CALL_DEPTH
                {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_TOO_DEEP;
                    break 'trace_loop;
                }

                if op_array_fn_flags(
                    vmh_ex_func(execute_data)
                        as *const zend_op_array,
                ) & ZEND_ACC_CALL_VIA_TRAMPOLINE != 0
                {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_TRAMPOLINE;
                    break 'trace_loop;
                }

                if !vmh_op_array_prop_info(
                    vmh_ex_func(execute_data)
                        as *const zend_op_array,
                )
                .is_null()
                {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_PROP_HOOK_CALL;
                    break 'trace_loop;
                }

                if op_array_fn_flags(
                    vmh_ex_func(execute_data)
                        as *const zend_op_array,
                ) & ZEND_ACC_FAKE_CLOSURE != 0
                {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER;
                    break 'trace_loop;
                }

                trace_record!(
                    'trace_loop,
                    trace_buffer,
                    idx,
                    stop,
                    ZEND_JIT_TRACE_ENTER,
                    if !vmh_ex_return_value(execute_data)
                        .is_null()
                    {
                        ZEND_JIT_TRACE_RETURN_VALUE_USED
                    } else {
                        0u32
                    },
                    op_array as *const c_void
                );

                count =
                    zend_jit_trace_recursive_call_count(
                        vmh_ex_func(execute_data)
                            as *const zend_op_array,
                        unrolled_calls.as_ptr(),
                        ret_level,
                        level,
                    );

                if opline == orig_opline {
                    if (count + 1) as zend_long
                        >= jit_globals
                            .max_recursive_calls
                    {
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RECURSIVE_CALL;
                        break 'trace_loop;
                    }
                    backtrack_recursion = idx;
                } else if count as zend_long
                    >= jit_globals.max_recursive_calls
                {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_DEEP_RECURSION;
                    break 'trace_loop;
                }

                unrolled_calls
                    [(ret_level + level) as usize] =
                    vmh_ex_func(execute_data)
                        as *const zend_op_array;
                level += 1;
            } else {
                // Return from function
                prev_call = vmh_ex_call(execute_data);
                if php_zend_type_core::value_is_zero(level) {
                    if start
                        == ZEND_JIT_TRACE_START_RETURN
                        && jit_globals
                            .max_recursive_returns
                            > 0
                        && !vmh_ex_prev_execute_data(
                            execute_data,
                        )
                        .is_null()
                        && !vmh_ex_func(
                            vmh_ex_prev_execute_data(
                                execute_data,
                            ),
                        )
                        .is_null()
                        && func_type(vmh_ex_func(
                            vmh_ex_prev_execute_data(
                                execute_data,
                            ),
                        )) == ZEND_USER_FUNCTION
                        && zend_jit_trace_has_recursive_ret(
                            execute_data,
                            // trace_buffer[0].op_array
                            *((trace_buffer as *const u8)
                                .add(8)
                                as *const *const zend_op_array),
                            orig_opline,
                            ret_level,
                        ) != 0
                    {
                        if ret_level
                            > ZEND_JIT_TRACE_MAX_RET_DEPTH
                        {
                            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_TOO_DEEP_RET;
                            break 'trace_loop;
                        }
                        trace_record!(
                            'trace_loop,
                            trace_buffer,
                            idx,
                            stop,
                            ZEND_JIT_TRACE_BACK,
                            0u32,
                            op_array as *const c_void
                        );
                        count = zend_jit_trace_recursive_ret_count(
                            vmh_ex_func(execute_data)
                                as *const zend_op_array,
                            unrolled_calls.as_ptr(),
                            ret_level,
                        );
                        if opline == orig_opline {
                            if (count + 1) as zend_long
                                >= jit_globals
                                    .max_recursive_returns
                            {
                                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RECURSIVE_RET;
                                break 'trace_loop;
                            }
                            backtrack_ret_recursion = idx;
                            backtrack_ret_recursion_level =
                                ret_level;
                        } else if count as zend_long
                            >= jit_globals
                                .max_recursive_returns
                        {
                            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_DEEP_RECURSION;
                            break 'trace_loop;
                        }

                        unrolled_calls
                            [ret_level as usize] =
                            vmh_ex_func(execute_data)
                                as *const zend_op_array;
                        ret_level += 1;
                        last_loop_opline =
                            ::core::ptr::null();

                        if php_zend_type_core::ptr_is_present(prev_call.is_null()) {
                            let ret = zend_jit_trace_record_fake_init_call(
                                prev_call,
                                trace_buffer,
                                idx,
                                0,
                            );
                            if php_zend_type_core::value_is_negative(ret) {
                                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_BAD_FUNC;
                                break 'trace_loop;
                            }
                            idx = ret;
                        }
                    } else if php_zend_type_core::flags_any_set(start, ZEND_JIT_TRACE_START_LOOP)
                        && zend_jit_trace_bad_stop_event(
                            orig_opline,
                            // JIT_G(blacklist_root_
                            // trace) - 1, truncated
                            // to the int parameter
                            // as in C.
                            jit_globals
                                .blacklist_root_trace
                                .wrapping_sub(1)
                                as c_int,
                        ) != zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LOOP_EXIT
                            as u8
                    {
                        // Fail to try close the
                        // loop. If this doesn't
                        // work terminate it.
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LOOP_EXIT;
                        break 'trace_loop;
                    } else if php_zend_type_core::flags_any_set(start, ZEND_JIT_TRACE_START_ENTER)
                        && !vmh_ex_prev_execute_data(
                            execute_data,
                        )
                        .is_null()
                        && vmh_ex_func(execute_data)
                            == vmh_ex_func(
                                vmh_ex_prev_execute_data(
                                    execute_data,
                                ),
                            )
                        && zend_jit_trace_bad_stop_event(
                            orig_opline,
                            jit_globals
                                .blacklist_root_trace
                                .wrapping_sub(1)
                                as c_int,
                        ) != zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RECURSION_EXIT
                            as u8
                    {
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RECURSION_EXIT;
                        break 'trace_loop;
                    } else if php_zend_type_core::flags_any_set(start, ZEND_JIT_TRACE_START_SIDE)
                        && ret_level < ret_depth
                    {
                        trace_record!(
                            'trace_loop,
                            trace_buffer,
                            idx,
                            stop,
                            ZEND_JIT_TRACE_BACK,
                            0u32,
                            op_array as *const c_void
                        );
                        ret_level += 1;
                        last_loop_opline =
                            ::core::ptr::null();

                        if php_zend_type_core::ptr_is_present(prev_call.is_null()) {
                            let ret = zend_jit_trace_record_fake_init_call(
                                prev_call,
                                trace_buffer,
                                idx,
                                0,
                            );
                            if php_zend_type_core::value_is_negative(ret) {
                                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_BAD_FUNC;
                                break 'trace_loop;
                            }
                            idx = ret;
                        }
                    } else {
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RETURN;
                        break 'trace_loop;
                    }
                } else {
                    level -= 1;
                    if level < last_loop_level {
                        last_loop_opline =
                            ::core::ptr::null();
                    }
                    trace_record!(
                        'trace_loop,
                        trace_buffer,
                        idx,
                        stop,
                        ZEND_JIT_TRACE_BACK,
                        0u32,
                        op_array as *const c_void
                    );
                }
            }
            prev_execute_data = execute_data;
        }
        if vmh_ex_call(execute_data) != prev_call {
            if !vmh_ex_call(execute_data).is_null()
                && vmh_ex_prev_execute_data(
                    vmh_ex_call(execute_data),
                ) == prev_call
            {
                let mut func: *mut zend_function;
                let mut info: u32 = 0;
                let mut jit_extension: *mut zend_jit_op_array_trace_extension;

                func = vmh_ex_func(vmh_ex_call(
                    execute_data,
                ));
                if func_type(func)
                    == ZEND_INTERNAL_FUNCTION
                    && func_fn_flags(func)
                        & (ZEND_ACC_CLOSURE
                            | ZEND_ACC_FAKE_CLOSURE)
                        != 0
                {
                    func = ::core::ptr::null_mut();
                } else if func_type(func)
                    == ZEND_USER_FUNCTION
                {
                    jit_extension = zend_func_info_of(
                        func as *const zend_op_array,
                    ) as *mut zend_jit_op_array_trace_extension;
                    if (php_zend_type_core::ptr_is_absent(jit_extension.is_null())
                        && php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CLOSURE))
                        || (php_zend_type_core::ptr_is_present(jit_extension.is_null())
                            && vmh_func_info_flags(
                                jit_extension,
                            ) & ZEND_FUNC_JIT_ON_HOT_TRACE == 0)
                        || php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_FAKE_CLOSURE)
                    {
                        func = ::core::ptr::null_mut();
                    } else if php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CLOSURE)
                    {
                        func = vmh_trace_extension_op_array(
                            jit_extension,
                        ) as *mut zend_function;
                    }
                }

                if php_zend_type_core::ptr_is_absent(func.is_null())
                    || php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CALL_VIA_TRAMPOLINE)
                    || php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_NEVER_CACHE)
                    || !vmh_func_prop_info(func).is_null()
                {
                    // continue recording
                    func = ::core::ptr::null_mut();
                } else if jit_globals
                    .max_polymorphic_calls
                    == 0
                    && zend_jit_may_be_polymorphic_call(
                        opline.sub(1),
                    )
                {
                    func = ::core::ptr::null_mut();
                    vmh_add_call_flag(
                        vmh_ex_call(execute_data),
                        ZEND_CALL_MEGAMORPHIC,
                    );
                } else if (is_megamorphic
                    == ZEND_JIT_EXIT_METHOD_CALL
                    || is_megamorphic
                        == ZEND_JIT_EXIT_CLOSURE_CALL)
                    // trace_buffer[1].opline
                    // (record 1 ptr@8, 16-byte
                    // stride)
                    && *((trace_buffer as *const u8)
                        .add(16 + 8)
                        as *const *const zend_op)
                        == opline.sub(1)
                {
                    func = ::core::ptr::null_mut();
                    vmh_add_call_flag(
                        vmh_ex_call(execute_data),
                        ZEND_CALL_MEGAMORPHIC,
                    );
                }
                if php_zend_type_core::ptr_is_absent(func.is_null()) {
                    // ZEND_JIT_TRACE_NUM_ARGS_INFO(
                    //   ZEND_CALL_NUM_ARGS(
                    //     EX(call))) is count<<16.
                    info = vmh_call_num_args(
                        vmh_ex_call(execute_data),
                    ) << 16;
                }
                trace_record!(
                    'trace_loop,
                    trace_buffer,
                    idx,
                    stop,
                    ZEND_JIT_TRACE_INIT_CALL,
                    info,
                    func as *const c_void
                );
            }
            prev_call = vmh_ex_call(execute_data);
        }

        if (*opline).opcode == ZEND_HANDLE_EXCEPTION {
            // Abort trace because of exception.
            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_EXCEPTION;
            break 'trace_loop;
        }

        trace_flags =
            (*vmh_op_trace_info(opline, offset)).trace_flags;
        if php_zend_type_core::value_is_nonzero(trace_flags) {
            if php_zend_type_core::flags_any_set(trace_flags, ZEND_JIT_TRACE_JITED) {
                if php_zend_type_core::flags_any_set(trace_flags, ZEND_JIT_TRACE_START_LOOP)
                {
                    if php_zend_type_core::flags_any_set(start, ZEND_JIT_TRACE_START_LOOP)
                        && level + ret_level == 0
                        && zend_jit_trace_bad_stop_event(
                            orig_opline,
                            jit_globals
                                .blacklist_root_trace
                                .wrapping_sub(1)
                                as c_int,
                        ) != zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_COMPILED_LOOP
                            as u8
                    {
                        // Fail to try close outer
                        // loop through side exit.
                        // If this doesn't work
                        // just link.
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_COMPILED_LOOP;
                        break 'trace_loop;
                    } else {
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LINK;
                        break 'trace_loop;
                    }
                } else if php_zend_type_core::flags_any_set(trace_flags, ZEND_JIT_TRACE_START_ENTER)
                {
                    if start
                        != ZEND_JIT_TRACE_START_RETURN
                    {
                        // TODO: We may try to
                        // inline function ???
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LINK;
                        break 'trace_loop;
                    }
                    if php_zend_type_core::value_is_negative(backtrack_link_to_enter) {
                        backtrack_link_to_enter = idx;
                        link_to_enter_opline = opline;
                    }
                } else {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LINK;
                    break 'trace_loop;
                }
            } else if php_zend_type_core::flags_any_set(trace_flags, ZEND_JIT_TRACE_BLACKLISTED)
            {
                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_BLACK_LIST;
                break 'trace_loop;
            } else if php_zend_type_core::flags_any_set(trace_flags, ZEND_JIT_TRACE_START_LOOP)
            {
                let bad_stop: u8;

                if start != ZEND_JIT_TRACE_START_SIDE {
                    if opline == orig_opline
                        && level + ret_level == 0
                    {
                        stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LOOP;
                        break 'trace_loop;
                    }
                }

                if start != ZEND_JIT_TRACE_START_SIDE
                    || level + ret_level != 0
                {
                    // First try creating a trace
                    // for inner loop. If this
                    // doesn't work try loop
                    // unroling. (sic, upstream)
                    bad_stop =
                        zend_jit_trace_bad_stop_event(
                            opline,
                            // JIT_G(blacklist_root_
                            // trace) / 2, truncated
                            // to int as in C.
                            (jit_globals
                                .blacklist_root_trace
                                / 2) as c_int,
                        );
                    if bad_stop
                        != zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INNER_LOOP
                            as u8
                        && bad_stop
                            != zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LOOP_EXIT
                                as u8
                    {
                        if start
                            == ZEND_JIT_TRACE_START_SIDE
                            || zend_jit_trace_bad_stop_event(
                                orig_opline,
                                (jit_globals
                                    .blacklist_root_trace
                                    / 2)
                                    as c_int,
                            ) != zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INNER_LOOP
                                as u8
                        {
                            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INNER_LOOP;
                            break 'trace_loop;
                        }
                    }
                }

                if opline == last_loop_opline
                    && level == last_loop_level
                {
                    idx = zend_jit_trace_subtrace(
                        trace_buffer,
                        last_loop,
                        idx,
                        ZEND_JIT_TRACE_START_LOOP,
                        op_array,
                        opline,
                    );
                    start = ZEND_JIT_TRACE_START_LOOP;
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LOOP;
                    ret_level = 0;
                    break 'trace_loop;
                } else if (loop_unroll_limit as zend_long)
                    < jit_globals.max_loop_unrolls
                {
                    last_loop = idx;
                    last_loop_opline = opline;
                    last_loop_level = level;
                    loop_unroll_limit += 1;
                } else {
                    stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LOOP_UNROLL;
                    break 'trace_loop;
                }
            } else if php_zend_type_core::flags_any_set(trace_flags, ZEND_JIT_TRACE_UNSUPPORTED)
            {
                trace_record!(
                    'trace_loop,
                    trace_buffer,
                    idx,
                    stop,
                    ZEND_JIT_TRACE_VM,
                    0u32,
                    opline as *const c_void
                );
                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_NOT_SUPPORTED;
                break 'trace_loop;
            }
        }
    }

    end_opline = opline;
    // !ZEND_JIT_TRACE_STOP_OK(stop):
    // stop >= ZEND_JIT_TRACE_STOP_COMPILED (9).
    if stop as u32
        >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_COMPILED
            as u32
    {
        if php_zend_type_core::value_is_positive(backtrack_recursion) {
            idx = backtrack_recursion;
            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RECURSIVE_CALL;
            end_opline = orig_opline;
        } else if php_zend_type_core::value_is_positive(backtrack_ret_recursion) {
            idx = backtrack_ret_recursion;
            ret_level = backtrack_ret_recursion_level;
            stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RECURSIVE_RET;
            end_opline = orig_opline;
        } else if php_zend_type_core::value_is_positive(backtrack_link_to_enter) {
            if stop
                == zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_DEEP_RECURSION
                && zend_jit_trace_bad_stop_event(
                    orig_opline,
                    (jit_globals.blacklist_root_trace
                        / 2) as c_int,
                ) == zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_DEEP_RECURSION
                    as u8
            {
                idx = backtrack_link_to_enter;
                stop = zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LINK;
                end_opline = link_to_enter_opline;
            }
        }
    }

    if stop == zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_LINK {
        // Shrink fake INIT_CALLs.
        // trace_buffer[idx-1].op / .info at the
        // 16-byte record stride, no idx guard
        // exactly as upstream.
        while *((trace_buffer as *const u8).offset(
            (idx as isize - 1) * 16,
        )) == ZEND_JIT_TRACE_INIT_CALL
            && *((trace_buffer as *const u8).offset(
                (idx as isize - 1) * 16,
            ) as *const u32) & ZEND_JIT_TRACE_FAKE_INIT_CALL != 0
        {
            idx -= 1;
        }
    }

    trace_end!(
        trace_buffer,
        idx,
        ret_level,
        ZEND_JIT_TRACE_END,
        stop,
        end_opline as *const c_void
    );

    if php_zend_type_core::value_is_zero(halt as u32) {
        vmh_set_ex_opline(execute_data, opline);
    }

    // No register restore (header).
    // return stop | halt;
    ::core::mem::transmute::<u32, zend_jit_trace_stop>(
        stop as u32 | halt as u32,
    )
}
