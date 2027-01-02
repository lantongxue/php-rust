//! Round 563 (JIT stage 5): faithful hand translation of
//! `ext/opcache/jit/ir/ir_gcm.c` (1,519 lines): GCM global
//! code motion (schedule early/late, LCA, best-block
//! selection with LICM/OSR-entry guards, partially-dead
//! node splitting with clones), the scheduler (BB order
//! fixing, stable topological sort inside blocks, IR
//! buffer rebuild with constant compaction, operand
//! swapping per folding rules, binding translation) and
//! ir_build_prev_refs. IR_GCM_SPLIT and
//! IR_SCHEDULE_SWAP_OPS are 1 in the C source; the #if 0
//! comparison-fusion guard in ir_gcm_select_best_block and
//! the #if 0 early-out in ir_fix_bb_order map to nothing.
//! IR_DEBUG is not defined in this build, so the debug
//! prints, ir_gcm_dominates and the ir_check call map to
//! nothing exactly as the C preprocessor leaves them (the
//! dominates assert in schedule_late is kept as a
//! debug_assert! over the same walk); IR_ASSERT maps to
//! debug_assert!, matching the non-debug C build. The
//! ir_block idom alias uses dom_parent (shared slot). The
//! OVERFLOW-projection loop in schedule_late keeps the C
//! `php_zend_type_core::value_is_negative(n)` condition verbatim (count is never negative, so
//! the loop body never runs, exactly as in C).
//! Compile-wired behind the existing JIT degrade; not yet
//! called by the JIT itself.

#![allow(non_camel_case_types, dead_code)]

use ::core::ffi::{c_int, c_void};

use crate::ext_opcache_jit_ir::*;

// IR_GCM_IS_SCHEDULED_EARLY / IR_GCM_EARLY_BLOCK (ir_gcm.c:17-18).
fn ir_gcm_is_scheduled_early(b: u32) -> bool {
    (b as i32) < 0
}
fn ir_gcm_early_block(b: u32) -> u32 {
    (-(b as i32)) as u32
}

fn ir_gcm_schedule_early(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    queue_late: *mut ir_list,
) -> u32 {
    unsafe {
    let insn = (*ctx).ir_base.offset(ref_ as isize);
    debug_assert!((*insn).op != IR_PARAM && (*insn).op != IR_VAR);
    debug_assert!((*insn).op != IR_PHI && (*insn).op != IR_PI);

    let mut result: u32 = 1;
    let mut dom_depth: u32 = 0;

    let mut n = (*insn).inputs_count as ir_ref;
    let mut p = (insn as *const ir_ref).add(1);
    while php_zend_type_core::value_is_positive(n) {
        let input = *p;
        if php_zend_type_core::value_is_positive(input) {
            let mut b = *(*ctx).cfg_map.offset(input as isize);
            if ir_gcm_is_scheduled_early(b) {
                b = ir_gcm_early_block(b);
            } else if php_zend_type_core::value_is_zero(b) {
                b = ir_gcm_schedule_early(ctx, input, queue_late);
            }
            if dom_depth < (*(*ctx).cfg_blocks.add(b as usize)).dom_depth {
                dom_depth = (*(*ctx).cfg_blocks.add(b as usize)).dom_depth;
                result = b;
            }
        }
        p = p.add(1);
        n -= 1;
    }

    *(*ctx).cfg_map.offset(ref_ as isize) = ir_gcm_early_block(result);
    ir_list_push_unchecked(queue_late, ref_);
    result
    }
}

/* Last Common Ancestor */
fn ir_gcm_find_lca(mut ctx: *const ir_ctx, mut b1: u32, mut b2: u32) -> u32 {
    {
    let mut dom_depth = php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b2 as usize)).dom_depth;
    while php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b1 as usize)).dom_depth > dom_depth {
        b1 = php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b1 as usize)).dom_parent;
    }
    dom_depth = php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b1 as usize)).dom_depth;
    while php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b2 as usize)).dom_depth > dom_depth {
        b2 = php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b2 as usize)).dom_parent;
    }
    while b1 != b2 {
        b1 = php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b1 as usize)).dom_parent;
        b2 = php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(ctx).cfg_blocks.wrapping_add(b2 as usize)).dom_parent;
    }
    b2
    }
}

fn ir_gcm_select_best_block(ctx: *const ir_ctx, ref_: ir_ref, lca: u32) -> u32 {
    unsafe {
    let mut bb = (*ctx).cfg_blocks.add(lca as usize);
    let mut loop_depth = (*bb).loop_depth;
    let mut flags: u32;
    let mut best: u32;
    let mut b: u32;

    if php_zend_type_core::value_is_zero(loop_depth) {
        return lca;
    }

    flags = if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER) {
        (*bb).flags
    } else {
        (*(*ctx).cfg_blocks.add((*bb).loop_header as usize)).flags
    };
    if flags & (IR_BB_LOOP_WITH_ENTRY | IR_BB_LOOP_WITH_ENTRY_IN_PREDS) != 0
        && !(php_zend_type_core::ptr_is_present((*ctx).binding.is_null()) && ir_binding_find(ctx, ref_) != 0)
    {
        /* Don't move loop invariant code across an OSR ENTRY if we can't restore it */
        return lca;
    }

    best = lca;
    b = lca;
    loop {
        b = (*bb).dom_parent;
        bb = (*ctx).cfg_blocks.add(b as usize);
        if (*bb).loop_depth < loop_depth {
            if php_zend_type_core::value_is_zero((*bb).loop_depth) {
                /* Avoid LICM if LOOP doesn't have a pre-header block */
                let mut loop_bb = (*ctx).cfg_blocks.add(best as usize);

                if php_zend_type_core::flags_are_clear((*loop_bb).flags, IR_BB_LOOP_HEADER) {
                    loop_bb = (*ctx).cfg_blocks.add((*loop_bb).loop_header as usize);
                }
                if (*loop_bb).predecessors_count > 2 {
                    let mut n = (*loop_bb).predecessors_count as i32;
                    let mut p = (*ctx).cfg_edges.add((*loop_bb).predecessors as usize);

                    while php_zend_type_core::value_is_nonzero(n) && *p != b {
                        n -= 1;
                        p = p.add(1);
                    }
                    if php_zend_type_core::value_is_zero(n) {
                        break;
                    }
                }
                best = b;
                break;
            }
            flags = if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER) {
                (*bb).flags
            } else {
                (*(*ctx).cfg_blocks.add((*bb).loop_header as usize)).flags
            };
            if flags & (IR_BB_LOOP_WITH_ENTRY | IR_BB_LOOP_WITH_ENTRY_IN_PREDS) != 0
                && !(php_zend_type_core::ptr_is_present((*ctx).binding.is_null()) && ir_binding_find(ctx, ref_) != 0)
            {
                break;
            }
            loop_depth = (*bb).loop_depth;
            best = b;
        }
        if b == *(*ctx).cfg_map.offset(ref_ as isize) {
            break;
        }
    }

    best
    }
}

/* Partially Dead Code Elimination through splitting the node and sinking the clones
 *
 * This code is based on the Benedikt Meurer's idea first implemented in V8.
 * See: https://codereview.chromium.org/899433005
 */

#[repr(C)]
struct ir_gcm_split_data {
    totally_useful: ir_sparse_set,
    worklist: ir_list,
}

fn _push_predecessors(
    ctx: *const ir_ctx,
    bb: *const ir_block,
    data: *mut ir_gcm_split_data,
) {
    unsafe {
    let mut n = (*bb).predecessors_count;
    debug_assert!(php_zend_type_core::value_is_positive(n));
    let mut p = (*ctx).cfg_edges.add((*bb).predecessors as usize);
    loop {
        let i = *p;
        if !ir_sparse_set_in(&(*data).totally_useful, i) {
            ir_list_push(&mut (*data).worklist, i as ir_ref);
        }
        p = p.add(1);
        n -= 1;
        if php_zend_type_core::value_is_zero(n) {
            break;
        }
    }
    }
}

fn _check_successors(
    ctx: *const ir_ctx,
    bb: *const ir_block,
    data: *const ir_gcm_split_data,
) -> bool {
    unsafe {
    let mut n = (*bb).successors_count;

    if n <= 1 {
        debug_assert!(ir_sparse_set_in(
            &(*data).totally_useful,
            *(*ctx).cfg_edges.add((*bb).successors as usize)
        ));
        return true;
    }

    let mut p = (*ctx).cfg_edges.add((*bb).successors as usize);
    loop {
        let i = *p;
        if !ir_sparse_set_in(&(*data).totally_useful, i) {
            return false;
        }
        p = p.add(1);
        n -= 1;
        if php_zend_type_core::value_is_zero(n) {
            break;
        }
    }

    true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ir_gcm_clone {
    ref_: ir_ref,
    block: u32,
    lca: u32,
    use_count: u32,
    use_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ir_gcm_use {
    ref_: ir_ref,
    block: u32,
    next: u32,
}

fn ir_split_partially_dead_node(ctx: *mut ir_ctx, ref_: ir_ref, b: u32) -> bool {
    unsafe {
    let data = (*ctx).data as *mut ir_gcm_split_data;

    debug_assert!(php_zend_type_core::value_is_positive(b) && b <= (*ctx).cfg_blocks_count);

    /* 1. Find a set of blocks where the node is TOTALLY_USEFUL (not PARTIALLY_DEAD)
     * 1.1. Collect the blocks where the node is really USED.
     */
    ir_sparse_set_clear(&mut *(&mut (*data).totally_useful));

    let mut use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        let insn = (*ctx).ir_base.offset(use_ as isize);
        if (*insn).op == IR_PHI {
            let mut pp = (insn as *const ir_ref).add(2); /* PHI data inputs */
            let merge = (*ctx).ir_base.offset((*insn).op1 as isize);
            let mut q = (merge as *const ir_ref).add(1); /* MERGE inputs */
            let mut nn = (*insn).inputs_count as ir_ref - 1;

            while php_zend_type_core::value_is_positive(nn) {
                if *pp == ref_ {
                    let i = *(*ctx).cfg_map.offset(*q as isize);
                    debug_assert!(php_zend_type_core::value_is_positive(i) && i <= (*ctx).cfg_blocks_count);
                    if !ir_sparse_set_in(&(*data).totally_useful, i) {
                        if i == b {
                            return false; /* node is totally-useful in the scheduled block */
                        }
                        ir_sparse_set_add(&mut (*data).totally_useful, i);
                    }
                }
                pp = pp.add(1);
                q = q.add(1);
                nn -= 1;
            }
        } else {
            let i = *(*ctx).cfg_map.offset(use_ as isize);
            if php_zend_type_core::value_is_nonzero(i) {
                debug_assert!(php_zend_type_core::value_is_positive(i) && i <= (*ctx).cfg_blocks_count);
                if !ir_sparse_set_in(&(*data).totally_useful, i) {
                    if i == b {
                        return false; /* node is totally-useful in the scheduled block */
                    }
                    ir_sparse_set_add(&mut (*data).totally_useful, i);
                }
            }
        }
        p = p.add(1);
        n -= 1;
    }

    /* 1.2. Iteratively check the predecessors of already found TOTALLY_USEFUL blocks and
     *      add them into TOTALLY_USEFUL set if all of their successors are already there.
     */
    {
        // IR_SPARSE_SET_FOREACH(&data->totally_useful, i)
        let _len = (*data).totally_useful.len;
        let mut _p = (*data).totally_useful.data;
        let mut _i: u32 = 0;
        while _i < _len {
            let i = *_p;
            _push_predecessors(ctx, (*ctx).cfg_blocks.add(i as usize), data);
            _p = _p.add(1);
            _i += 1;
        }
    }

    while ir_list_len(&*(&(*data).worklist)) != 0 {
        let i = ir_list_pop(&mut (*data).worklist) as u32;
        if !ir_sparse_set_in(&(*data).totally_useful, i) {
            let bb = (*ctx).cfg_blocks.add(i as usize);

            if _check_successors(ctx, bb, data) {
                if i == b {
                    /* node is TOTALLY_USEFUL in the scheduled block */
                    ir_list_clear(&mut *(&mut (*data).worklist));
                    return false;
                }
                ir_sparse_set_add(&mut (*data).totally_useful, i);
                _push_predecessors(ctx, bb, data);
            }
        }
    }

    debug_assert!(!ir_sparse_set_in(&(*data).totally_useful, b));

    /* 2. Split the USEs into partitions */
    use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut hash = ::core::mem::MaybeUninit::<ir_hashtab>::uninit();
    let hash = hash.as_mut_ptr();
    let mut clones_count: u32 = 0;
    let mut uses_count: u32 = 0;
    let clones = ir_mem_malloc(
        ::core::mem::size_of::<ir_gcm_clone>() * (*use_list).count as usize,
    ) as *mut ir_gcm_clone;
    let uses = ir_mem_malloc(
        ::core::mem::size_of::<ir_gcm_use>() * (*use_list).count as usize,
    ) as *mut ir_gcm_use;

    ir_hashtab_init(hash, (*use_list).count as u32);
    n = (*use_list).count;
    p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        let insn = (*ctx).ir_base.offset(use_ as isize);
        if (*insn).op == IR_PHI {
            let mut pp = (insn as *const ir_ref).add(2); /* PHI data inputs */
            let merge = (*ctx).ir_base.offset((*insn).op1 as isize);
            let mut q = (merge as *const ir_ref).add(1); /* MERGE inputs */
            let mut nn = (*insn).inputs_count as ir_ref - 1;

            /* PHIs must be processed once */
            if ir_hashtab_find(hash, (-use_) as u32) != IR_INVALID_VAL as ir_ref {
                p = p.add(1);
                n -= 1;
                continue;
            }
            ir_hashtab_add(hash, (-use_) as u32, IR_NULL);
            while php_zend_type_core::value_is_positive(nn) {
                if *pp == ref_ {
                    let i = *(*ctx).cfg_map.offset(*q as isize);
                    let mut j = i;
                    while ir_sparse_set_in(
                        &(*data).totally_useful,
                        (*(*ctx).cfg_blocks.add(j as usize)).dom_parent, // idom
                    ) {
                        j = (*(*ctx).cfg_blocks.add(j as usize)).dom_parent;
                    }
                    let mut clone = ir_hashtab_find(hash, j) as u32;
                    if clone == IR_INVALID_VAL {
                        clone = clones_count;
                        clones_count += 1;
                        ir_hashtab_add(hash, j, clone as ir_ref);
                        (*clones.add(clone as usize)).block = j;
                        (*clones.add(clone as usize)).lca = i;
                        (*clones.add(clone as usize)).use_count = 0;
                        (*clones.add(clone as usize)).use_ = u32::MAX;
                    } else {
                        (*clones.add(clone as usize)).lca =
                            ir_gcm_find_lca(ctx, (*clones.add(clone as usize)).lca, i);
                    }
                    (*uses.add(uses_count as usize)).ref_ = use_;
                    (*uses.add(uses_count as usize)).block = i;
                    (*uses.add(uses_count as usize)).next =
                        (*clones.add(clone as usize)).use_;
                    (*clones.add(clone as usize)).use_count += 1;
                    (*clones.add(clone as usize)).use_ = uses_count;
                    uses_count += 1;
                }
                pp = pp.add(1);
                q = q.add(1);
                nn -= 1;
            }
        } else {
            let i = *(*ctx).cfg_map.offset(use_ as isize);
            let mut j = i;
            if php_zend_type_core::value_is_nonzero(i) {
                debug_assert!(php_zend_type_core::value_is_positive(i));
                while ir_sparse_set_in(
                    &(*data).totally_useful,
                    (*(*ctx).cfg_blocks.add(j as usize)).dom_parent, // idom
                ) {
                    j = (*(*ctx).cfg_blocks.add(j as usize)).dom_parent;
                }
            }
            let mut clone = ir_hashtab_find(hash, j) as u32;
            if clone == IR_INVALID_VAL {
                clone = clones_count;
                clones_count += 1;
                ir_hashtab_add(hash, j, clone as ir_ref);
                (*clones.add(clone as usize)).block = j;
                (*clones.add(clone as usize)).lca = i;
                (*clones.add(clone as usize)).use_count = 0;
                (*clones.add(clone as usize)).use_ = u32::MAX;
            } else {
                (*clones.add(clone as usize)).lca =
                    ir_gcm_find_lca(ctx, (*clones.add(clone as usize)).lca, i);
            }
            (*uses.add(uses_count as usize)).ref_ = use_;
            (*uses.add(uses_count as usize)).block = i;
            (*uses.add(uses_count as usize)).next = (*clones.add(clone as usize)).use_;
            (*clones.add(clone as usize)).use_count += 1;
            (*clones.add(clone as usize)).use_ = uses_count;
            uses_count += 1;
        }
        p = p.add(1);
        n -= 1;
    }

    /* Select best blocks to insert clones */
    let mut i: u32 = 0;
    while i < clones_count {
        let b0 = (*clones.add(i as usize)).block;
        let mut lca = (*clones.add(i as usize)).lca;

        if b0 != lca {
            let mut bb = (*ctx).cfg_blocks.add(lca as usize);
            let mut loop_depth = (*bb).loop_depth;

            if php_zend_type_core::value_is_nonzero(loop_depth) {
                let mut bb2: u32;
                let mut best: u32;

                best = lca;
                bb2 = lca;
                loop {
                    bb2 = (*bb).dom_parent;
                    bb = (*ctx).cfg_blocks.add(bb2 as usize);
                    if (*bb).loop_depth < loop_depth {
                        if php_zend_type_core::value_is_zero((*bb).loop_depth) {
                            best = bb2;
                            break;
                        }
                        loop_depth = (*bb).loop_depth;
                        best = bb2;
                    }
                    if bb2 == b0 {
                        break;
                    }
                }
                lca = best;
            }
            (*clones.add(i as usize)).block = lca;
        }
        i += 1;
    }

    // TODO: instead of inserting clone into the block where the expressin is partially available,
    //       we should insert PHI and the actual clones into the block sources where it's not available
    //       (similar to SSAPRE)

    /* Create Clones */
    let mut insn = (*ctx).ir_base.offset(ref_ as isize);
    (*clones.add(0)).ref_ = ref_;
    i = 1;
    while i < clones_count {
        let clone = ir_emit(ctx, (*insn).optx(), (*insn).op1, (*insn).op2, (*insn).op3);
        (*clones.add(i as usize)).ref_ = clone;
        insn = (*ctx).ir_base.offset(ref_ as isize);
        /* Depending on the flags in IR_OPS, these can be references or data. */
        if php_zend_type_core::value_is_positive((*insn).op1) && (*insn).inputs_count >= 1 {
            ir_use_list_add(ctx, (*insn).op1, clone);
        }
        if php_zend_type_core::value_is_positive((*insn).op2) && (*insn).inputs_count >= 2 {
            ir_use_list_add(ctx, (*insn).op2, clone);
        }
        if php_zend_type_core::value_is_positive((*insn).op3) && (*insn).inputs_count >= 3 {
            ir_use_list_add(ctx, (*insn).op3, clone);
        }
        i += 1;
    }

    /* Reconstruct IR: Update DEF->USE lists, CFG mapping and etc */
    let mut nn = (*(*ctx).use_lists.offset(ref_ as isize)).refs;
    i = 0;
    while i < clones_count {
        let clone = (*clones.add(i as usize)).ref_;
        if (*clones.add(i as usize)).block != 0
            && (*clones.add(i as usize)).use_count == 1
            && (*(*ctx)
                .cfg_blocks
                .add((*clones.add(i as usize)).block as usize))
            .loop_depth
                >= (*(*ctx)
                    .cfg_blocks
                    .add((*uses.add((*clones.add(i as usize)).use_ as usize)).block as usize))
                .loop_depth
        {
            /* TOTALLY_USEFUL block may be a head of a diamond above the real usage.
             * Sink it down to the real usage block.
             * Clones with few uses will be sunk into the LCA block.
             */
            (*clones.add(i as usize)).block =
                (*uses.add((*clones.add(i as usize)).use_ as usize)).block;
        }
        *(*ctx).cfg_map.offset(clone as isize) = (*clones.add(i as usize)).block;
        (*(*ctx).use_lists.offset(clone as isize)).count =
            (*clones.add(i as usize)).use_count as ir_ref;
        (*(*ctx).use_lists.offset(clone as isize)).refs = nn;

        let mut u = (*clones.add(i as usize)).use_;
        while u != u32::MAX {
            let src = (*uses.add(u as usize)).block;
            let use_ = (*uses.add(u as usize)).ref_;
            *(*ctx).use_edges.offset(nn as isize) = use_;
            nn += 1;
            u = (*uses.add(u as usize)).next;
            if php_zend_type_core::value_is_positive(i) {
                /* replace inputs */
                let insn = (*ctx).ir_base.offset(use_ as isize);
                let l = (*insn).inputs_count as ir_ref;
                let mut k: ir_ref;

                if (*insn).op == IR_PHI {
                    let merge = (*ctx).ir_base.offset((*insn).op1 as isize);
                    k = 2;
                    while k <= l {
                        let mut j =
                            *(*ctx).cfg_map.offset(ir_insn_op(merge, k - 1) as isize);
                        if j == src {
                            debug_assert!(ir_insn_op(insn, k) == ref_);
                            if j != (*clones.add(i as usize)).block {
                                let dom_depth = (*(*ctx)
                                    .cfg_blocks
                                    .add((*clones.add(i as usize)).block as usize))
                                .dom_depth;
                                while (*(*ctx).cfg_blocks.add(j as usize)).dom_depth
                                    > dom_depth
                                {
                                    j = (*(*ctx).cfg_blocks.add(j as usize)).dom_parent;
                                }
                                if j != (*clones.add(i as usize)).block {
                                    k += 1;
                                    continue;
                                }
                            }
                            ir_insn_set_op(insn, k, clone);
                            break;
                        }
                        k += 1;
                    }
                } else {
                    k = 1;
                    while k <= l {
                        if ir_insn_op(insn, k) == ref_ {
                            ir_insn_set_op(insn, k, clone);
                            break;
                        }
                        k += 1;
                    }
                }
            }
        }
        i += 1;
    }

    ir_mem_free(uses as *mut c_void);
    ir_mem_free(clones as *mut c_void);
    ir_hashtab_free(hash);

    true
    }
}

fn ir_gcm_schedule_late(ctx: *mut ir_ctx, ref_: ir_ref, mut b: u32) {
    unsafe {
    let mut lca: u32 = 0;

    debug_assert!(
        (*(*ctx).ir_base.offset(ref_ as isize)).op != IR_PARAM
            && (*(*ctx).ir_base.offset(ref_ as isize)).op != IR_VAR
    );
    debug_assert!(
        (*(*ctx).ir_base.offset(ref_ as isize)).op != IR_PHI
            && (*(*ctx).ir_base.offset(ref_ as isize)).op != IR_PI
    );

    debug_assert!(ir_gcm_is_scheduled_early(b));
    b = ir_gcm_early_block(b);
    *(*ctx).cfg_map.offset(ref_ as isize) = b;

    let mut n: ir_ref = 0;
    while n < (*(*ctx).use_lists.offset(ref_ as isize)).count {
        let use_ = *(*ctx)
            .use_edges
            .offset(((*(*ctx).use_lists.offset(ref_ as isize)).refs + n) as isize);
        b = *(*ctx).cfg_map.offset(use_ as isize);
        if ir_gcm_is_scheduled_early(b) {
            ir_gcm_schedule_late(ctx, use_, b);
            b = *(*ctx).cfg_map.offset(use_ as isize);
            debug_assert!(php_zend_type_core::value_is_nonzero(b));
        } else if php_zend_type_core::value_is_zero(b) {
            n += 1;
            continue;
        } else if (*(*ctx).ir_base.offset(use_ as isize)).op == IR_PHI {
            let insn = (*ctx).ir_base.offset(use_ as isize);
            let mut p = (insn as *const ir_ref).add(2); /* PHI data inputs */
            let merge = (*ctx).ir_base.offset((*insn).op1 as isize);
            let mut q = (merge as *const ir_ref).add(1); /* MERGE inputs */
            let mut nn = (*insn).inputs_count as ir_ref - 1;

            while php_zend_type_core::value_is_positive(nn) {
                if *p == ref_ {
                    b = *(*ctx).cfg_map.offset(*q as isize);
                    lca = if php_zend_type_core::value_is_zero(lca) {
                        b
                    } else {
                        ir_gcm_find_lca(ctx, lca, b)
                    };
                }
                p = p.add(1);
                q = q.add(1);
                nn -= 1;
            }
            n += 1;
            continue;
        }
        lca = if php_zend_type_core::value_is_zero(lca) {
            b
        } else {
            ir_gcm_find_lca(ctx, lca, b)
        };
        n += 1;
    }

    debug_assert!(php_zend_type_core::value_is_nonzero(lca));
    // IR_ASSERT(ir_gcm_dominates(ctx, ctx->cfg_map[ref], lca))
    #[cfg(debug_assertions)]
    {
        let b1 = *(*ctx).cfg_map.offset(ref_ as isize);
        let b1_depth = (*(*ctx).cfg_blocks.add(b1 as usize)).dom_depth;
        let mut b2 = lca;
        let mut bb2 = (*ctx).cfg_blocks.add(b2 as usize);
        while (*bb2).dom_depth > b1_depth {
            b2 = (*bb2).dom_parent;
            bb2 = (*ctx).cfg_blocks.add(b2 as usize);
        }
        debug_assert!(b1 == b2);
    }

    if (*(*ctx).use_lists.offset(ref_ as isize)).count > 1
        && ir_split_partially_dead_node(ctx, ref_, lca)
    {
        return;
    }

    if lca != *(*ctx).cfg_map.offset(ref_ as isize) {
        b = ir_gcm_select_best_block(ctx, ref_, lca);

        *(*ctx).cfg_map.offset(ref_ as isize) = b;

        /* OVERFLOW is a projection of ADD/SUB/MUL_OV and must be scheduled into the same block */
        let op = (*(*ctx).ir_base.offset(ref_ as isize)).op;
        if op >= IR_ADD_OV && op <= IR_MUL_OV {
            let use_list = (*ctx).use_lists.offset(ref_ as isize);
            let mut n = (*use_list).count;
            let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
            // C: for (n = use_list->count, p = ...; php_zend_type_core::value_is_negative(n); p++, n--)
            while php_zend_type_core::value_is_negative(n) {
                let use_ = *p;
                if (*(*ctx).ir_base.offset(use_ as isize)).op == IR_OVERFLOW {
                    *(*ctx).cfg_map.offset(use_ as isize) = b;
                    break;
                }
                p = p.add(1);
                n -= 1;
            }
        }
    }
    }
}

pub fn ir_gcm(ctx: *mut ir_ctx) -> c_int {
    unsafe {
    let mut queue_early = ::core::mem::MaybeUninit::<ir_list>::uninit();
    let queue_early = queue_early.as_mut_ptr();
    let mut queue_late = ::core::mem::MaybeUninit::<ir_list>::uninit();
    let queue_late = queue_late.as_mut_ptr();

    debug_assert!(php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null()));
    let _blocks = (*ctx).cfg_map;

    ir_list_init(queue_early, (*ctx).insns_count as u32);

    if php_zend_type_core::value_is_one((*ctx).cfg_blocks_count) {
        let mut ref_ = (*(*ctx).cfg_blocks.add(1)).end;
        loop {
            let insn = (*ctx).ir_base.offset(ref_ as isize);
            *_blocks.offset(ref_ as isize) = 1; /* pin to block */
            if (*insn).inputs_count > 1 {
                /* insn has input data edges */
                ir_list_push_unchecked(queue_early, ref_);
            }
            ref_ = (*insn).op1; /* control predecessor */
            if php_zend_type_core::value_is_one(ref_) {
                break; /* IR_START */
            }
        }
        *_blocks.offset(1) = 1; /* pin to block */

        let use_list = (*ctx).use_lists.offset(1);
        let mut n = (*use_list).count;
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
        while php_zend_type_core::value_is_positive(n) {
            ref_ = *p;
            let use_insn = (*ctx).ir_base.offset(ref_ as isize);
            if (*use_insn).op == IR_PARAM || (*use_insn).op == IR_VAR {
                (*(*ctx).cfg_blocks.add(1)).flags |= if (*use_insn).op == IR_PARAM {
                    IR_BB_HAS_PARAM
                } else {
                    IR_BB_HAS_VAR
                };
                *_blocks.offset(ref_ as isize) = 1; /* pin to block */
            }
            n -= 1;
            p = p.add(1);
        }

        /* Place all live nodes to the first block */
        while ir_list_len(&*(queue_early)) != 0 {
            ref_ = ir_list_pop(queue_early);
            let insn = (*ctx).ir_base.offset(ref_ as isize);
            let mut n = (*insn).inputs_count as ir_ref;
            let mut p = (insn as *const ir_ref).add(1);
            while php_zend_type_core::value_is_positive(n) {
                ref_ = *p;
                if php_zend_type_core::value_is_positive(ref_) && *_blocks.offset(ref_ as isize) == 0 {
                    *_blocks.offset(ref_ as isize) = 1;
                    ir_list_push_unchecked(queue_early, ref_);
                }
                p = p.add(1);
                n -= 1;
            }
        }

        ir_list_free(queue_early);

        return 1;
    }

    ir_list_init(queue_late, (*ctx).insns_count as u32);

    /* pin and collect control and control depended (PARAM, VAR, PI) instructions */
    let mut b = (*ctx).cfg_blocks_count;
    let mut bb = (*ctx).cfg_blocks.add(b as usize);
    while php_zend_type_core::value_is_positive(b) {
        debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
        let mut ref_ = (*bb).end;

        /* process the last instruction of the block */
        let mut insn = (*ctx).ir_base.offset(ref_ as isize);
        *_blocks.offset(ref_ as isize) = b; /* pin to block */
        if (*insn).inputs_count > 1 {
            /* insn has input data edges */
            ir_list_push_unchecked(queue_early, ref_);
        }
        ref_ = (*insn).op1; /* control predecessor */

        while ref_ != (*bb).start {
            insn = (*ctx).ir_base.offset(ref_ as isize);
            *_blocks.offset(ref_ as isize) = b; /* pin to block */
            if (*insn).inputs_count > 1 {
                /* insn has input data edges */
                ir_list_push_unchecked(queue_early, ref_);
            }
            if (*insn).type_ != IR_VOID {
                debug_assert!(
                    php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_MEM)
                );
            }
            ref_ = (*insn).op1; /* control predecessor */
        }

        /* process the first instruction of the block */
        *_blocks.offset(ref_ as isize) = b; /* pin to block */

        let use_list = (*ctx).use_lists.offset(ref_ as isize);
        let mut n = (*use_list).count;
        if n > 1 {
            let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
            while php_zend_type_core::value_is_positive(n) {
                ref_ = *p;
                let use_insn = (*ctx).ir_base.offset(ref_ as isize);
                if (*use_insn).op == IR_PHI || (*use_insn).op == IR_PI {
                    (*bb).flags |= if (*use_insn).op == IR_PHI {
                        IR_BB_HAS_PHI
                    } else {
                        IR_BB_HAS_PI
                    };
                    if (*(*ctx).use_lists.offset(ref_ as isize)).count != 0 {
                        *_blocks.offset(ref_ as isize) = b; /* pin to block */
                        ir_list_push_unchecked(queue_early, ref_);
                    }
                } else if (*use_insn).op == IR_PARAM {
                    (*bb).flags |= IR_BB_HAS_PARAM;
                    *_blocks.offset(ref_ as isize) = b; /* pin to block */
                } else if (*use_insn).op == IR_VAR {
                    (*bb).flags |= IR_BB_HAS_VAR;
                    *_blocks.offset(ref_ as isize) = b; /* pin to block */
                }
                n -= 1;
                p = p.add(1);
            }
        }
        bb = bb.sub(1);
        b -= 1;
    }

    let mut n = ir_list_len(&*(queue_early));
    while php_zend_type_core::value_is_positive(n) {
        n -= 1;
        let mut ref_ = ir_list_at(queue_early, n);
        let insn = (*ctx).ir_base.offset(ref_ as isize);
        let mut k = (*insn).inputs_count as ir_ref - 1;
        let mut p = (insn as *const ir_ref).add(2);
        while php_zend_type_core::value_is_positive(k) {
            ref_ = *p;
            if php_zend_type_core::value_is_positive(ref_) && *_blocks.offset(ref_ as isize) == 0 {
                ir_gcm_schedule_early(ctx, ref_, queue_late);
            }
            p = p.add(1);
            k -= 1;
        }
    }

    let mut data = ::core::mem::MaybeUninit::<ir_gcm_split_data>::uninit();
    let data = data.as_mut_ptr();
    ir_sparse_set_init(&mut (*data).totally_useful, (*ctx).cfg_blocks_count + 1);
    ir_list_init(&mut (*data).worklist, (*ctx).cfg_blocks_count + 1);
    (*ctx).data = data as *mut c_void;

    let mut n = ir_list_len(&*(queue_late));
    while php_zend_type_core::value_is_positive(n) {
        n -= 1;
        let ref_ = ir_list_at(queue_late, n);
        let b = *(*ctx).cfg_map.offset(ref_ as isize);
        if ir_gcm_is_scheduled_early(b) {
            ir_gcm_schedule_late(ctx, ref_, b);
        }
    }

    ir_list_free(&mut (*data).worklist);
    ir_sparse_set_free(&mut (*data).totally_useful);
    (*ctx).data = ::core::ptr::null_mut();

    ir_list_free(queue_early);
    ir_list_free(queue_late);

    1
    }
}

fn ir_xlat_binding(ctx: *mut ir_ctx, _xlat: *mut ir_ref) {
    unsafe {
    let binding = (*ctx).binding;
    let hash_size = (-((*binding).mask as i32)) as u32;

    libc::memset(
        ((*binding).data as *mut u8)
            .sub(hash_size as usize * ::core::mem::size_of::<u32>())
            as *mut c_void,
        -1,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    let mut n1 = (*binding).count;
    let mut n2: u32 = 0;
    let mut pos: u32 = 0;
    let mut b1 = (*binding).data as *mut ir_hashtab_bucket;
    let mut b2 = (*binding).data as *mut ir_hashtab_bucket;
    while php_zend_type_core::value_is_positive(n1) {
        let mut key = (*b1).key;
        debug_assert!((key as ir_ref) < (*ctx).insns_count);
        if *_xlat.offset(key as isize) != 0 {
            key = *_xlat.offset(key as isize) as u32;
            (*b2).key = key;
            if php_zend_type_core::value_is_positive((*b1).val) {
                debug_assert!(*_xlat.offset((*b1).val as isize) != 0);
                (*b2).val = *_xlat.offset((*b1).val as isize);
            } else {
                (*b2).val = (*b1).val;
            }
            key |= (*binding).mask;
            let slot = ((*binding).data as *mut u32).offset(key as i32 as isize);
            (*b2).next = *slot;
            *slot = pos;
            pos += ::core::mem::size_of::<ir_hashtab_bucket>() as u32;
            b2 = b2.add(1);
            n2 += 1;
        }
        b1 = b1.add(1);
        n1 -= 1;
    }
    (*binding).count = n2;
    }
}

fn ir_count_constant(mut _xlat: *mut ir_ref, ref_: ir_ref) -> ir_ref {
    unsafe {
    if *_xlat.wrapping_offset(ref_ as isize) == 0 {
        *_xlat.wrapping_offset(ref_ as isize) = ref_; /* this is only a "used constant" marker */
        return 1;
    }
    0
    }
}

fn ir_is_good_bb_order(
    mut ctx: *const ir_ctx,
    b: u32,
    mut bb: *const ir_block,
    start: ir_ref,
) -> bool {
    unsafe {
    let insn = (*ctx).ir_base.wrapping_offset(start as isize);
    let n = (*insn).inputs_count as u32;
    let mut p = (insn as *const ir_ref).wrapping_add(1);

    if php_zend_type_core::value_is_one(n) {
        return *(*ctx).cfg_map.wrapping_offset(*p as isize) < b;
    } else {
        debug_assert!(n > 1);
        let mut n = n;
        while php_zend_type_core::value_is_positive(n) {
            let input = *p;

            if !ir_is_const_ref(input) {
                let input_b = *(*ctx).cfg_map.wrapping_offset(input as isize);

                if input_b < b {
                    /* ordered */
                } else if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER)
                    && (input_b == b
                        || (*(*ctx).cfg_blocks.wrapping_add(input_b as usize)).loop_header == b)
                {
                    /* back-edge of reducible loop */
                } else if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_IRREDUCIBLE_LOOP)
                    && (*(*ctx).cfg_blocks.wrapping_add(input_b as usize)).loop_header
                        == (*bb).loop_header
                {
                    /* closing edge of irreducible loop */
                } else {
                    return false;
                }
            }
            p = p.wrapping_add(1);
            n -= 1;
        }
        return true;
    }
    }
}

fn ir_fix_bb_order(ctx: *mut ir_ctx, _prev: *mut ir_ref, _next: *mut ir_ref) {
    unsafe {
    let mut count = (*ctx).cfg_blocks_count + 1;
    let new_blocks =
        ir_mem_malloc(count as usize * ::core::mem::size_of::<ir_block>()) as *mut ir_block;
    let xlat = ir_mem_malloc(count as usize * ::core::mem::size_of::<u32>()) as *mut u32;
    let mut worklist = ::core::mem::MaybeUninit::<ir_worklist>::uninit();
    let worklist = worklist.as_mut_ptr();
    ir_worklist_init(worklist, count);
    ir_worklist_push(worklist, 1);
    /* Schedule blocks bottom-up. Place block only after all its successurs (except back-edges) are placed. */
    while ir_worklist_len(worklist) != 0 {
        'next: loop {
            let b = ir_worklist_peek(worklist) as u32;
            let bb = (*ctx).cfg_blocks.add(b as usize);
            let mut n = (*bb).successors_count as ir_ref;
            if php_zend_type_core::value_is_one(n) {
                let succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
                if ir_bitset_in((*worklist).visited, succ) {
                    /* already processed */
                } else if php_zend_type_core::flags_any_set((*(*ctx).cfg_blocks.add(succ as usize)).flags, IR_BB_IRREDUCIBLE_LOOP)
                    && if php_zend_type_core::flags_any_set((*(*ctx).cfg_blocks.add(b as usize)).flags, IR_BB_LOOP_HEADER) {
                        (*(*ctx).cfg_blocks.add(succ as usize)).loop_header != b
                    } else {
                        (*(*ctx).cfg_blocks.add(succ as usize)).loop_header
                            != (*(*ctx).cfg_blocks.add(b as usize)).loop_header
                    }
                {
                    /* "side" entry of irreducible loop (ignore) */
                } else if ir_worklist_push(worklist, succ as ir_ref) {
                    continue 'next;
                }
            } else if n > 1 {
                let mut best: u32 = 0;
                let mut best_loop_depth: u32 = 0;

                let mut q = (*ctx)
                    .cfg_edges
                    .add(((*bb).successors as ir_ref + n) as usize);
                loop {
                    q = q.sub(1);
                    let succ = *q;
                    if ir_bitset_in((*worklist).visited, succ) {
                        /* already processed */
                    } else if php_zend_type_core::flags_any_set((*(*ctx).cfg_blocks.add(succ as usize)).flags, IR_BB_IRREDUCIBLE_LOOP)
                        && if php_zend_type_core::flags_any_set((*(*ctx).cfg_blocks.add(b as usize)).flags, IR_BB_LOOP_HEADER)
                        {
                            (*(*ctx).cfg_blocks.add(succ as usize)).loop_header != b
                        } else {
                            (*(*ctx).cfg_blocks.add(succ as usize)).loop_header
                                != (*(*ctx).cfg_blocks.add(b as usize)).loop_header
                        }
                    {
                        /* "side" entry of irreducible loop (ignore) */
                    } else if php_zend_type_core::value_is_zero(best) {
                        best = succ;
                        best_loop_depth =
                            (*(*ctx).cfg_blocks.add(best as usize)).loop_depth;
                    } else if (*(*ctx).cfg_blocks.add(succ as usize)).loop_depth
                        < best_loop_depth
                    {
                        /* prefer deeper loop */
                        best = succ;
                        best_loop_depth =
                            (*(*ctx).cfg_blocks.add(best as usize)).loop_depth;
                    }
                    n -= 1;
                    if php_zend_type_core::value_is_zero(n) {
                        break;
                    }
                }
                if php_zend_type_core::value_is_nonzero(best) {
                    ir_worklist_push(worklist, best as ir_ref);
                    continue 'next;
                }
            }

            /* All successors of "b" are placed. Now we can place "b" itself. */
            ir_worklist_pop(worklist);
            count -= 1;
            *new_blocks.add(count as usize) = *bb;
            *xlat.add(b as usize) = count;
            break 'next;
        }
    }
    debug_assert!(php_zend_type_core::value_is_one(count));
    *xlat.add(0) = 0;
    ir_worklist_free(worklist);

    let mut prev: ir_ref = 0;
    let mut b: u32 = 1;
    let mut bb = new_blocks.add(1);
    while b <= (*ctx).cfg_blocks_count {
        (*bb).dom_parent = *xlat.add((*bb).dom_parent as usize); // idom
        (*bb).loop_header = *xlat.add((*bb).loop_header as usize);
        let mut n = (*bb).successors_count as ir_ref;
        if php_zend_type_core::value_is_positive(n) {
            let mut q = (*ctx).cfg_edges.add((*bb).successors as usize);
            while php_zend_type_core::value_is_positive(n) {
                *q = *xlat.add(*q as usize);
                q = q.add(1);
                n -= 1;
            }
        }
        n = (*bb).predecessors_count as ir_ref;
        if php_zend_type_core::value_is_positive(n) {
            let mut q = (*ctx).cfg_edges.add((*bb).predecessors as usize);
            while php_zend_type_core::value_is_positive(n) {
                *q = *xlat.add(*q as usize);
                q = q.add(1);
                n -= 1;
            }
        }
        *_next.offset(prev as isize) = (*bb).start;
        *_prev.offset((*bb).start as isize) = prev;
        prev = (*bb).end;
        b += 1;
        bb = bb.add(1);
    }
    *_next.offset(0) = 0;
    *_next.offset(prev as isize) = 0;

    let mut ref_: ir_ref = 2;
    while ref_ < (*ctx).insns_count {
        *(*ctx).cfg_map.offset(ref_ as isize) =
            *xlat.add(*(*ctx).cfg_map.offset(ref_ as isize) as usize);
        ref_ += 1;
    }
    ir_mem_free(xlat as *mut c_void);

    ir_mem_free((*ctx).cfg_blocks as *mut c_void);
    (*ctx).cfg_blocks = new_blocks;
    }
}

/* Simple Stable Topological Sort */
fn ir_schedule_topsort(
    ctx: *const ir_ctx,
    b: u32,
    bb: *const ir_block,
    _xlat: *mut ir_ref,
    _next: *mut ir_ref,
    _prev: *mut ir_ref,
    ref_: ir_ref,
    end: ir_ref,
    insns_count: *mut ir_ref,
    consts_count: *mut ir_ref,
) {
    unsafe {
    let mut i = ref_;

    if (*bb).successors_count > 1 {
        let j = (*bb).end;
        let end_insn = (*ctx).ir_base.offset(j as isize);

        if (*end_insn).op == IR_IF {
            /* Move condition closer to IF */
            let input = (*end_insn).op2;
            if php_zend_type_core::value_is_positive(input)
                && *(*ctx).cfg_map.offset(input as isize) == b
                && *_xlat.offset(input as isize) == 0
                && *_prev.offset(j as isize) != input
                && (ir_op_flags[(*(*ctx).ir_base.offset(input as isize)).op as usize]
                    & IR_OP_FLAG_CONTROL == 0
                    || (*end_insn).op1 == input)
            {
                if input == i {
                    i = *_next.offset(i as isize);
                }
                /* remove "input" */
                *_prev.offset(*_next.offset(input as isize) as isize) =
                    *_prev.offset(input as isize);
                *_next.offset(*_prev.offset(input as isize) as isize) =
                    *_next.offset(input as isize);
                /* insert before "j" */
                *_prev.offset(input as isize) = *_prev.offset(j as isize);
                *_next.offset(input as isize) = j;
                *_next.offset(*_prev.offset(j as isize) as isize) = input;
                *_prev.offset(j as isize) = input;
            }
        }
    }

    while i != end {
        'restart: loop {
            debug_assert!(*(*ctx).cfg_map.offset(i as isize) == b);
            let insn = (*ctx).ir_base.offset(i as isize);
            let n = (*insn).inputs_count as ir_ref;
            let mut j = n;
            let mut p = (insn as *const ir_ref).add(1);
            while php_zend_type_core::value_is_positive(j) {
                let input = *p;
                if *_xlat.offset(input as isize) == 0 {
                    /* input is not scheduled yet */
                    if php_zend_type_core::value_is_positive(input) {
                        if *(*ctx).cfg_map.offset(input as isize) == b {
                            /* "input" should be before "i" to satisfy dependency */
                            /* remove "input" */
                            *_prev.offset(*_next.offset(input as isize) as isize) =
                                *_prev.offset(input as isize);
                            *_next.offset(*_prev.offset(input as isize) as isize) =
                                *_next.offset(input as isize);
                            /* insert before "i" */
                            *_prev.offset(input as isize) = *_prev.offset(i as isize);
                            *_next.offset(input as isize) = i;
                            *_next.offset(*_prev.offset(i as isize) as isize) = input;
                            *_prev.offset(i as isize) = input;
                            /* restart from "input" */
                            i = input;
                            continue 'restart;
                        }
                    } else if input < IR_TRUE {
                        *consts_count += ir_count_constant(_xlat, input);
                    }
                }
                p = p.add(1);
                j -= 1;
            }

            *_xlat.offset(i as isize) = *insns_count;
            *insns_count += ir_insn_inputs_to_len(n as u32) as ir_ref;
            debug_assert!(*_next.offset(i as isize) != IR_UNUSED);
            i = *_next.offset(i as isize);
            break 'restart;
        }
    }
    }
}

pub fn ir_schedule(ctx: *mut ir_ctx) -> c_int {
    unsafe {
    let mut _next =
        ir_mem_malloc((*ctx).insns_count as usize * ::core::mem::size_of::<ir_ref>())
            as *mut ir_ref;
    let mut _prev =
        ir_mem_malloc((*ctx).insns_count as usize * ::core::mem::size_of::<ir_ref>())
            as *mut ir_ref;
    let mut bad_bb_order = false;

    /* Create a double-linked list of nodes ordered by BB, respecting BB->start and BB->end */
    debug_assert!(*(*ctx).cfg_map.offset(1) == 1);

    /* link BB boundaries */
    *_prev.offset(1) = 0;
    let mut prev_b_end = (*(*ctx).cfg_blocks.add(1)).end;
    *_next.offset(1) = prev_b_end;
    *_prev.offset(prev_b_end as isize) = 1;
    let mut b: u32 = 2;
    let mut bb = (*ctx).cfg_blocks.add(2);
    while b <= (*ctx).cfg_blocks_count {
        let start = (*bb).start;
        let end = (*bb).end;
        *_next.offset(prev_b_end as isize) = start;
        *_prev.offset(start as isize) = prev_b_end;
        *_next.offset(start as isize) = end;
        *_prev.offset(end as isize) = start;
        prev_b_end = end;
        if !ir_is_good_bb_order(ctx, b, bb, start) {
            bad_bb_order = true;
        }
        b += 1;
        bb = bb.add(1);
    }
    *_next.offset(prev_b_end as isize) = 0;

    /* insert intermediate BB nodes */
    let mut use_edges_count = (*(*ctx).use_lists.offset(1)).count;
    let mut i: ir_ref = 2;
    let mut use_list = (*ctx).use_lists.offset(i as isize);
    while i < (*ctx).insns_count {
        b = *(*ctx).cfg_map.offset(i as isize);
        if php_zend_type_core::value_is_nonzero(b) {
            use_edges_count += (*use_list).count;
            bb = (*ctx).cfg_blocks.add(b as usize);
            if i != (*bb).start && i != (*bb).end {
                /* insert before "end" */
                let next = (*bb).end;
                let prev = *_prev.offset(next as isize);
                *_prev.offset(i as isize) = prev;
                *_next.offset(i as isize) = next;
                *_next.offset(prev as isize) = i;
                *_prev.offset(next as isize) = i;
            }
        }
        use_list = use_list.add(1);
        i += 1;
    }

    if bad_bb_order {
        ir_fix_bb_order(ctx, _prev, _next);
    }

    let mut _xlat = ir_mem_calloc(
        ((*ctx).consts_count + (*ctx).insns_count) as usize,
        ::core::mem::size_of::<ir_ref>(),
    ) as *mut ir_ref;
    _xlat = _xlat.offset((*ctx).consts_count as isize);
    *_xlat.offset(IR_TRUE as isize) = IR_TRUE;
    *_xlat.offset(IR_FALSE as isize) = IR_FALSE;
    *_xlat.offset(IR_NULL as isize) = IR_NULL;
    *_xlat.offset(IR_UNUSED as isize) = IR_UNUSED;
    let mut insns_count: ir_ref = 1;
    let mut consts_count: ir_ref = -(IR_TRUE - 1);

    /* Schedule instructions inside each BB (now just topological sort according to dependencies) */
    b = 1;
    bb = (*ctx).cfg_blocks.add(1);
    while b <= (*ctx).cfg_blocks_count {
        debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
        /* Schedule BB start */
        let start = (*bb).start;
        i = start;
        *_xlat.offset(i as isize) = insns_count;
        (*bb).start = insns_count;
        let mut insn = (*ctx).ir_base.offset(i as isize);
        if (*insn).op == IR_BEGIN {
            if php_zend_type_core::value_is_nonzero((*insn).op2) {
                consts_count += ir_count_constant(_xlat, (*insn).op2);
            }
        } else if (*insn).op == IR_CASE_VAL {
            debug_assert!((*insn).op2 < IR_TRUE);
            consts_count += ir_count_constant(_xlat, (*insn).op2);
        } else if (*insn).op == IR_CASE_RANGE {
            debug_assert!((*insn).op2 < IR_TRUE);
            consts_count += ir_count_constant(_xlat, (*insn).op2);
            debug_assert!((*insn).op3 < IR_TRUE);
            consts_count += ir_count_constant(_xlat, (*insn).op3);
        }
        let n = (*insn).inputs_count as ir_ref;
        insns_count += ir_insn_inputs_to_len(n as u32) as ir_ref;
        i = *_next.offset(i as isize);
        insn = (*ctx).ir_base.offset(i as isize);
        if (*bb).flags & (IR_BB_HAS_PHI | IR_BB_HAS_PI | IR_BB_HAS_PARAM | IR_BB_HAS_VAR)
            != 0
        {
            let mut count: c_int = 0;

            /* Schedule PARAM, VAR, PI */
            while (*insn).op == IR_PARAM || (*insn).op == IR_VAR || (*insn).op == IR_PI {
                *_xlat.offset(i as isize) = insns_count;
                insns_count += 1;
                i = *_next.offset(i as isize);
                insn = (*ctx).ir_base.offset(i as isize);
                count += 1;
            }
            /* Schedule PHIs */
            while (*insn).op == IR_PHI {
                *_xlat.offset(i as isize) = insns_count;
                /* Reuse "n" from MERGE and skip first input */
                insns_count += ir_insn_inputs_to_len((n + 1) as u32) as ir_ref;
                let mut j = n;
                let mut p = (insn as *const ir_ref).add(2);
                while php_zend_type_core::value_is_positive(j) {
                    let input = *p;
                    if input < IR_TRUE {
                        consts_count += ir_count_constant(_xlat, input);
                    }
                    p = p.add(1);
                    j -= 1;
                }
                i = *_next.offset(i as isize);
                insn = (*ctx).ir_base.offset(i as isize);
                count += 1;
            }
            /* Schedule remaining PHIs */
            if count < (*(*ctx).use_lists.offset(start as isize)).count - 1 {
                let use_list = (*ctx).use_lists.offset(start as isize);
                let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
                let mut count = (*use_list).count;
                let mut phis = *_prev.offset(i as isize);

                while php_zend_type_core::value_is_positive(count) {
                    let use_ = *p;
                    let use_insn = (*ctx).ir_base.offset(use_ as isize);
                    if *_xlat.offset(use_ as isize) == 0
                        && *(*ctx).cfg_map.offset(use_ as isize) != 0
                    {
                        if (*use_insn).op == IR_PARAM
                            || (*use_insn).op == IR_VAR
                            || (*use_insn).op == IR_PI
                            || (*use_insn).op == IR_PHI
                        {
                            debug_assert!(
                                *(*ctx).cfg_map.offset(use_ as isize) == b
                            );
                            if *_prev.offset(use_ as isize) != phis {
                                /* remove "use" */
                                *_prev.offset(*_next.offset(use_ as isize) as isize) =
                                    *_prev.offset(use_ as isize);
                                *_next.offset(*_prev.offset(use_ as isize) as isize) =
                                    *_next.offset(use_ as isize);
                                /* insert "use" after "phis" */
                                *_prev.offset(use_ as isize) = phis;
                                *_next.offset(use_ as isize) =
                                    *_next.offset(phis as isize);
                                *_prev.offset(*_next.offset(phis as isize) as isize) =
                                    use_;
                                *_next.offset(phis as isize) = use_;
                            }
                            phis = use_;
                            *_xlat.offset(use_ as isize) = insns_count;
                            if (*use_insn).op == IR_PHI {
                                /* Reuse "n" from MERGE and skip first input */
                                insns_count +=
                                    ir_insn_inputs_to_len((n + 1) as u32) as ir_ref;
                                let mut j = n;
                                let mut q = (use_insn as *const ir_ref).add(2);
                                while php_zend_type_core::value_is_positive(j) {
                                    let input = *q;
                                    if input < IR_TRUE {
                                        consts_count += ir_count_constant(_xlat, input);
                                    }
                                    q = q.add(1);
                                    j -= 1;
                                }
                            } else {
                                insns_count += 1;
                            }
                        }
                    }
                    p = p.add(1);
                    count -= 1;
                }
                i = *_next.offset(phis as isize);
                // insn = &ctx->ir_base[i]; (unused after this in C)
            }
        }

        if i != (*bb).end {
            ir_schedule_topsort(
                ctx,
                b,
                bb,
                _xlat,
                _next,
                _prev,
                i,
                (*bb).end,
                &mut insns_count,
                &mut consts_count,
            );
        }

        /* Schedule BB end */
        i = (*bb).end;
        insn = (*ctx).ir_base.offset(i as isize);
        *_xlat.offset(i as isize) = insns_count;
        (*bb).end = insns_count;
        insns_count += 1;
        if ir_op_flags[(*insn).op as usize] & IR_OP_FLAG_EDGES_MASK == 2 {
            if (*insn).op2 < IR_TRUE {
                consts_count += ir_count_constant(_xlat, (*insn).op2);
            }
        }
        b += 1;
        bb = bb.add(1);
    }

    /* Check if scheduling didn't make any modifications */
    if consts_count == (*ctx).consts_count && insns_count == (*ctx).insns_count {
        let mut changed = false;

        i = 1;
        while php_zend_type_core::value_is_nonzero(i) {
            if *_xlat.offset(i as isize) != i {
                changed = true;
                break;
            }
            i = *_next.offset(i as isize);
        }
        if !changed {
            _xlat = _xlat.offset(-((*ctx).consts_count as isize));
            ir_mem_free(_xlat as *mut c_void);
            ir_mem_free(_next as *mut c_void);

            (*ctx).prev_ref = _prev;
            (*ctx).flags2 |= IR_LINEAR;
            ir_truncate(ctx);

            return 1;
        }
    }

    ir_mem_free(_prev as *mut c_void);

    let map = ir_mem_calloc(
        insns_count as usize,
        ::core::mem::size_of::<u32>(),
    ) as *mut u32;
    _prev = ir_mem_malloc(insns_count as usize * ::core::mem::size_of::<ir_ref>())
        as *mut ir_ref;
    let lists = ir_mem_malloc(
        insns_count as usize * ::core::mem::size_of::<ir_use_list>(),
    ) as *mut ir_use_list;
    let mut edges = ir_mem_malloc(use_edges_count as usize * ::core::mem::size_of::<ir_ref>())
        as *mut ir_ref;
    let use_edges = edges;
    let mut base = ir_mem_malloc(
        (consts_count + insns_count) as usize * ::core::mem::size_of::<ir_insn>(),
    ) as *mut ir_insn;
    base = base.offset(consts_count as isize);

    /* Copy constants */
    if (*ctx).consts_count == consts_count {
        libc::memcpy(
            base.offset(-(consts_count as isize) + 1) as *mut c_void,
            (*ctx).ir_base.offset(-(consts_count as isize) + 1) as *const c_void,
            ::core::mem::size_of::<ir_insn>() * consts_count as usize,
        );
        let mut j = -consts_count + 1;
        while j < IR_TRUE {
            *_xlat.offset(j as isize) = j;
            j += 1;
        }
    } else {
        let mut src = (*ctx).ir_base.offset(-((*ctx).consts_count as isize) + 1);
        let mut dst = base.offset(-(consts_count as isize) + 1);

        i = -(*ctx).consts_count + 1;
        let mut j = -consts_count + 1;
        while i < IR_TRUE {
            if *_xlat.offset(i as isize) != 0 {
                *dst = *src;
                (*dst).op1 = 0; // prev_const
                *_xlat.offset(i as isize) = j;
                dst = dst.add(1);
                j += 1;
            }
            src = src.add(1);
            i += 1;
        }
        debug_assert!(j == IR_TRUE);
        // base[IR_TRUE].optx = IR_OPT(IR_C_BOOL, IR_BOOL); val.u64 = 1
        let t = base.offset(IR_TRUE as isize);
        (*t).op = IR_C_BOOL;
        (*t).type_ = IR_BOOL;
        (*t).inputs_count = 0;
        (*t).op2 = 1;
        (*t).op3 = 0;
        let f = base.offset(IR_FALSE as isize);
        (*f).op = IR_C_BOOL;
        (*f).type_ = IR_BOOL;
        (*f).inputs_count = 0;
        (*f).op2 = 0;
        (*f).op3 = 0;
        let nul = base.offset(IR_NULL as isize);
        (*nul).op = IR_C_ADDR;
        (*nul).type_ = IR_ADDR;
        (*nul).inputs_count = 0;
        (*nul).op2 = 0;
        (*nul).op3 = 0;
        make_nop(&mut *(base.offset(IR_UNUSED as isize)));
    }

    /* Copy instructions, use lists and use edges */
    let mut prev_ref: ir_ref = 0;
    use_edges_count = 0;
    i = 1;
    while php_zend_type_core::value_is_nonzero(i) {
        let new_ref = *_xlat.offset(i as isize);
        *map.offset(new_ref as isize) = *(*ctx).cfg_map.offset(i as isize);
        *_prev.offset(new_ref as isize) = prev_ref;
        prev_ref = new_ref;

        let use_list = (*ctx).use_lists.offset(i as isize);
        let mut n = (*use_list).count;
        let mut k: ir_ref = 0;
        if php_zend_type_core::value_is_one(n) {
            let ref_ = *(*ctx).use_edges.offset((*use_list).refs as isize);
            if *_xlat.offset(ref_ as isize) != 0 {
                *edges = *_xlat.offset(ref_ as isize);
                edges = edges.add(1);
                k = 1;
            }
        } else {
            let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
            while php_zend_type_core::value_is_nonzero(n) {
                n -= 1;
                let ref_ = *p;
                if *_xlat.offset(ref_ as isize) != 0 {
                    *edges = *_xlat.offset(ref_ as isize);
                    edges = edges.add(1);
                    k += 1;
                }
                p = p.add(1);
            }
        }
        let new_list = lists.offset(new_ref as isize);
        (*new_list).refs = use_edges_count;
        use_edges_count += k;
        (*new_list).count = k;

        let insn = (*ctx).ir_base.offset(i as isize);
        let new_insn = base.offset(new_ref as isize);

        // new_insn->optx = insn->optx
        (*new_insn).op = (*insn).op;
        (*new_insn).type_ = (*insn).type_;
        (*new_insn).inputs_count = (*insn).inputs_count;
        let n = (*new_insn).inputs_count as ir_ref;
        match n {
            0 => {
                (*new_insn).op1 = (*insn).op1;
                (*new_insn).op2 = (*insn).op2;
                (*new_insn).op3 = (*insn).op3;
            }
            1 => {
                (*new_insn).op1 = *_xlat.offset((*insn).op1 as isize);
                if (*new_insn).op == IR_BEGIN && php_zend_type_core::value_is_nonzero((*insn).op2) {
                    (*new_insn).op2 = *_xlat.offset((*insn).op2 as isize);
                } else {
                    (*new_insn).op2 = (*insn).op2;
                }
                (*new_insn).op3 = (*insn).op3;
            }
            2 => {
                (*new_insn).op1 = *_xlat.offset((*insn).op1 as isize);
                (*new_insn).op2 = *_xlat.offset((*insn).op2 as isize);
                (*new_insn).op3 = (*insn).op3;
                /* Swap operands according to folding rules */
                if (*new_insn).op1 < (*new_insn).op2 {
                    match (*new_insn).op {
                        IR_EQ | IR_NE | IR_ORDERED | IR_UNORDERED | IR_ADD | IR_MUL
                        | IR_ADD_OV | IR_MUL_OV | IR_OR | IR_AND | IR_XOR | IR_MIN
                        | IR_MAX => {
                            ::core::mem::swap(
                                &mut (*new_insn).op1,
                                &mut (*new_insn).op2,
                            );
                        }
                        IR_LT | IR_GE | IR_LE | IR_GT | IR_ULT | IR_UGE | IR_ULE
                        | IR_UGT => {
                            ::core::mem::swap(
                                &mut (*new_insn).op1,
                                &mut (*new_insn).op2,
                            );
                            (*new_insn).op ^= 3; /* [U]LT <-> [U]GT, [U]LE <-> [U]GE */
                        }
                        _ => {}
                    }
                }
            }
            3 => {
                (*new_insn).op1 = *_xlat.offset((*insn).op1 as isize);
                (*new_insn).op2 = *_xlat.offset((*insn).op2 as isize);
                (*new_insn).op3 = *_xlat.offset((*insn).op3 as isize);
            }
            _ => {
                let mut j = n;
                let mut p = (insn as *const ir_ref).add(1);
                let mut q = (new_insn as *mut ir_ref).add(1);
                while php_zend_type_core::value_is_positive(j) {
                    *q = *_xlat.offset(*p as isize);
                    p = p.add(1);
                    q = q.add(1);
                    j -= 1;
                }
            }
        }
        i = *_next.offset(i as isize);
    }

    /* Update list of terminators (IR_OPND_CONTROL_REF) */
    let mut insn = base.offset(1);
    let mut ref_ = (*insn).op1;
    if php_zend_type_core::value_is_nonzero(ref_) {
        ref_ = *_xlat.offset(ref_ as isize);
        (*insn).op1 = ref_;
        loop {
            insn = base.offset(ref_ as isize);
            ref_ = (*insn).op3;
            if php_zend_type_core::value_is_zero(ref_) {
                break;
            }
            ref_ = *_xlat.offset(ref_ as isize);
            (*insn).op3 = ref_;
        }
    }

    if php_zend_type_core::ptr_is_present((*ctx).binding.is_null()) {
        ir_xlat_binding(ctx, _xlat);
    }

    _xlat = _xlat.offset(-((*ctx).consts_count as isize));
    ir_mem_free(_xlat as *mut c_void);
    ir_mem_free(_next as *mut c_void);

    /* Switch to new IR buffer */
    ir_mem_free(
        (*ctx).ir_base.offset(-((*ctx).consts_limit as isize)) as *mut c_void,
    );
    (*ctx).ir_base = base;
    (*ctx).insns_count = insns_count;
    (*ctx).insns_limit = insns_count;
    (*ctx).consts_count = consts_count;
    (*ctx).consts_limit = consts_count;

    ir_mem_free((*ctx).use_lists as *mut c_void);
    ir_mem_free((*ctx).use_edges as *mut c_void);
    (*ctx).use_lists = lists;
    (*ctx).use_edges = use_edges;
    (*ctx).use_edges_count = use_edges_count;

    ir_mem_free((*ctx).cfg_map as *mut c_void);
    (*ctx).cfg_map = map;

    (*ctx).prev_ref = _prev;

    (*ctx).flags2 |= IR_LINEAR;

    1
    }
}

pub fn ir_build_prev_refs(ctx: *mut ir_ctx) {
    unsafe {
    (*ctx).prev_ref =
        ir_mem_malloc((*ctx).insns_count as usize * ::core::mem::size_of::<ir_ref>())
            as *mut ir_ref;
    let mut prev: ir_ref = 0;
    let mut b: u32 = 1;
    let mut bb = (*ctx).cfg_blocks.add(b as usize);
    while b <= (*ctx).cfg_blocks_count {
        debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
        let mut i = (*bb).start;
        let mut insn = (*ctx).ir_base.offset(i as isize);
        while i < (*bb).end {
            *(*ctx).prev_ref.offset(i as isize) = prev;
            let n = ir_insn_len(insn) as ir_ref;
            prev = i;
            i += n;
            insn = insn.offset(n as isize);
        }
        *(*ctx).prev_ref.offset(i as isize) = prev;
        b += 1;
        bb = bb.add(1);
    }
    }
}
