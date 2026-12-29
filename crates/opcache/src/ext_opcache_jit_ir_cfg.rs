//! Round 562 (JIT stage 4): faithful hand translation of
//! `ext/opcache/jit/ir/ir_cfg.c` (2,219 lines): CFG
//! construction (ir_build_cfg / ir_reset_cfg), unreachable
//! block removal, dominator tree (fast single-pass, iterative
//! and slow Cooper-Harvey-Kennedy variants), loop finding
//! (ir_find_loops with irreducible-loop collection), basic
//! block scheduling (bottom-up Pettis-Hansen chains and
//! top-down trace positioning), and the empty-block /
//! next-block / true-false-block queries. IR_DEBUG and
//! IR_DEBUG_BB_SCHEDULE_GRAPH are not defined in this build,
//! so the debug-only dump helpers (ir_dump_cfg_freq_graph /
//! ir_dump_edges / ir_dump_chains / ir_is_merged_loop_back_edge
//! call sites) map to nothing exactly as the C preprocessor
//! leaves them; IR_ASSERT maps to debug_assert!, matching
//! the non-debug C build. The ir_block union aliases
//! (idom/dom_parent, postnum/dom_depth, next_succ/loop_depth)
//! use the canonical field of each shared slot.
//! Compile-wired behind the existing JIT degrade; not yet
//! called by the JIT itself.

#![allow(non_camel_case_types, dead_code)]

use ::core::ffi::{c_int, c_void};

use crate::ext_opcache_jit_ir::*;

unsafe fn _ir_add_successors(ctx: *const ir_ctx, ref_: ir_ref, worklist: *mut ir_worklist) {
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    if n < 2 {
        if php_zend_type_core::value_is_one(n) {
            let use_ = *(*ctx).use_edges.offset((*use_list).refs as isize);
            debug_assert!(
                ir_op_flags[(*(*ctx).ir_base.offset(use_ as isize)).op as usize]
                    & IR_OP_FLAG_CONTROL != 0
            );
            ir_worklist_push(worklist, use_);
        }
    } else {
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
        if n == 2 {
            let mut use_ = *p;
            debug_assert!(
                ir_op_flags[(*(*ctx).ir_base.offset(use_ as isize)).op as usize]
                    & IR_OP_FLAG_CONTROL != 0
            );
            ir_worklist_push(worklist, use_);
            use_ = *p.add(1);
            debug_assert!(
                ir_op_flags[(*(*ctx).ir_base.offset(use_ as isize)).op as usize]
                    & IR_OP_FLAG_CONTROL != 0
            );
            ir_worklist_push(worklist, use_);
        } else {
            while php_zend_type_core::value_is_positive(n) {
                let use_ = *p;
                debug_assert!(
                    ir_op_flags[(*(*ctx).ir_base.offset(use_ as isize)).op as usize]
                        & IR_OP_FLAG_CONTROL != 0
                );
                ir_worklist_push(worklist, use_);
                p = p.add(1);
                n -= 1;
            }
        }
    }
}

unsafe fn _ir_add_predecessors(insn: *const ir_insn, worklist: *mut ir_worklist) {
    if (*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN {
        let mut n = (*insn).inputs_count as ir_ref;
        let mut p = (insn as *const ir_ref).add(1);
        while php_zend_type_core::value_is_positive(n) {
            let ref_ = *p;
            debug_assert!(php_zend_type_core::value_is_nonzero(ref_));
            ir_worklist_push(worklist, ref_);
            p = p.add(1);
            n -= 1;
        }
    } else if (*insn).op != IR_START && php_zend_type_core::value_is_nonzero((*insn).op1) {
        ir_worklist_push(worklist, (*insn).op1);
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_reset_cfg(ctx: *mut ir_ctx) {
    (*ctx).cfg_blocks_count = 0;
    (*ctx).cfg_edges_count = 0;
    if php_zend_type_core::ptr_is_present((*ctx).cfg_blocks.is_null()) {
        ir_mem_free((*ctx).cfg_blocks as *mut c_void);
        (*ctx).cfg_blocks = ::core::ptr::null_mut();
        if php_zend_type_core::ptr_is_present((*ctx).cfg_edges.is_null()) {
            ir_mem_free((*ctx).cfg_edges as *mut c_void);
            (*ctx).cfg_edges = ::core::ptr::null_mut();
        }
        if php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null()) {
            ir_mem_free((*ctx).cfg_map as *mut c_void);
            (*ctx).cfg_map = ::core::ptr::null_mut();
        }
    }
}

unsafe fn ir_remove_phis_inputs(
    ctx: *mut ir_ctx,
    use_list: *mut ir_use_list,
    new_inputs_count: c_int,
    life_inputs: ir_bitset,
) {
    if php_zend_type_core::value_is_one(new_inputs_count) {
        let mut k = (*use_list).count;
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
        let mut q = p;
        while php_zend_type_core::value_is_positive(k) {
            let use_ = *p;
            let use_insn = (*ctx).ir_base.offset(use_ as isize);
            if (*use_insn).op == IR_PHI {
                /* Convert PHI to COPY */
                let n = (*use_insn).inputs_count as ir_ref;
                let mut j: ir_ref = 2;
                while j <= n {
                    let input = ir_insn_op(use_insn, j);
                    if ir_bitset_in(life_inputs, (j - 1) as u32) {
                        (*use_insn).op1 = ir_insn_op(use_insn, j);
                    } else if php_zend_type_core::value_is_positive(input) {
                        ir_use_list_remove_one(ctx, input, use_);
                    }
                    j += 1;
                }
                (*use_insn).op = IR_COPY;
                (*use_insn).inputs_count = 1;
                let mut j: ir_ref = 2;
                while j <= n {
                    ir_insn_set_op(use_insn, j, IR_UNUSED);
                    j += 1;
                }
                p = p.add(1);
                k -= 1;
                continue;
            }

            /* compact use list */
            if p != q {
                *q = use_;
            }
            q = q.add(1);
            p = p.add(1);
            k -= 1;
        }

        if p != q {
            (*use_list).count -= (p as isize - q as isize) as ir_ref
                / ::core::mem::size_of::<ir_ref>() as ir_ref;
            loop {
                *q = IR_UNUSED; /* clean-up the removed tail */
                q = q.add(1);
                if p == q {
                    break;
                }
            }
        }
    } else {
        let mut k = (*use_list).count;
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
        while php_zend_type_core::value_is_positive(k) {
            let use_ = *p;
            let use_insn = (*ctx).ir_base.offset(use_ as isize);
            if (*use_insn).op == IR_PHI {
                let n = (*use_insn).inputs_count as ir_ref;
                let mut i: ir_ref = 2;
                let mut j: ir_ref = 2;
                while j <= n {
                    let input = ir_insn_op(use_insn, j);
                    if ir_bitset_in(life_inputs, (j - 1) as u32) {
                        debug_assert!(php_zend_type_core::value_is_nonzero(input));
                        if i != j {
                            ir_insn_set_op(use_insn, i, input);
                        }
                        i += 1;
                    } else if php_zend_type_core::value_is_positive(input) {
                        ir_use_list_remove_one(ctx, input, use_);
                    }
                    j += 1;
                }
                (*use_insn).inputs_count = (i - 1) as u16;
                let mut j = i;
                while j <= n {
                    ir_insn_set_op(use_insn, j, IR_UNUSED);
                    j += 1;
                }
            }
            p = p.add(1);
            k -= 1;
        }
    }
}

unsafe fn ir_cfg_remove_dead_inputs(
    ctx: *mut ir_ctx,
    blocks_map: *mut u32,
    blocks: *mut ir_block,
    bb_count: u32,
) -> u32 {
    let mut count: u32 = 0;
    let mut bb = blocks.add(1);
    let mut life_inputs: ir_bitset = ::core::ptr::null_mut();

    let mut b: u32 = 1;
    while b <= bb_count {
        (*bb).successors = count;
        count += (*(*ctx).use_lists.offset((*bb).end as isize)).count as u32;
        (*bb).successors_count = 0;
        (*bb).predecessors = count;
        let insn = (*ctx).ir_base.offset((*bb).start as isize);
        if (*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN {
            let n = (*insn).inputs_count as ir_ref;
            let ops = insn as *mut ir_ref;
            let mut i: ir_ref = 1;
            let mut j: ir_ref = 1;
            while i <= n {
                let input = *ops.offset(i as isize);
                if *blocks_map.offset(input as isize) != 0 {
                    if php_zend_type_core::ptr_is_present(life_inputs.is_null()) {
                        ir_bitset_incl(life_inputs, i as u32);
                    }
                    if i != j {
                        *ops.offset(j as isize) = *ops.offset(i as isize);
                    }
                    j += 1;
                } else {
                    if (*(*ctx).use_lists.offset((*bb).start as isize)).count > 1 {
                        /* Some inputs of this MERGE are deleted and we have to update the depended PHIs */
                        if php_zend_type_core::ptr_is_absent(life_inputs.is_null()) {
                            life_inputs = ir_bitset_malloc((n + 1) as u32);
                            let mut k: ir_ref = 1;
                            while k < i {
                                ir_bitset_incl(life_inputs, k as u32);
                                k += 1;
                            }
                        }
                    }
                    debug_assert!(php_zend_type_core::value_is_positive(input));
                    debug_assert!(
                        (*(*ctx).use_lists.offset(input as isize)).count == 1
                            && *(*ctx).use_edges.offset(
                                (*(*ctx).use_lists.offset(input as isize)).refs as isize
                            ) == (*bb).start
                    );
                    clear_uses(ctx, input);
                }
                i += 1;
            }
            j -= 1;
            if j != n {
                if php_zend_type_core::value_is_one(j) {
                    (*insn).op = IR_BEGIN;
                }
                (*insn).inputs_count = j as u16;
                (*bb).predecessors_count = j as u32;
                j += 1;
                while j <= n {
                    *ops.offset(j as isize) = IR_UNUSED;
                    j += 1;
                }
                if php_zend_type_core::ptr_is_present(life_inputs.is_null()) {
                    ir_remove_phis_inputs(
                        ctx,
                        (*ctx).use_lists.offset((*bb).start as isize),
                        (*insn).inputs_count as c_int,
                        life_inputs,
                    );
                    ir_mem_free(life_inputs as *mut c_void);
                    life_inputs = ::core::ptr::null_mut();
                }
            }
        }
        count += (*bb).predecessors_count;
        b += 1;
        bb = bb.add(1);
    }
    count
}

#[no_mangle]
pub unsafe extern "C" fn ir_build_cfg(ctx: *mut ir_ctx) -> c_int {
    let mut worklist: ir_worklist = ::core::mem::zeroed();
    let mut bb_count: u32 = 0;
    let mut edges_count: u32 = 0;
    let len = ir_bitset_len((*ctx).insns_count as u32);
    let bb_starts = ir_mem_calloc((len * 2) as usize, (IR_BITSET_BITS / 8) as usize) as ir_bitset;
    let bb_leaks = bb_starts.add(len as usize);
    let blocks_map = ir_mem_calloc(
        (*ctx).insns_limit as usize,
        ::core::mem::size_of::<u32>(),
    ) as *mut u32;
    ir_worklist_init(&mut worklist, (*ctx).insns_count as u32);

    /* First try to perform backward DFS search starting from "stop" nodes */

    /* Add all "stop" nodes */
    let mut ref_ = (*(*ctx).ir_base.offset(1)).op1;
    while php_zend_type_core::value_is_nonzero(ref_) {
        ir_worklist_push(&mut worklist, ref_);
        ref_ = (*(*ctx).ir_base.offset(ref_ as isize)).op3;
    }

    while ir_worklist_len(&worklist) != 0 {
        ref_ = ir_worklist_pop(&mut worklist);
        let mut insn = (*ctx).ir_base.offset(ref_ as isize);

        if (*insn).op == IR_NOP {
            continue;
        }
        debug_assert!(ir_is_bb_end((*insn).op));
        /* Remember BB end */
        let end = ref_;
        /* Some successors of IF and SWITCH nodes may be inaccessible by backward DFS */
        let use_list = (*ctx).use_lists.offset(end as isize);
        let mut n = (*use_list).count;
        if n > 1 || (php_zend_type_core::value_is_one(n) && php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_TERMINATOR)) {
            let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
            while php_zend_type_core::value_is_positive(n) {
                /* Remember possible inaccessible successors */
                ir_bitset_incl(bb_leaks, *p as u32);
                p = p.add(1);
                n -= 1;
            }
        }
        /* Skip control nodes untill BB start */
        ref_ = (*insn).op1;
        loop {
            insn = (*ctx).ir_base.offset(ref_ as isize);
            if ir_is_bb_start((*insn).op) {
                break;
            }
            ref_ = (*insn).op1; // follow connected control blocks untill BB start
        }
        /* Mark BB Start */
        bb_count += 1;
        *blocks_map.offset(ref_ as isize) = end as u32;
        ir_bitset_incl(bb_starts, ref_ as u32);
        /* Add predecessors */
        _ir_add_predecessors(insn, &mut worklist);
    }

    /* Backward DFS way miss some branches ending by infinite loops.  */
    /* Try forward DFS. (in most cases all nodes are already proceed). */

    /* START node may be inaccessible from "stop" nodes */
    ir_bitset_incl(bb_leaks, 1);

    /* Add not processed START and successor of IF and SWITCH */
    // IR_BITSET_FOREACH_DIFFERENCE(bb_leaks, bb_starts, len, start)
    {
        let mut i: u32 = 0;
        while i < len {
            let mut x = *bb_leaks.add(i as usize) & !*bb_starts.add(i as usize);
            while php_zend_type_core::value_is_nonzero(x) {
                let start = (IR_BITSET_BITS * i + ir_ntzl(x)) as ir_ref;
                x &= x - 1;
                ir_worklist_push(&mut worklist, start);
            }
            i += 1;
        }
    }

    if ir_worklist_len(&worklist) != 0 {
        ir_bitset_union(worklist.visited, bb_starts, len);
        loop {
            ref_ = ir_worklist_pop(&mut worklist);
            let mut insn = (*ctx).ir_base.offset(ref_ as isize);

            if (*insn).op == IR_NOP {
                continue;
            }
            debug_assert!(ir_is_bb_start((*insn).op));
            /* Remember BB start */
            let start = ref_;
            /* Skip control nodes untill BB end */
            loop {
                ref_ = ir_next_control(ctx, ref_);
                insn = (*ctx).ir_base.offset(ref_ as isize);
                if ir_is_bb_end((*insn).op) {
                    break;
                }
            }
            /* Mark BB Start */
            bb_count += 1;
            *blocks_map.offset(start as isize) = ref_ as u32;
            ir_bitset_incl(bb_starts, start as u32);
            /* Add successors */
            _ir_add_successors(ctx, ref_, &mut worklist);
            if ir_worklist_len(&worklist) == 0 {
                break;
            }
        }
    }

    debug_assert!(php_zend_type_core::value_is_positive(bb_count));

    /* Create array of basic blocks and count successor/predecessors edges for each BB */
    let blocks = ir_mem_malloc((bb_count as usize + 1) * ::core::mem::size_of::<ir_block>())
        as *mut ir_block;
    let mut b: u32 = 1;
    let mut bb = blocks.add(1);
    let mut count: u32 = 0;
    /* SCCP already removed UNREACHABKE blocks, otherwise all blocks are marked as UNREACHABLE first */
    let bb_init_flags = if php_zend_type_core::flags_any_set((*ctx).flags2, IR_CFG_REACHABLE) {
        0
    } else {
        IR_BB_UNREACHABLE
    };
    // IR_BITSET_FOREACH(bb_starts, len, start)
    {
        let mut set = bb_starts;
        let mut i: u32 = 0;
        while i < len {
            let mut x = *set;
            while php_zend_type_core::value_is_nonzero(x) {
                let start = (IR_BITSET_BITS * i + ir_ntzl(x)) as ir_ref;
                x &= x - 1;
                let insn = (*ctx).ir_base.offset(start as isize);
                if (*insn).op == IR_NOP {
                    *blocks_map.offset(start as isize) = 0;
                    continue;
                }
                let end = *blocks_map.offset(start as isize) as ir_ref;
                *blocks_map.offset(start as isize) = b;
                *blocks_map.offset(end as isize) = b;
                debug_assert!(ir_is_bb_start((*insn).op));
                (*bb).start = start;
                (*bb).end = end;
                (*bb).successors = count;
                count += (*(*ctx).use_lists.offset(end as isize)).count as u32;
                (*bb).successors_count = 0;
                (*bb).predecessors = count;
                (*bb).dom_parent = 0;
                (*bb).dom_depth = 0;
                (*bb).dom_child = 0;
                (*bb).dom_next_child = 0;
                (*bb).loop_header = 0;
                (*bb).loop_depth = 0;
                if (*insn).op == IR_START {
                    (*bb).flags = IR_BB_START;
                    (*bb).predecessors_count = 0;
                } else {
                    (*bb).flags = bb_init_flags;
                    if (*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN {
                        let n = (*insn).inputs_count as u32;
                        (*bb).predecessors_count = n;
                        edges_count += n;
                        count += n;
                    } else if php_zend_type_core::value_is_nonzero((*insn).op1) {
                        if (*insn).op == IR_ENTRY {
                            (*bb).flags |= IR_BB_ENTRY;
                            (*ctx).entries_count += 1;
                        }
                        (*bb).predecessors_count = 1;
                        edges_count += 1;
                        count += 1;
                    } else {
                        debug_assert!((*insn).op == IR_BEGIN); /* start of unreachable block */
                        (*bb).predecessors_count = 0;
                    }
                }
                b += 1;
                bb = bb.add(1);
            }
            set = set.add(1);
            i += 1;
        }
    }
    bb_count = b - 1;
    if count != edges_count * 2 {
        count = ir_cfg_remove_dead_inputs(ctx, blocks_map, blocks, bb_count);
        debug_assert!(count != edges_count * 2);
    }
    ir_mem_free(bb_starts as *mut c_void);

    /* Create an array of successor/predecessors control edges */
    let edges = ir_mem_malloc(edges_count as usize * 2 * ::core::mem::size_of::<u32>())
        as *mut u32;
    bb = blocks.add(1);
    b = 1;
    while b <= bb_count {
        let insn = (*ctx).ir_base.offset((*bb).start as isize);
        if (*bb).predecessors_count > 1 {
            let mut q = edges.add((*bb).predecessors as usize);
            let mut n = (*insn).inputs_count as ir_ref;
            let mut p = (insn as *mut ir_ref).add(1);
            while php_zend_type_core::value_is_positive(n) {
                ref_ = *p;
                debug_assert!(php_zend_type_core::value_is_nonzero(ref_));
                let pred_b = *blocks_map.offset(ref_ as isize);
                let pred_bb = blocks.add(pred_b as usize);
                debug_assert!(php_zend_type_core::value_is_positive(pred_b));
                *q = pred_b;
                *edges.add(((*pred_bb).successors + (*pred_bb).successors_count) as usize) = b;
                (*pred_bb).successors_count += 1;
                p = p.add(1);
                q = q.add(1);
                n -= 1;
            }
        } else if php_zend_type_core::value_is_one((*bb).predecessors_count) {
            ref_ = (*insn).op1;
            debug_assert!(php_zend_type_core::value_is_nonzero(ref_));
            debug_assert!(
                ir_opnd_kind(ir_op_flags[(*insn).op as usize], 1) == IR_OPND_CONTROL
            );
            let pred_b = *blocks_map.offset(ref_ as isize) as ir_ref;
            let pred_bb = blocks.offset(pred_b as isize);
            *edges.add((*bb).predecessors as usize) = pred_b as u32;
            *edges.add(((*pred_bb).successors + (*pred_bb).successors_count) as usize) = b;
            (*pred_bb).successors_count += 1;
        }
        b += 1;
        bb = bb.add(1);
    }

    (*ctx).cfg_blocks_count = bb_count;
    (*ctx).cfg_edges_count = edges_count * 2;
    (*ctx).cfg_blocks = blocks;
    (*ctx).cfg_edges = edges;
    (*ctx).cfg_map = blocks_map;

    if php_zend_type_core::flags_are_clear((*ctx).flags2, IR_CFG_REACHABLE) {
        let mut reachable_count: u32 = 0;

        /* Mark reachable blocks */
        ir_worklist_clear(&mut worklist);
        ir_worklist_push(&mut worklist, 1);
        while ir_worklist_len(&worklist) != 0 {
            reachable_count += 1;
            b = ir_worklist_pop(&mut worklist) as u32;
            bb = blocks.add(b as usize);
            (*bb).flags &= !IR_BB_UNREACHABLE;
            let mut n = (*bb).successors_count;
            if n > 1 {
                let mut p = edges.add((*bb).successors as usize);
                while php_zend_type_core::value_is_positive(n) {
                    ir_worklist_push(&mut worklist, *p as ir_ref);
                    p = p.add(1);
                    n -= 1;
                }
            } else if php_zend_type_core::value_is_one(n) {
                ir_worklist_push(
                    &mut worklist,
                    *edges.add((*bb).successors as usize) as ir_ref,
                );
            }
        }
        if reachable_count != (*ctx).cfg_blocks_count {
            ir_remove_unreachable_blocks(ctx);
        }
    }

    ir_worklist_free(&mut worklist);

    1
}

unsafe fn ir_remove_predecessor(mut ctx: *mut ir_ctx, mut bb: *mut ir_block, from: u32) {
    let mut n: u32 = 0;
    let mut p = (*ctx).cfg_edges.wrapping_add((*bb).predecessors as usize);
    let mut q = p;
    let mut i: u32 = 0;
    while i < (*bb).predecessors_count {
        if *p != from {
            if p != q {
                *q = *p;
            }
            q = q.wrapping_add(1);
            n += 1;
        }
        i += 1;
        p = p.wrapping_add(1);
    }
    debug_assert!(n != (*bb).predecessors_count);
    (*bb).predecessors_count = n;
}

unsafe fn ir_remove_merge_input(ctx: *mut ir_ctx, merge: ir_ref, from: ir_ref) {
    let insn = (*ctx).ir_base.offset(merge as isize);

    debug_assert!((*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN);
    let n = (*insn).inputs_count as ir_ref;
    let mut i: ir_ref = 1;
    let life_inputs = ir_bitset_malloc((n + 1) as u32);
    let mut j: ir_ref = 1;
    while j <= n {
        let input = ir_insn_op(insn, j);
        if input != from {
            if i != j {
                ir_insn_set_op(insn, i, input);
            }
            ir_bitset_incl(life_inputs, j as u32);
            i += 1;
        }
        j += 1;
    }
    i -= 1;
    let mut j = i + 1;
    while j <= n {
        ir_insn_set_op(insn, j, IR_UNUSED);
        j += 1;
    }
    if php_zend_type_core::value_is_one(i) {
        (*insn).op = IR_BEGIN;
    }
    (*insn).inputs_count = i as u16;

    let use_list = (*ctx).use_lists.offset(merge as isize);
    if (*use_list).count > 1 {
        ir_remove_phis_inputs(ctx, use_list, i, life_inputs);
    }

    ir_mem_free(life_inputs as *mut c_void);
    debug_assert!(
        (*(*ctx).use_lists.offset(from as isize)).count == 1
            && *(*ctx)
                .use_edges
                .offset((*(*ctx).use_lists.offset(from as isize)).refs as isize)
                == merge
    );
    clear_uses(ctx, from);
}

/* CFG constructed after SCCP pass doesn't have unreachable BBs, otherwise they should be removed */
unsafe fn ir_remove_unreachable_blocks(ctx: *mut ir_ctx) -> c_int {
    let mut unreachable_count: u32 = 0;
    let mut bb_count = (*ctx).cfg_blocks_count;
    let mut bb = (*ctx).cfg_blocks.add(1);

    let mut b: u32 = 1;
    while b <= bb_count {
        if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_UNREACHABLE) {
            if php_zend_type_core::value_is_nonzero((*bb).successors_count) {
                let mut p = (*ctx).cfg_edges.add((*bb).successors as usize);
                let mut i: u32 = 0;
                while i < (*bb).successors_count {
                    let succ_bb = (*ctx).cfg_blocks.add(*p as usize);
                    if php_zend_type_core::flags_are_clear((*succ_bb).flags, IR_BB_UNREACHABLE) {
                        ir_remove_predecessor(ctx, succ_bb, b);
                        ir_remove_merge_input(ctx, (*succ_bb).start, (*bb).end);
                    }
                    i += 1;
                    p = p.add(1);
                }
            } else {
                let ref_ = (*bb).end;
                let insn = (*ctx).ir_base.offset(ref_ as isize);
                debug_assert!(php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_TERMINATOR));
                /* remove from terminators list */
                let mut prev = (*(*ctx).ir_base.offset(1)).op1;
                if prev == ref_ {
                    (*(*ctx).ir_base.offset(1)).op1 = (*insn).op3;
                } else {
                    while php_zend_type_core::value_is_nonzero(prev) {
                        if (*(*ctx).ir_base.offset(prev as isize)).op3 == ref_ {
                            (*(*ctx).ir_base.offset(prev as isize)).op3 = (*insn).op3;
                            break;
                        }
                        prev = (*(*ctx).ir_base.offset(prev as isize)).op3;
                    }
                }
            }
            *(*ctx).cfg_map.offset((*bb).start as isize) = 0;
            *(*ctx).cfg_map.offset((*bb).end as isize) = 0;
            unreachable_count += 1;
        }
        b += 1;
        bb = bb.add(1);
    }

    if php_zend_type_core::value_is_nonzero(unreachable_count) {
        let mut n: u32 = 1;
        let mut dst_bb = (*ctx).cfg_blocks.add(1);
        bb = dst_bb;
        b = 1;
        while b <= bb_count {
            if php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE) {
                if dst_bb != bb {
                    ::core::ptr::copy_nonoverlapping(bb, dst_bb, 1);
                    *(*ctx).cfg_map.offset((*dst_bb).start as isize) = n;
                    *(*ctx).cfg_map.offset((*dst_bb).end as isize) = n;
                }
                (*dst_bb).successors_count = 0;
                dst_bb = dst_bb.add(1);
                n += 1;
            }
            b += 1;
            bb = bb.add(1);
        }
        bb_count = n - 1;
        (*ctx).cfg_blocks_count = bb_count;

        /* Rebuild successor/predecessors control edges */
        let edges = (*ctx).cfg_edges;
        bb = (*ctx).cfg_blocks.add(1);
        b = 1;
        while b <= bb_count {
            let insn = (*ctx).ir_base.offset((*bb).start as isize);
            let mut n = (*bb).predecessors_count;
            if n > 1 {
                let mut q = edges.add((*bb).predecessors as usize);
                debug_assert!(n == (*insn).inputs_count as u32);
                let mut p = (insn as *mut ir_ref).add(1);
                while php_zend_type_core::value_is_positive(n) {
                    let ref_ = *p;
                    debug_assert!(php_zend_type_core::value_is_nonzero(ref_));
                    let pred_b = *(*ctx).cfg_map.offset(ref_ as isize);
                    let pred_bb = (*ctx).cfg_blocks.add(pred_b as usize);
                    *q = pred_b;
                    *edges.add(((*pred_bb).successors + (*pred_bb).successors_count) as usize) =
                        b;
                    (*pred_bb).successors_count += 1;
                    p = p.add(1);
                    q = q.add(1);
                    n -= 1;
                }
            } else if php_zend_type_core::value_is_one(n) {
                let ref_ = (*insn).op1;
                debug_assert!(php_zend_type_core::value_is_nonzero(ref_));
                debug_assert!(
                    ir_opnd_kind(ir_op_flags[(*insn).op as usize], 1) == IR_OPND_CONTROL
                );
                let pred_b = *(*ctx).cfg_map.offset(ref_ as isize) as ir_ref;
                let pred_bb = (*ctx).cfg_blocks.offset(pred_b as isize);
                *edges.add((*bb).predecessors as usize) = pred_b as u32;
                *edges.add(((*pred_bb).successors + (*pred_bb).successors_count) as usize) = b;
                (*pred_bb).successors_count += 1;
            }
            b += 1;
            bb = bb.add(1);
        }
    }

    1
}

/* Computes dominator tree using algorithm from "A Simple, Fast Dominance Algorithm" by
 * Cooper, Harvey and Kennedy. */
unsafe fn ir_build_dominators_tree_slow(ctx: *mut ir_ctx) -> c_int {
    let rpo = ir_mem_malloc(((*ctx).cfg_blocks_count as usize + 1) * ::core::mem::size_of::<u32>())
        as *mut u32;
    let blocks = (*ctx).cfg_blocks;
    let edges = (*ctx).cfg_edges;
    let blocks_count = (*ctx).cfg_blocks_count;

    (*ctx).flags2 &= !IR_NO_LOOPS;

    let mut postnum: u32 = 1;
    let mut work: ir_worklist = ::core::mem::zeroed();
    ir_worklist_init(&mut work, (*ctx).cfg_blocks_count + 1);
    ir_worklist_push(&mut work, 1);
    debug_assert!((*blocks.add(1)).loop_depth == 0); // next_succ
    'next: while ir_worklist_len(&work) != 0 {
        let b = ir_worklist_peek(&work) as u32;
        let bb = blocks.add(b as usize);
        let mut n = (*bb).successors_count - (*bb).loop_depth;
        if php_zend_type_core::value_is_nonzero(n) {
            let mut p = edges.add(((*bb).successors + (*bb).loop_depth) as usize);
            while php_zend_type_core::value_is_positive(n) {
                let succ = *p;
                if ir_worklist_push(&mut work, succ as ir_ref) {
                    (*bb).loop_depth = (*bb).successors_count - n + 1;
                    debug_assert!((*blocks.add(succ as usize)).loop_depth == 0);
                    continue 'next;
                }
                p = p.add(1);
                n -= 1;
            }
        }

        /* Start from bb->idom calculated by the fast dominators algorithm */
        // bb->idom = 0;
        (*bb).loop_depth = 0;
        *rpo.add(postnum as usize) = b;
        (*bb).dom_depth = postnum; // postnum
        postnum += 1;
        ir_worklist_pop(&mut work);
    }
    ir_worklist_free(&mut work);

    debug_assert!(*rpo.add(blocks_count as usize) == 1);

    /* Find immediate dominators by iterative fixed-point algorithm */
    (*blocks.add(1)).dom_parent = 1; // idom
    loop {
        let mut changed = false;

        /* Iterating in Reverse Post Order */
        let mut i = blocks_count - 1;
        while php_zend_type_core::value_is_positive(i) {
            let b = *rpo.add(i as usize);
            let bb = blocks.add(b as usize);
            debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
            debug_assert!(php_zend_type_core::value_is_positive((*bb).predecessors_count));
            if php_zend_type_core::value_is_one((*bb).predecessors_count) {
                let pred_b = *edges.add((*bb).predecessors as usize);
                if (*blocks.add(pred_b as usize)).dom_parent > 0
                    && (*bb).dom_parent != pred_b
                {
                    (*bb).dom_parent = pred_b;
                    changed = true;
                }
            } else if php_zend_type_core::value_is_nonzero((*bb).predecessors_count) {
                let mut idom: u32 = 0;
                let mut k = (*bb).predecessors_count;
                let mut p = edges.add((*bb).predecessors as usize);
                loop {
                    let mut pred_b = *p;
                    let mut pred_bb = blocks.add(pred_b as usize);
                    if php_zend_type_core::value_is_positive((*pred_bb).dom_parent) {
                        idom = pred_b;
                        let mut idom_bb = blocks.add(idom as usize);
                        k -= 1;
                        while php_zend_type_core::value_is_positive(k) {
                            p = p.add(1);
                            pred_b = *p;
                            pred_bb = blocks.add(pred_b as usize);
                            if php_zend_type_core::value_is_positive((*pred_bb).dom_parent) {
                                while idom != pred_b {
                                    while (*pred_bb).dom_depth < (*idom_bb).dom_depth {
                                        pred_b = (*pred_bb).dom_parent;
                                        pred_bb = blocks.add(pred_b as usize);
                                    }
                                    while (*idom_bb).dom_depth < (*pred_bb).dom_depth {
                                        idom = (*idom_bb).dom_parent;
                                        idom_bb = blocks.add(idom as usize);
                                    }
                                }
                            }
                            k -= 1;
                        }
                        if (*bb).dom_parent != idom {
                            (*bb).dom_parent = idom;
                            changed = true;
                        }
                        break;
                    }
                    p = p.add(1);
                    k -= 1;
                    if php_zend_type_core::value_is_zero(k) {
                        break;
                    }
                }
                let _ = idom;
            }
            i -= 1;
        }
        if !changed {
            break;
        }
    }

    ir_mem_free(rpo as *mut c_void);

    /* Build dominators tree */
    (*blocks.add(1)).dom_parent = 0;
    (*blocks.add(1)).dom_depth = 0;

    /* Construct children lists sorted by block number */
    let mut b = blocks_count;
    let mut bb = blocks.add(b as usize);
    while b >= 2 {
        let idom_bb = blocks.add((*bb).dom_parent as usize);
        (*bb).dom_depth = 0;
        (*bb).dom_next_child = (*idom_bb).dom_child;
        (*idom_bb).dom_child = b;
        b -= 1;
        bb = bb.sub(1);
    }

    /* Recalculate dom_depth for all blocks */
    let mut b: u32 = 2;
    let mut bb = blocks.add(2);
    while b <= blocks_count {
        let mut idom = (*bb).dom_parent;
        let mut dom_depth: u32 = 0;
        while php_zend_type_core::value_is_nonzero(idom) {
            dom_depth += 1;
            if (*blocks.add(idom as usize)).dom_depth > 0 {
                dom_depth += (*blocks.add(idom as usize)).dom_depth;
                break;
            } else {
                idom = (*blocks.add(idom as usize)).dom_parent;
            }
        }
        (*bb).dom_depth = dom_depth;
        b += 1;
        bb = bb.add(1);
    }

    1
}

/* A single pass modification of "A Simple, Fast Dominance Algorithm" by
 * Cooper, Harvey and Kennedy, that relays on IR block ordering.
 * It may fallback to the general slow fixed-point algorithm.  */
#[no_mangle]
pub unsafe extern "C" fn ir_build_dominators_tree(ctx: *mut ir_ctx) -> c_int {
    let mut worklist: ir_list = ::core::mem::zeroed();
    ir_list_init(&mut worklist, (*ctx).cfg_blocks_count / 2);

    (*ctx).flags2 |= IR_NO_LOOPS;

    /* Find immediate dominators */
    let blocks = (*ctx).cfg_blocks;
    let edges = (*ctx).cfg_edges;
    let blocks_count = (*ctx).cfg_blocks_count;
    (*blocks.add(1)).dom_parent = 1; // idom
    (*blocks.add(1)).dom_depth = 0;

    /* Iterating in Reverse Post Order (relay on existing BB order and fall-back to slow algorithm) */
    let mut b: u32 = 2;
    let mut bb = blocks.add(2);
    while b <= blocks_count {
        debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
        debug_assert!(php_zend_type_core::value_is_positive((*bb).predecessors_count));
        let mut k = (*bb).predecessors_count;
        let mut p = edges.add((*bb).predecessors as usize);
        let mut idom = *p;

        if idom >= b {
            /* In rare cases, LOOP_BEGIN.op1 may be a back-edge. Skip back-edges. */
            (*ctx).flags2 &= !IR_NO_LOOPS;
            if k <= 1 {
                ir_list_free(&mut worklist);
                return ir_build_dominators_tree_slow(ctx);
            }
            ir_list_push(&mut worklist, idom as ir_ref);
            loop {
                k -= 1;
                p = p.add(1);
                idom = *p;
                if idom < b {
                    break;
                }
                if php_zend_type_core::value_is_zero(k) {
                    ir_list_free(&mut worklist);
                    return ir_build_dominators_tree_slow(ctx);
                }
                ir_list_push(&mut worklist, idom as ir_ref);
            }
        }
        debug_assert!((*blocks.add(idom as usize)).dom_parent > 0);
        debug_assert!(php_zend_type_core::value_is_nonzero(k));

        k -= 1;
        while php_zend_type_core::value_is_positive(k) {
            p = p.add(1);
            let mut pred_b = *p;
            if pred_b < b {
                debug_assert!((*blocks.add(pred_b as usize)).dom_parent > 0);
                while idom != pred_b {
                    while pred_b > idom {
                        pred_b = (*blocks.add(pred_b as usize)).dom_parent;
                    }
                    while idom > pred_b {
                        idom = (*blocks.add(idom as usize)).dom_parent;
                    }
                }
            } else {
                (*ctx).flags2 &= !IR_NO_LOOPS;
                debug_assert!((*bb).predecessors_count > 1);
                ir_list_push(&mut worklist, pred_b as ir_ref);
            }
            k -= 1;
        }
        (*bb).dom_parent = idom;
        let idom_bb = blocks.add(idom as usize);
        (*bb).dom_depth = (*idom_bb).dom_depth + 1;
        b += 1;
        bb = bb.add(1);
    }

    (*blocks.add(1)).dom_parent = 0;

    if ir_list_len(&*(&worklist)) != 0 {
        let mut complete = true;

        /* Check if all the back-edges lead to the loop headers */
        loop {
            b = ir_list_pop(&mut worklist) as u32;
            bb = blocks.add(b as usize);
            let mut succ_b = *(*ctx).cfg_edges.add((*bb).successors as usize);
            if php_zend_type_core::value_is_not_one((*bb).successors_count) {
                /* LOOP_END/END may be linked with the following ENTRY by a fake edge */
                if (*bb).successors_count != 2 {
                    complete = false;
                    break;
                } else if php_zend_type_core::flags_any_set((*blocks.add(succ_b as usize)).flags, IR_BB_ENTRY) {
                    succ_b = *(*ctx).cfg_edges.add(((*bb).successors + 1) as usize);
                } else if (*blocks.add(*(*ctx).cfg_edges.add(((*bb).successors + 1) as usize) as usize)).flags & IR_BB_ENTRY == 0
                {
                    complete = false;
                    break;
                }
            }
            let dom_depth = (*blocks.add(succ_b as usize)).dom_depth;
            while (*bb).dom_depth > dom_depth {
                b = (*bb).dom_parent;
                bb = blocks.add(b as usize);
            }
            if b != succ_b {
                complete = false;
                break;
            }
            if ir_list_len(&*(&worklist)) == 0 {
                break;
            }
        }

        if !complete {
            ir_list_free(&mut worklist);
            return ir_build_dominators_tree_iterative(ctx);
        }
    }

    /* Construct children lists sorted by block number */
    let mut b = blocks_count;
    let mut bb = blocks.add(b as usize);
    while b >= 2 {
        let idom_bb = blocks.add((*bb).dom_parent as usize);
        (*bb).dom_next_child = (*idom_bb).dom_child;
        (*idom_bb).dom_child = b;
        b -= 1;
        bb = bb.sub(1);
    }

    ir_list_free(&mut worklist);

    1
}

unsafe fn ir_build_dominators_tree_iterative(mut ctx: *mut ir_ctx) -> c_int {
    /* Find immediate dominators */
    let blocks = (*ctx).cfg_blocks;
    let edges = (*ctx).cfg_edges;
    let blocks_count = (*ctx).cfg_blocks_count;

    /* Clear the dominators tree, but keep already found dominators */
    let mut b: u32 = 0;
    let mut bb = blocks;
    while b <= blocks_count {
        (*bb).dom_depth = 0;
        b += 1;
        bb = bb.wrapping_add(1);
    }

    /* Find immediate dominators by iterative fixed-point algorithm */
    (*blocks.wrapping_add(1)).dom_parent = 1;
    loop {
        let mut changed = false;

        let mut b: u32 = 2;
        let mut bb = blocks.wrapping_add(2);
        while b <= blocks_count {
            debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
            debug_assert!(php_zend_type_core::value_is_positive((*bb).predecessors_count));
            let mut k = (*bb).predecessors_count;
            let mut p = edges.wrapping_add((*bb).predecessors as usize);
            let mut idom = *p;

            if (*blocks.wrapping_add(idom as usize)).dom_parent == 0 {
                let mut skip = false;
                loop {
                    k -= 1;
                    if php_zend_type_core::value_is_zero(k) {
                        skip = true;
                        break;
                    }
                    p = p.wrapping_add(1);
                    idom = *p;
                    if (*blocks.wrapping_add(idom as usize)).dom_parent > 0 {
                        break;
                    }
                }
                if skip {
                    b += 1;
                    bb = bb.wrapping_add(1);
                    continue;
                }
            }
            debug_assert!(php_zend_type_core::value_is_nonzero(k));
            k -= 1;
            while php_zend_type_core::value_is_positive(k) {
                p = p.wrapping_add(1);
                let mut pred_b = *p;
                if (*blocks.wrapping_add(pred_b as usize)).dom_parent > 0 {
                    while idom != pred_b {
                        while pred_b > idom {
                            pred_b = (*blocks.wrapping_add(pred_b as usize)).dom_parent;
                        }
                        while idom > pred_b {
                            idom = (*blocks.wrapping_add(idom as usize)).dom_parent;
                        }
                    }
                }
                k -= 1;
            }
            if (*bb).dom_parent != idom {
                (*bb).dom_parent = idom;
                changed = true;
            }
            b += 1;
            bb = bb.wrapping_add(1);
        }
        if !changed {
            break;
        }
    }

    /* Build dominators tree */
    (*blocks.wrapping_add(1)).dom_parent = 0;
    (*blocks.wrapping_add(1)).dom_depth = 0;
    let mut b: u32 = 2;
    let mut bb = blocks.wrapping_add(2);
    while b <= blocks_count {
        let idom = (*bb).dom_parent;
        let idom_bb = blocks.wrapping_add(idom as usize);
        (*bb).dom_depth = (*idom_bb).dom_depth + 1;
        b += 1;
        bb = bb.wrapping_add(1);
    }

    /* Construct children lists sorted by block number */
    let mut b = blocks_count;
    let mut bb = blocks.wrapping_add(b as usize);
    while b >= 2 {
        let idom_bb = blocks.wrapping_add((*bb).dom_parent as usize);
        (*bb).dom_next_child = (*idom_bb).dom_child;
        (*idom_bb).dom_child = b;
        b -= 1;
        bb = bb.wrapping_sub(1);
    }

    1
}

unsafe fn ir_dominates(mut blocks: *const ir_block, b1: u32, mut b2: u32) -> bool {
    let b1_depth = (*blocks.wrapping_add(b1 as usize)).dom_depth;
    let mut bb2 = blocks.wrapping_add(b2 as usize);
    while (*bb2).dom_depth > b1_depth {
        b2 = (*bb2).dom_parent;
        bb2 = blocks.wrapping_add(b2 as usize);
    }
    b1 == b2
}

/* Identify loops. See Sreedhar et al, "Identifying Loops Using DJ Graphs" and
 * G. Ramalingam "Identifying Loops In Almost Linear Time". */

// ENTRY_TIME(b) = times[b * 2], EXIT_TIME(b) = times[b * 2 + 1]
unsafe fn entry_time(times: *mut u32, b: u32) -> u32 {
    *times.add((b * 2) as usize)
}
unsafe fn exit_time(times: *mut u32, b: u32) -> u32 {
    *times.add((b * 2 + 1) as usize)
}

unsafe fn ir_collect_irreducible_loops(
    ctx: *mut ir_ctx,
    times: *mut u32,
    work: *mut ir_worklist,
    list: *mut ir_list,
) {
    let blocks = (*ctx).cfg_blocks;
    let edges = (*ctx).cfg_edges;

    debug_assert!(ir_list_len(&*(list)) != 0);
    if ir_list_len(&*(list)) > 1 {
        /* Sort list to process irreducible loops in DFS order (insertion sort) */
        let a = (*list).a.refs;
        let n = ir_list_len(&*(list));
        let mut i: u32 = 1;
        while i < n {
            let mut j = i;
            while php_zend_type_core::value_is_positive(j)
                && entry_time(times, *a.add((j - 1) as usize) as u32)
                    > entry_time(times, *a.add(j as usize) as u32)
            {
                let tmp = *a.add(j as usize);
                *a.add(j as usize) = *a.add((j - 1) as usize);
                *a.add((j - 1) as usize) = tmp;
                j -= 1;
            }
            i += 1;
        }
    }
    while ir_list_len(&*(list)) != 0 {
        let hdr = ir_list_pop(list) as u32;
        let mut bb = blocks.add(hdr as usize);

        debug_assert!(php_zend_type_core::flags_any_set((*bb).flags, IR_BB_IRREDUCIBLE_LOOP));
        debug_assert!(php_zend_type_core::value_is_zero((*bb).loop_depth));
        if php_zend_type_core::value_is_zero((*bb).loop_depth) {
            /* process irreducible loop */

            (*bb).flags |= IR_BB_LOOP_HEADER;
            (*bb).loop_depth = 1;
            if (*(*ctx).ir_base.offset((*bb).start as isize)).op == IR_MERGE {
                (*(*ctx).ir_base.offset((*bb).start as isize)).op = IR_LOOP_BEGIN;
            }

            /* find the closing edge(s) of the irreucible loop */
            debug_assert!((*bb).predecessors_count > 1);
            debug_assert!(ir_worklist_len(work) == 0);
            ir_bitset_clear(
                (*work).visited,
                ir_bitset_len(ir_worklist_capasity(&*(work))),
            );
            ir_bitset_incl((*work).visited, hdr);

            let mut p = edges.add((*bb).predecessors as usize);
            let mut n = (*bb).predecessors_count;
            loop {
                let pred = *p;
                if entry_time(times, pred) > entry_time(times, hdr)
                    && exit_time(times, pred) < exit_time(times, hdr)
                {
                    ir_worklist_push(work, pred as ir_ref);
                }
                p = p.add(1);
                n -= 1;
                if php_zend_type_core::value_is_zero(n) {
                    break;
                }
            }

            /* collect members of the irreducible loop */
            while ir_worklist_len(work) != 0 {
                let b = ir_worklist_pop(work) as u32;
                bb = blocks.add(b as usize);
                if php_zend_type_core::value_is_zero((*bb).loop_header) {
                    (*bb).loop_header = hdr;
                }

                let mut p = edges.add((*bb).predecessors as usize);
                let mut n = (*bb).predecessors_count;
                while php_zend_type_core::value_is_positive(n) {
                    let mut pred = *p;
                    if !ir_bitset_in((*work).visited, pred) {
                        if (*blocks.add(pred as usize)).loop_header != 0 {
                            if (*blocks.add(pred as usize)).loop_header == b {
                                p = p.add(1);
                                n -= 1;
                                continue;
                            }
                            loop {
                                pred = (*blocks.add(pred as usize)).loop_header;
                                if (*blocks.add(pred as usize)).loop_header == 0 {
                                    break;
                                }
                            }
                        }
                        if entry_time(times, pred) > entry_time(times, hdr)
                            && exit_time(times, pred) < exit_time(times, hdr)
                        {
                            /* "pred" is a descendant of "hdr" */
                            ir_worklist_push(work, pred as ir_ref);
                        } else if (*bb).predecessors_count > 1 {
                            /* another entry to the irreducible loop */
                            (*bb).flags |= IR_BB_IRREDUCIBLE_LOOP;
                            if (*(*ctx).ir_base.offset((*bb).start as isize)).op == IR_MERGE {
                                (*(*ctx).ir_base.offset((*bb).start as isize)).op =
                                    IR_LOOP_BEGIN;
                            }
                        }
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }
        }
    }
}

unsafe fn ir_check_loop_entry_in_preds(ctx: *mut ir_ctx, hdr: u32, work: *mut ir_worklist) {
    let blocks = (*ctx).cfg_blocks;
    let edges = (*ctx).cfg_edges;

    ir_worklist_clear(work);
    ir_bitset_incl((*work).visited, (*blocks.add(hdr as usize)).dom_parent);
    ir_worklist_push(work, hdr as ir_ref);
    while ir_worklist_len(work) != 0 {
        let bb = blocks.add(ir_worklist_pop(work) as usize);
        if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_ENTRY) {
            (*blocks.add(hdr as usize)).flags |= IR_BB_LOOP_WITH_ENTRY_IN_PREDS;
            break;
        }

        let mut p = edges.add((*bb).predecessors as usize);
        let mut count = (*bb).predecessors_count;
        while php_zend_type_core::value_is_positive(count) {
            if !ir_dominates(blocks, hdr, *p) {
                ir_worklist_push(work, *p as ir_ref);
            }
            p = p.add(1);
            count -= 1;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_find_loops(ctx: *mut ir_ctx) -> c_int {
    let blocks = (*ctx).cfg_blocks;
    let edges = (*ctx).cfg_edges;
    let mut work: ir_worklist = ::core::mem::zeroed();

    if php_zend_type_core::flags_any_set((*ctx).flags2, IR_NO_LOOPS) {
        return 1;
    }

    /* Compute entry/exit times for the CFG DFS spanning tree to perform ancestor and back-edge queries. */
    ir_worklist_init(&mut work, (*ctx).cfg_blocks_count + 1);
    let times = ir_mem_malloc(
        ((*ctx).cfg_blocks_count as usize + 1) * 3 * ::core::mem::size_of::<u32>(),
    ) as *mut u32;
    let sorted_blocks = times.add(((*ctx).cfg_blocks_count as usize + 1) * 2);
    let mut time: u32 = 1;

    let visited = ir_bitset_malloc((*ctx).cfg_blocks_count + 1);
    ir_worklist_push(&mut work, 1);
    'next: while ir_worklist_len(&work) != 0 {
        let b = ir_worklist_peek(&work) as u32;
        let bb = blocks.add(b as usize);

        if !ir_bitset_in(visited, b) {
            ir_bitset_incl(visited, b);
            *times.add((b * 2) as usize) = time;
            time += 1;
        }

        let mut n = (*bb).successors_count - (*bb).loop_depth; // next_succ
        if php_zend_type_core::value_is_nonzero(n) {
            let mut p = edges.add(((*bb).successors + (*bb).loop_depth) as usize);
            while php_zend_type_core::value_is_positive(n) {
                let succ = *p;
                if ir_worklist_push(&mut work, succ as ir_ref) {
                    (*bb).loop_depth = (*bb).successors_count - n + 1;
                    debug_assert!((*blocks.add(succ as usize)).loop_depth == 0);
                    continue 'next;
                }
                p = p.add(1);
                n -= 1;
            }
        }

        (*bb).loop_depth = 0;
        *times.add((b * 2 + 1) as usize) = time;
        time += 1;
        ir_worklist_pop(&mut work);
    }
    ir_mem_free(visited as *mut c_void);

    /* Sort blocks by level, which is the opposite order in which we want to process them */
    /* (Breadth First Search using "sorted_blocks" as a queue) */
    *sorted_blocks.add(1) = 1;
    let mut j: u32 = 1;
    let mut n: u32 = 2;
    while j != n {
        let mut i = j;
        j = n;
        while i < j {
            let mut child = (*blocks.add(*sorted_blocks.add(i as usize) as usize)).dom_child
                as c_int;
            while php_zend_type_core::value_is_positive(child) {
                *sorted_blocks.add(n as usize) = child as u32;
                n += 1;
                child = (*blocks.add(child as usize)).dom_next_child as c_int;
            }
            i += 1;
        }
    }
    debug_assert!(n == (*ctx).cfg_blocks_count + 1);

    let mut irreducible_depth: u32 = 0;
    let mut irreducible_list: ir_list = ::core::mem::zeroed();

    while n > 1 {
        n -= 1;
        let mut b = *sorted_blocks.add(n as usize);
        let bb = blocks.add(b as usize);

        if (*bb).dom_depth < irreducible_depth {
            ir_collect_irreducible_loops(ctx, times, &mut work, &mut irreducible_list);
            irreducible_depth = 0;
        }

        if (*bb).predecessors_count > 1 {
            let mut irreducible = false;
            let b_entry_time = entry_time(times, b);
            let b_exit_time = exit_time(times, b);
            let mut p = edges.add((*bb).predecessors as usize);

            let mut j = (*bb).predecessors_count;
            while php_zend_type_core::value_is_positive(j) {
                let pred = *p;
                /* Check back-edges */
                if entry_time(times, pred) >= b_entry_time
                    && exit_time(times, pred) <= b_exit_time
                {
                    if ir_dominates(blocks, b, pred) {
                        /* In a loop back-edge (back-join edge), the successor dominates
                           the predecessor.  */
                        if ir_worklist_len(&work) == 0 {
                            ir_bitset_clear(
                                work.visited,
                                ir_bitset_len(ir_worklist_capasity(&*(&work))),
                            );
                        }
                        ir_worklist_push(&mut work, pred as ir_ref);
                    } else {
                        /* Otherwise it's a back-edge of irreducible loop. */
                        irreducible = true;
                        break;
                    }
                }
                p = p.add(1);
                j -= 1;
            }

            if irreducible {
                (*bb).flags |= IR_BB_IRREDUCIBLE_LOOP;
                (*ctx).flags2 |= IR_CFG_HAS_LOOPS | IR_IRREDUCIBLE_CFG;
                /* Delay processing of all irreducible loops
                   after all reducible loops with the same dominator tree depth
                 */
                irreducible_depth = (*bb).dom_depth;
                if ir_list_capasity(&*(&irreducible_list)) == 0 {
                    ir_list_init(&mut irreducible_list, 16);
                }
                ir_list_push(&mut irreducible_list, b as ir_ref);
                ir_list_clear(&mut *(&mut work.l));
            } else if ir_worklist_len(&work) != 0 {
                /* collect members of the reducible loop */
                let hdr = b;

                (*bb).flags |= IR_BB_LOOP_HEADER;
                (*ctx).flags2 |= IR_CFG_HAS_LOOPS;
                (*bb).loop_depth = 1;
                if (*(*ctx).ir_base.offset((*bb).start as isize)).op == IR_MERGE {
                    (*(*ctx).ir_base.offset((*bb).start as isize)).op = IR_LOOP_BEGIN;
                }
                ir_bitset_incl(work.visited, hdr);
                while ir_worklist_len(&work) != 0 {
                    b = ir_worklist_pop(&mut work) as u32;
                    if b != hdr {
                        let bb = blocks.add(b as usize);

                        if php_zend_type_core::value_is_zero((*bb).loop_header) {
                            (*bb).loop_header = hdr;
                        }

                        let mut p = edges.add((*bb).predecessors as usize);
                        let mut n = (*bb).predecessors_count;
                        while php_zend_type_core::value_is_positive(n) {
                            let mut pred = *p;
                            if !ir_bitset_in(work.visited, pred) {
                                if (*blocks.add(pred as usize)).loop_header != 0 {
                                    if (*blocks.add(pred as usize)).loop_header == b {
                                        p = p.add(1);
                                        n -= 1;
                                        continue;
                                    }
                                    loop {
                                        pred = (*blocks.add(pred as usize)).loop_header;
                                        if (*blocks.add(pred as usize)).loop_header == 0 {
                                            break;
                                        }
                                    }
                                    ir_worklist_push(&mut work, pred as ir_ref);
                                } else {
                                    ir_bitset_incl(work.visited, pred);
                                    ir_list_push_unchecked(&mut work.l, pred as ir_ref);
                                }
                            }
                            p = p.add(1);
                            n -= 1;
                        }
                    }
                }
            }
        }
    }

    debug_assert!(php_zend_type_core::value_is_zero(irreducible_depth));
    if ir_list_capasity(&*(&irreducible_list)) != 0 {
        ir_list_free(&mut irreducible_list);
    }

    if php_zend_type_core::flags_any_set((*ctx).flags2, IR_CFG_HAS_LOOPS) {
        let n = (*ctx).cfg_blocks_count + 1;
        let mut j: u32 = 1;
        while j < n {
            let b = *sorted_blocks.add(j as usize);
            let mut bb = blocks.add(b as usize);
            if php_zend_type_core::value_is_positive((*bb).loop_header) {
                let loop_ = blocks.add((*bb).loop_header as usize);
                let mut loop_depth = (*loop_).loop_depth;

                if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER) {
                    loop_depth += 1;
                }
                (*bb).loop_depth = loop_depth;
                if (*bb).flags & (IR_BB_ENTRY | IR_BB_LOOP_WITH_ENTRY) != 0 {
                    (*loop_).flags |= IR_BB_LOOP_WITH_ENTRY;
                    if loop_depth > 1 {
                        /* Set IR_BB_LOOP_WITH_ENTRY flag for all the enclosing loops */
                        bb = blocks.add((*loop_).loop_header as usize);
                        loop {
                            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_WITH_ENTRY) {
                                break;
                            }
                            (*bb).flags |= IR_BB_LOOP_WITH_ENTRY;
                            if php_zend_type_core::value_is_one((*bb).loop_depth) {
                                break;
                            }
                            bb = blocks.add((*loop_).loop_header as usize);
                        }
                    }
                }
            }
            bb = blocks.add(b as usize);
            if php_zend_type_core::value_is_nonzero((*ctx).entries_count)
                && (*bb).flags & (IR_BB_LOOP_HEADER | IR_BB_LOOP_WITH_ENTRY)
                    == IR_BB_LOOP_HEADER
                && ((*bb).predecessors_count > 2
                    || php_zend_type_core::flags_any_set((*bb).flags, IR_BB_IRREDUCIBLE_LOOP))
            {
                ir_check_loop_entry_in_preds(ctx, b, &mut work);
            }
            j += 1;
        }
    }

    ir_mem_free(times as *mut c_void);
    ir_worklist_free(&mut work);

    1
}

unsafe fn _ir_skip_empty_blocks(mut ctx: *const ir_ctx, mut b: u32) -> u32 {
    loop {
        let bb = (*ctx).cfg_blocks.wrapping_add(b as usize);
        if (*bb).flags & (IR_BB_START | IR_BB_ENTRY | IR_BB_EMPTY) == IR_BB_EMPTY {
            debug_assert!(php_zend_type_core::value_is_one((*bb).successors_count));
            b = *(*ctx).cfg_edges.wrapping_add((*bb).successors as usize);
        } else {
            return b;
        }
    }
}

/* A variation of "Bottom-up Positioning" algorithm described by
 * Karl Pettis and Robert C. Hansen "Profile Guided Code Positioning" */
#[repr(C)]
#[derive(Clone, Copy)]
struct ir_edge_info {
    from: u32,
    to: u32,
    freq: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ir_chain {
    head: u32,
    next: u32,
    // union { prev, tail }
    prev: u32,
}

unsafe extern "C" fn ir_edge_info_cmp(b1: *const c_void, b2: *const c_void) -> c_int {
    let e1 = b1 as *const ir_edge_info;
    let e2 = b2 as *const ir_edge_info;

    if (*e1).freq != (*e2).freq {
        return if (*e1).freq < (*e2).freq { 1 } else { -1 };
    }
    /* In case of equal frequencies, try to avoid penalization of one of the "equal" paths by
     * preferring the first RPO successor (in conditional branches) and the last RPO predecessor
     * (in merge points).
     *
     * See "Static Basic Block Reordering Heuristics for Implicit Control Flow in Baseline JITs"
     * Polito Guillermo, Ducasse Stephane, and Tesone Pablo (2021)
     */
    if (*e1).from != (*e2).from {
        (*e2).from as c_int - (*e1).from as c_int
    } else {
        (*e1).to as c_int - (*e2).to as c_int
    }
}

unsafe fn ir_chain_head_path_compress(chains: *mut ir_chain, mut src: u32, mut head: u32) -> u32 {
    debug_assert!(php_zend_type_core::value_is_nonzero(head));
    loop {
        head = (*chains.add(head as usize)).head;
        if (*chains.add(head as usize)).head == head {
            break;
        }
    }
    loop {
        let next = (*chains.add(src as usize)).head;
        (*chains.add(src as usize)).head = head;
        src = next;
        if (*chains.add(src as usize)).head == head {
            break;
        }
    }
    head
}

unsafe fn ir_chain_head(chains: *mut ir_chain, src: u32) -> u32 {
    let head = (*chains.add(src as usize)).head;
    if (*chains.add(head as usize)).head == head {
        head
    } else {
        ir_chain_head_path_compress(chains, src, head)
    }
}

unsafe fn ir_join_chains(chains: *mut ir_chain, src: u32, dst: u32) {
    let dst_tail = (*chains.add(dst as usize)).prev; // tail
    let src_tail = (*chains.add(src as usize)).prev; // tail

    (*chains.add(dst_tail as usize)).next = src;
    (*chains.add(dst as usize)).prev = src_tail;
    (*chains.add(src_tail as usize)).next = dst;
    (*chains.add(src as usize)).prev = dst_tail; // tail
    (*chains.add(dst as usize)).head = src;
}

unsafe fn ir_insert_chain_before(chains: *mut ir_chain, c: u32, before: u32) {
    let this = chains.add(c as usize);
    let next = chains.add(before as usize);

    debug_assert!((*chains.add(c as usize)).head == c);
    if (*chains.add(before as usize)).head != before {
        (*this).head = (*next).head;
    } else {
        (*next).head = c;
    }
    (*this).next = before;
    (*this).prev = (*next).prev;
    (*next).prev = c;
    (*chains.add((*this).prev as usize)).next = c;
}

unsafe fn ir_should_align_loop(
    ctx: *mut ir_ctx,
    chains: *mut ir_chain,
    b: u32,
    bb: *mut ir_block,
) -> bool {
    let mut n = (*bb).predecessors_count;
    let mut p = (*ctx).cfg_edges.add((*bb).predecessors as usize);

    while php_zend_type_core::value_is_positive(n) {
        let pred = *p;
        if (*chains.add(pred as usize)).head != 0 {
            if ir_chain_head(chains, pred) == b {
                return true;
            }
        } else if ir_should_align_loop(ctx, chains, b, (*ctx).cfg_blocks.add(pred as usize)) {
            return true;
        }
        p = p.add(1);
        n -= 1;
    }

    false
}

unsafe fn ir_schedule_blocks_bottom_up(ctx: *mut ir_ctx) -> c_int {
    let max_edges_count = (*ctx).cfg_edges_count / 2;
    let mut edges_count: u32 = 0;

    (*ctx).cfg_schedule = ir_mem_malloc(
        ::core::mem::size_of::<u32>() * ((*ctx).cfg_blocks_count as usize + 2),
    ) as *mut u32;
    let mut schedule_end = (*ctx).cfg_schedule.add((*ctx).cfg_blocks_count as usize);

    /* 1. Create initial chains for each BB */
    let chains = ir_mem_malloc(
        ::core::mem::size_of::<ir_chain>() * ((*ctx).cfg_blocks_count as usize + 1),
    ) as *mut ir_chain;
    (*chains).head = 0;
    (*chains).next = 0;
    (*chains).prev = 0;
    let mut b: u32 = 1;
    while b <= (*ctx).cfg_blocks_count {
        (*chains.add(b as usize)).head = b;
        (*chains.add(b as usize)).next = b;
        (*chains.add(b as usize)).prev = b;
        b += 1;
    }

    /* 2. Collect information about BBs and EDGEs frequencies */
    let edges = ir_mem_malloc(
        ::core::mem::size_of::<ir_edge_info>() * max_edges_count as usize,
    ) as *mut ir_edge_info;
    let bb_freq = ir_mem_calloc(
        (*ctx).cfg_blocks_count as usize + 1,
        ::core::mem::size_of::<f32>(),
    ) as *mut f32;
    *bb_freq.add(1) = 1.0;
    let visited = ir_bitset_malloc((*ctx).cfg_blocks_count + 1);
    let mut worklist: ir_bitqueue = ::core::mem::zeroed();
    ir_bitqueue_init(&mut worklist, (*ctx).cfg_blocks_count + 1);
    ir_bitqueue_add(&mut worklist, 1);
    'outer: loop {
        let mut b = ir_bitqueue_pop(&mut worklist);
        if b == -1 {
            break;
        }
        'restart: loop {
            let bb = (*ctx).cfg_blocks.add(b as usize);
            if php_zend_type_core::value_is_nonzero((*bb).predecessors_count) {
                let mut n = (*bb).predecessors_count;
                let mut p = (*ctx).cfg_edges.add((*bb).predecessors as usize);
                while php_zend_type_core::value_is_positive(n) {
                    let predecessor = *p;
                    /* Basic Blocks are ordered in a way that usual predecessors ids are less than successors.
                     * So we may compare blocks ids (predecessor < b) instead of a more expensive check for back edge
                     */
                    if predecessor < b as u32 {
                        if !ir_bitset_in(visited, predecessor) {
                            b = predecessor as c_int;
                            ir_bitqueue_del(&mut worklist, b as u32);
                            continue 'restart;
                        }
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }

            ir_bitset_incl(visited, b as u32);

            if (*bb).flags & (IR_BB_START | IR_BB_ENTRY | IR_BB_EMPTY) == IR_BB_EMPTY {
                let successor = *(*ctx).cfg_edges.add((*bb).successors as usize);

                /* move empty blocks to the end */
                debug_assert!((*chains.add(b as usize)).head == b as u32);
                (*chains.add(b as usize)).head = 0;
                *schedule_end = b as u32;
                schedule_end = schedule_end.sub(1);

                if successor > b as u32 {
                    *bb_freq.add(successor as usize) += *bb_freq.add(b as usize);
                    b = successor as c_int;
                    ir_bitqueue_del(&mut worklist, b as u32);
                    continue 'restart;
                } else {
                    continue 'outer;
                }
            }

            let loop_depth = (*bb).loop_depth;
            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER) {
                // TODO: Estimate the loop iterations count
                *bb_freq.add(b as usize) *= 10.0;
            }

            if php_zend_type_core::value_is_nonzero((*bb).successors_count) {
                let mut n = (*bb).successors_count;
                let mut p = (*ctx).cfg_edges.add((*bb).successors as usize);

                if php_zend_type_core::value_is_one(n) {
                    let mut successor = *p;
                    debug_assert!(edges_count < max_edges_count);
                    let freq = *bb_freq.add(b as usize);
                    if successor > b as u32 {
                        debug_assert!(!ir_bitset_in(visited, successor));
                        *bb_freq.add(successor as usize) += freq;
                        ir_bitqueue_add(&mut worklist, successor);
                    }
                    successor = _ir_skip_empty_blocks(ctx, successor);
                    (*edges.add(edges_count as usize)).from = b as u32;
                    (*edges.add(edges_count as usize)).to = successor;
                    (*edges.add(edges_count as usize)).freq = freq;
                    edges_count += 1;
                } else if n == 2
                    && (*(*ctx).ir_base.offset((*bb).end as isize)).op == IR_IF
                {
                    let mut successor1 = *p;
                    let successor1_bb = (*ctx).cfg_blocks.add(successor1 as usize);
                    let insn1 = (*ctx).ir_base.offset((*successor1_bb).start as isize);
                    let mut successor2 = *p.add(1);
                    let successor2_bb = (*ctx).cfg_blocks.add(successor2 as usize);
                    let insn2 = (*ctx).ir_base.offset((*successor2_bb).start as isize);
                    let mut prob1: c_int;
                    let mut prob2: c_int;
                    let mut prob_n: c_int = 100;

                    if php_zend_type_core::value_is_nonzero((*insn1).op2) {
                        prob1 = (*insn1).op2;
                        if php_zend_type_core::value_is_nonzero((*insn2).op2) {
                            prob2 = (*insn2).op2;
                            prob_n = prob1 + prob2;
                        } else {
                            if prob1 > 100 {
                                prob1 = 100;
                            }
                            prob2 = 100 - prob1;
                        }
                    } else if php_zend_type_core::value_is_nonzero((*insn2).op2) {
                        prob2 = (*insn2).op2;
                        if prob2 > 100 {
                            prob2 = 100;
                        }
                        prob1 = 100 - prob2;
                    } else if (*successor1_bb).loop_depth >= loop_depth
                        && (*successor2_bb).loop_depth < loop_depth
                    {
                        prob1 = 90;
                        prob2 = 10;
                    } else if (*successor1_bb).loop_depth < loop_depth
                        && (*successor2_bb).loop_depth >= loop_depth
                    {
                        prob1 = 10;
                        prob2 = 90;
                    } else if php_zend_type_core::flags_any_set((*successor2_bb).flags, IR_BB_EMPTY) {
                        prob1 = 51;
                        prob2 = 49;
                    } else if php_zend_type_core::flags_any_set((*successor1_bb).flags, IR_BB_EMPTY) {
                        prob1 = 49;
                        prob2 = 51;
                    } else {
                        prob1 = 50;
                        prob2 = 50;
                    }
                    'do1: {
                        let freq = *bb_freq.add(b as usize) * prob1 as f32 / prob_n as f32;
                        if successor1 > b as u32 {
                            debug_assert!(!ir_bitset_in(visited, successor1));
                            *bb_freq.add(successor1 as usize) += freq;
                            if php_zend_type_core::value_is_zero((*successor1_bb).successors_count) && php_zend_type_core::value_is_one((*insn1).op2) {
                                /* move cold block without successors to the end */
                                debug_assert!(
                                    (*chains.add(successor1 as usize)).head == successor1
                                );
                                (*chains.add(successor1 as usize)).head = 0;
                                *schedule_end = successor1;
                                schedule_end = schedule_end.sub(1);
                                break 'do1;
                            } else {
                                ir_bitqueue_add(&mut worklist, successor1);
                            }
                        }
                        /* try to join edges early to reduce number of edges and the cost of their sorting */
                        if prob1 > prob2
                            && (*successor1_bb).flags
                                & (IR_BB_START | IR_BB_ENTRY | IR_BB_EMPTY)
                                != IR_BB_EMPTY
                        {
                            let src = (*chains.add(b as usize)).next;
                            debug_assert!((*chains.add(src as usize)).head == src);
                            debug_assert!(src == ir_chain_head(chains, b as u32));
                            debug_assert!(
                                (*chains.add(successor1 as usize)).head == successor1
                            );
                            ir_join_chains(chains, src, successor1);
                            break 'do1;
                        }
                        successor1 = _ir_skip_empty_blocks(ctx, successor1);
                        debug_assert!(edges_count < max_edges_count);
                        (*edges.add(edges_count as usize)).from = b as u32;
                        (*edges.add(edges_count as usize)).to = successor1;
                        (*edges.add(edges_count as usize)).freq = freq;
                        edges_count += 1;
                    }
                    'do2: {
                        let freq = *bb_freq.add(b as usize) * prob2 as f32 / prob_n as f32;
                        if successor2 > b as u32 {
                            debug_assert!(!ir_bitset_in(visited, successor2));
                            *bb_freq.add(successor2 as usize) += freq;
                            if php_zend_type_core::value_is_zero((*successor2_bb).successors_count) && php_zend_type_core::value_is_one((*insn2).op2) {
                                /* move cold block without successors to the end */
                                debug_assert!(
                                    (*chains.add(successor2 as usize)).head == successor2
                                );
                                (*chains.add(successor2 as usize)).head = 0;
                                *schedule_end = successor2;
                                schedule_end = schedule_end.sub(1);
                                break 'do2;
                            } else {
                                ir_bitqueue_add(&mut worklist, successor2);
                            }
                        }
                        if prob2 > prob1
                            && (*successor2_bb).flags
                                & (IR_BB_START | IR_BB_ENTRY | IR_BB_EMPTY)
                                != IR_BB_EMPTY
                        {
                            let src = (*chains.add(b as usize)).next;
                            debug_assert!((*chains.add(src as usize)).head == src);
                            debug_assert!(src == ir_chain_head(chains, b as u32));
                            debug_assert!(
                                (*chains.add(successor2 as usize)).head == successor2
                            );
                            ir_join_chains(chains, src, successor2);
                            break 'do2;
                        }
                        successor2 = _ir_skip_empty_blocks(ctx, successor2);
                        debug_assert!(edges_count < max_edges_count);
                        (*edges.add(edges_count as usize)).from = b as u32;
                        (*edges.add(edges_count as usize)).to = successor2;
                        (*edges.add(edges_count as usize)).freq = freq;
                        edges_count += 1;
                    }
                } else {
                    while php_zend_type_core::value_is_positive(n) {
                        let mut successor = *p;
                        let successor_bb = (*ctx).cfg_blocks.add(successor as usize);
                        let insn = (*ctx).ir_base.offset((*successor_bb).start as isize);
                        let prob: c_int;
                        if (*insn).op == IR_CASE_DEFAULT {
                            prob = if php_zend_type_core::value_is_nonzero((*insn).op2) {
                                (*insn).op2
                            } else {
                                100 / (*bb).successors_count as c_int
                            };
                        } else if (*insn).op == IR_CASE_VAL {
                            prob = if php_zend_type_core::value_is_nonzero((*insn).op3) {
                                (*insn).op3
                            } else {
                                100 / (*bb).successors_count as c_int
                            };
                        } else if (*insn).op == IR_ENTRY {
                            if php_zend_type_core::flags_any_set((*ctx).flags, IR_MERGE_EMPTY_ENTRIES)
                                && php_zend_type_core::flags_any_set((*successor_bb).flags, IR_BB_EMPTY)
                            {
                                prob = 99; /* prefer empty ENTRY block to go first */
                            } else {
                                prob = 1;
                            }
                        } else {
                            prob = 100 / (*bb).successors_count as c_int;
                        }
                        let freq = *bb_freq.add(b as usize) * prob as f32 / 100.0;
                        if successor > b as u32 {
                            debug_assert!(!ir_bitset_in(visited, successor));
                            *bb_freq.add(successor as usize) += freq;
                            ir_bitqueue_add(&mut worklist, successor);
                        }
                        successor = _ir_skip_empty_blocks(ctx, successor);
                        debug_assert!(edges_count < max_edges_count);
                        (*edges.add(edges_count as usize)).from = b as u32;
                        (*edges.add(edges_count as usize)).to = successor;
                        (*edges.add(edges_count as usize)).freq = freq;
                        edges_count += 1;
                        p = p.add(1);
                        n -= 1;
                    }
                }
            }
            break 'restart;
        }
    }
    ir_bitqueue_free(&mut worklist);
    ir_mem_free(visited as *mut c_void);

    /* 2. Sort EDGEs according to their frequencies */
    libc::qsort(
        edges as *mut c_void,
        edges_count as usize,
        ::core::mem::size_of::<ir_edge_info>(),
        Some(ir_edge_info_cmp),
    );

    /* 3. Process EDGEs in the decreasing frequency order and join the connected chains */
    let mut e = edges;
    let mut i = edges_count;
    while php_zend_type_core::value_is_positive(i) {
        let dst = (*chains.add((*e).to as usize)).head;
        if dst == (*e).to {
            let src = (*chains.add((*e).from as usize)).next;
            if (*chains.add(src as usize)).head == src {
                debug_assert!(
                    src == ir_chain_head(chains, (*e).from)
                        && (*chains.add(src as usize)).prev == (*e).from
                );
                if src != dst {
                    ir_join_chains(chains, src, dst);
                } else if (*(*ctx).cfg_blocks.add((*e).from as usize)).successors_count < 2 {
                    /* Try to rotate loop chian to finish it with a conditional branch */
                    let tail = (*e).from;
                    let mut prev = src;
                    let mut next = (*chains.add(prev as usize)).next;
                    let mut best: u32 = 0;

                    while prev != tail {
                        if (*(*ctx)
                            .ir_base
                            .offset((*(*ctx).cfg_blocks.add(prev as usize)).end as isize))
                        .op
                            == IR_IF
                        {
                            if (*(*ctx).ir_base.offset(
                                (*(*ctx).cfg_blocks.add(prev as usize)).start as isize,
                            ))
                            .op
                                == IR_LOOP_BEGIN
                                && (*(*ctx).cfg_blocks.add(prev as usize)).loop_depth > 1
                            {
                                best = next;
                                break;
                            } else if php_zend_type_core::value_is_zero(best)
                                || *bb_freq.add(next as usize) < *bb_freq.add(best as usize)
                            {
                                /* Find the successor of IF with the least frequency */
                                best = next;
                            }
                        }
                        prev = next;
                        next = (*chains.add(next as usize)).next;
                    }
                    if php_zend_type_core::value_is_nonzero(best) {
                        /* change the head of the chain */
                        (*chains.add(src as usize)).head = best;
                        (*chains.add(best as usize)).head = best;
                    }
                }
                (*e).from = 0; /* reset "from" to avoid check on step #5 */
            }
        }
        e = e.add(1);
        i -= 1;
    }

    ir_mem_free(bb_freq as *mut c_void);

    /* 4. Merge empty entry blocks */
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_MERGE_EMPTY_ENTRIES) && php_zend_type_core::value_is_nonzero((*ctx).entries_count) {
        let mut i: u32 = 0;
        while i < (*ctx).entries_count {
            let b = *(*ctx).entries.add(i as usize);
            debug_assert!(php_zend_type_core::flags_any_set((*(*ctx).cfg_blocks.add(b as usize)).flags, IR_BB_ENTRY));
            if php_zend_type_core::value_is_nonzero(b)
                && (*chains.add(b as usize)).head == b
                && (*chains.add(b as usize)).prev == b
            {
                let mut bb = (*ctx).cfg_blocks.add(b as usize);
                if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_EMPTY) {
                    let mut successor: u32;
                    loop {
                        debug_assert!(php_zend_type_core::value_is_one((*bb).successors_count));
                        successor = *(*ctx).cfg_edges.add((*bb).successors as usize);
                        bb = (*ctx).cfg_blocks.add(successor as usize);
                        if (*bb).flags & (IR_BB_START | IR_BB_ENTRY | IR_BB_EMPTY)
                            != IR_BB_EMPTY
                        {
                            break;
                        }
                    }
                    debug_assert!((*chains.add(successor as usize)).head != 0);
                    ir_insert_chain_before(chains, b, successor);
                }
            }
            i += 1;
        }
    }

    /* 5. Align loop headers */
    let mut b: u32 = 1;
    while b <= (*ctx).cfg_blocks_count {
        if (*chains.add(b as usize)).head == b {
            let bb = (*ctx).cfg_blocks.add(b as usize);
            if php_zend_type_core::value_is_nonzero((*bb).loop_depth) && ir_should_align_loop(ctx, chains, b, bb) {
                (*bb).flags |= IR_BB_ALIGN_LOOP;
            }
        }
        b += 1;
    }

    /* 6. Group chains according to the most frequent edge between them */
    // TODO: Try to find a better heuristic
    let mut e = edges;
    let mut i = edges_count;
    while php_zend_type_core::value_is_positive(i) {
        if php_zend_type_core::value_is_nonzero((*e).from) {
            let src = ir_chain_head(chains, (*e).from);
            let dst = ir_chain_head(chains, (*e).to);
            if src != dst {
                if php_zend_type_core::value_is_one(dst) {
                    ir_join_chains(chains, dst, src);
                } else {
                    ir_join_chains(chains, src, dst);
                }
            }
        }
        e = e.add(1);
        i -= 1;
    }

    /* 7. Form a final BB order */
    let mut count: u32 = 0;
    let mut b: u32 = 1;
    while b <= (*ctx).cfg_blocks_count {
        if (*chains.add(b as usize)).head == b {
            let tail = (*chains.add(b as usize)).prev; // tail
            let mut i = b;
            loop {
                count += 1;
                *(*ctx).cfg_schedule.add(count as usize) = i;
                if i == tail {
                    break;
                }
                i = (*chains.add(i as usize)).next;
            }
        }
        b += 1;
    }

    debug_assert!((*ctx).cfg_schedule.add(count as usize) == schedule_end);
    *(*ctx)
        .cfg_schedule
        .add(((*ctx).cfg_blocks_count + 1) as usize) = 0;

    ir_mem_free(edges as *mut c_void);
    ir_mem_free(chains as *mut c_void);

    1
}

/* A variation of "Top-down Positioning" algorithm described by
 * Karl Pettis and Robert C. Hansen "Profile Guided Code Positioning" */
unsafe fn ir_schedule_blocks_top_down(ctx: *mut ir_ctx) -> c_int {
    let mut blocks: ir_bitqueue = ::core::mem::zeroed();
    ir_bitqueue_init(&mut blocks, (*ctx).cfg_blocks_count + 1);
    blocks.pos = 0;
    let list = ir_mem_malloc(
        ::core::mem::size_of::<u32>() * ((*ctx).cfg_blocks_count as usize + 2),
    ) as *mut u32;
    *list.add(((*ctx).cfg_blocks_count + 1) as usize) = 0;
    let mut schedule_end = list.add((*ctx).cfg_blocks_count as usize);
    let mut b: u32 = 1;
    while b <= (*ctx).cfg_blocks_count {
        ir_bitset_incl(blocks.set, b);
        b += 1;
    }

    let mut count: u32 = 0;
    'outer: loop {
        let mut b = ir_bitqueue_pop(&mut blocks);
        if b == -1 {
            break;
        }
        /* Start trace */
        let mut last_non_empty: u32 = 0;
        let mut bb = (*ctx).cfg_blocks.add(b as usize);
        'trace: loop {
            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_PREV_EMPTY_ENTRY)
                && ir_bitqueue_in(&blocks, (b - 1) as u32)
            {
                /* Schedule the previous empty ENTRY block before this one */
                let predecessor = (b - 1) as u32;
                ir_bitqueue_del(&mut blocks, predecessor);
                count += 1;
                *list.add(count as usize) = predecessor;
            }
            if (*bb).flags & (IR_BB_START | IR_BB_ENTRY | IR_BB_EMPTY) == IR_BB_EMPTY {
                /* move empty blocks to the end */
                *schedule_end = b as u32;
                schedule_end = schedule_end.sub(1);
            } else {
                count += 1;
                *list.add(count as usize) = b as u32;
                last_non_empty = b as u32;
            }
            let mut best_successor: u32 = 0;
            let mut best_successor_bb: *mut ir_block = ::core::ptr::null_mut();
            if php_zend_type_core::value_is_one((*bb).successors_count) {
                best_successor = *(*ctx).cfg_edges.add((*bb).successors as usize);
                if ir_bitqueue_in(&blocks, best_successor) {
                    best_successor_bb = (*ctx).cfg_blocks.add(best_successor as usize);
                }
            } else if (*bb).successors_count > 1 {
                let mut best_successor_prob: u32 = 0;
                let mut p = (*ctx).cfg_edges.add((*bb).successors as usize);
                let mut idx: u32 = 0;
                while idx < (*bb).successors_count {
                    let successor = *p;
                    if ir_bitqueue_in(&blocks, successor) {
                        let successor_bb = (*ctx).cfg_blocks.add(successor as usize);
                        let insn = (*ctx).ir_base.offset((*successor_bb).start as isize);
                        let mut prob: u32;
                        if (*insn).op == IR_IF_TRUE || (*insn).op == IR_IF_FALSE {
                            prob = (*insn).op2 as u32;
                            if php_zend_type_core::value_is_zero(prob) {
                                prob = 100 / (*bb).successors_count;
                                if php_zend_type_core::flags_are_clear((*successor_bb).flags, IR_BB_EMPTY) {
                                    prob += 1;
                                }
                            }
                        } else if (*insn).op == IR_CASE_DEFAULT {
                            prob = (*insn).op2 as u32;
                            if php_zend_type_core::value_is_zero(prob) {
                                prob = 100 / (*bb).successors_count;
                            }
                        } else if (*insn).op == IR_CASE_VAL {
                            prob = (*insn).op3 as u32;
                            if php_zend_type_core::value_is_zero(prob) {
                                prob = 100 / (*bb).successors_count;
                            }
                        } else if (*insn).op == IR_ENTRY {
                            if php_zend_type_core::flags_any_set((*ctx).flags, IR_MERGE_EMPTY_ENTRIES)
                                && php_zend_type_core::flags_any_set((*successor_bb).flags, IR_BB_EMPTY)
                            {
                                prob = 99; /* prefer empty ENTRY block to go first */
                            } else {
                                prob = 1;
                            }
                        } else {
                            prob = 100 / (*bb).successors_count;
                        }
                        if php_zend_type_core::ptr_is_absent(best_successor_bb.is_null())
                            || (*successor_bb).loop_depth > (*best_successor_bb).loop_depth
                            || prob > best_successor_prob
                        {
                            best_successor = successor;
                            best_successor_bb = successor_bb;
                            best_successor_prob = prob;
                        }
                    }
                    idx += 1;
                    p = p.add(1);
                }
            }
            if php_zend_type_core::ptr_is_absent(best_successor_bb.is_null()) {
                /* Try to continue trace using the other successor of the last IF */
                if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_EMPTY) && php_zend_type_core::value_is_nonzero(last_non_empty) {
                    bb = (*ctx).cfg_blocks.add(last_non_empty as usize);
                    if (*bb).successors_count == 2
                        && (*(*ctx).ir_base.offset((*bb).end as isize)).op == IR_IF
                    {
                        b = *(*ctx).cfg_edges.add((*bb).successors as usize) as c_int;
                        if !ir_bitqueue_in(&blocks, b as u32) {
                            b = *(*ctx).cfg_edges.add(((*bb).successors + 1) as usize)
                                as c_int;
                        }
                        if ir_bitqueue_in(&blocks, b as u32) {
                            bb = (*ctx).cfg_blocks.add(b as usize);
                            ir_bitqueue_del(&mut blocks, b as u32);
                            continue 'trace;
                        }
                    }
                }
                /* End trace */
                break 'trace;
            }
            b = best_successor as c_int;
            bb = best_successor_bb;
            ir_bitqueue_del(&mut blocks, b as u32);
        }
        let _ = &mut b;
        continue 'outer;
    }

    debug_assert!(list.add(count as usize) == schedule_end);
    (*ctx).cfg_schedule = list;
    ir_bitqueue_free(&mut blocks);

    1
}

#[no_mangle]
pub unsafe extern "C" fn ir_schedule_blocks(ctx: *mut ir_ctx) -> c_int {
    if (*ctx).cfg_blocks_count <= 2 {
        return 1;
    }

    /* Mark "stop" blocks termintated with UNREACHABLE as "unexpected" */
    let mut ref_ = (*(*ctx).ir_base.offset(1)).op1;
    while php_zend_type_core::value_is_nonzero(ref_) {
        let insn = (*ctx).ir_base.offset(ref_ as isize);
        if (*insn).op == IR_UNREACHABLE
            && (*(*ctx).ir_base.offset((*insn).op1 as isize)).op != IR_TAILCALL
        {
            let mut bb = (*ctx)
                .cfg_blocks
                .add(*(*ctx).cfg_map.offset(ref_ as isize) as usize);
            let mut n = (*bb).predecessors_count;

            if php_zend_type_core::value_is_one(n) {
                let start_insn = (*ctx).ir_base.offset((*bb).start as isize);
                if (*start_insn).op == IR_IF_TRUE
                    || (*start_insn).op == IR_IF_FALSE
                    || (*start_insn).op == IR_CASE_DEFAULT
                {
                    if php_zend_type_core::value_is_zero((*start_insn).op2) {
                        (*start_insn).op2 = 1;
                    }
                } else if (*start_insn).op == IR_CASE_VAL && php_zend_type_core::value_is_zero((*start_insn).op3) {
                    (*start_insn).op3 = 1;
                }
            } else if n > 1 {
                let mut p = (*ctx).cfg_edges.add((*bb).predecessors as usize);
                while php_zend_type_core::value_is_positive(n) {
                    bb = (*ctx).cfg_blocks.add(*p as usize);
                    if php_zend_type_core::value_is_one((*bb).predecessors_count) {
                        let start_insn = (*ctx).ir_base.offset((*bb).start as isize);
                        if (*start_insn).op == IR_IF_TRUE
                            || (*start_insn).op == IR_IF_FALSE
                            || (*start_insn).op == IR_CASE_DEFAULT
                        {
                            if php_zend_type_core::value_is_zero((*start_insn).op2) {
                                (*start_insn).op2 = 1;
                            }
                        } else if (*start_insn).op == IR_CASE_VAL && php_zend_type_core::value_is_zero((*start_insn).op3) {
                            (*start_insn).op3 = 1;
                        }
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }
        }
        ref_ = (*insn).op3;
    }

    /* The bottom-up Pettis-Hansen algorithm is expensive - O(n^3),
     * use it only for relatively small functions.
     *
     * TODO: make the choice between top-down and bottom-up algorithm configurable
     */
    if (*ctx).flags2 & IR_IRREDUCIBLE_CFG != 0 || (*ctx).cfg_blocks_count > 256 {
        ir_schedule_blocks_top_down(ctx)
    } else {
        ir_schedule_blocks_bottom_up(ctx)
    }
}

/* JMP target optimisation */
#[no_mangle]
pub unsafe extern "C" fn ir_skip_empty_target_blocks(ctx: *const ir_ctx, b: u32) -> u32 {
    _ir_skip_empty_blocks(ctx, b)
}

#[no_mangle]
pub unsafe extern "C" fn ir_next_block(ctx: *const ir_ctx, mut b: u32) -> u32 {
    if php_zend_type_core::ptr_is_present((*ctx).cfg_schedule.is_null()) {
        b += 1;
        let mut ret = *(*ctx).cfg_schedule.add(b as usize);
        /* Check for empty ENTRY block */
        while php_zend_type_core::value_is_nonzero(ret)
            && (*(*ctx).cfg_blocks.add(ret as usize)).flags & (IR_BB_START | IR_BB_EMPTY)
                == IR_BB_EMPTY
        {
            b += 1;
            ret = *(*ctx).cfg_schedule.add(b as usize);
        }
        return ret;
    }

    b += 1;
    loop {
        if b > (*ctx).cfg_blocks_count {
            return 0;
        }
        let bb = (*ctx).cfg_blocks.add(b as usize);
        if (*bb).flags & (IR_BB_START | IR_BB_EMPTY) == IR_BB_EMPTY {
            b += 1;
        } else {
            break;
        }
    }
    b
}

#[no_mangle]
pub unsafe extern "C" fn ir_get_true_false_blocks(
    ctx: *const ir_ctx,
    b: u32,
    true_block: *mut u32,
    false_block: *mut u32,
) {
    *true_block = 0;
    *false_block = 0;
    let bb = (*ctx).cfg_blocks.add(b as usize);
    debug_assert!((*(*ctx).ir_base.offset((*bb).end as isize)).op == IR_IF);
    debug_assert!((*bb).successors_count == 2);
    let p = (*ctx).cfg_edges.add((*bb).successors as usize);
    let mut use_block = *p;
    if (*(*ctx)
        .ir_base
        .offset((*(*ctx).cfg_blocks.add(use_block as usize)).start as isize))
    .op
        == IR_IF_TRUE
    {
        *true_block = ir_skip_empty_target_blocks(ctx, use_block);
        use_block = *p.add(1);
        debug_assert!(
            (*(*ctx)
                .ir_base
                .offset((*(*ctx).cfg_blocks.add(use_block as usize)).start as isize))
            .op
                == IR_IF_FALSE
        );
        *false_block = ir_skip_empty_target_blocks(ctx, use_block);
    } else {
        debug_assert!(
            (*(*ctx)
                .ir_base
                .offset((*(*ctx).cfg_blocks.add(use_block as usize)).start as isize))
            .op
                == IR_IF_FALSE
        );
        *false_block = ir_skip_empty_target_blocks(ctx, use_block);
        use_block = *p.add(1);
        debug_assert!(
            (*(*ctx)
                .ir_base
                .offset((*(*ctx).cfg_blocks.add(use_block as usize)).start as isize))
            .op
                == IR_IF_TRUE
        );
        *true_block = ir_skip_empty_target_blocks(ctx, use_block);
    }
    debug_assert!(*true_block != 0 && *false_block != 0);
}
