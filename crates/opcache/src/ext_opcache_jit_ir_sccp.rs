//! Round 564 (JIT stage 6): faithful hand translation of
//! `ext/opcache/jit/ir/ir_sccp.c` (3,943 lines): SCCP
//! (sparse conditional constant propagation, Wegman-Zadeck)
//! with combo copy propagation (IR_COMBO_COPY_PROPAGATION=1:
//! identity partitions as circular double-linked lists),
//! the SCCP transformation (constant/copy replacement,
//! unreachable removal, one-way IF/SWITCH removal,
//! unfeasible MERGE input removal), and the iterative
//! optimizer it drives (folding/CSE, FP and integer
//! promotion, induction-variable extension promotion,
//! empty-diamond / PHI-to-MIN/MAX/ABS/COND conversion,
//! IF splitting, condition/guard optimization, dead and
//! aliased load/store elimination) plus ir_iter_cleanup.
//! IR_SCCP_TRACE and IR_DEBUG are not defined in this
//! build, so the trace helpers and the IR_DEBUG_SCCP dump
//! map to nothing exactly as the C preprocessor leaves
//! them; the #if 0 blocks (CHECK_LIST body, ir_sccp_meet,
//! dead-loop and PHI-removal fragments) map to nothing;
//! IR_ASSERT maps to debug_assert!, matching the
//! non-debug C build. The ir_sccp_val union is layout-
//! identical to ir_insn (optx / copy=op1 / next=op2,
//! prev=op3 overlaying val), so it is aliased to ir_insn.
//! Compile-wired behind the existing JIT degrade; not yet
//! called by the JIT itself.

#![allow(non_camel_case_types, dead_code, unused_assignments)]

use ::core::ffi::{c_int, c_void};

use crate::ext_opcache_jit_ir::*;

// ir_sccp.c:15-27.
const IR_TOP: u8 = IR_UNUSED as u8;
const IR_BOTTOM: u8 = IR_LAST_OP as u8;

type ir_sccp_val = ir_insn;

use crate::ext_opcache_jit_ir::base_insn as base;
fn val_at(values: *const ir_sccp_val, ref_: ir_ref) -> *mut ir_sccp_val {
    values.wrapping_offset(ref_ as isize) as *mut ir_sccp_val
}
/// insn->opt (op | type<<8, the uint16 overlay).
fn opt_of(insn: &ir_insn) -> u32 {
    (*insn).optx() & 0xffff
}
fn set_opt(insn: &mut ir_insn, opt: u32) {
    (*insn).op = opt as u8;
    (*insn).type_ = (opt >> 8) as u8;
}
use crate::ext_opcache_jit_ir::set_optx as set_optx;
fn set_val_u64(insn: &mut ir_insn, v: u64) {
    (*insn).op2 = v as u32 as ir_ref;
    (*insn).op3 = (v >> 32) as u32 as ir_ref;
}
/// insn->ops pointer (ops[0] is the optx slot).
fn ops_ptr(insn: *const ir_insn) -> *mut ir_ref {
    insn as *mut ir_ref
}
fn use_count(mut ctx: *const ir_ctx, ref_: ir_ref) -> ir_ref {
    {
    php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).use_lists.wrapping_offset(ref_ as isize)).count
    }
}
fn use_edge(mut ctx: *const ir_ctx, ref_: ir_ref, j: ir_ref) -> ir_ref {
    unsafe {
    *(*ctx)
        .use_edges
        .wrapping_offset(((*(*ctx).use_lists.wrapping_offset(ref_ as isize)).refs + j) as isize)
    }
}
fn is_const_ref(ref_: ir_ref) -> bool {
    php_zend_type_core::value_is_negative(ref_)
}
fn is_foldable_op(op: u8) -> bool {
    op <= IR_LAST_FOLDABLE_OP
}
fn is_top(mut values: *const ir_sccp_val, ref_: ir_ref) -> bool {
    php_zend_type_core::value_is_nonnegative(ref_) && php_zend_helpers::ptr_mut(val_at(values, ref_)).op == IR_TOP
    }
fn make_bottom(mut values: *mut ir_sccp_val, ref_: ir_ref) {
    unsafe {
    debug_assert!(php_zend_type_core::value_is_positive(ref_));
    set_optx(&mut *(val_at(values, ref_)), IR_BOTTOM as u32);
    }
}
/// IR_IS_CONST(ref) (ir_sccp.c:27).
fn is_const(mut values: *const ir_sccp_val, ref_: ir_ref) -> bool {
    is_const_ref(ref_) || ir_is_const_op(php_zend_helpers::ptr_mut(val_at(values, ref_)).op)
    }

// _ir_is_reachable_ctrl (ir_sccp.c:68-73).
fn ir_is_reachable_ctrl(
    ctx: *const ir_ctx,
    values: *const ir_sccp_val,
    ref_: ir_ref,
) -> bool {
    unsafe {
    debug_assert!(!is_const_ref(ref_));
    debug_assert!(php_zend_type_core::flags_any_set(ir_op_flags[(*base(&*(ctx), ref_)).op as usize], IR_OP_FLAG_CONTROL));
    (*val_at(values, ref_)).op != IR_TOP
    }
}
macro_rules! is_reachable {
    ($ctx:expr, $values:expr, $ref:expr) => {
        ir_is_reachable_ctrl($ctx, $values, $ref)
    };
}

// ir_sccp_add_uses (ir_sccp.c:75-90).
fn ir_sccp_add_uses(
    ctx: *const ir_ctx,
    values: *const ir_sccp_val,
    worklist: *mut ir_bitqueue,
    ref_: ir_ref,
) {
    unsafe {
    debug_assert!(!is_const_ref(ref_));
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        if (*val_at(values, use_)).op != IR_BOTTOM {
            ir_bitqueue_add(worklist, use_ as u32);
        }
        p = p.add(1);
        n -= 1;
    }
    }
}

// ir_sccp_add_input (ir_sccp.c:92-101); visited overlays op1.
fn ir_sccp_add_input(
    _ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    ref_: ir_ref,
) {
    debug_assert!(!is_const_ref(ref_));
    debug_assert!(php_zend_helpers::ptr_mut(val_at(values, ref_)).op == IR_TOP);
    if php_zend_helpers::ptr_mut(val_at(values, ref_)).op1 == 0 {
        php_zend_helpers::ptr_mut(val_at(values, ref_)).op1 = 1;
        ir_bitqueue_add(worklist, ref_ as u32);
    }
    }

// ir_sccp_identity (ir_sccp.c:104-115); copy overlays op1.
fn ir_sccp_identity(
    _ctx: *const ir_ctx,
    values: *const ir_sccp_val,
    mut a: ir_ref,
) -> ir_ref {
    if php_zend_type_core::value_is_positive(a) && php_zend_helpers::ptr_mut(val_at(values, a)).op == IR_COPY {
        loop {
            a = php_zend_helpers::ptr_mut(val_at(values, a)).op1;
            debug_assert!(php_zend_type_core::value_is_positive(a));
            if php_zend_helpers::ptr_mut(val_at(values, a)).op != IR_COPY {
                break;
            }
        }
        debug_assert!(php_zend_helpers::ptr_mut(val_at(values, a)).op == IR_BOTTOM);
    }
    a
    }

// ir_sccp_add_identity (ir_sccp.c:130-157);
// next/prev overlay op2/op3.
fn ir_sccp_add_identity(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    mut src: ir_ref,
    dst: ir_ref,
) {
    unsafe {
    debug_assert!(
        php_zend_type_core::value_is_positive(dst)
            && (*val_at(values, dst)).op != IR_BOTTOM
            && (*val_at(values, dst)).op != IR_COPY
    );
    debug_assert!(
        php_zend_type_core::value_is_positive(src)
            && ((*val_at(values, src)).op == IR_BOTTOM
                || (*val_at(values, src)).op == IR_COPY)
    );
    debug_assert!(ir_sccp_identity(ctx, values, src) != dst);

    set_optx(&mut *(val_at(values, dst)), IR_COPY as u32);
    (*val_at(values, dst)).op1 = src;

    if (*val_at(values, src)).op == IR_BOTTOM {
        if (*val_at(values, src)).op1 != src {
            (*val_at(values, src)).op1 = src;
            (*val_at(values, src)).op2 = src;
            (*val_at(values, src)).op3 = src;
        }
    } else {
        src = ir_sccp_identity(ctx, values, src);
    }

    let prev = (*val_at(values, src)).op3;
    (*val_at(values, dst)).op2 = src;
    (*val_at(values, dst)).op3 = prev;
    (*val_at(values, src)).op3 = dst;
    (*val_at(values, prev)).op2 = dst;
    }
}

// ir_sccp_split_partition (ir_sccp.c:159-212).
fn ir_sccp_split_partition(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    ref_: ir_ref,
) {
    make_bottom(values, ref_);
    php_zend_helpers::ptr_mut(val_at(values, ref_)).op1 = ref_;

    let mut member = php_zend_helpers::ptr_mut(val_at(values, ref_)).op2;
    let mut head: ir_ref = IR_UNUSED;
    let mut tail: ir_ref = IR_UNUSED;
    while member != ref_ {
        if php_zend_helpers::ptr_mut(val_at(values, member)).op != IR_BOTTOM {
            ir_bitqueue_add(worklist, member as u32);
        }
        ir_sccp_add_uses(ctx, values, worklist, member);

        let next = php_zend_helpers::ptr_mut(val_at(values, member)).op2;
        if ir_sccp_identity(ctx, values, member) == ref_ {
            let prev = php_zend_helpers::ptr_mut(val_at(values, member)).op3;
            php_zend_helpers::ptr_mut(val_at(values, prev)).op2 = next;
            php_zend_helpers::ptr_mut(val_at(values, next)).op3 = prev;

            if php_zend_type_core::value_is_zero(head) {
                head = member;
                tail = member;
            } else {
                php_zend_helpers::ptr_mut(val_at(values, tail)).op2 = member;
                php_zend_helpers::ptr_mut(val_at(values, member)).op3 = tail;
                tail = member;
            }
        }
        member = next;
    }

    let next = php_zend_helpers::ptr_mut(val_at(values, ref_)).op2;
    let prev = php_zend_helpers::ptr_mut(val_at(values, ref_)).op3;
    php_zend_helpers::ptr_mut(val_at(values, prev)).op2 = next;
    php_zend_helpers::ptr_mut(val_at(values, next)).op3 = prev;

    if php_zend_type_core::value_is_nonzero(head) {
        php_zend_helpers::ptr_mut(val_at(values, ref_)).op2 = head;
        php_zend_helpers::ptr_mut(val_at(values, ref_)).op3 = tail;
        php_zend_helpers::ptr_mut(val_at(values, tail)).op2 = ref_;
        php_zend_helpers::ptr_mut(val_at(values, head)).op3 = ref_;
    } else {
        php_zend_helpers::ptr_mut(val_at(values, ref_)).op2 = ref_;
        php_zend_helpers::ptr_mut(val_at(values, ref_)).op3 = ref_;
    }
    }

// ir_sccp_make_bottom_ex (ir_sccp.c:214-221).
fn ir_sccp_make_bottom_ex(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    ref_: ir_ref,
) {
    if php_zend_helpers::ptr_mut(val_at(values, ref_)).op == IR_COPY {
        ir_sccp_split_partition(ctx, values, worklist, ref_);
    } else {
        make_bottom(values, ref_);
    }
    }
macro_rules! make_bottom_ex {
    ($ctx:expr, $values:expr, $worklist:expr, $ref:expr) => {
        ir_sccp_make_bottom_ex($ctx, $values, $worklist, $ref)
    };
}

// ir_sccp_meet_const (ir_sccp.c:229-247).
fn ir_sccp_meet_const(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    ref_: ir_ref,
    val_insn: *const ir_insn,
) -> bool {
    unsafe {
    debug_assert!(ir_is_const_op((*val_insn).op) || ir_is_sym_const((*val_insn).op));

    if (*val_at(values, ref_)).op == IR_TOP {
        set_optx(&mut *(val_at(values, ref_)), opt_of(&*(val_insn)));
        set_val_u64(&mut *(val_at(values, ref_)), (*val_insn).val().u64_);
        return true;
    } else if opt_of(&*(val_at(values, ref_))) == opt_of(&*(val_insn)) {
        if (*val_at(values, ref_)).val().u64_ == (*val_insn).val().u64_ {
            return false;
        }
    }

    make_bottom_ex!(ctx, values, worklist, ref_);
    true
    }
}

// ir_sccp_meet_copy (ir_sccp.c:249-271).
fn ir_sccp_meet_copy(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    ref_: ir_ref,
    val: ir_ref,
) -> bool {
    if php_zend_helpers::ptr_mut(val_at(values, ref_)).op == IR_COPY {
        if ir_sccp_identity(ctx, values, ref_) == ir_sccp_identity(ctx, values, val) {
            return false;
        }
        ir_sccp_split_partition(ctx, values, worklist, ref_);
        return true;
    } else {
        debug_assert!(php_zend_helpers::ptr_mut(val_at(values, ref_)).op != IR_BOTTOM);
        ir_sccp_add_identity(ctx, values, val, ref_);
        return true;
    }
    }

// ir_sccp_fold (ir_sccp.c:291-336).
fn ir_sccp_fold(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    ref_: ir_ref,
    mut insn: *const ir_insn,
) -> ir_ref {
    unsafe {
    let mut opt = opt_of(&*(insn));
    let mut op1 = ir_sccp_identity(ctx, values, (*insn).op1);
    let mut op2 = ir_sccp_identity(ctx, values, (*insn).op2);
    let mut op3 = ir_sccp_identity(ctx, values, (*insn).op3);

    loop {
        let op1_insn = if php_zend_type_core::value_is_positive(op1) && ir_is_const_op((*val_at(values, op1)).op) {
            val_at(values, op1) as *const ir_insn
        } else {
            base(&*(ctx), op1) as *const ir_insn
        };
        let op2_insn = if php_zend_type_core::value_is_positive(op2) && ir_is_const_op((*val_at(values, op2)).op) {
            val_at(values, op2) as *const ir_insn
        } else {
            base(&*(ctx), op2) as *const ir_insn
        };
        let op3_insn = if php_zend_type_core::value_is_positive(op3) && ir_is_const_op((*val_at(values, op3)).op) {
            val_at(values, op3) as *const ir_insn
        } else {
            base(&*(ctx), op3) as *const ir_insn
        };

        match ir_folding(
            ctx as *mut ir_ctx,
            opt,
            op1,
            op2,
            op3,
            op1_insn,
            op2_insn,
            op3_insn,
        ) {
            IR_FOLD_DO_RESTART => {
                opt = (*ctx).fold_insn.optx();
                op1 = (*ctx).fold_insn.op1;
                op2 = (*ctx).fold_insn.op2;
                op3 = (*ctx).fold_insn.op3;
            }
            IR_FOLD_DO_CSE | IR_FOLD_DO_EMIT => {
                make_bottom_ex!(ctx, values, worklist, ref_);
                return 1;
            }
            IR_FOLD_DO_COPY => {
                let copy = (*ctx).fold_insn.op1;
                if is_const_ref(copy) {
                    insn = base(&*(ctx), copy);
                } else {
                    insn = val_at(values, copy);
                    if !ir_is_const_op((*insn).op) && !ir_is_sym_const((*insn).op) {
                        return ir_sccp_meet_copy(ctx, values, worklist, ref_, copy) as ir_ref;
                    }
                }
                return ir_sccp_meet_const(ctx, values, worklist, ref_, insn) as ir_ref;
            }
            IR_FOLD_DO_CONST => {
                insn = &(*ctx).fold_insn;
                return ir_sccp_meet_const(ctx, values, worklist, ref_, insn) as ir_ref;
            }
            _ => {
                debug_assert!(false);
                return 0;
            }
        }
    }
    }
}

// ir_sccp_analyze_phi (ir_sccp.c:338-467).
fn ir_sccp_analyze_phi(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    i: ir_ref,
    insn: *const ir_insn,
) -> bool {
    unsafe {
    let mut new_const: *const ir_insn = ::core::ptr::null();
    let mut new_copy: ir_ref = IR_UNUSED;
    let mut new_copy_identity: ir_ref = IR_UNUSED;
    let phi_identity = ir_sccp_identity(ctx, values, i);

    if !is_reachable!(ctx, values, (*insn).op1) {
        return false;
    }
    let mut n = (*insn).inputs_count as ir_ref;
    if n > 3 && (*val_at(values, i)).op == IR_TOP {
        let mut j: ir_ref = 0;
        while j < (n >> 2) {
            set_optx(&mut *(val_at(values, i + j + 1)), IR_BOTTOM as u32);
            j += 1;
        }
    }

    let mut p = ops_ptr(insn).add(2) as *const ir_ref;
    let mut merge_input =
        ops_ptr(base(&*(ctx), (*insn).op1)).add(1) as *const ir_ref;
    // First feasible input decides the candidate (goto next);
    // exhausting the loop returns 0.
    let mut found = false;
    loop {
        n -= 1;
        if php_zend_type_core::value_is_nonpositive(n) {
            break;
        }
        debug_assert!(*merge_input > 0);
        if is_reachable!(ctx, values, *merge_input) {
            let input = *p;
            if is_const_ref(input) {
                new_const = base(&*(ctx), input);
                found = true;
                break;
            } else if input != i {
                let v = val_at(values, input) as *const ir_insn;
                if (*v).op == IR_TOP {
                    ir_sccp_add_input(ctx, values, worklist, input);
                } else if (*v).op == IR_COPY {
                    let input2 = (*v).op1;
                    new_copy_identity = ir_sccp_identity(ctx, values, input2);
                    if new_copy_identity == phi_identity {
                        new_copy_identity = IR_UNUSED;
                    } else {
                        new_copy = input2;
                        found = true;
                        break;
                    }
                } else if (*v).op == IR_BOTTOM {
                    if input != phi_identity {
                        new_copy = input;
                        new_copy_identity = input;
                        found = true;
                        break;
                    }
                } else {
                    new_const = v;
                    found = true;
                    break;
                }
            }
        }
        p = p.add(1);
        merge_input = merge_input.add(1);
    }
    if !found {
        return false;
    }

    // next: remaining live merge inputs must agree.
    p = p.add(1);
    merge_input = merge_input.add(1);
    loop {
        n -= 1;
        if php_zend_type_core::value_is_nonpositive(n) {
            break;
        }
        debug_assert!(*merge_input > 0);
        if is_reachable!(ctx, values, *merge_input) {
            let input = *p;
            let mut v: *const ir_insn = ::core::ptr::null();
            let mut check_const = true;
            if is_const_ref(input) {
                if php_zend_type_core::value_is_nonzero(new_copy) {
                    make_bottom_ex!(ctx, values, worklist, i);
                    return true;
                }
                v = base(&*(ctx), input);
            } else if input == i {
                check_const = false;
            } else {
                v = val_at(values, input);
                if (*v).op == IR_TOP {
                    ir_sccp_add_input(ctx, values, worklist, input);
                    check_const = false;
                } else if (*v).op == IR_COPY {
                    let identity = ir_sccp_identity(ctx, values, (*v).op1);
                    if identity == phi_identity || identity == new_copy_identity {
                        check_const = false;
                    } else {
                        make_bottom_ex!(ctx, values, worklist, i);
                        return true;
                    }
                } else if (*v).op == IR_BOTTOM {
                    if input == phi_identity || input == new_copy_identity {
                        check_const = false;
                    } else {
                        make_bottom_ex!(ctx, values, worklist, i);
                        return true;
                    }
                }
            }
            if check_const
                && (php_zend_type_core::ptr_is_absent(new_const.is_null())
                    || opt_of(&*(new_const)) != opt_of(&*(v))
                    || (*new_const).val().u64_ != (*v).val().u64_)
            {
                make_bottom_ex!(ctx, values, worklist, i);
                return true;
            }
        }
        p = p.add(1);
        merge_input = merge_input.add(1);
    }

    if php_zend_type_core::value_is_nonzero(new_copy) {
        debug_assert!(!is_const_ref(new_copy));
        debug_assert!(
            !ir_is_const_op((*val_at(values, new_copy)).op)
                && !ir_is_sym_const((*val_at(values, new_copy)).op)
        );
        return ir_sccp_meet_copy(ctx, values, worklist, i, new_copy);
    }

    ir_sccp_meet_const(ctx, values, worklist, i, new_const)
    }
}

// ir_is_dead_load_ex / ir_is_dead_load / ir_is_dead
// (ir_sccp.c:469-502).
fn ir_is_dead_load_ex(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    flags: u32,
    insn: *const ir_insn,
) -> bool {
    {
    if flags & (IR_OP_FLAG_MEM | IR_OP_FLAG_MEM_MASK)
        == (IR_OP_FLAG_MEM | IR_OP_FLAG_MEM_LOAD)
    {
        return use_count(ctx, ref_) == 1;
    } else if php_zend_helpers::ptr_mut_c(insn).op == IR_ALLOCA || php_zend_helpers::ptr_mut_c(insn).op == IR_BLOCK_BEGIN {
        return use_count(ctx, ref_) == 1;
    }
    false
    }
}

fn ir_is_dead_load(ctx: *const ir_ctx, ref_: ir_ref) -> bool {
    unsafe {
    if use_count(ctx, ref_) == 1 {
        let insn = base(&*(ctx), ref_);
        let flags = ir_op_flags[(*insn).op as usize];
        if flags & (IR_OP_FLAG_MEM | IR_OP_FLAG_MEM_MASK)
            == (IR_OP_FLAG_MEM | IR_OP_FLAG_MEM_LOAD)
        {
            return true;
        } else if (*insn).op == IR_ALLOCA || (*insn).op == IR_BLOCK_BEGIN {
            return true;
        }
    }
    false
    }
}

fn ir_is_dead(ctx: *const ir_ctx, ref_: ir_ref) -> bool {
    unsafe {
    if use_count(ctx, ref_) == 0 {
        is_foldable_op((*base(&*(ctx), ref_)).op)
    } else {
        ir_is_dead_load(ctx, ref_)
    }
    }
}

// ir_sccp_is_true / is_equal / in_range (ir_sccp.c:504-536).
fn ir_sccp_is_true(
    ctx: *const ir_ctx,
    values: *const ir_sccp_val,
    a: ir_ref,
) -> bool {
    unsafe {
    let v = if is_const_ref(a) {
        base(&*(ctx), a) as *const ir_insn
    } else {
        val_at(values, a) as *const ir_insn
    };
    ir_const_is_true(v)
    }
}

fn ir_sccp_is_equal(
    ctx: *const ir_ctx,
    values: *const ir_sccp_val,
    a: ir_ref,
    b: ir_ref,
) -> bool {
    unsafe {
    let v1 = if is_const_ref(a) {
        base(&*(ctx), a) as *const ir_insn
    } else {
        val_at(values, a) as *const ir_insn
    };
    let v2 = if is_const_ref(b) {
        base(&*(ctx), b) as *const ir_insn
    } else {
        val_at(values, b) as *const ir_insn
    };
    debug_assert!(!ir_is_sym_const((*v1).op));
    debug_assert!(!ir_is_sym_const((*v2).op));
    (*v1).val().u64_ == (*v2).val().u64_
    }
}

fn ir_sccp_in_range(
    ctx: *const ir_ctx,
    values: *const ir_sccp_val,
    a: ir_ref,
    b: ir_ref,
    c: ir_ref,
) -> bool {
    unsafe {
    let v1 = if is_const_ref(a) {
        base(&*(ctx), a) as *const ir_insn
    } else {
        val_at(values, a) as *const ir_insn
    };
    let v2 = if is_const_ref(b) {
        base(&*(ctx), b) as *const ir_insn
    } else {
        val_at(values, b) as *const ir_insn
    };
    let v3 = if is_const_ref(c) {
        base(&*(ctx), c) as *const ir_insn
    } else {
        val_at(values, c) as *const ir_insn
    };
    debug_assert!(!ir_is_sym_const((*v1).op));
    debug_assert!(!ir_is_sym_const((*v2).op));
    debug_assert!(!ir_is_sym_const((*v3).op));
    if ir_is_type_signed((*v1).type_) {
        (*v1).val().i64_ >= (*v2).val().i64_ && (*v1).val().i64_ <= (*v3).val().i64_
    } else {
        (*v1).val().u64_ >= (*v2).val().u64_ && (*v1).val().u64_ <= (*v3).val().u64_
    }
    }
}

// ir_sccp_analyze (ir_sccp.c:578-857). IR_SCCP_TRACE /
// IR_DEBUG dumps map to nothing (not defined).
fn ir_sccp_analyze(
    ctx: *const ir_ctx,
    values: *mut ir_sccp_val,
    worklist: *mut ir_bitqueue,
    iter_worklist: *mut ir_bitqueue,
) {
    unsafe {
    (*worklist).pos = 0;
    ir_bitset_incl((*worklist).set, 1);
    loop {
        let i = ir_bitqueue_pop(worklist);
        if php_zend_type_core::value_is_negative(i) {
            break;
        }
        debug_assert!((*val_at(values, i)).op != IR_BOTTOM);
        let mut insn = base(&*(ctx), i) as *const ir_insn;
        let flags = ir_op_flags[(*insn).op as usize];
        if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA) {
            if use_count(ctx, i) == 0 {
                continue;
            } else if (*insn).op == IR_PHI {
                if !ir_sccp_analyze_phi(ctx, values, worklist, i, insn) {
                    continue;
                }
            } else if is_foldable_op((*insn).op) {
                let mut may_benefit = false;
                let mut has_top = false;

                if (*val_at(values, i)).op != IR_TOP || (*insn).op == IR_COPY {
                    may_benefit = true;
                }

                debug_assert!(php_zend_type_core::flags_are_clear(flags, IR_OP_FLAG_VAR_INPUTS));
                let mut n = (flags & IR_OP_FLAG_EDGES_MASK) as ir_ref;
                if (*insn).op == IR_DIV || (*insn).op == IR_MOD {
                    n -= 1;
                }
                let mut p = ops_ptr(insn).add(1) as *const ir_ref;
                while php_zend_type_core::value_is_positive(n) {
                    let input = *p;
                    if php_zend_type_core::value_is_positive(input) {
                        if (*val_at(values, input)).op == IR_TOP {
                            has_top = true;
                            ir_sccp_add_input(ctx, values, worklist, input);
                        } else if (*val_at(values, input)).op != IR_BOTTOM {
                            may_benefit = true;
                        }
                    }
                    p = p.add(1);
                    n -= 1;
                }
                if has_top {
                    continue;
                }
                if !may_benefit {
                    make_bottom_ex!(ctx, values, worklist, i);
                    if (*insn).op == IR_FP2FP
                        || (*insn).op == IR_FP2INT
                        || (*insn).op == IR_TRUNC
                    {
                        ir_bitqueue_add(iter_worklist, i as u32);
                    }
                } else if ir_sccp_fold(ctx, values, worklist, i, insn) == 0 {
                    continue;
                } else if (*val_at(values, i)).op == IR_BOTTOM {
                    insn = base(&*(ctx), i);
                    if (*insn).op == IR_FP2FP
                        || (*insn).op == IR_FP2INT
                        || (*insn).op == IR_TRUNC
                    {
                        ir_bitqueue_add(iter_worklist, i as u32);
                    }
                }
            } else {
                make_bottom_ex!(ctx, values, worklist, i);
                let mut n = (flags & IR_OP_FLAG_EDGES_MASK) as ir_ref;
                let mut p = ops_ptr(insn).add(1) as *const ir_ref;
                while php_zend_type_core::value_is_positive(n) {
                    let input = *p;
                    if php_zend_type_core::value_is_positive(input) && (*val_at(values, input)).op == IR_TOP {
                        ir_sccp_add_input(ctx, values, worklist, input);
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }
        } else if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_BB_START) {
            if (*insn).op == IR_MERGE
                || (*insn).op == IR_LOOP_BEGIN
                || (*insn).op == IR_BEGIN
            {
                ir_bitqueue_add(iter_worklist, i as u32);
            }
            if (*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN {
                let mut unfeasible_inputs: ir_ref = 0;

                let mut n = (*insn).inputs_count as ir_ref;
                if n > 3 && (*val_at(values, i)).op == IR_TOP {
                    let mut j: ir_ref = 0;
                    while j < (n >> 2) {
                        set_optx(&mut *(val_at(values, i + j + 1)), IR_BOTTOM as u32);
                        j += 1;
                    }
                }
                let mut p = ops_ptr(insn).add(1) as *const ir_ref;
                while php_zend_type_core::value_is_positive(n) {
                    let input = *p;
                    debug_assert!(php_zend_type_core::value_is_positive(input));
                    if !is_reachable!(ctx, values, input) {
                        unfeasible_inputs += 1;
                    }
                    p = p.add(1);
                    n -= 1;
                }
                if php_zend_type_core::value_is_zero(unfeasible_inputs) {
                    make_bottom(values, i);
                } else if (*val_at(values, i)).op != IR_MERGE
                    || (*val_at(values, i)).op1 != unfeasible_inputs
                {
                    set_optx(&mut *(val_at(values, i)), IR_MERGE as u32);
                    (*val_at(values, i)).op1 = unfeasible_inputs;
                } else {
                    continue;
                }
                if php_zend_type_core::flags_any_set((*ctx).flags2, IR_MEM2SSA_VARS) {
                    let use_list = (*ctx).use_lists.offset(i as isize);
                    let mut n = (*use_list).count;
                    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize)
                        as *const ir_ref;
                    while php_zend_type_core::value_is_positive(n) {
                        let use_ = *p;
                        if (*val_at(values, use_)).op != IR_BOTTOM {
                            if (*base(&*(ctx), use_)).op == IR_PHI {
                                ir_bitqueue_del(worklist, use_ as u32);
                                if use_count(ctx, use_) != 0
                                    && ir_sccp_analyze_phi(
                                        ctx,
                                        values,
                                        worklist,
                                        use_,
                                        base(&*(ctx), use_),
                                    )
                                {
                                    ir_sccp_add_uses(ctx, values, worklist, use_);
                                }
                            } else {
                                ir_bitqueue_add(worklist, use_ as u32);
                            }
                        }
                        p = p.add(1);
                        n -= 1;
                    }
                    continue;
                }
            } else {
                debug_assert!(
                    (*insn).op == IR_START || is_reachable!(ctx, values, (*insn).op1)
                );
                make_bottom(values, i);
            }
        } else {
            debug_assert!(php_zend_type_core::value_is_positive((*insn).op1));
            if !is_reachable!(ctx, values, (*insn).op1) {
                continue;
            }
            if (*insn).op == IR_IF {
                if is_top(values, (*insn).op2) {
                    ir_sccp_add_input(ctx, values, worklist, (*insn).op2);
                    continue;
                }
                if is_const(values, (*insn).op2) {
                    let b = ir_sccp_is_true(ctx, values, (*insn).op2);
                    let use_list = (*ctx).use_lists.offset(i as isize);
                    debug_assert!((*use_list).count == 2);
                    let p = (*ctx).use_edges.offset((*use_list).refs as isize);
                    let mut use_ = *p;
                    let use_insn = base(&*(ctx), use_);
                    debug_assert!(
                        (*use_insn).op == IR_IF_TRUE || (*use_insn).op == IR_IF_FALSE
                    );
                    if ((*use_insn).op == IR_IF_TRUE) != b {
                        use_ = *p.add(1);
                        debug_assert!(
                            (*base(&*(ctx), use_)).op == IR_IF_TRUE
                                || (*base(&*(ctx), use_)).op == IR_IF_FALSE
                        );
                    }
                    if (*val_at(values, i)).op == IR_TOP {
                        set_optx(&mut *(val_at(values, i)), IR_IF as u32);
                        (*val_at(values, i)).op1 = use_;
                        ir_bitqueue_add(worklist, use_ as u32);
                        continue;
                    } else if (*val_at(values, i)).op == IR_IF
                        && (*val_at(values, i)).op1 == use_
                    {
                        continue;
                    }
                }
                make_bottom(values, i);
                ir_bitqueue_add(iter_worklist, i as u32);
            } else if (*insn).op == IR_SWITCH {
                if is_top(values, (*insn).op2) {
                    ir_sccp_add_input(ctx, values, worklist, (*insn).op2);
                    continue;
                }
                if is_const(values, (*insn).op2) {
                    let mut use_case: ir_ref = IR_UNUSED;

                    let use_list = (*ctx).use_lists.offset(i as isize);
                    let mut n = (*use_list).count;
                    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize)
                        as *const ir_ref;
                    while php_zend_type_core::value_is_positive(n) {
                        let use_ = *p;
                        debug_assert!(php_zend_type_core::value_is_positive(use_));
                        let use_insn = base(&*(ctx), use_);
                        if (*use_insn).op == IR_CASE_VAL {
                            if ir_sccp_is_equal(ctx, values, (*insn).op2, (*use_insn).op2)
                            {
                                use_case = use_;
                                break;
                            }
                        } else if (*use_insn).op == IR_CASE_DEFAULT {
                            use_case = use_;
                        } else if (*use_insn).op == IR_CASE_RANGE
                            && ir_sccp_in_range(
                                ctx,
                                values,
                                (*insn).op2,
                                (*use_insn).op2,
                                (*use_insn).op3,
                            )
                        {
                            use_case = use_;
                            break;
                        }
                        p = p.add(1);
                        n -= 1;
                    }
                    if php_zend_type_core::value_is_nonzero(use_case) {
                        if (*val_at(values, i)).op == IR_TOP {
                            set_optx(&mut *(val_at(values, i)), IR_IF as u32);
                            (*val_at(values, i)).op1 = use_case;
                            ir_bitqueue_add(worklist, use_case as u32);
                            continue;
                        } else if (*val_at(values, i)).op == IR_IF
                            || (*val_at(values, i)).op1 == use_case
                        {
                            continue;
                        }
                    }
                }
                make_bottom(values, i);
            } else if ir_is_dead_load_ex(ctx, i, flags, insn) {
                ir_bitqueue_add(iter_worklist, i as u32);
                make_bottom(values, i);
            } else {
                let mut n = (flags & IR_OP_FLAG_EDGES_MASK) as ir_ref;
                if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_VAR_INPUTS) {
                    n = (*insn).inputs_count as ir_ref;
                    if n > 3 {
                        let mut j: ir_ref = 0;
                        while j < (n >> 2) {
                            set_optx(&mut *(val_at(values, i + j + 1)), IR_BOTTOM as u32);
                            j += 1;
                        }
                        let mut j: ir_ref = 2;
                        let mut p = ops_ptr(insn).add(j as usize) as *const ir_ref;
                        while j <= n {
                            debug_assert!(
                                ir_opnd_kind(flags, j) == IR_OPND_DATA
                            );
                            let use_ = *p;
                            if php_zend_type_core::value_is_positive(use_) && (*val_at(values, use_)).op == IR_TOP {
                                ir_sccp_add_input(ctx, values, worklist, use_);
                            }
                            j += 1;
                            p = p.add(1);
                        }
                    } else if n >= 2 {
                        debug_assert!(ir_opnd_kind(flags, 2) == IR_OPND_DATA);
                        let use_ = (*insn).op2;
                        if php_zend_type_core::value_is_positive(use_) && (*val_at(values, use_)).op == IR_TOP {
                            ir_sccp_add_input(ctx, values, worklist, use_);
                        }
                        if n > 2 {
                            debug_assert!(n == 3);
                            debug_assert!(
                                ir_opnd_kind(flags, 3) == IR_OPND_DATA
                            );
                            let use_ = (*insn).op3;
                            if php_zend_type_core::value_is_positive(use_) && (*val_at(values, use_)).op == IR_TOP {
                                ir_sccp_add_input(ctx, values, worklist, use_);
                            }
                        }
                    }
                } else if n >= 2 {
                    debug_assert!(ir_opnd_kind(flags, 2) == IR_OPND_DATA);
                    let use_ = (*insn).op2;
                    if php_zend_type_core::value_is_positive(use_) && (*val_at(values, use_)).op == IR_TOP {
                        ir_sccp_add_input(ctx, values, worklist, use_);
                    }
                    if n > 2 {
                        debug_assert!(n == 3);
                        debug_assert!(ir_opnd_kind(flags, 3) == IR_OPND_DATA);
                        let use_ = (*insn).op3;
                        if php_zend_type_core::value_is_positive(use_) && (*val_at(values, use_)).op == IR_TOP {
                            ir_sccp_add_input(ctx, values, worklist, use_);
                        }
                    }
                }
                make_bottom(values, i);
            }
        }
        ir_sccp_add_uses(ctx, values, worklist, i);
    }
    }
}

// ir_sccp_make_nop (ir_sccp.c:859-871).
fn ir_sccp_make_nop(ctx: *mut ir_ctx, ref_: ir_ref) {
    unsafe {
    clear_uses(ctx, ref_);
    let insn = base(&*(ctx), ref_);
    let n = (*insn).inputs_count as ir_ref;
    set_opt(&mut *(insn), IR_NOP as u32);
    let mut j: ir_ref = 1;
    let mut p = ops_ptr(insn).add(1);
    while j <= n {
        *p = IR_UNUSED;
        j += 1;
        p = p.add(1);
    }
    }
}

// ir_sccp_remove_insn (ir_sccp.c:873-894).
fn ir_sccp_remove_insn(
    ctx: *mut ir_ctx,
    values: *const ir_sccp_val,
    ref_: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    clear_uses(ctx, ref_);
    let insn = base(&*(ctx), ref_);
    let n = (*insn).inputs_count as ir_ref;
    set_opt(&mut *(insn), IR_NOP as u32);
    let mut j: ir_ref = 1;
    let mut p = ops_ptr(insn).add(1);
    while j <= n {
        let input = *p;
        *p = IR_UNUSED;
        if php_zend_type_core::value_is_positive(input) && (*val_at(values, input)).op > IR_COPY {
            ir_use_list_remove_one(ctx, input, ref_);
            if ir_is_dead(ctx, input) {
                ir_bitqueue_add(worklist, input as u32);
            }
        }
        j += 1;
        p = p.add(1);
    }
    }
}

// ir_sccp_replace_insn (ir_sccp.c:896-972).
fn ir_sccp_replace_insn(
    ctx: *mut ir_ctx,
    values: *const ir_sccp_val,
    ref_: ir_ref,
    new_ref: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    debug_assert!(ref_ != new_ref);

    let mut insn = base(&*(ctx), ref_);

    if php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_MEM)
        && is_reachable!(ctx, values, (*insn).op1)
    {
        let prev = (*insn).op1;
        let next = ir_next_control(ctx, ref_);
        (*base(&*(ctx), next)).op1 = prev;
        ir_use_list_remove_one(ctx, ref_, next);
        ir_use_list_replace_one(ctx, prev, ref_, next);
        (*insn).op1 = IR_UNUSED;
    }

    let mut n = (*insn).inputs_count as ir_ref;
    set_opt(&mut *(insn), IR_NOP as u32);
    let mut j: ir_ref = 1;
    let mut p = ops_ptr(insn).add(1);
    while j <= n {
        let input = *p;
        *p = IR_UNUSED;
        if php_zend_type_core::value_is_positive(input) && (*val_at(values, input)).op > IR_COPY {
            ir_use_list_remove_one(ctx, input, ref_);
            if ir_is_dead(ctx, input) {
                ir_bitqueue_add(worklist, input as u32);
            }
        }
        j += 1;
        p = p.add(1);
    }

    let mut use_list = (*ctx).use_lists.offset(ref_ as isize);
    n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    if php_zend_type_core::value_is_nonpositive(new_ref) {
        while php_zend_type_core::value_is_nonzero(n) {
            let use_ = *p;
            if (*val_at(values, use_)).op > IR_COPY {
                insn = base(&*(ctx), use_);
                let i = ir_insn_find_op(insn, ref_) as ir_ref;
                if php_zend_type_core::value_is_nonzero(i) {
                    debug_assert!(php_zend_type_core::value_is_positive(i));
                    ir_insn_set_op(insn, i, new_ref);
                    ir_bitqueue_add(worklist, use_ as u32);
                }
            }
            p = p.add(1);
            n -= 1;
        }
    } else {
        let mut j: ir_ref = 0;
        while j < n {
            let use_ = *p;
            if (*val_at(values, use_)).op == IR_BOTTOM {
                insn = base(&*(ctx), use_);
                let i = ir_insn_find_op(insn, ref_) as ir_ref;
                debug_assert!(php_zend_type_core::value_is_positive(i));
                ir_insn_set_op(insn, i, new_ref);
                if ir_use_list_add(ctx, new_ref, use_) {
                    use_list = (*ctx).use_lists.offset(ref_ as isize);
                    n = (*use_list).count;
                    p = (*ctx)
                        .use_edges
                        .offset(((*use_list).refs + j) as isize);
                }
                ir_bitqueue_add(worklist, use_ as u32);
            }
            j += 1;
            p = p.add(1);
        }
    }
    clear_uses(ctx, ref_);
    }
}

// ir_sccp_remove_if (ir_sccp.c:974-996).
fn ir_sccp_remove_if(
    ctx: *mut ir_ctx,
    _values: *const ir_sccp_val,
    ref_: ir_ref,
    dst: ir_ref,
) {
    unsafe {
    let insn = base(&*(ctx), ref_);
    if use_count(ctx, dst) == 1 {
        let next = use_edge(ctx, dst, 0);
        let next_insn = base(&*(ctx), next);
        (*next_insn).op1 = (*insn).op1;
        ir_use_list_replace_one(ctx, (*insn).op1, ref_, next);
        ir_sccp_make_nop(ctx, ref_);
        ir_sccp_make_nop(ctx, dst);
    } else {
        (*insn).op2 = IR_UNUSED;
        set_optx(&mut *(insn), ir_optx(IR_END as u32, IR_VOID as u32, 1));
        let next_insn = base(&*(ctx), dst);
        (*next_insn).op = IR_BEGIN;
        (*next_insn).op2 = IR_UNUSED;
    }
    }
}

// ir_sccp_remove_unfeasible_merge_inputs (ir_sccp.c:998-1120).
fn ir_sccp_remove_unfeasible_merge_inputs(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) -> bool {
    unsafe {
    debug_assert!((*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN);
    let old_merge_inputs = (*insn).inputs_count as ir_ref;
    let mut new_merge_inputs: ir_ref = 0;
    let mut holder: ir_bitset_base_t = 0;
    let life_inputs: ir_bitset = if old_merge_inputs < IR_BITSET_BITS as ir_ref {
        &mut holder
    } else {
        ir_bitset_malloc((old_merge_inputs + 1) as u32)
    };

    let mut i: ir_ref = 1;
    while i <= old_merge_inputs {
        let input = ir_insn_op(insn, i);
        if php_zend_type_core::value_is_nonzero(input) {
            new_merge_inputs += 1;
            if new_merge_inputs != i {
                ir_insn_set_op(insn, new_merge_inputs, input);
            }
            ir_bitset_incl(life_inputs, i as u32);
        }
        i += 1;
    }

    if new_merge_inputs == old_merge_inputs {
        if life_inputs != &mut holder as ir_bitset {
            ir_mem_free(life_inputs as *mut c_void);
        }
        return false;
    }

    let mut i = new_merge_inputs + 1;
    while i <= old_merge_inputs {
        ir_insn_set_op(insn, i, IR_UNUSED);
        i += 1;
    }

    if new_merge_inputs <= 1 {
        set_optx(&mut *(insn), ir_optx(IR_BEGIN as u32, IR_VOID as u32, 1));
        ir_bitqueue_add(worklist, ref_ as u32);
    } else {
        (*insn).inputs_count = new_merge_inputs as u16;
    }

    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    if (*use_list).count > 1 {
        let mut use_count2: ir_ref = 0;
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
        let mut q = p;
        let mut i: ir_ref = 0;
        while i < (*use_list).count {
            let use_ = *p;
            let use_insn = base(&*(ctx), use_);

            if (*use_insn).op == IR_PHI {
                let mut j: ir_ref = 1;
                let mut k: ir_ref = 1;
                while j <= old_merge_inputs {
                    let input = ir_insn_op(use_insn, j + 1);
                    if ir_bitset_in(life_inputs, j as u32) {
                        debug_assert!(php_zend_type_core::value_is_nonzero(input));
                        if k != j {
                            ir_insn_set_op(use_insn, k + 1, input);
                        }
                        k += 1;
                    } else if php_zend_type_core::value_is_positive(input) {
                        ir_use_list_remove_one(ctx, input, use_);
                    }
                    j += 1;
                }
                while k <= old_merge_inputs {
                    k += 1;
                    ir_insn_set_op(use_insn, k, IR_UNUSED);
                }

                if php_zend_type_core::value_is_zero(new_merge_inputs) {
                    debug_assert!(false);
                    p = p.add(1);
                    i += 1;
                    continue;
                } else if php_zend_type_core::value_is_one(new_merge_inputs) {
                    set_optx(&mut *(use_insn), ir_optx(IR_COPY as u32, (*use_insn).type_ as u32, 1));
                    (*use_insn).op1 = (*use_insn).op2;
                    (*use_insn).op2 = IR_UNUSED;
                    ir_bitqueue_add(worklist, use_ as u32);
                    p = p.add(1);
                    i += 1;
                    continue;
                } else {
                    (*use_insn).inputs_count = (new_merge_inputs + 1) as u16;
                }
            }
            if p != q {
                *q = use_;
            }
            q = q.add(1);
            use_count2 += 1;
            p = p.add(1);
            i += 1;
        }
        let mut i = use_count2;
        while i < (*use_list).count {
            *q = IR_UNUSED;
            q = q.add(1);
            i += 1;
        }
        (*use_list).count = use_count2;
    }

    if life_inputs != &mut holder as ir_bitset {
        ir_mem_free(life_inputs as *mut c_void);
    }

    true
    }
}

// ir_sccp_transform (ir_sccp.c:1122-1187).
fn ir_sccp_transform(
    ctx: *mut ir_ctx,
    values: *const ir_sccp_val,
    worklist: *mut ir_bitqueue,
    iter_worklist: *mut ir_bitqueue,
) {
    unsafe {
    let mut i: ir_ref = 1;
    let mut value = values.add(1);
    while i < (*ctx).insns_count {
        if (*value).op == IR_BOTTOM {
            // continue
        } else if ir_is_const_op((*value).op) {
            let j = ir_const(ctx, (*value).val(), (*value).type_);
            ir_sccp_replace_insn(ctx, values, i, j, iter_worklist);
        } else if ir_is_sym_const((*value).op) {
            let j = ir_const_ex(ctx, (*value).val(), (*value).type_, (*value).optx());
            ir_sccp_replace_insn(ctx, values, i, j, iter_worklist);
        } else if (*value).op == IR_COPY {
            let identity = ir_sccp_identity(ctx, values, (*value).op1);
            ir_sccp_replace_insn(ctx, values, i, identity, iter_worklist);
        } else if (*value).op == IR_TOP {
            let insn = base(&*(ctx), i);
            if (*insn).op == IR_NOP {
                // already removed
            } else if ir_op_flags[(*insn).op as usize]
                & (IR_OP_FLAG_DATA | IR_OP_FLAG_MEM)
                != 0
            {
                if (*insn).op != IR_PARAM {
                    ir_sccp_remove_insn(ctx, values, i, iter_worklist);
                }
            } else {
                if php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_TERMINATOR) {
                    let mut prev = (*base(&*(ctx), 1)).op1;
                    if prev == i {
                        (*base(&*(ctx), 1)).op1 = (*insn).op3;
                    } else {
                        while php_zend_type_core::value_is_nonzero(prev) {
                            if (*base(&*(ctx), prev)).op3 == i {
                                (*base(&*(ctx), prev)).op3 = (*insn).op3;
                                break;
                            }
                            prev = (*base(&*(ctx), prev)).op3;
                        }
                    }
                }
                ir_sccp_replace_insn(ctx, values, i, IR_UNUSED, iter_worklist);
            }
        } else if (*value).op == IR_IF {
            ir_sccp_remove_if(ctx, values, i, (*value).op1);
        } else if (*value).op == IR_MERGE {
            ir_bitqueue_add(worklist, i as u32);
        }
        value = value.add(1);
        i += 1;
    }

    loop {
        let i = ir_bitqueue_pop(worklist);
        if php_zend_type_core::value_is_negative(i) {
            break;
        }
        debug_assert!((*val_at(values, i)).op == IR_MERGE);
        ir_sccp_remove_unfeasible_merge_inputs(ctx, i, base(&*(ctx), i), iter_worklist);
    }
    }
}

// ir_iter_add_uses (ir_sccp.c:1189-1198).
pub fn ir_iter_add_uses(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        ir_bitqueue_add(worklist, *p as u32);
        p = p.add(1);
        n -= 1;
    }
    }
}

// ir_iter_add_related_uses (ir_sccp.c:1210-1226). Note the
// C reads use_insn from ref, not from use (kept verbatim).
fn ir_iter_add_related_uses(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    let insn = base(&*(ctx), ref_);
    if (*insn).op == IR_ADD || (*insn).op == IR_SUB {
        let use_list = (*ctx).use_lists.offset(ref_ as isize);
        if php_zend_type_core::value_is_one((*use_list).count) {
            let use_ = *(*ctx).use_edges.offset((*use_list).refs as isize);
            let use_insn = base(&*(ctx), ref_);
            if (*use_insn).op == IR_ADD || (*use_insn).op == IR_SUB {
                ir_bitqueue_add(worklist, use_ as u32);
            }
        }
    }
    }
}

// ir_iter_remove_insn (ir_sccp.c:1228-1251).
fn ir_iter_remove_insn(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    clear_uses(ctx, ref_);
    let insn = base(&*(ctx), ref_);
    let n = (*insn).inputs_count as ir_ref;
    set_opt(&mut *(insn), IR_NOP as u32);
    let mut j: ir_ref = 1;
    let mut p = ops_ptr(insn).add(1);
    while j <= n {
        let input = *p;
        *p = IR_UNUSED;
        if php_zend_type_core::value_is_positive(input) {
            ir_use_list_remove_one(ctx, input, ref_);
            if ir_is_dead(ctx, input) {
                ir_bitqueue_add(worklist, input as u32);
            } else if (*base(&*(ctx), input)).op == IR_PHI && use_count(ctx, input) == 1 {
                ir_bitqueue_add(worklist, (*base(&*(ctx), input)).op1 as u32);
            }
        }
        j += 1;
        p = p.add(1);
    }
    }
}

// ir_iter_replace (ir_sccp.c:1253-1295).
pub fn ir_iter_replace(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    new_ref: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    debug_assert!(ref_ != new_ref);

    let mut use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    if php_zend_type_core::value_is_nonpositive(new_ref) {
        while php_zend_type_core::value_is_nonzero(n) {
            let use_ = *p;
            debug_assert!(use_ != ref_);
            let insn = base(&*(ctx), use_);
            let i = ir_insn_find_op(insn, ref_) as ir_ref;
            debug_assert!(php_zend_type_core::value_is_positive(i));
            ir_insn_set_op(insn, i, new_ref);
            ir_bitqueue_add(worklist, use_ as u32);
            ir_iter_add_related_uses(ctx, use_, worklist);
            p = p.add(1);
            n -= 1;
        }
    } else {
        let mut j: ir_ref = 0;
        while j < n {
            let use_ = *p;
            debug_assert!(use_ != ref_);
            let insn = base(&*(ctx), use_);
            let i = ir_insn_find_op(insn, ref_) as ir_ref;
            debug_assert!(php_zend_type_core::value_is_positive(i));
            ir_insn_set_op(insn, i, new_ref);
            if ir_use_list_add(ctx, new_ref, use_) {
                use_list = (*ctx).use_lists.offset(ref_ as isize);
                n = (*use_list).count;
                p = (*ctx).use_edges.offset(((*use_list).refs + j) as isize);
            }
            ir_bitqueue_add(worklist, use_ as u32);
            j += 1;
            p = p.add(1);
        }
    }
    }
}

// ir_iter_replace_insn (ir_sccp.c:1297-1323).
fn ir_iter_replace_insn(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    new_ref: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    let insn = base(&*(ctx), ref_);
    let n = (*insn).inputs_count as ir_ref;
    set_opt(&mut *(insn), IR_NOP as u32);
    let mut j: ir_ref = 1;
    let mut p = ops_ptr(insn).add(1);
    while j <= n {
        let input = *p;
        *p = IR_UNUSED;
        if php_zend_type_core::value_is_positive(input) {
            ir_use_list_remove_one(ctx, input, ref_);
            if ir_is_dead(ctx, input) {
                ir_bitqueue_add(worklist, input as u32);
            } else if (*base(&*(ctx), input)).op == IR_PHI && use_count(ctx, input) == 1 {
                ir_bitqueue_add(worklist, (*base(&*(ctx), input)).op1 as u32);
            }
        }
        j += 1;
        p = p.add(1);
    }

    ir_iter_replace(ctx, ref_, new_ref, worklist);

    clear_uses(ctx, ref_);
    }
}

// ir_iter_update_op (ir_sccp.c:1325-1342).
pub fn ir_iter_update_op(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    idx: u32,
    new_val: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    let insn = base(&*(ctx), ref_);
    let old_val = ir_insn_op(insn, idx as ir_ref);

    debug_assert!(old_val != new_val);
    if !is_const_ref(new_val) {
        ir_use_list_add(ctx, new_val, ref_);
    }
    ir_insn_set_op(insn, idx as ir_ref, new_val);
    if !is_const_ref(old_val) {
        ir_use_list_remove_one(ctx, old_val, ref_);
        if ir_is_dead(ctx, old_val) {
            ir_bitqueue_add(worklist, old_val as u32);
        }
    }
    }
}

// ir_iter_find_cse1 (ir_sccp.c:1344-1362).
fn ir_iter_find_cse1(ctx: *const ir_ctx, optx: u32, op1: ir_ref) -> ir_ref {
    unsafe {
    debug_assert!(!is_const_ref(op1));

    let use_list = (*ctx).use_lists.offset(op1 as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        let use_insn = base(&*(ctx), use_);
        if (*use_insn).optx() == optx {
            debug_assert!((*use_insn).op1 == op1);
            return use_;
        }
        p = p.add(1);
        n -= 1;
    }
    IR_UNUSED
    }
}

// ir_iter_find_cse (ir_sccp.c:1364-1447).
fn ir_iter_find_cse(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    opt: u32,
    op1: ir_ref,
    op2: ir_ref,
    op3: ir_ref,
    worklist: *mut ir_bitqueue,
) -> ir_ref {
    unsafe {
    let mut n =
        (ir_op_flags[(opt & IR_OPT_OP_MASK) as usize] & IR_OP_FLAG_EDGES_MASK) as ir_ref;
    let mut use_list: *const ir_use_list = ::core::ptr::null();

    if n == 2 {
        if !is_const_ref(op1) {
            use_list = (*ctx).use_lists.offset(op1 as isize);
        }
        if !is_const_ref(op2)
            && (php_zend_type_core::ptr_is_absent(use_list.is_null()) || (*use_list).count > use_count(ctx, op2))
        {
            use_list = (*ctx).use_lists.offset(op2 as isize);
        }
        if php_zend_type_core::ptr_is_present(use_list.is_null()) {
            n = (*use_list).count;
            let mut p =
                (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
            while php_zend_type_core::value_is_positive(n) {
                let use_ = *p;
                if use_ != ref_ {
                    let use_insn = base(&*(ctx), use_);
                    if opt_of(&*(use_insn)) == opt
                        && (*use_insn).op1 == op1
                        && (*use_insn).op2 == op2
                    {
                        debug_assert!((*use_insn).op3 == op3);
                        if use_ < ref_ {
                            return use_;
                        } else {
                            ir_bitqueue_add(worklist, use_ as u32);
                        }
                    }
                }
                p = p.add(1);
                n -= 1;
            }
        }
    } else if n < 2 {
        if php_zend_type_core::value_is_positive(op1) {
            debug_assert!(php_zend_type_core::value_is_one(n));
            use_list = (*ctx).use_lists.offset(op1 as isize);
            n = (*use_list).count;
            let mut p =
                (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
            while php_zend_type_core::value_is_positive(n) {
                let use_ = *p;
                if use_ != ref_ {
                    let use_insn = base(&*(ctx), use_);
                    if opt_of(&*(use_insn)) == opt {
                        debug_assert!((*use_insn).op1 == op1);
                        debug_assert!((*use_insn).op2 == op2);
                        debug_assert!((*use_insn).op3 == op3);
                        if use_ < ref_ {
                            return use_;
                        } else {
                            ir_bitqueue_add(worklist, use_ as u32);
                        }
                    }
                }
                p = p.add(1);
                n -= 1;
            }
        }
    } else {
        debug_assert!(n == 3);
        if !is_const_ref(op1) {
            use_list = (*ctx).use_lists.offset(op1 as isize);
        }
        if !is_const_ref(op2)
            && (php_zend_type_core::ptr_is_absent(use_list.is_null()) || (*use_list).count > use_count(ctx, op2))
        {
            use_list = (*ctx).use_lists.offset(op2 as isize);
        }
        if php_zend_type_core::value_is_positive(op3) && (php_zend_type_core::ptr_is_absent(use_list.is_null()) || (*use_list).count > use_count(ctx, op3)) {
            use_list = (*ctx).use_lists.offset(op3 as isize);
        }
        if php_zend_type_core::ptr_is_present(use_list.is_null()) {
            n = (*use_list).count;
            let mut p =
                (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
            while php_zend_type_core::value_is_positive(n) {
                let use_ = *p;
                if use_ != ref_ {
                    let use_insn = base(&*(ctx), use_);
                    if opt_of(&*(use_insn)) == opt
                        && (*use_insn).op1 == op1
                        && (*use_insn).op2 == op2
                        && (*use_insn).op3 == op3
                    {
                        if use_ < ref_ {
                            return use_;
                        } else {
                            ir_bitqueue_add(worklist, use_ as u32);
                        }
                    }
                }
                p = p.add(1);
                n -= 1;
            }
        }
    }
    IR_UNUSED
    }
}

// ir_iter_fold (ir_sccp.c:1449-1535).
fn ir_iter_fold(ctx: *mut ir_ctx, ref_: ir_ref, worklist: *mut ir_bitqueue) {
    unsafe {
    let mut insn = base(&*(ctx), ref_);
    let mut opt = opt_of(&*(insn));
    let mut op1 = (*insn).op1;
    let mut op2 = (*insn).op2;
    let mut op3 = (*insn).op3;

    loop {
        let op1_insn = base(&*(ctx), op1) as *const ir_insn;
        let op2_insn = base(&*(ctx), op2) as *const ir_insn;
        let op3_insn = base(&*(ctx), op3) as *const ir_insn;

        let fold_result =
            ir_folding(ctx, opt, op1, op2, op3, op1_insn, op2_insn, op3_insn);
        match fold_result {
            IR_FOLD_DO_RESTART => {
                opt = (*ctx).fold_insn.optx();
                op1 = (*ctx).fold_insn.op1;
                op2 = (*ctx).fold_insn.op2;
                op3 = (*ctx).fold_insn.op3;
            }
            IR_FOLD_DO_CSE | IR_FOLD_DO_EMIT => {
                if fold_result == IR_FOLD_DO_CSE {
                    let copy = ir_iter_find_cse(
                        ctx,
                        ref_,
                        opt_of(&*(&(*ctx).fold_insn)),
                        (*ctx).fold_insn.op1,
                        (*ctx).fold_insn.op2,
                        (*ctx).fold_insn.op3,
                        worklist,
                    );
                    if php_zend_type_core::value_is_nonzero(copy) {
                        ir_iter_replace_insn(ctx, ref_, copy, worklist);
                        return;
                    }
                }
                insn = base(&*(ctx), ref_);
                if opt_of(&*(insn)) != opt_of(&*(&(*ctx).fold_insn))
                    || (*insn).op1 != (*ctx).fold_insn.op1
                    || (*insn).op2 != (*ctx).fold_insn.op2
                    || (*insn).op3 != (*ctx).fold_insn.op3
                {
                    set_optx(&mut *(insn), opt_of(&*(&(*ctx).fold_insn)));
                    debug_assert!(
                        ir_op_flags[(opt & IR_OPT_OP_MASK) as usize]
                            & IR_OP_FLAG_VAR_INPUTS == 0
                    );
                    (*insn).inputs_count = (ir_op_flags
                        [(opt & IR_OPT_OP_MASK) as usize]
                        & IR_OP_FLAG_EDGES_MASK) as u16;
                    if (*insn).op1 != (*ctx).fold_insn.op1 {
                        if php_zend_type_core::value_is_positive((*insn).op1) {
                            ir_use_list_remove_one(ctx, (*insn).op1, ref_);
                        }
                        if php_zend_type_core::value_is_positive((*ctx).fold_insn.op1) {
                            ir_use_list_add(ctx, (*ctx).fold_insn.op1, ref_);
                        }
                    }
                    if (*insn).op2 != (*ctx).fold_insn.op2 {
                        if php_zend_type_core::value_is_positive((*insn).op2) {
                            ir_use_list_remove_one(ctx, (*insn).op2, ref_);
                        }
                        if php_zend_type_core::value_is_positive((*ctx).fold_insn.op2) {
                            ir_use_list_add(ctx, (*ctx).fold_insn.op2, ref_);
                        }
                    }
                    if (*insn).op3 != (*ctx).fold_insn.op3 {
                        if php_zend_type_core::value_is_positive((*insn).op3) {
                            ir_use_list_remove_one(ctx, (*insn).op3, ref_);
                        }
                        if php_zend_type_core::value_is_positive((*ctx).fold_insn.op3) {
                            ir_use_list_add(ctx, (*ctx).fold_insn.op3, ref_);
                        }
                    }
                    (*insn).op1 = (*ctx).fold_insn.op1;
                    (*insn).op2 = (*ctx).fold_insn.op2;
                    (*insn).op3 = (*ctx).fold_insn.op3;

                    ir_iter_add_uses(ctx, ref_, worklist);
                }
                return;
            }
            IR_FOLD_DO_COPY => {
                op1 = (*ctx).fold_insn.op1;
                ir_iter_replace_insn(ctx, ref_, op1, worklist);
                return;
            }
            IR_FOLD_DO_CONST => {
                op1 = ir_const(ctx, (*ctx).fold_insn.val(), (*ctx).fold_insn.type_);
                ir_iter_replace_insn(ctx, ref_, op1, worklist);
                return;
            }
            _ => {
                debug_assert!(false);
                return;
            }
        }
    }
    }
}

// ir_may_promote_d2f (ir_sccp.c:1537-1568).
fn ir_may_promote_d2f(ctx: *const ir_ctx, ref_: ir_ref) -> bool {
    unsafe {
    let insn = base(&*(ctx), ref_);
    debug_assert!((*insn).type_ == IR_DOUBLE);
    if is_const_ref(ref_) {
        !ir_is_sym_const((*insn).op) && (*insn).val().d == (*insn).val().d as f32 as f64
    } else {
        match (*insn).op {
            IR_FP2FP => true,
            IR_NEG | IR_ABS => {
                use_count(ctx, ref_) == 1 && ir_may_promote_d2f(ctx, (*insn).op1)
            }
            IR_ADD | IR_SUB | IR_MUL | IR_DIV | IR_MIN | IR_MAX => {
                use_count(ctx, ref_) == 1
                    && ir_may_promote_d2f(ctx, (*insn).op1)
                    && ir_may_promote_d2f(ctx, (*insn).op2)
            }
            _ => false,
        }
    }
    }
}

// ir_may_promote_f2d (ir_sccp.c:1570-1601).
fn ir_may_promote_f2d(ctx: *const ir_ctx, ref_: ir_ref) -> bool {
    unsafe {
    let insn = base(&*(ctx), ref_);
    debug_assert!((*insn).type_ == IR_FLOAT);
    if is_const_ref(ref_) {
        !ir_is_sym_const((*insn).op) && (*insn).val().f == (*insn).val().f as f64 as f32
    } else {
        match (*insn).op {
            IR_FP2FP => true,
            IR_NEG | IR_ABS => {
                use_count(ctx, ref_) == 1 && ir_may_promote_f2d(ctx, (*insn).op1)
            }
            IR_ADD | IR_SUB | IR_MUL | IR_MIN | IR_MAX => {
                use_count(ctx, ref_) == 1
                    && ir_may_promote_f2d(ctx, (*insn).op1)
                    && ir_may_promote_f2d(ctx, (*insn).op2)
            }
            _ => false,
        }
    }
    }
}

// Shared FP2FP arm of ir_promote_d2f/f2d.
fn promote_fp2fp(
    ctx: *mut ir_ctx,
    mut ref_: ir_ref,
    use_: ir_ref,
    insn: *mut ir_insn,
) -> ir_ref {
    unsafe {
    let mut count = use_count(ctx, ref_) as u32;
    ir_use_list_remove_all(ctx, ref_, use_);
    if use_count(ctx, ref_) == 0 {
        ir_use_list_replace_one(ctx, (*insn).op1, ref_, use_);
        if count > 1 {
            loop {
                ir_use_list_add(ctx, (*insn).op1, use_);
                count -= 1;
                if count <= 1 {
                    break;
                }
            }
        }
        ref_ = (*insn).op1;
        make_nop(&mut *(insn));
        return ref_;
    } else {
        ir_use_list_add(ctx, (*insn).op1, use_);
        count -= use_count(ctx, ref_) as u32;
        if count > 1 {
            loop {
                ir_use_list_add(ctx, (*insn).op1, use_);
                count -= 1;
                if count <= 1 {
                    break;
                }
            }
        }
    }
    (*insn).op1
    }
}

// ir_promote_d2f (ir_sccp.c:1603-1665).
fn ir_promote_d2f(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    use_: ir_ref,
    worklist: *mut ir_bitqueue,
) -> ir_ref {
    unsafe {
    let insn = base(&*(ctx), ref_);
    debug_assert!((*insn).type_ == IR_DOUBLE);
    if is_const_ref(ref_) {
        return ir_const_float(ctx, (*insn).val().d as f32);
    }
    ir_bitqueue_add(worklist, ref_ as u32);
    match (*insn).op {
        IR_FP2FP => promote_fp2fp(ctx, ref_, use_, insn),
        IR_NEG | IR_ABS => {
            (*insn).op1 = ir_promote_d2f(ctx, (*insn).op1, ref_, worklist);
            (*insn).type_ = IR_FLOAT;
            ref_
        }
        IR_ADD | IR_SUB | IR_MUL | IR_DIV | IR_MIN | IR_MAX => {
            if (*insn).op1 == (*insn).op2 {
                let promoted = ir_promote_d2f(ctx, (*insn).op1, ref_, worklist);
                (*insn).op2 = promoted;
                (*insn).op1 = promoted;
            } else {
                (*insn).op1 = ir_promote_d2f(ctx, (*insn).op1, ref_, worklist);
                (*insn).op2 = ir_promote_d2f(ctx, (*insn).op2, ref_, worklist);
            }
            (*insn).type_ = IR_FLOAT;
            ref_
        }
        _ => {
            debug_assert!(false);
            ref_
        }
    }
    }
}

// ir_promote_f2d (ir_sccp.c:1667-1739).
fn ir_promote_f2d(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    use_: ir_ref,
    worklist: *mut ir_bitqueue,
) -> ir_ref {
    unsafe {
    let insn = base(&*(ctx), ref_);
    debug_assert!((*insn).type_ == IR_FLOAT);
    if is_const_ref(ref_) {
        return ir_const_double(ctx, (*insn).val().f as f64);
    }
    ir_bitqueue_add(worklist, ref_ as u32);
    match (*insn).op {
        IR_FP2FP => promote_fp2fp(ctx, ref_, use_, insn),
        IR_INT2FP => {
            let old_ref = ir_iter_find_cse1(
                ctx,
                ir_optx(IR_INT2FP as u32, IR_DOUBLE as u32, 1),
                (*insn).op1,
            );
            if php_zend_type_core::value_is_nonzero(old_ref) {
                debug_assert!(use_count(ctx, ref_) == 1);
                ir_use_list_remove_one(ctx, (*insn).op1, ref_);
                clear_uses(ctx, ref_);
                make_nop(&mut *(insn));
                ir_use_list_add(ctx, old_ref, use_);
                return old_ref;
            }
            (*insn).type_ = IR_DOUBLE;
            ref_
        }
        IR_NEG | IR_ABS => {
            (*insn).op1 = ir_promote_f2d(ctx, (*insn).op1, ref_, worklist);
            (*insn).type_ = IR_DOUBLE;
            ref_
        }
        IR_ADD | IR_SUB | IR_MUL | IR_MIN | IR_MAX => {
            if (*insn).op1 == (*insn).op2 {
                let promoted = ir_promote_f2d(ctx, (*insn).op1, ref_, worklist);
                (*insn).op2 = promoted;
                (*insn).op1 = promoted;
            } else {
                (*insn).op1 = ir_promote_f2d(ctx, (*insn).op1, ref_, worklist);
                (*insn).op2 = ir_promote_f2d(ctx, (*insn).op2, ref_, worklist);
            }
            (*insn).type_ = IR_DOUBLE;
            ref_
        }
        _ => {
            debug_assert!(false);
            ref_
        }
    }
    }
}

// ir_may_promote_trunc (ir_sccp.c:1741-1810).
fn ir_may_promote_trunc(ctx: *const ir_ctx, type_: ir_type, ref_: ir_ref) -> bool {
    unsafe {
    let insn = base(&*(ctx), ref_);
    if is_const_ref(ref_) {
        return !ir_is_sym_const((*insn).op);
    }
    match (*insn).op {
        IR_ZEXT | IR_SEXT | IR_TRUNC => {
            (*base(&*(ctx), (*insn).op1)).type_ as ir_type == type_
                || use_count(ctx, ref_) == 1
        }
        IR_NEG | IR_ABS | IR_NOT => {
            use_count(ctx, ref_) == 1 && ir_may_promote_trunc(ctx, type_, (*insn).op1)
        }
        IR_ADD | IR_SUB | IR_MUL | IR_MIN | IR_MAX | IR_OR | IR_AND | IR_XOR
        | IR_SHL => {
            use_count(ctx, ref_) == 1
                && ir_may_promote_trunc(ctx, type_, (*insn).op1)
                && ir_may_promote_trunc(ctx, type_, (*insn).op2)
        }
        IR_COND => {
            use_count(ctx, ref_) == 1
                && ir_may_promote_trunc(ctx, type_, (*insn).op2)
                && ir_may_promote_trunc(ctx, type_, (*insn).op3)
        }
        IR_PHI => {
            if use_count(ctx, ref_) != 1 {
                let use_list = (*ctx).use_lists.offset(ref_ as isize);
                let mut count: ir_ref = 0;
                let mut n = (*use_list).count;
                let mut p =
                    (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
                while php_zend_type_core::value_is_positive(n) {
                    if *p != ref_ {
                        if php_zend_type_core::value_is_nonzero(count) {
                            return false;
                        }
                        count = 1;
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }
            let mut n = (*insn).inputs_count as ir_ref - 1;
            let mut p = ops_ptr(insn).add(2) as *const ir_ref;
            while php_zend_type_core::value_is_positive(n) {
                let input = *p;
                if input != ref_ && !ir_may_promote_trunc(ctx, type_, input) {
                    return false;
                }
                p = p.add(1);
                n -= 1;
            }
            true
        }
        _ => false,
    }
    }
}

// ir_promote_i2i (ir_sccp.c:1812-1970).
fn ir_promote_i2i(
    ctx: *mut ir_ctx,
    type_: ir_type,
    mut ref_: ir_ref,
    use_: ir_ref,
    worklist: *mut ir_bitqueue,
) -> ir_ref {
    unsafe {
    let insn = base(&*(ctx), ref_);
    if is_const_ref(ref_) {
        let val = match type_ as u8 {
            IR_I8 => ir_val {
                i64_: (*insn).val().i8_ as i64,
            },
            IR_U8 => ir_val {
                u64_: (*insn).val().u8_ as u64,
            },
            IR_I16 => ir_val {
                i64_: (*insn).val().i16_ as i64,
            },
            IR_U16 => ir_val {
                u64_: (*insn).val().u16_ as u64,
            },
            IR_I32 => ir_val {
                i64_: (*insn).val().i32_ as i64,
            },
            IR_U32 => ir_val {
                u64_: (*insn).val().u32_ as u64,
            },
            IR_CHAR => ir_val {
                i64_: (*insn).val().i8_ as i64,
            },
            IR_BOOL => ir_val {
                u64_: ((*insn).val().u8_ != 0) as u64,
            },
            _ => {
                debug_assert!(false);
                ir_val { u64_: 0 }
            }
        };
        return ir_const(ctx, val, type_ as u8);
    }
    ir_bitqueue_add(worklist, ref_ as u32);
    match (*insn).op {
        IR_ZEXT | IR_SEXT | IR_TRUNC => {
            if (*base(&*(ctx), (*insn).op1)).type_ as ir_type != type_ {
                let src_type = (*base(&*(ctx), (*insn).op1)).type_;
                if ir_type_size[src_type as usize] == ir_type_size[type_ as usize] {
                    (*insn).op = IR_BITCAST;
                } else if ir_type_size[src_type as usize]
                    > ir_type_size[type_ as usize]
                {
                    (*insn).op = IR_TRUNC;
                } else if (*insn).op != IR_SEXT && (*insn).op != IR_ZEXT {
                    (*insn).op = if ir_is_type_signed(type_ as u8) {
                        IR_SEXT
                    } else {
                        IR_ZEXT
                    };
                }
                (*insn).type_ = type_ as u8;
                ir_iter_add_uses(ctx, ref_, worklist);
                return ref_;
            }

            let mut count = use_count(ctx, ref_) as u32;
            ir_use_list_remove_all(ctx, ref_, use_);
            if use_count(ctx, ref_) == 0 {
                ir_use_list_replace_one(ctx, (*insn).op1, ref_, use_);
                if count > 1 {
                    loop {
                        ir_use_list_add(ctx, (*insn).op1, use_);
                        count -= 1;
                        if count <= 1 {
                            break;
                        }
                    }
                }
                ref_ = (*insn).op1;
                make_nop(&mut *(insn));
                return ref_;
            } else {
                ir_use_list_add(ctx, (*insn).op1, use_);
                count -= use_count(ctx, ref_) as u32;
                if count > 1 {
                    loop {
                        ir_use_list_add(ctx, (*insn).op1, use_);
                        count -= 1;
                        if count <= 1 {
                            break;
                        }
                    }
                }
            }
            (*insn).op1
        }
        IR_NEG | IR_ABS | IR_NOT => {
            (*insn).op1 = ir_promote_i2i(ctx, type_, (*insn).op1, ref_, worklist);
            (*insn).type_ = type_ as u8;
            ref_
        }
        IR_ADD | IR_SUB | IR_MUL | IR_MIN | IR_MAX | IR_OR | IR_AND | IR_XOR
        | IR_SHL => {
            if (*insn).op1 == (*insn).op2 {
                let promoted = ir_promote_i2i(ctx, type_, (*insn).op1, ref_, worklist);
                (*insn).op2 = promoted;
                (*insn).op1 = promoted;
            } else {
                (*insn).op1 = ir_promote_i2i(ctx, type_, (*insn).op1, ref_, worklist);
                (*insn).op2 = ir_promote_i2i(ctx, type_, (*insn).op2, ref_, worklist);
            }
            (*insn).type_ = type_ as u8;
            ref_
        }
        IR_COND => {
            if (*insn).op2 == (*insn).op3 {
                let promoted = ir_promote_i2i(ctx, type_, (*insn).op2, ref_, worklist);
                (*insn).op3 = promoted;
                (*insn).op2 = promoted;
            } else {
                (*insn).op2 = ir_promote_i2i(ctx, type_, (*insn).op2, ref_, worklist);
                (*insn).op3 = ir_promote_i2i(ctx, type_, (*insn).op3, ref_, worklist);
            }
            (*insn).type_ = type_ as u8;
            if ir_is_type_signed(type_ as u8) {
                let cond = base(&*(ctx), (*insn).op1);
                if (*cond).op == IR_LT
                    || (*cond).op == IR_LE
                    || (*cond).op == IR_GT
                    || (*cond).op == IR_GE
                {
                    if (*cond).op1 == (*insn).op2 && (*cond).op2 == (*insn).op3 {
                        (*insn).op = if (*cond).op == IR_LT || (*cond).op == IR_LE {
                            IR_MIN
                        } else {
                            IR_MAX
                        };
                        ir_use_list_remove_one(ctx, (*insn).op1, ref_);
                        ir_bitqueue_add(worklist, (*insn).op1 as u32);
                        (*insn).op1 = (*insn).op2;
                        (*insn).op2 = (*insn).op3;
                        (*insn).op3 = IR_UNUSED;
                    } else if (*cond).op1 == (*insn).op3
                        && (*cond).op2 == (*insn).op1
                    {
                        // C compares cond->op2 with insn->op1 (the
                        // cond ref itself); kept verbatim.
                        (*insn).op = if (*cond).op == IR_LT || (*cond).op == IR_LE {
                            IR_MAX
                        } else {
                            IR_MIN
                        };
                        ir_use_list_remove_one(ctx, (*insn).op1, ref_);
                        ir_bitqueue_add(worklist, (*insn).op1 as u32);
                        (*insn).op1 = (*insn).op2;
                        (*insn).op2 = (*insn).op3;
                        (*insn).op3 = IR_UNUSED;
                    }
                }
            } else {
                debug_assert!(ir_is_type_unsigned(type_ as u8));
                let cond = base(&*(ctx), (*insn).op1);
                if (*cond).op == IR_ULT
                    || (*cond).op == IR_ULE
                    || (*cond).op == IR_UGT
                    || (*cond).op == IR_UGE
                {
                    if (*cond).op1 == (*insn).op2 && (*cond).op2 == (*insn).op3 {
                        (*insn).op =
                            if (*cond).op == IR_ULT || (*cond).op == IR_ULE {
                                IR_MIN
                            } else {
                                IR_MAX
                            };
                        ir_use_list_remove_one(ctx, (*insn).op1, ref_);
                        ir_bitqueue_add(worklist, (*insn).op1 as u32);
                        (*insn).op1 = (*insn).op2;
                        (*insn).op2 = (*insn).op3;
                        (*insn).op3 = IR_UNUSED;
                    } else if (*cond).op1 == (*insn).op3
                        && (*cond).op2 == (*insn).op1
                    {
                        (*insn).op =
                            if (*cond).op == IR_ULT || (*cond).op == IR_ULE {
                                IR_MAX
                            } else {
                                IR_MIN
                            };
                        ir_use_list_remove_one(ctx, (*insn).op1, ref_);
                        ir_bitqueue_add(worklist, (*insn).op1 as u32);
                        (*insn).op1 = (*insn).op2;
                        (*insn).op2 = (*insn).op3;
                        (*insn).op3 = IR_UNUSED;
                    }
                }
            }
            ref_
        }
        IR_PHI => {
            let mut n = (*insn).inputs_count as ir_ref - 1;
            let mut p = ops_ptr(insn).add(2);
            while php_zend_type_core::value_is_positive(n) {
                let input = *p;
                if input != ref_ {
                    *p = ir_promote_i2i(ctx, type_, input, ref_, worklist);
                }
                p = p.add(1);
                n -= 1;
            }
            (*insn).type_ = type_ as u8;
            ref_
        }
        _ => {
            debug_assert!(false);
            ref_
        }
    }
    }
}

// ir_ext_const (ir_sccp.c:1972-2007).
fn ir_ext_const(
    ctx: *mut ir_ctx,
    val_insn: *const ir_insn,
    op: ir_op,
    type_: ir_type,
) -> ir_ref {
    unsafe {
    let new_val = match (*val_insn).type_ {
        IR_I8 | IR_U8 | IR_BOOL | IR_CHAR => {
            if op == IR_SEXT as ir_op {
                ir_val {
                    i64_: (*val_insn).val().i8_ as i64,
                }
            } else {
                ir_val {
                    u64_: (*val_insn).val().u8_ as u64,
                }
            }
        }
        IR_I16 | IR_U16 => {
            if op == IR_SEXT as ir_op {
                ir_val {
                    i64_: (*val_insn).val().i16_ as i64,
                }
            } else {
                ir_val {
                    u64_: (*val_insn).val().u16_ as u64,
                }
            }
        }
        IR_I32 | IR_U32 => {
            if op == IR_SEXT as ir_op {
                ir_val {
                    i64_: (*val_insn).val().i32_ as i64,
                }
            } else {
                ir_val {
                    u64_: (*val_insn).val().u32_ as u64,
                }
            }
        }
        _ => {
            debug_assert!(false);
            // C falls through to the IR_I8 case.
            if op == IR_SEXT as ir_op {
                ir_val {
                    i64_: (*val_insn).val().i8_ as i64,
                }
            } else {
                ir_val {
                    u64_: (*val_insn).val().u8_ as u64,
                }
            }
        }
    };
    ir_const(ctx, new_val, type_ as u8)
    }
}

// ir_ext_ref (ir_sccp.c:2009-2034).
fn ir_ext_ref(
    ctx: *mut ir_ctx,
    var_ref: ir_ref,
    src_ref: ir_ref,
    op: ir_op,
    type_: ir_type,
    worklist: *mut ir_bitqueue,
) -> ir_ref {
    let optx = ir_optx(op as u32, type_ as u32, 1);
    if !is_const_ref(src_ref) {
        let ref_ = ir_iter_find_cse1(ctx, optx, src_ref);
        if php_zend_type_core::value_is_nonzero(ref_) {
            ir_use_list_add(ctx, ref_, var_ref);
            if !is_const_ref(src_ref) {
                ir_use_list_remove_one(ctx, src_ref, var_ref);
            }
            ir_bitqueue_add(worklist, ref_ as u32);
            return ref_;
        }
    }

    let ref_ = ir_emit1(ctx, optx, src_ref);
    ir_use_list_add(ctx, ref_, var_ref);
    if !is_const_ref(src_ref) {
        ir_use_list_replace_one(ctx, src_ref, var_ref, ref_);
    }
    ir_bitqueue_grow(worklist, (ref_ + 1) as u32);
    ir_bitqueue_add(worklist, ref_ as u32);
    ref_
    }

// _ir_estimated_control (ir_sccp.c:2036-2069).
fn _ir_estimated_control(ctx: *const ir_ctx, val: ir_ref, loop_: ir_ref) -> u32 {
    unsafe {
    if php_zend_type_core::value_is_nonpositive(val) {
        return 1;
    }
    let insn = base(&*(ctx), val);
    if ir_op_flags[(*insn).op as usize] & (IR_OP_FLAG_CONTROL | IR_OP_FLAG_MEM) != 0 {
        return val as u32;
    }
    debug_assert!(php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_DATA));
    if ir_opnd_kind(ir_op_flags[(*insn).op as usize], 1) == IR_OPND_CONTROL_DEP {
        return (*insn).op1 as u32;
    }

    let mut n = (*insn).inputs_count as ir_ref;
    let mut p = ops_ptr(insn).add(1) as *const ir_ref;
    let mut result: ir_ref = 1;
    while php_zend_type_core::value_is_positive(n) {
        let input = *p;
        let ctrl = _ir_estimated_control(ctx, input, loop_) as ir_ref;
        if ctrl >= loop_ {
            return ctrl as u32;
        }
        if ctrl > result {
            result = ctrl;
        }
        p = p.add(1);
        n -= 1;
    }
    result as u32
    }
}

// ir_is_loop_invariant (ir_sccp.c:2071-2075).
fn ir_is_loop_invariant(ctx: *const ir_ctx, ref_: ir_ref, loop_: ir_ref) -> bool {
    (_ir_estimated_control(ctx, ref_, loop_) as ir_ref) < loop_
    }

// ir_is_cheaper_ext (ir_sccp.c:2077-2115).
fn ir_is_cheaper_ext(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    loop_: ir_ref,
    ext_ref: ir_ref,
    op: ir_op,
) -> bool {
    unsafe {
    if is_const_ref(ref_) {
        return true;
    }
    let insn = base(&*(ctx), ref_);
    if (*insn).op == IR_LOAD {
        if ir_is_loop_invariant(ctx, ref_, loop_) {
            return true;
        } else if use_count(ctx, ref_) == 2 {
            return true;
        } else if use_count(ctx, ref_) == 3 {
            let use_list = (*ctx).use_lists.offset(ref_ as isize);
            let mut n = (*use_list).count;
            let mut p =
                (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
            while php_zend_type_core::value_is_positive(n) {
                let use_ = *p;
                if use_ != ext_ref {
                    let use_insn = base(&*(ctx), use_);
                    if (*use_insn).op as ir_op != op
                        && (ir_op_flags[(*use_insn).op as usize]
                            & (IR_OP_FLAG_CONTROL | IR_OP_FLAG_MEM)
                            == 0
                            || (*use_insn).op1 != ref_)
                    {
                        return false;
                    }
                }
                p = p.add(1);
                n -= 1;
            }
            return true;
        }
        false
    } else {
        ir_is_loop_invariant(ctx, ref_, loop_)
    }
    }
}

// The two symmetric use scans of
// ir_try_promote_induction_var_ext (ir_sccp.c:2117-2307).
#[allow(clippy::too_many_arguments)]
fn induction_check_uses(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    skip_a: ir_ref,
    skip_b: ir_ref,
    phi_ref: ir_ref,
    ext_ref: ir_ref,
    op: ir_op,
    type_: ir_type,
    ext_ref_2: &mut ir_ref,
) -> bool {
    unsafe {
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    if n > 1 {
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
        while php_zend_type_core::value_is_positive(n) {
            let use_ = *p;
            if use_ != skip_a && use_ != skip_b {
                let use_insn = base(&*(ctx), use_);
                if (*use_insn).op >= IR_EQ && (*use_insn).op <= IR_UGT {
                    if (*use_insn).op1 == ref_ {
                        if ir_is_type_signed(type_ as u8)
                            != ir_is_type_signed(
                                (*base(&*(ctx), (*use_insn).op2)).type_,
                            )
                        {
                            return false;
                        }
                        if !ir_is_cheaper_ext(
                            ctx,
                            (*use_insn).op2,
                            (*base(&*(ctx), phi_ref)).op1,
                            ext_ref,
                            op,
                        ) {
                            return false;
                        }
                    } else if (*use_insn).op2 == ref_ {
                        if ir_is_type_signed(type_ as u8)
                            != ir_is_type_signed(
                                (*base(&*(ctx), (*use_insn).op1)).type_,
                            )
                        {
                            return false;
                        }
                        if !ir_is_cheaper_ext(
                            ctx,
                            (*use_insn).op1,
                            (*base(&*(ctx), phi_ref)).op1,
                            ext_ref,
                            op,
                        ) {
                            return false;
                        }
                    } else {
                        return false;
                    }
                } else if (*use_insn).op == IR_IF {
                    // continue
                } else if *ext_ref_2 == 0
                    && (*use_insn).op as ir_op == op
                    && (*use_insn).type_ as ir_type == type_
                {
                    *ext_ref_2 = use_;
                } else {
                    return false;
                }
            }
            p = p.add(1);
            n -= 1;
        }
    }
    true
    }
}

// The two symmetric operand-rewrite scans of
// ir_try_promote_induction_var_ext.
#[allow(clippy::too_many_arguments)]
fn induction_rewrite_uses(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    phi_ref: ir_ref,
    ext_ref: ir_ref,
    ext_ref_2: ir_ref,
    op: ir_op,
    type_: ir_type,
    worklist: *mut ir_bitqueue,
    phi_side: bool,
) {
    unsafe {
    let mut n: ir_ref = 0;
    while n < use_count(ctx, ref_) {
        let use_ = use_edge(ctx, ref_, n);
        if use_ == ext_ref || (!phi_side && use_ == phi_ref) {
            n += 1;
            continue;
        }
        let mut use_insn = base(&*(ctx), use_);
        if (*use_insn).op == IR_IF {
            n += 1;
            continue;
        } else if (*use_insn).op as ir_op == op {
            debug_assert!(ext_ref_2 == use_);
            n += 1;
            continue;
        }
        if phi_side {
            debug_assert!(
                (((*use_insn).op >= IR_EQ && (*use_insn).op <= IR_UGT)
                    || (*use_insn).op == IR_ADD
                    || (*use_insn).op == IR_SUB
                    || (*use_insn).op == IR_MUL)
                    && ((*use_insn).op1 == ref_ || (*use_insn).op2 == ref_)
            );
        } else {
            debug_assert!((*use_insn).op >= IR_EQ && (*use_insn).op <= IR_UGT);
        }
        if (*use_insn).op1 != ref_ {
            if is_const_ref((*use_insn).op1)
                && !ir_is_sym_const((*base(&*(ctx), (*use_insn).op1)).op)
            {
                (*base(&*(ctx), use_)).op1 =
                    ir_ext_const(ctx, base(&*(ctx), (*use_insn).op1), op, type_);
            } else {
                let tmp = ir_ext_ref(ctx, use_, (*use_insn).op1, op, type_, worklist);
                use_insn = base(&*(ctx), use_);
                (*use_insn).op1 = tmp;
            }
            ir_bitqueue_add(worklist, use_ as u32);
        }
        if (*use_insn).op2 != ref_ {
            if is_const_ref((*use_insn).op2)
                && !ir_is_sym_const((*base(&*(ctx), (*use_insn).op2)).op)
            {
                (*base(&*(ctx), use_)).op2 =
                    ir_ext_const(ctx, base(&*(ctx), (*use_insn).op2), op, type_);
            } else {
                let tmp = ir_ext_ref(ctx, use_, (*use_insn).op2, op, type_, worklist);
                use_insn = base(&*(ctx), use_);
                (*use_insn).op2 = tmp;
            }
            ir_bitqueue_add(worklist, use_ as u32);
        }
        n += 1;
    }
    }
}

// ir_try_promote_induction_var_ext (ir_sccp.c:2117-2307).
fn ir_try_promote_induction_var_ext(
    ctx: *mut ir_ctx,
    ext_ref: ir_ref,
    phi_ref: ir_ref,
    op_ref: ir_ref,
    worklist: *mut ir_bitqueue,
) -> bool {
    unsafe {
    let op = (*base(&*(ctx), ext_ref)).op as ir_op;
    let type_ = (*base(&*(ctx), ext_ref)).type_ as ir_type;
    let mut ext_ref_2: ir_ref = IR_UNUSED;

    if !induction_check_uses(
        ctx,
        phi_ref,
        op_ref,
        ext_ref,
        phi_ref,
        ext_ref,
        op,
        type_,
        &mut ext_ref_2,
    ) {
        return false;
    }
    if !induction_check_uses(
        ctx,
        op_ref,
        phi_ref,
        ext_ref,
        phi_ref,
        ext_ref,
        op,
        type_,
        &mut ext_ref_2,
    ) {
        return false;
    }

    induction_rewrite_uses(
        ctx, phi_ref, phi_ref, ext_ref, ext_ref_2, op, type_, worklist, true,
    );
    if use_count(ctx, op_ref) > 1 {
        induction_rewrite_uses(
            ctx, op_ref, phi_ref, ext_ref, ext_ref_2, op, type_, worklist, false,
        );
    }

    ir_iter_replace_insn(ctx, ext_ref, (*base(&*(ctx), ext_ref)).op1, worklist);

    if php_zend_type_core::value_is_nonzero(ext_ref_2) {
        ir_iter_replace_insn(ctx, ext_ref_2, (*base(&*(ctx), ext_ref_2)).op1, worklist);
    }

    (*base(&*(ctx), op_ref)).type_ = type_ as u8;

    let phi_insn = base(&*(ctx), phi_ref);
    (*phi_insn).type_ = type_ as u8;
    if is_const_ref((*phi_insn).op2)
        && !ir_is_sym_const((*base(&*(ctx), (*phi_insn).op2)).op)
    {
        (*base(&*(ctx), phi_ref)).op2 =
            ir_ext_const(ctx, base(&*(ctx), (*phi_insn).op2), op, type_);
    } else {
        let tmp = ir_ext_ref(ctx, phi_ref, (*phi_insn).op2, op, type_, worklist);
        (*base(&*(ctx), phi_ref)).op2 = tmp;
    }

    true
    }
}

// ir_try_promote_ext (ir_sccp.c:2309-2351).
fn ir_try_promote_ext(
    ctx: *mut ir_ctx,
    ext_ref: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) -> bool {
    unsafe {
    let ref_ = (*insn).op1;

    let insn = base(&*(ctx), ref_);
    if (*insn).op == IR_PHI
        && (*insn).inputs_count == 3
        && (*base(&*(ctx), (*insn).op1)).op == IR_LOOP_BEGIN
    {
        let op_ref = (*insn).op3;
        let op_insn = base(&*(ctx), op_ref);
        if (*op_insn).op == IR_ADD || (*op_insn).op == IR_SUB || (*op_insn).op == IR_MUL
        {
            if (*op_insn).op1 == ref_ {
                if ir_is_loop_invariant(ctx, (*op_insn).op2, (*insn).op1) {
                    return ir_try_promote_induction_var_ext(
                        ctx, ext_ref, ref_, op_ref, worklist,
                    );
                }
            } else if (*op_insn).op2 == ref_
                && ir_is_loop_invariant(ctx, (*op_insn).op1, (*insn).op1)
            {
                return ir_try_promote_induction_var_ext(
                    ctx, ext_ref, ref_, op_ref, worklist,
                );
            }
        }
    } else if (*insn).op == IR_ADD || (*insn).op == IR_SUB || (*insn).op == IR_MUL {
        if !is_const_ref((*insn).op1)
            && (*base(&*(ctx), (*insn).op1)).op == IR_PHI
            && (*base(&*(ctx), (*insn).op1)).inputs_count == 3
            && (*base(&*(ctx), (*insn).op1)).op3 == ref_
            && (*base(&*(ctx), (*base(&*(ctx), (*insn).op1)).op1)).op == IR_LOOP_BEGIN
            && ir_is_loop_invariant(
                ctx,
                (*insn).op2,
                (*base(&*(ctx), (*insn).op1)).op1,
            )
        {
            return ir_try_promote_induction_var_ext(
                ctx,
                ext_ref,
                (*insn).op1,
                ref_,
                worklist,
            );
        } else if !is_const_ref((*insn).op2)
            && (*base(&*(ctx), (*insn).op2)).op == IR_PHI
            && (*base(&*(ctx), (*insn).op2)).inputs_count == 3
            && (*base(&*(ctx), (*insn).op2)).op3 == ref_
            && (*base(&*(ctx), (*base(&*(ctx), (*insn).op2)).op1)).op == IR_LOOP_BEGIN
            && ir_is_loop_invariant(
                ctx,
                (*insn).op1,
                (*base(&*(ctx), (*insn).op2)).op1,
            )
        {
            return ir_try_promote_induction_var_ext(
                ctx,
                ext_ref,
                (*insn).op2,
                ref_,
                worklist,
            );
        }
    }

    false
    }
}

// ir_get_true_false_refs (ir_sccp.c:2353-2369).
fn ir_get_true_false_refs(
    ctx: *const ir_ctx,
    if_ref: ir_ref,
    if_true_ref: *mut ir_ref,
    if_false_ref: *mut ir_ref,
) {
    unsafe {
    let use_list = (*ctx).use_lists.offset(if_ref as isize);
    let p = (*ctx).use_edges.offset((*use_list).refs as isize);
    debug_assert!((*use_list).count == 2);
    if (*base(&*(ctx), *p)).op == IR_IF_TRUE {
        debug_assert!((*base(&*(ctx), *p.add(1))).op == IR_IF_FALSE);
        *if_true_ref = *p;
        *if_false_ref = *p.add(1);
    } else {
        debug_assert!((*base(&*(ctx), *p)).op == IR_IF_FALSE);
        debug_assert!((*base(&*(ctx), *p.add(1))).op == IR_IF_TRUE);
        *if_false_ref = *p;
        *if_true_ref = *p.add(1);
    }
    }
}

// ir_merge_blocks (ir_sccp.c:2371-2398).
fn ir_merge_blocks(
    ctx: *mut ir_ctx,
    end: ir_ref,
    begin: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    debug_assert!((*base(&*(ctx), begin)).op == IR_BEGIN);
    debug_assert!((*base(&*(ctx), end)).op == IR_END);
    debug_assert!((*base(&*(ctx), begin)).op1 == end);
    debug_assert!(use_count(ctx, end) == 1);

    let prev = (*base(&*(ctx), end)).op1;

    let use_list = (*ctx).use_lists.offset(begin as isize);
    debug_assert!(php_zend_type_core::value_is_one((*use_list).count));
    let next = *(*ctx).use_edges.offset((*use_list).refs as isize);

    make_nop(&mut *(base(&*(ctx), begin)));
    clear_uses(ctx, begin);
    make_nop(&mut *(base(&*(ctx), end)));
    clear_uses(ctx, end);

    (*base(&*(ctx), next)).op1 = prev;
    ir_use_list_replace_one(ctx, prev, end, next);

    if (*base(&*(ctx), prev)).op == IR_BEGIN || (*base(&*(ctx), prev)).op == IR_MERGE {
        ir_bitqueue_add(worklist, prev as u32);
    }
    }
}

// ir_remove_unused_vars (ir_sccp.c:2400-2414).
fn ir_remove_unused_vars(ctx: *mut ir_ctx, start: ir_ref, end: ir_ref) {
    unsafe {
    let use_list = (*ctx).use_lists.offset(start as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        if use_ != end {
            let use_insn = base(&*(ctx), use_);
            debug_assert!((*use_insn).op == IR_VAR);
            debug_assert!(use_count(ctx, use_) == 0);
            make_nop(&mut *(use_insn));
        }
        p = p.add(1);
        n -= 1;
    }
    }
}

// ir_try_remove_empty_diamond (ir_sccp.c:2416-2559).
fn ir_try_remove_empty_diamond(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) -> bool {
    unsafe {
    if (*insn).inputs_count == 2 {
        let end1_ref = (*insn).op1;
        let end2_ref = (*insn).op2;
        let end1 = base(&*(ctx), end1_ref);
        let end2 = base(&*(ctx), end2_ref);

        if (*end1).op != IR_END || (*end2).op != IR_END {
            return false;
        }

        let start1_ref = (*end1).op1;
        let start2_ref = (*end2).op1;
        let start1 = base(&*(ctx), start1_ref);
        let start2 = base(&*(ctx), start2_ref);

        if (*start1).op1 != (*start2).op1 {
            return false;
        }

        let root_ref = (*start1).op1;
        let root = base(&*(ctx), root_ref);

        if (*root).op != IR_IF
            && !((*root).op == IR_SWITCH && use_count(ctx, root_ref) == 2)
        {
            return false;
        }

        let next_ref = use_edge(ctx, ref_, 0);
        let next = base(&*(ctx), next_ref);

        if use_count(ctx, start1_ref) != 1 {
            ir_remove_unused_vars(ctx, start1_ref, end1_ref);
        }
        if use_count(ctx, start2_ref) != 1 {
            ir_remove_unused_vars(ctx, start2_ref, end2_ref);
        }

        (*next).op1 = (*root).op1;
        ir_use_list_replace_one(ctx, (*root).op1, root_ref, next_ref);
        if !is_const_ref((*root).op2) {
            ir_use_list_remove_one(ctx, (*root).op2, root_ref);
            if ir_is_dead(ctx, (*root).op2) {
                ir_bitqueue_add(worklist, (*root).op2 as u32);
            }
        }

        make_nop(&mut *(root));
        clear_uses(ctx, root_ref);
        make_nop(&mut *(start1));
        clear_uses(ctx, start1_ref);
        make_nop(&mut *(start2));
        clear_uses(ctx, start2_ref);
        make_nop(&mut *(end1));
        clear_uses(ctx, end1_ref);
        make_nop(&mut *(end2));
        clear_uses(ctx, end2_ref);
        make_nop(&mut *(insn));
        clear_uses(ctx, ref_);

        if (*base(&*(ctx), (*next).op1)).op == IR_BEGIN
            || (*base(&*(ctx), (*next).op1)).op == IR_MERGE
        {
            ir_bitqueue_add(worklist, (*next).op1 as u32);
        }

        true
    } else {
        let count = (*insn).inputs_count as ir_ref;
        let ops = ops_ptr(insn).add(1);
        let mut root_ref: ir_ref = IR_UNUSED;

        let mut i: ir_ref = 0;
        while i < count {
            let end_ref = *ops.offset(i as isize);
            let end = base(&*(ctx), end_ref);
            if (*end).op != IR_END {
                return false;
            }
            let start_ref = (*end).op1;
            let start = base(&*(ctx), start_ref);
            if (*start).op != IR_CASE_VAL
                && (*start).op != IR_CASE_RANGE
                && (*start).op != IR_CASE_DEFAULT
            {
                return false;
            }
            if use_count(ctx, start_ref) != 1 {
                ir_remove_unused_vars(ctx, start_ref, end_ref);
            }
            if php_zend_type_core::value_is_zero(root_ref) {
                root_ref = (*start).op1;
                if use_count(ctx, root_ref) != count {
                    return false;
                }
            } else if (*start).op1 != root_ref {
                return false;
            }
            i += 1;
        }

        let next_ref = use_edge(ctx, ref_, 0);
        let next = base(&*(ctx), next_ref);
        let root = base(&*(ctx), root_ref);

        (*next).op1 = (*root).op1;
        ir_use_list_replace_one(ctx, (*root).op1, root_ref, next_ref);

        if !is_const_ref((*root).op2) {
            ir_use_list_remove_one(ctx, (*root).op2, root_ref);
            if ir_is_dead(ctx, (*root).op2) {
                ir_bitqueue_add(worklist, (*root).op2 as u32);
            }
        }

        make_nop(&mut *(root));
        clear_uses(ctx, root_ref);

        let mut i: ir_ref = 0;
        while i < count {
            let end_ref = *ops.offset(i as isize);
            let end = base(&*(ctx), end_ref);
            let start_ref = (*end).op1;
            let start = base(&*(ctx), start_ref);

            make_nop(&mut *(start));
            clear_uses(ctx, start_ref);
            make_nop(&mut *(end));
            clear_uses(ctx, end_ref);
            i += 1;
        }

        make_nop(&mut *(insn));
        clear_uses(ctx, ref_);

        if (*base(&*(ctx), (*next).op1)).op == IR_BEGIN
            || (*base(&*(ctx), (*next).op1)).op == IR_MERGE
        {
            ir_bitqueue_add(worklist, (*next).op1 as u32);
        }

        true
    }
    }
}

// ir_is_zero (ir_sccp.c:2561-2566).
fn ir_is_zero(ctx: *const ir_ctx, ref_: ir_ref) -> bool {
    unsafe {
    is_const_ref(ref_)
        && !ir_is_sym_const((*base(&*(ctx), ref_)).op)
        && (*base(&*(ctx), ref_)).val().u32_ == 0
    }
}

// ir_fix_min_max_const (ir_sccp.c:2568-2612).
fn ir_fix_min_max_const(
    ctx: *mut ir_ctx,
    cond: *mut ir_insn,
    ref_: ir_ref,
) -> bool {
    unsafe {
    if (*cond).op == IR_ULE || (*cond).op == IR_LE {
        if !ir_is_sym_const((*base(&*(ctx), (*cond).op2)).op)
            && !ir_is_sym_const((*base(&*(ctx), ref_)).op)
            && (*base(&*(ctx), (*cond).op2)).val().u64_
                == (*base(&*(ctx), ref_)).val().u64_.wrapping_sub(1)
            && (*base(&*(ctx), (*cond).op2)).type_ == (*base(&*(ctx), ref_)).type_
        {
            (*cond).op2 = ref_;
            return true;
        }
    } else if (*cond).op == IR_UGE {
        if !ir_is_sym_const((*base(&*(ctx), (*cond).op2)).op)
            && !ir_is_sym_const((*base(&*(ctx), ref_)).op)
            && (*base(&*(ctx), (*cond).op2)).val().u64_
                == (*base(&*(ctx), ref_)).val().u64_.wrapping_add(1)
            && (*base(&*(ctx), (*cond).op2)).type_ == (*base(&*(ctx), ref_)).type_
        {
            (*cond).op2 = ref_;
            return true;
        }
    } else if (*cond).op == IR_GE {
        if !ir_is_sym_const((*base(&*(ctx), (*cond).op2)).op)
            && !ir_is_sym_const((*base(&*(ctx), ref_)).op)
            && (*base(&*(ctx), (*cond).op2)).val().i64_
                == (*base(&*(ctx), ref_)).val().i64_.wrapping_add(1)
            && (*base(&*(ctx), (*cond).op2)).type_ == (*base(&*(ctx), ref_)).type_
        {
            (*cond).op2 = ref_;
            return true;
        }
    }
    false
    }
}

// ir_optimize_phi (ir_sccp.c:2614-2905): PHI in an empty
// diamond becomes MIN/MAX, ABS or COND.
fn ir_optimize_phi(
    ctx: *mut ir_ctx,
    merge_ref: ir_ref,
    merge: *mut ir_insn,
    ref_: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) -> bool {
    unsafe {
    debug_assert!((*insn).inputs_count == 3);
    debug_assert!(use_count(ctx, merge_ref) == 2);

    let end1_ref = (*merge).op1;
    let end2_ref = (*merge).op2;
    let end1 = base(&*(ctx), end1_ref);
    let end2 = base(&*(ctx), end2_ref);

    if (*end1).op == IR_END && (*end2).op == IR_END {
        let start1_ref = (*end1).op1;
        let start2_ref = (*end2).op1;
        let start1 = base(&*(ctx), start1_ref);
        let start2 = base(&*(ctx), start2_ref);

        if (*start1).op1 == (*start2).op1 {
            let root_ref = (*start1).op1;
            let root = base(&*(ctx), root_ref);

            if (*root).op == IR_IF && !is_const_ref((*root).op2) {
                let cond_ref = (*root).op2;
                let cond = base(&*(ctx), cond_ref);
                let type_ = (*insn).type_;
                let (is_cmp, is_less) = if ir_is_type_fp(type_) {
                    (
                        (*cond).op == IR_LT
                            || (*cond).op == IR_LE
                            || (*cond).op == IR_GT
                            || (*cond).op == IR_GE
                            || (*cond).op == IR_ULT
                            || (*cond).op == IR_ULE
                            || (*cond).op == IR_UGT
                            || (*cond).op == IR_UGE,
                        (*cond).op == IR_LT
                            || (*cond).op == IR_LE
                            || (*cond).op == IR_ULT
                            || (*cond).op == IR_ULE,
                    )
                } else if ir_is_type_signed(type_) {
                    (
                        (*cond).op == IR_LT
                            || (*cond).op == IR_LE
                            || (*cond).op == IR_GT
                            || (*cond).op == IR_GE,
                        (*cond).op == IR_LT || (*cond).op == IR_LE,
                    )
                } else {
                    debug_assert!(ir_is_type_unsigned(type_));
                    (
                        (*cond).op == IR_ULT
                            || (*cond).op == IR_ULE
                            || (*cond).op == IR_UGT
                            || (*cond).op == IR_UGE,
                        (*cond).op == IR_ULT || (*cond).op == IR_ULE,
                    )
                };

                if is_cmp
                    && (((*insn).op2 == (*cond).op1
                        && ((*insn).op3 == (*cond).op2
                            || (is_const_ref((*cond).op2)
                                && is_const_ref((*insn).op3)
                                && ir_is_type_int((*insn).type_)
                                && ir_fix_min_max_const(ctx, cond, (*insn).op3))))
                        || ((*insn).op3 == (*cond).op1
                            && ((*insn).op2 == (*cond).op2
                                || (is_const_ref((*cond).op2)
                                    && is_const_ref((*insn).op2)
                                    && ir_is_type_int((*insn).type_)
                                    && ir_fix_min_max_const(
                                        ctx,
                                        cond,
                                        (*insn).op2,
                                    )))))
                {
                    // MIN/MAX
                    let mut next_ref = use_edge(ctx, merge_ref, 0);
                    if next_ref == ref_ {
                        next_ref = use_edge(ctx, merge_ref, 1);
                    }
                    let next = base(&*(ctx), next_ref);

                    if use_count(ctx, start1_ref) != 1 {
                        ir_remove_unused_vars(ctx, start1_ref, end1_ref);
                    }
                    if use_count(ctx, start2_ref) != 1 {
                        ir_remove_unused_vars(ctx, start2_ref, end2_ref);
                    }

                    (*insn).op = if (if is_less {
                        (*cond).op1
                    } else {
                        (*cond).op2
                    }) == (if (*start1).op == IR_IF_TRUE {
                        (*insn).op2
                    } else {
                        (*insn).op3
                    }) {
                        IR_MIN
                    } else {
                        IR_MAX
                    };
                    (*insn).inputs_count = 2;
                    if (*insn).op2 > (*insn).op3 {
                        (*insn).op1 = (*insn).op2;
                        (*insn).op2 = (*insn).op3;
                    } else {
                        (*insn).op1 = (*insn).op3;
                    }
                    (*insn).op3 = IR_UNUSED;

                    (*next).op1 = (*root).op1;
                    ir_use_list_replace_one(ctx, (*root).op1, root_ref, next_ref);

                    if use_count(ctx, cond_ref) == 1 {
                        if !is_const_ref((*insn).op1) {
                            ir_use_list_remove_one(ctx, (*insn).op1, cond_ref);
                        }
                        if !is_const_ref((*insn).op2) {
                            ir_use_list_remove_one(ctx, (*insn).op2, cond_ref);
                        }
                        make_nop(&mut *(cond));
                        clear_uses(ctx, cond_ref);
                    } else {
                        ir_use_list_remove_one(ctx, cond_ref, root_ref);
                    }
                    make_nop(&mut *(root));
                    clear_uses(ctx, root_ref);
                    make_nop(&mut *(start1));
                    clear_uses(ctx, start1_ref);
                    make_nop(&mut *(start2));
                    clear_uses(ctx, start2_ref);
                    make_nop(&mut *(end1));
                    clear_uses(ctx, end1_ref);
                    make_nop(&mut *(end2));
                    clear_uses(ctx, end2_ref);
                    make_nop(&mut *(merge));
                    clear_uses(ctx, merge_ref);

                    if (*base(&*(ctx), (*next).op1)).op == IR_BEGIN
                        || (*base(&*(ctx), (*next).op1)).op == IR_MERGE
                    {
                        ir_bitqueue_add(worklist, (*next).op1 as u32);
                    }

                    return true;
                } else if is_cmp
                    && (((*base(&*(ctx), (*insn).op2)).op == IR_NEG
                        && use_count(ctx, (*insn).op2) == 1
                        && (*base(&*(ctx), (*insn).op2)).op1 == (*insn).op3
                        && (((*cond).op1 == (*insn).op3
                            && ir_is_zero(ctx, (*cond).op2)
                            && is_less == ((*start1).op == IR_IF_TRUE))
                            || ((*cond).op2 == (*insn).op3
                                && ir_is_zero(ctx, (*cond).op1)
                                && is_less != ((*start1).op == IR_IF_TRUE))))
                        || ((*base(&*(ctx), (*insn).op3)).op == IR_NEG
                            && use_count(ctx, (*insn).op3) == 1
                            && (*base(&*(ctx), (*insn).op3)).op1 == (*insn).op2
                            && (((*cond).op1 == (*insn).op2
                                && ir_is_zero(ctx, (*cond).op2)
                                && is_less != ((*start1).op == IR_IF_TRUE))
                                || ((*cond).op2 == (*insn).op2
                                    && ir_is_zero(ctx, (*cond).op1)
                                    && is_less == ((*start1).op == IR_IF_TRUE)))))
                {
                    // ABS
                    let mut next_ref = use_edge(ctx, merge_ref, 0);
                    if next_ref == ref_ {
                        next_ref = use_edge(ctx, merge_ref, 1);
                    }
                    let next = base(&*(ctx), next_ref);

                    if use_count(ctx, start1_ref) != 1 {
                        ir_remove_unused_vars(ctx, start1_ref, end1_ref);
                    }
                    if use_count(ctx, start2_ref) != 1 {
                        ir_remove_unused_vars(ctx, start2_ref, end2_ref);
                    }

                    (*insn).op = IR_ABS;
                    (*insn).inputs_count = 1;
                    let neg_ref;
                    if (*base(&*(ctx), (*insn).op2)).op == IR_NEG {
                        neg_ref = (*insn).op2;
                        (*insn).op1 = (*insn).op3;
                    } else {
                        neg_ref = (*insn).op3;
                        (*insn).op1 = (*insn).op2;
                    }
                    (*insn).op2 = IR_UNUSED;
                    (*insn).op3 = IR_UNUSED;

                    (*next).op1 = (*root).op1;
                    ir_use_list_replace_one(ctx, (*root).op1, root_ref, next_ref);
                    ir_use_list_remove_one(ctx, (*insn).op1, neg_ref);

                    if use_count(ctx, cond_ref) == 1 {
                        if !is_const_ref((*insn).op1) {
                            ir_use_list_remove_one(ctx, (*insn).op1, cond_ref);
                        }
                        make_nop(&mut *(cond));
                        clear_uses(ctx, cond_ref);
                    } else {
                        ir_use_list_remove_one(ctx, cond_ref, root_ref);
                    }
                    make_nop(&mut *(root));
                    clear_uses(ctx, root_ref);
                    make_nop(&mut *(start1));
                    clear_uses(ctx, start1_ref);
                    make_nop(&mut *(start2));
                    clear_uses(ctx, start2_ref);
                    make_nop(&mut *(end1));
                    clear_uses(ctx, end1_ref);
                    make_nop(&mut *(end2));
                    clear_uses(ctx, end2_ref);
                    make_nop(&mut *(merge));
                    clear_uses(ctx, merge_ref);
                    make_nop(&mut *(base(&*(ctx), neg_ref)));
                    clear_uses(ctx, neg_ref);

                    if (*base(&*(ctx), (*next).op1)).op == IR_BEGIN
                        || (*base(&*(ctx), (*next).op1)).op == IR_MERGE
                    {
                        ir_bitqueue_add(worklist, (*next).op1 as u32);
                    }

                    return true;
                } else if (*insn).op2 <= root_ref
                    && (*insn).op3 <= root_ref
                    && (*cond).op != IR_OVERFLOW
                    && (*cond).op != IR_RLOAD
                    && !(((*cond).op >= IR_EQ && (*cond).op <= IR_UNORDERED)
                        && ((!is_const_ref((*cond).op1)
                            && (*base(&*(ctx), (*cond).op1)).op == IR_RLOAD)
                            || (!is_const_ref((*cond).op2)
                                && (*base(&*(ctx), (*cond).op2)).op == IR_RLOAD)))
                {
                    // COND
                    let mut next_ref = use_edge(ctx, merge_ref, 0);
                    if next_ref == ref_ {
                        next_ref = use_edge(ctx, merge_ref, 1);
                    }
                    let next = base(&*(ctx), next_ref);

                    if use_count(ctx, start1_ref) != 1 {
                        ir_remove_unused_vars(ctx, start1_ref, end1_ref);
                    }
                    if use_count(ctx, start2_ref) != 1 {
                        ir_remove_unused_vars(ctx, start2_ref, end2_ref);
                    }

                    (*insn).op = IR_COND;
                    (*insn).inputs_count = 3;
                    (*insn).op1 = cond_ref;
                    if (*start1).op == IR_IF_FALSE {
                        ::core::mem::swap(&mut (*insn).op2, &mut (*insn).op3);
                    }

                    (*next).op1 = (*root).op1;
                    ir_use_list_replace_one(ctx, cond_ref, root_ref, ref_);
                    ir_use_list_replace_one(ctx, (*root).op1, root_ref, next_ref);
                    ir_use_list_remove_one(ctx, (*root).op2, root_ref);

                    make_nop(&mut *(root));
                    clear_uses(ctx, root_ref);
                    make_nop(&mut *(start1));
                    clear_uses(ctx, start1_ref);
                    make_nop(&mut *(start2));
                    clear_uses(ctx, start2_ref);
                    make_nop(&mut *(end1));
                    clear_uses(ctx, end1_ref);
                    make_nop(&mut *(end2));
                    clear_uses(ctx, end2_ref);
                    make_nop(&mut *(merge));
                    clear_uses(ctx, merge_ref);

                    ir_bitqueue_add(worklist, ref_ as u32);
                    if (*base(&*(ctx), (*next).op1)).op == IR_BEGIN
                        || (*base(&*(ctx), (*next).op1)).op == IR_MERGE
                    {
                        ir_bitqueue_add(worklist, (*next).op1 as u32);
                    }

                    return true;
                }
            }
        }
    }

    false
    }
}

// ir_cmp_is_true (ir_sccp.c:2907-3011).
fn ir_cmp_is_true(op: ir_op, op1: *const ir_insn, op2: *const ir_insn) -> bool {
    unsafe {
    debug_assert!((*op1).type_ == (*op2).type_);
    if ir_is_type_int((*op1).type_) {
        match op as u8 {
            IR_EQ => (*op1).val().u64_ == (*op2).val().u64_,
            IR_NE => (*op1).val().u64_ != (*op2).val().u64_,
            IR_LT => {
                if ir_is_type_signed((*op1).type_) {
                    (*op1).val().i64_ < (*op2).val().i64_
                } else {
                    (*op1).val().u64_ < (*op2).val().u64_
                }
            }
            IR_GE => {
                if ir_is_type_signed((*op1).type_) {
                    (*op1).val().i64_ >= (*op2).val().i64_
                } else {
                    (*op1).val().u64_ >= (*op2).val().u64_
                }
            }
            IR_LE => {
                if ir_is_type_signed((*op1).type_) {
                    (*op1).val().i64_ <= (*op2).val().i64_
                } else {
                    (*op1).val().u64_ <= (*op2).val().u64_
                }
            }
            IR_GT => {
                if ir_is_type_signed((*op1).type_) {
                    (*op1).val().i64_ > (*op2).val().i64_
                } else {
                    (*op1).val().u64_ > (*op2).val().u64_
                }
            }
            IR_ULT => (*op1).val().u64_ < (*op2).val().u64_,
            IR_UGE => (*op1).val().u64_ >= (*op2).val().u64_,
            IR_ULE => (*op1).val().u64_ <= (*op2).val().u64_,
            IR_UGT => (*op1).val().u64_ > (*op2).val().u64_,
            _ => {
                debug_assert!(false);
                false
            }
        }
    } else if (*op1).type_ == IR_DOUBLE {
        let a = (*op1).val().d;
        let b = (*op2).val().d;
        match op as u8 {
            IR_EQ => a == b,
            IR_NE => a != b,
            IR_LT => a < b,
            IR_GE => a >= b,
            IR_LE => a <= b,
            IR_GT => a > b,
            IR_ULT => !(a >= b),
            IR_UGE => !(a < b),
            IR_ULE => !(a > b),
            IR_UGT => !(a <= b),
            IR_ORDERED => !a.is_nan() && !b.is_nan(),
            IR_UNORDERED => a.is_nan() || b.is_nan(),
            _ => {
                debug_assert!(false);
                false
            }
        }
    } else {
        debug_assert!((*op1).type_ == IR_FLOAT);
        let a = (*op1).val().f;
        let b = (*op2).val().f;
        match op as u8 {
            IR_EQ => a == b,
            IR_NE => a != b,
            IR_LT => a < b,
            IR_GE => a >= b,
            IR_LE => a <= b,
            IR_GT => a > b,
            IR_ULT => !(a >= b),
            IR_UGE => !(a < b),
            IR_ULE => !(a > b),
            IR_UGT => !(a <= b),
            IR_ORDERED => !a.is_nan() && !b.is_nan(),
            IR_UNORDERED => a.is_nan() || b.is_nan(),
            _ => {
                debug_assert!(false);
                false
            }
        }
    }
    }
}

// ir_try_split_if (ir_sccp.c:3013-3191).
fn ir_try_split_if(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) -> bool {
    unsafe {
    let cond_ref = (*insn).op2;
    let cond = base(&*(ctx), cond_ref);

    if (*cond).op == IR_PHI
        && (*cond).inputs_count == 3
        && (*cond).op1 == (*insn).op1
        && ((is_const_ref((*cond).op2)
            && !ir_is_sym_const((*base(&*(ctx), (*cond).op2)).op))
            || (is_const_ref((*cond).op3)
                && !ir_is_sym_const((*base(&*(ctx), (*cond).op3)).op)))
    {
        let merge_ref = (*insn).op1;
        let merge = base(&*(ctx), merge_ref);

        if use_count(ctx, merge_ref) == 2 {
            let mut end1_ref = (*merge).op1;
            let mut end2_ref = (*merge).op2;
            let mut end1 = base(&*(ctx), end1_ref);
            let mut end2 = base(&*(ctx), end2_ref);

            if (*end1).op == IR_END && (*end2).op == IR_END {
                let mut if_true_ref: ir_ref = 0;
                let mut if_false_ref: ir_ref = 0;
                let mut op: u8 = IR_IF_FALSE;

                ir_get_true_false_refs(
                    ctx,
                    ref_,
                    &mut if_true_ref,
                    &mut if_false_ref,
                );

                if !is_const_ref((*cond).op2)
                    || ir_is_sym_const((*base(&*(ctx), (*cond).op2)).op)
                {
                    debug_assert!(is_const_ref((*cond).op3));
                    ::core::mem::swap(&mut (*cond).op2, &mut (*cond).op3);
                    ::core::mem::swap(&mut (*merge).op1, &mut (*merge).op2);
                    ::core::mem::swap(&mut end1_ref, &mut end2_ref);
                    ::core::mem::swap(&mut end1, &mut end2);
                }
                if ir_const_is_true(base(&*(ctx), (*cond).op2)) {
                    ::core::mem::swap(&mut if_true_ref, &mut if_false_ref);
                    op = IR_IF_TRUE;
                }
                let if_true = base(&*(ctx), if_true_ref);
                let if_false = base(&*(ctx), if_false_ref);

                if is_const_ref((*cond).op3)
                    && !ir_is_sym_const((*base(&*(ctx), (*cond).op3)).op)
                {
                    if ir_const_is_true(base(&*(ctx), (*cond).op3))
                        ^ (op == IR_IF_TRUE)
                    {
                        ir_use_list_replace_one(
                            ctx,
                            end1_ref,
                            merge_ref,
                            if_false_ref,
                        );
                        ir_use_list_replace_one(
                            ctx,
                            end2_ref,
                            merge_ref,
                            if_true_ref,
                        );

                        make_nop(&mut *(merge));
                        clear_uses(ctx, merge_ref);
                        make_nop(&mut *(cond));
                        clear_uses(ctx, cond_ref);
                        make_nop(&mut *(insn));
                        clear_uses(ctx, ref_);

                        set_optx(&mut *(if_false), ir_optx(IR_BEGIN as u32, IR_VOID as u32, 1));
                        (*if_false).op1 = end1_ref;
                        (*if_false).op2 = IR_UNUSED;

                        set_optx(&mut *(if_true), ir_optx(IR_BEGIN as u32, IR_VOID as u32, 1));
                        (*if_true).op1 = end2_ref;
                        (*if_true).op2 = IR_UNUSED;

                        ir_bitqueue_add(worklist, if_false_ref as u32);
                        ir_bitqueue_add(worklist, if_true_ref as u32);

                        return true;
                    } else {
                        ir_use_list_replace_one(
                            ctx,
                            end1_ref,
                            merge_ref,
                            if_false_ref,
                        );
                        ir_use_list_replace_one(
                            ctx,
                            end2_ref,
                            merge_ref,
                            if_false_ref,
                        );

                        make_nop(&mut *(merge));
                        clear_uses(ctx, merge_ref);
                        make_nop(&mut *(cond));
                        clear_uses(ctx, cond_ref);
                        make_nop(&mut *(insn));
                        clear_uses(ctx, ref_);

                        set_optx(&mut *(if_false), ir_optx(IR_MERGE as u32, IR_VOID as u32, 2));
                        (*if_false).op1 = end1_ref;
                        (*if_false).op2 = end2_ref;

                        set_optx(&mut *(if_true), IR_BEGIN as u32);
                        (*if_true).op1 = IR_UNUSED;
                        (*if_true).op2 = IR_UNUSED;

                        (*ctx).flags2 &= !IR_CFG_REACHABLE;

                        ir_bitqueue_add(worklist, if_false_ref as u32);

                        return true;
                    }
                }

                ir_use_list_remove_one(ctx, merge_ref, cond_ref);
                ir_use_list_remove_one(ctx, ref_, if_true_ref);
                if !is_const_ref((*cond).op3) {
                    ir_use_list_replace_one(ctx, (*cond).op3, cond_ref, end2_ref);
                }
                ir_use_list_replace_one(ctx, end1_ref, merge_ref, if_false_ref);
                ir_use_list_add(ctx, end2_ref, if_true_ref);

                set_optx(&mut *(end2), ir_optx(IR_IF as u32, IR_VOID as u32, 2));
                (*end2).op2 = (*cond).op3;
                ir_bitqueue_add(worklist, end2_ref as u32);

                set_optx(&mut *(merge), ir_optx(op as u32, IR_VOID as u32, 1));
                (*merge).op1 = end2_ref;
                (*merge).op2 = IR_UNUSED;

                make_nop(&mut *(cond));
                clear_uses(ctx, cond_ref);

                set_optx(&mut *(insn), ir_optx(IR_END as u32, IR_VOID as u32, 1));
                (*insn).op1 = merge_ref;
                (*insn).op2 = IR_UNUSED;

                (*if_true).op1 = end2_ref;

                set_optx(&mut *(if_false), ir_optx(IR_MERGE as u32, IR_VOID as u32, 2));
                (*if_false).op1 = end1_ref;
                (*if_false).op2 = ref_;

                ir_bitqueue_add(worklist, if_false_ref as u32);
                if (*base(&*(ctx), (*end2).op1)).op == IR_BEGIN
                    || (*base(&*(ctx), (*end2).op1)).op == IR_MERGE
                {
                    ir_bitqueue_add(worklist, (*end2).op1 as u32);
                }

                return true;
            }
        }
    }

    false
    }
}

// ir_try_split_if_cmp (ir_sccp.c:3193-3393).
fn ir_try_split_if_cmp(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) -> bool {
    unsafe {
    let cond_ref = (*insn).op2;
    let cond = base(&*(ctx), cond_ref);

    if (*cond).op >= IR_EQ
        && (*cond).op <= IR_UGT
        && is_const_ref((*cond).op2)
        && !ir_is_sym_const((*base(&*(ctx), (*cond).op2)).op)
        && use_count(ctx, (*insn).op2) == 1
    {
        let phi_ref = (*cond).op1;
        let phi = base(&*(ctx), phi_ref);

        if (*phi).op == IR_PHI
            && (*phi).inputs_count == 3
            && (*phi).op1 == (*insn).op1
            && use_count(ctx, phi_ref) == 1
            && ((is_const_ref((*phi).op2)
                && !ir_is_sym_const((*base(&*(ctx), (*phi).op2)).op))
                || (is_const_ref((*phi).op3)
                    && !ir_is_sym_const((*base(&*(ctx), (*phi).op3)).op)))
        {
            let merge_ref = (*insn).op1;
            let merge = base(&*(ctx), merge_ref);

            if use_count(ctx, merge_ref) == 2 {
                let mut end1_ref = (*merge).op1;
                let mut end2_ref = (*merge).op2;
                let mut end1 = base(&*(ctx), end1_ref);
                let mut end2 = base(&*(ctx), end2_ref);

                if (*end1).op == IR_END && (*end2).op == IR_END {
                    let mut if_true_ref: ir_ref = 0;
                    let mut if_false_ref: ir_ref = 0;
                    let mut op: u8 = IR_IF_FALSE;

                    ir_get_true_false_refs(
                        ctx,
                        ref_,
                        &mut if_true_ref,
                        &mut if_false_ref,
                    );

                    if !is_const_ref((*phi).op2)
                        || ir_is_sym_const((*base(&*(ctx), (*phi).op2)).op)
                    {
                        debug_assert!(is_const_ref((*phi).op3));
                        ::core::mem::swap(&mut (*phi).op2, &mut (*phi).op3);
                        ::core::mem::swap(&mut (*merge).op1, &mut (*merge).op2);
                        ::core::mem::swap(&mut end1_ref, &mut end2_ref);
                        ::core::mem::swap(&mut end1, &mut end2);
                    }
                    if ir_cmp_is_true(
                        (*cond).op as ir_op,
                        base(&*(ctx), (*phi).op2),
                        base(&*(ctx), (*cond).op2),
                    ) {
                        ::core::mem::swap(&mut if_true_ref, &mut if_false_ref);
                        op = IR_IF_TRUE;
                    }
                    let if_true = base(&*(ctx), if_true_ref);
                    let if_false = base(&*(ctx), if_false_ref);

                    if is_const_ref((*phi).op3)
                        && !ir_is_sym_const((*base(&*(ctx), (*phi).op3)).op)
                    {
                        if ir_cmp_is_true(
                            (*cond).op as ir_op,
                            base(&*(ctx), (*phi).op3),
                            base(&*(ctx), (*cond).op2),
                        ) ^ (op == IR_IF_TRUE)
                        {
                            ir_use_list_replace_one(
                                ctx,
                                end1_ref,
                                merge_ref,
                                if_false_ref,
                            );
                            ir_use_list_replace_one(
                                ctx,
                                end2_ref,
                                merge_ref,
                                if_true_ref,
                            );

                            make_nop(&mut *(merge));
                            clear_uses(ctx, merge_ref);
                            make_nop(&mut *(phi));
                            clear_uses(ctx, phi_ref);
                            make_nop(&mut *(cond));
                            clear_uses(ctx, cond_ref);
                            make_nop(&mut *(insn));
                            clear_uses(ctx, ref_);

                            set_optx(&mut *(if_false), ir_optx(IR_BEGIN as u32, IR_VOID as u32, 1));
                            (*if_false).op1 = end1_ref;
                            (*if_false).op2 = IR_UNUSED;

                            set_optx(&mut *(if_true), ir_optx(IR_BEGIN as u32, IR_VOID as u32, 1));
                            (*if_true).op1 = end2_ref;
                            (*if_true).op2 = IR_UNUSED;

                            ir_bitqueue_add(worklist, if_false_ref as u32);
                            ir_bitqueue_add(worklist, if_true_ref as u32);

                            return true;
                        } else {
                            ir_use_list_replace_one(
                                ctx,
                                end1_ref,
                                merge_ref,
                                if_false_ref,
                            );
                            ir_use_list_replace_one(
                                ctx,
                                end2_ref,
                                merge_ref,
                                if_false_ref,
                            );

                            make_nop(&mut *(merge));
                            clear_uses(ctx, merge_ref);
                            make_nop(&mut *(phi));
                            clear_uses(ctx, phi_ref);
                            make_nop(&mut *(cond));
                            clear_uses(ctx, cond_ref);
                            make_nop(&mut *(insn));
                            clear_uses(ctx, ref_);

                            set_optx(&mut *(if_false), ir_optx(IR_MERGE as u32, IR_VOID as u32, 2));
                            (*if_false).op1 = end1_ref;
                            (*if_false).op2 = end2_ref;

                            set_optx(&mut *(if_true), IR_BEGIN as u32);
                            (*if_true).op1 = IR_UNUSED;
                            (*if_true).op2 = IR_UNUSED;

                            (*ctx).flags2 &= !IR_CFG_REACHABLE;

                            ir_bitqueue_add(worklist, if_false_ref as u32);

                            return true;
                        }
                    } else {
                        ir_use_list_remove_one(ctx, merge_ref, phi_ref);
                        ir_use_list_remove_one(ctx, ref_, if_true_ref);
                        if !is_const_ref((*phi).op3) {
                            ir_use_list_replace_one(
                                ctx,
                                (*phi).op3,
                                phi_ref,
                                (*insn).op2,
                            );
                        }
                        ir_use_list_replace_one(
                            ctx,
                            end1_ref,
                            merge_ref,
                            if_false_ref,
                        );
                        ir_use_list_replace_one(ctx, cond_ref, ref_, end2_ref);
                        ir_use_list_add(ctx, end2_ref, if_true_ref);

                        set_optx(&mut *(end2), ir_optx(IR_IF as u32, IR_VOID as u32, 2));
                        (*end2).op2 = (*insn).op2;
                        ir_bitqueue_add(worklist, end2_ref as u32);

                        set_optx(&mut *(merge), ir_optx(op as u32, IR_VOID as u32, 1));
                        (*merge).op1 = end2_ref;
                        (*merge).op2 = IR_UNUSED;

                        (*cond).op1 = (*phi).op3;
                        make_nop(&mut *(phi));
                        clear_uses(ctx, phi_ref);

                        set_optx(&mut *(insn), ir_optx(IR_END as u32, IR_VOID as u32, 1));
                        (*insn).op1 = merge_ref;
                        (*insn).op2 = IR_UNUSED;

                        (*if_true).op1 = end2_ref;

                        set_optx(&mut *(if_false), ir_optx(IR_MERGE as u32, IR_VOID as u32, 2));
                        (*if_false).op1 = end1_ref;
                        (*if_false).op2 = ref_;

                        ir_bitqueue_add(worklist, if_false_ref as u32);
                        if (*base(&*(ctx), (*end2).op1)).op == IR_BEGIN
                            || (*base(&*(ctx), (*end2).op1)).op == IR_MERGE
                        {
                            ir_bitqueue_add(worklist, (*end2).op1 as u32);
                        }

                        return true;
                    }
                }
            }
        }
    }

    false
    }
}

// ir_iter_optimize_merge (ir_sccp.c:3395-3438).
fn ir_iter_optimize_merge(
    ctx: *mut ir_ctx,
    merge_ref: ir_ref,
    merge: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    let use_list = (*ctx).use_lists.offset(merge_ref as isize);

    if php_zend_type_core::value_is_one((*use_list).count) {
        ir_try_remove_empty_diamond(ctx, merge_ref, merge, worklist);
    } else if (*use_list).count == 2 && (*merge).inputs_count == 2 {
        let mut phi_ref = *(*ctx).use_edges.offset((*use_list).refs as isize);
        let mut phi = base(&*(ctx), phi_ref);

        let mut next_ref =
            *(*ctx).use_edges.offset(((*use_list).refs + 1) as isize);
        let mut next = base(&*(ctx), next_ref);

        if (*next).op == IR_PHI {
            ::core::mem::swap(&mut phi_ref, &mut next_ref);
            ::core::mem::swap(&mut phi, &mut next);
        }

        if (*phi).op == IR_PHI && (*next).op != IR_PHI {
            if (*next).op == IR_IF
                && (*next).op1 == merge_ref
                && use_count(ctx, phi_ref) == 1
            {
                if (*next).op2 == phi_ref {
                    if ir_try_split_if(ctx, next_ref, next, worklist) {
                        return;
                    }
                } else {
                    let cmp = base(&*(ctx), (*next).op2);
                    if (*cmp).op >= IR_EQ
                        && (*cmp).op <= IR_UGT
                        && (*cmp).op1 == phi_ref
                        && is_const_ref((*cmp).op2)
                        && !ir_is_sym_const((*base(&*(ctx), (*cmp).op2)).op)
                        && use_count(ctx, (*next).op2) == 1
                        && ir_try_split_if_cmp(ctx, next_ref, next, worklist)
                    {
                        return;
                    }
                }
            }
            ir_optimize_phi(ctx, merge_ref, merge, phi_ref, phi, worklist);
        }
    }
    }
}

// ir_find_ext_use (ir_sccp.c:3440-3454).
fn ir_find_ext_use(ctx: *const ir_ctx, ref_: ir_ref) -> ir_ref {
    unsafe {
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize) as *const ir_ref;
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        let use_insn = base(&*(ctx), use_);
        if (*use_insn).op == IR_SEXT || (*use_insn).op == IR_ZEXT {
            return use_;
        }
        p = p.add(1);
        n -= 1;
    }
    IR_UNUSED
    }
}

// ir_iter_optimize_induction_var (ir_sccp.c:3456-3467).
fn ir_iter_optimize_induction_var(
    ctx: *mut ir_ctx,
    phi_ref: ir_ref,
    op_ref: ir_ref,
    worklist: *mut ir_bitqueue,
) {
    let mut ext_ref = ir_find_ext_use(ctx, phi_ref);
    if php_zend_type_core::value_is_zero(ext_ref) {
        ext_ref = ir_find_ext_use(ctx, op_ref);
    }
    if php_zend_type_core::value_is_nonzero(ext_ref) {
        ir_try_promote_induction_var_ext(ctx, ext_ref, phi_ref, op_ref, worklist);
    }
    }

// ir_iter_optimize_loop (ir_sccp.c:3469-3500).
fn ir_iter_optimize_loop(
    ctx: *mut ir_ctx,
    loop_ref: ir_ref,
    loop_: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    if (*loop_).inputs_count != 2 || use_count(ctx, loop_ref) <= 1 {
        return;
    }

    let mut n: ir_ref = 0;
    while n < use_count(ctx, loop_ref) {
        let use_ = use_edge(ctx, loop_ref, n);
        let use_insn = base(&*(ctx), use_);
        if (*use_insn).op == IR_PHI {
            let op_ref = (*use_insn).op3;
            let op_insn = base(&*(ctx), op_ref);
            if (*op_insn).op == IR_ADD
                || (*op_insn).op == IR_SUB
                || (*op_insn).op == IR_MUL
            {
                if (*op_insn).op1 == use_ {
                    if ir_is_loop_invariant(ctx, (*op_insn).op2, loop_ref) {
                        ir_iter_optimize_induction_var(ctx, use_, op_ref, worklist);
                    }
                } else if (*op_insn).op2 == use_
                    && ir_is_loop_invariant(ctx, (*op_insn).op1, loop_ref)
                {
                    ir_iter_optimize_induction_var(ctx, use_, op_ref, worklist);
                }
            }
        }
        n += 1;
    }
    }
}

// ir_iter_optimize_condition (ir_sccp.c:3502-3564).
fn ir_iter_optimize_condition(
    ctx: *mut ir_ctx,
    control: ir_ref,
    mut condition: ir_ref,
    swap: *mut bool,
) -> ir_ref {
    unsafe {
    let mut condition_insn = base(&*(ctx), condition);

    while ((*condition_insn).op == IR_BITCAST
        || (*condition_insn).op == IR_ZEXT
        || (*condition_insn).op == IR_SEXT)
        && use_count(ctx, condition) == 1
    {
        condition = (*condition_insn).op1;
        condition_insn = base(&*(ctx), condition);
    }

    if opt_of(&*(condition_insn)) == ir_opt(IR_NOT as u32, IR_BOOL as u32) {
        *swap = true;
        condition = (*condition_insn).op1;
        condition_insn = base(&*(ctx), condition);
    }

    if (*condition_insn).op == IR_NE && is_const_ref((*condition_insn).op2) {
        let val_insn = base(&*(ctx), (*condition_insn).op2);
        if ir_is_type_int((*val_insn).type_) && (*val_insn).val().u64_ == 0 {
            condition = (*condition_insn).op1;
            condition_insn = base(&*(ctx), condition);
        }
    } else if (*condition_insn).op == IR_EQ && is_const_ref((*condition_insn).op2) {
        let val_insn = base(&*(ctx), (*condition_insn).op2);
        if (*condition_insn).op2 == IR_TRUE {
            condition = (*condition_insn).op1;
            condition_insn = base(&*(ctx), condition);
        } else if ir_is_type_int((*val_insn).type_) && (*val_insn).val().u64_ == 0 {
            condition = (*condition_insn).op1;
            condition_insn = base(&*(ctx), condition);
            *swap = !*swap;
        }
    }

    if (*condition_insn).op == IR_SHL && is_const_ref((*condition_insn).op1) {
        let val_insn = base(&*(ctx), (*condition_insn).op1);
        if !ir_is_sym_const((*val_insn).op) && (*val_insn).val().u64_ == 1 {
            return IR_TRUE;
        }
    }

    while ((*condition_insn).op == IR_BITCAST
        || (*condition_insn).op == IR_ZEXT
        || (*condition_insn).op == IR_SEXT)
        && use_count(ctx, condition) == 1
    {
        condition = (*condition_insn).op1;
        condition_insn = base(&*(ctx), condition);
    }

    if (*condition_insn).op == IR_ALLOCA || (*condition_insn).op == IR_VADDR {
        return IR_TRUE;
    }

    if !is_const_ref(condition) && use_count(ctx, condition) > 1 {
        condition = ir_check_dominating_predicates(ctx, control, condition);
    }

    condition
    }
}

// ir_iter_optimize_if (ir_sccp.c:3566-3629).
fn ir_iter_optimize_if(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    let mut swap = false;
    let condition =
        ir_iter_optimize_condition(ctx, (*insn).op1, (*insn).op2, &mut swap);

    if swap {
        let use_list = (*ctx).use_lists.offset(ref_ as isize);
        debug_assert!((*use_list).count == 2);
        let p = (*ctx).use_edges.offset((*use_list).refs as isize);
        let mut use_ = *p;
        if (*base(&*(ctx), use_)).op == IR_IF_TRUE {
            (*base(&*(ctx), use_)).op = IR_IF_FALSE;
            use_ = *p.add(1);
            (*base(&*(ctx), use_)).op = IR_IF_TRUE;
        } else {
            (*base(&*(ctx), use_)).op = IR_IF_TRUE;
            use_ = *p.add(1);
            (*base(&*(ctx), use_)).op = IR_IF_FALSE;
        }
    }

    if is_const_ref(condition) {
        set_optx(&mut *(insn), ir_optx(IR_END as u32, IR_VOID as u32, 1));
        if !is_const_ref((*insn).op2) {
            ir_use_list_remove_one(ctx, (*insn).op2, ref_);
            ir_bitqueue_add(worklist, (*insn).op2 as u32);
        }
        (*insn).op2 = IR_UNUSED;

        let mut if_true_ref: ir_ref = 0;
        let mut if_false_ref: ir_ref = 0;
        ir_get_true_false_refs(ctx, ref_, &mut if_true_ref, &mut if_false_ref);
        let if_true = base(&*(ctx), if_true_ref);
        let if_false = base(&*(ctx), if_false_ref);
        (*if_true).op = IR_BEGIN;
        (*if_true).op2 = IR_UNUSED;
        (*if_false).op = IR_BEGIN;
        (*if_false).op2 = IR_UNUSED;
        if ir_ref_is_true(ctx, condition) {
            (*if_false).op1 = IR_UNUSED;
            ir_use_list_remove_one(ctx, ref_, if_false_ref);
            ir_bitqueue_add(worklist, if_true_ref as u32);
        } else {
            (*if_true).op1 = IR_UNUSED;
            ir_use_list_remove_one(ctx, ref_, if_true_ref);
            ir_bitqueue_add(worklist, if_false_ref as u32);
        }
        (*ctx).flags2 &= !IR_CFG_REACHABLE;
    } else if (*insn).op2 != condition {
        ir_iter_update_op(ctx, ref_, 2, condition, worklist);
    }
    }
}

// ir_iter_optimize_guard (ir_sccp.c:3631-3699).
fn ir_iter_optimize_guard(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    insn: *mut ir_insn,
    worklist: *mut ir_bitqueue,
) {
    unsafe {
    let mut swap = false;
    let mut condition =
        ir_iter_optimize_condition(ctx, (*insn).op1, (*insn).op2, &mut swap);

    if swap {
        if (*insn).op == IR_GUARD {
            (*insn).op = IR_GUARD_NOT;
        } else {
            (*insn).op = IR_GUARD;
        }
    }

    if is_const_ref(condition) {
        let remove = if (*insn).op == IR_GUARD {
            if ir_ref_is_true(ctx, condition) {
                true
            } else {
                condition = IR_FALSE;
                false
            }
        } else if ir_ref_is_true(ctx, condition) {
            condition = IR_TRUE;
            false
        } else {
            true
        };
        if remove {
            // remove_guard:
            let mut prev = (*insn).op1;
            let next = ir_next_control(ctx, ref_);
            if (*base(&*(ctx), prev)).op == IR_SNAPSHOT {
                let snapshot = prev;
                prev = (*base(&*(ctx), prev)).op1;
                ir_use_list_remove_one(ctx, snapshot, ref_);
                ir_use_list_remove_one(ctx, ref_, next);
                ir_use_list_replace_one(ctx, prev, snapshot, next);
                ir_iter_remove_insn(ctx, snapshot, worklist);
            } else {
                ir_use_list_remove_one(ctx, ref_, next);
                ir_use_list_replace_one(ctx, prev, ref_, next);
            }
            (*base(&*(ctx), next)).op1 = prev;
            (*insn).op1 = IR_UNUSED;

            if !is_const_ref((*insn).op2) {
                ir_use_list_remove_one(ctx, (*insn).op2, ref_);
                if ir_is_dead(ctx, (*insn).op2) {
                    ir_bitqueue_add(worklist, (*insn).op2 as u32);
                }
            }

            if !is_const_ref((*insn).op3) {
                ir_use_list_remove_one(ctx, (*insn).op3, ref_);
                if ir_is_dead(ctx, (*insn).op3) {
                    ir_bitqueue_add(worklist, (*insn).op3 as u32);
                }
            }

            make_nop(&mut *(insn));
            return;
        }
    }

    if (*insn).op2 != condition {
        ir_iter_update_op(ctx, ref_, 2, condition, worklist);
    }
    }
}

// ir_iter_opt (ir_sccp.c:3701-3876).
pub fn ir_iter_opt(ctx: *mut ir_ctx, worklist: *mut ir_bitqueue) {
    unsafe {
    loop {
        let i = ir_bitqueue_pop(worklist);
        if php_zend_type_core::value_is_negative(i) {
            break;
        }
        let insn = base(&*(ctx), i);
        if is_foldable_op((*insn).op) {
            if use_count(ctx, i) == 0 {
                if (*insn).op == IR_PHI {
                    ir_bitqueue_add(worklist, (*insn).op1 as u32);
                }
                ir_iter_remove_insn(ctx, i, worklist);
            } else {
                let insn = base(&*(ctx), i);
                let mut folding = false;
                match (*insn).op {
                    IR_FP2FP => {
                        if (*insn).type_ == IR_FLOAT {
                            if ir_may_promote_d2f(ctx, (*insn).op1) {
                                let ref_ =
                                    ir_promote_d2f(ctx, (*insn).op1, i, worklist);
                                (*insn).op1 = ref_;
                                ir_iter_replace_insn(ctx, i, ref_, worklist);
                            } else {
                                folding = true;
                            }
                        } else if ir_may_promote_f2d(ctx, (*insn).op1) {
                            let ref_ = ir_promote_f2d(ctx, (*insn).op1, i, worklist);
                            (*insn).op1 = ref_;
                            ir_iter_replace_insn(ctx, i, ref_, worklist);
                        } else {
                            folding = true;
                        }
                    }
                    IR_FP2INT => {
                        if (*base(&*(ctx), (*insn).op1)).type_ == IR_DOUBLE {
                            if ir_may_promote_d2f(ctx, (*insn).op1) {
                                (*insn).op1 =
                                    ir_promote_d2f(ctx, (*insn).op1, i, worklist);
                            }
                        } else if ir_may_promote_f2d(ctx, (*insn).op1) {
                            (*insn).op1 =
                                ir_promote_f2d(ctx, (*insn).op1, i, worklist);
                        }
                        folding = true;
                    }
                    IR_TRUNC => {
                        if ir_may_promote_trunc(
                            ctx,
                            (*insn).type_ as ir_type,
                            (*insn).op1,
                        ) {
                            let ref_ = ir_promote_i2i(
                                ctx,
                                (*insn).type_ as ir_type,
                                (*insn).op1,
                                i,
                                worklist,
                            );
                            (*insn).op1 = ref_;
                            ir_iter_replace_insn(ctx, i, ref_, worklist);
                        } else {
                            folding = true;
                        }
                    }
                    IR_SEXT | IR_ZEXT => {
                        if !ir_try_promote_ext(ctx, i, insn, worklist) {
                            folding = true;
                        }
                    }
                    IR_PHI => {}
                    _ => {
                        folding = true;
                    }
                }
                if folding {
                    ir_iter_fold(ctx, i, worklist);
                }
            }
        } else if php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_BB_START) {
            if php_zend_type_core::flags_are_clear((*ctx).flags, IR_OPT_CFG) {
                // pass
            } else if (*insn).op == IR_BEGIN {
                if php_zend_type_core::value_is_nonzero((*insn).op1)
                    && php_zend_type_core::value_is_zero((*insn).op2)
                    && use_count(ctx, i) == 1
                    && (*base(&*(ctx), (*insn).op1)).op == IR_END
                {
                    ir_merge_blocks(ctx, (*insn).op1, i, worklist);
                }
            } else if (*insn).op == IR_MERGE {
                ir_iter_optimize_merge(ctx, i, insn, worklist);
            } else if (*insn).op == IR_LOOP_BEGIN {
                ir_iter_optimize_loop(ctx, i, insn, worklist);
            }
        } else if ir_is_dead_load(ctx, i) {
            // remove_mem_insn:
            let next = use_edge(ctx, i, 0);
            debug_assert!(use_count(ctx, i) == 1);
            (*base(&*(ctx), next)).op1 = (*insn).op1;
            ir_use_list_replace_one(ctx, (*insn).op1, i, next);
            (*insn).op1 = IR_UNUSED;
            ir_iter_remove_insn(ctx, i, worklist);
        } else if (*insn).op == IR_LOAD || (*insn).op == IR_VLOAD {
            let val = if (*insn).op == IR_LOAD {
                ir_find_aliasing_load(
                    ctx,
                    (*insn).op1,
                    (*insn).type_ as ir_type,
                    (*insn).op2,
                )
            } else {
                ir_find_aliasing_vload(
                    ctx,
                    (*insn).op1,
                    (*insn).type_ as ir_type,
                    (*insn).op2,
                )
            };
            if php_zend_type_core::value_is_nonzero(val) {
                // remove_aliased_load:
                let prev = (*insn).op1;
                let next = ir_next_control(ctx, i);
                (*base(&*(ctx), next)).op1 = prev;
                ir_use_list_remove_one(ctx, i, next);
                ir_use_list_replace_one(ctx, prev, i, next);
                (*insn).op1 = IR_UNUSED;

                let val_insn = base(&*(ctx), val);
                if (*val_insn).type_ == (*insn).type_ {
                    ir_iter_replace_insn(ctx, i, val, worklist);
                } else {
                    if !is_const_ref((*insn).op2) {
                        ir_use_list_remove_one(ctx, (*insn).op2, i);
                        if ir_is_dead(ctx, (*insn).op2) {
                            ir_bitqueue_add(worklist, (*insn).op2 as u32);
                        }
                    }
                    if !is_const_ref(val) {
                        ir_use_list_add(ctx, val, i);
                    }
                    if ir_type_size[(*val_insn).type_ as usize]
                        == ir_type_size[(*insn).type_ as usize]
                    {
                        set_optx(&mut *(insn), ir_optx(IR_BITCAST as u32, (*insn).type_ as u32, 1));
                    } else {
                        set_optx(&mut *(insn), ir_optx(IR_TRUNC as u32, (*insn).type_ as u32, 1));
                    }
                    (*insn).op1 = val;
                    (*insn).op2 = IR_UNUSED;
                    ir_bitqueue_add(worklist, i as u32);
                    ir_iter_add_uses(ctx, i, worklist);
                }
            }
        } else if (*insn).op == IR_STORE || (*insn).op == IR_VSTORE {
            let aliased = if (*insn).op == IR_STORE {
                ir_find_aliasing_store(ctx, (*insn).op1, (*insn).op2, (*insn).op3)
            } else {
                ir_find_aliasing_vstore(ctx, (*insn).op1, (*insn).op2, (*insn).op3)
            };
            if php_zend_type_core::value_is_nonzero(aliased) {
                // goto remove_mem_insn
                let next = use_edge(ctx, i, 0);
                debug_assert!(use_count(ctx, i) == 1);
                (*base(&*(ctx), next)).op1 = (*insn).op1;
                ir_use_list_replace_one(ctx, (*insn).op1, i, next);
                (*insn).op1 = IR_UNUSED;
                ir_iter_remove_insn(ctx, i, worklist);
            } else {
                // remove_bitcast:
                let val = (*insn).op3;
                let val_insn = base(&*(ctx), val);
                if (*val_insn).op == IR_BITCAST
                    && ir_type_size[(*val_insn).type_ as usize]
                        == ir_type_size[(*base(&*(ctx), (*val_insn).op1)).type_ as usize]
                {
                    (*insn).op3 = (*val_insn).op1;
                    ir_use_list_remove_one(ctx, val, i);
                    if use_count(ctx, val) == 0 {
                        if !is_const_ref((*val_insn).op1) {
                            ir_use_list_replace_one(ctx, (*val_insn).op1, val, i);
                        }
                        ir_iter_remove_insn(ctx, val, worklist);
                    } else if !is_const_ref((*val_insn).op1) {
                        ir_use_list_add(ctx, (*val_insn).op1, i);
                    }
                }
            }
        } else if (*insn).op == IR_IF {
            ir_iter_optimize_if(ctx, i, insn, worklist);
        } else if (*insn).op == IR_GUARD || (*insn).op == IR_GUARD_NOT {
            ir_iter_optimize_guard(ctx, i, insn, worklist);
        }
    }
    }
}

// ir_iter_cleanup (ir_sccp.c:3878-3917).
pub fn ir_iter_cleanup(ctx: *mut ir_ctx) {
    unsafe {
    let mut iter_worklist = ir_bitqueue {
        len: 0,
        pos: 0,
        set: ::core::ptr::null_mut(),
    };
    let mut cfg_worklist = ir_bitqueue {
        len: 0,
        pos: 0,
        set: ::core::ptr::null_mut(),
    };

    ir_bitqueue_init(&mut cfg_worklist, (*ctx).insns_count as u32);
    ir_bitqueue_init(&mut iter_worklist, (*ctx).insns_count as u32);

    let mut i: ir_ref = IR_UNUSED + 1;
    let mut insn = base(&*(ctx), i);
    while i < (*ctx).insns_count {
        if is_foldable_op((*insn).op) {
            if (*insn).op != IR_NOP && use_count(ctx, i) == 0 {
                ir_iter_remove_insn(ctx, i, &mut iter_worklist);
            }
        } else if (*insn).op == IR_IF || (*insn).op == IR_MERGE {
            ir_bitqueue_add(&mut cfg_worklist, i as u32);
        }
        let n = ir_insn_inputs_to_len((*insn).inputs_count as u32) as ir_ref;
        i += n;
        insn = insn.offset(n as isize);
    }

    loop {
        let i = ir_bitqueue_pop(&mut iter_worklist);
        if php_zend_type_core::value_is_negative(i) {
            break;
        }
        let insn = base(&*(ctx), i);
        if is_foldable_op((*insn).op) && use_count(ctx, i) == 0 {
            ir_iter_remove_insn(ctx, i, &mut iter_worklist);
        }
    }

    ir_iter_opt(ctx, &mut cfg_worklist);

    ir_bitqueue_free(&mut iter_worklist);
    ir_bitqueue_free(&mut cfg_worklist);
    }
}

// ir_sccp (ir_sccp.c:3919-3943).
pub fn ir_sccp(ctx: *mut ir_ctx) -> c_int {
    unsafe {
    let mut sccp_worklist = ir_bitqueue {
        len: 0,
        pos: 0,
        set: ::core::ptr::null_mut(),
    };
    let mut iter_worklist = ir_bitqueue {
        len: 0,
        pos: 0,
        set: ::core::ptr::null_mut(),
    };

    ir_bitqueue_init(&mut iter_worklist, (*ctx).insns_count as u32);
    ir_bitqueue_init(&mut sccp_worklist, (*ctx).insns_count as u32);
    let values = ir_mem_calloc(
        (*ctx).insns_count as usize,
        ::core::mem::size_of::<ir_sccp_val>(),
    ) as *mut ir_sccp_val;

    (*ctx).flags2 |= IR_OPT_IN_SCCP;
    ir_sccp_analyze(ctx, values, &mut sccp_worklist, &mut iter_worklist);
    ir_sccp_transform(ctx, values, &mut sccp_worklist, &mut iter_worklist);
    (*ctx).flags2 &= !IR_OPT_IN_SCCP;

    ir_mem_free(values as *mut c_void);
    ir_bitqueue_free(&mut sccp_worklist);

    (*ctx).flags2 |= IR_CFG_REACHABLE;

    ir_iter_opt(ctx, &mut iter_worklist);

    ir_bitqueue_free(&mut iter_worklist);

    1
    }
}
