//! Round 562 (JIT stage 4): faithful hand translation of
//! `ext/opcache/jit/ir/ir_dump.c` (781 lines): debug dumps
//! (ir_dump / ir_dump_dot / ir_dump_use_lists / ir_dump_cfg /
//! ir_dump_cfg_map / ir_dump_live_ranges / ir_dump_codegen
//! plus the static DESSA-moves and CFG-block helpers).
//! IR_DEBUG is not defined in this build, so the
//! IRREDUCIBLE_LOOP stderr line in ir_dump_cfg_block is the
//! plain C line (it is not conditional in the source) and
//! the IR_DEBUG-only fake-successor assert in
//! ir_dump_codegen maps to nothing, as in C. IR_ASSERT maps
//! to debug_assert!, matching the non-debug C build.
//! Compile-wired behind the existing JIT degrade; not yet
//! called by the JIT itself.

#![allow(non_camel_case_types, dead_code)]

use ::core::ffi::{c_char, c_int};

use crate::ext_opcache_jit_ir::*;
use crate::ext_opcache_jit_ir_cfg::{ir_get_true_false_blocks, ir_skip_empty_target_blocks};
use crate::ext_opcache_jit_ir_save::{ir_print_func_proto, ir_print_proto};

extern "C" {
    fn fprintf(stream: *mut libc::FILE, format: *const c_char, ...) -> c_int;
    static mut stderr: *mut libc::FILE;
}

#[no_mangle]
pub unsafe extern "C" fn ir_dump(ctx: *const ir_ctx, f: *mut libc::FILE) {
    let mut i: ir_ref;
    let mut insn: *mut ir_insn;

    i = 1 - (*ctx).consts_count;
    insn = (*ctx).ir_base.offset(i as isize);
    while i < IR_UNUSED {
        fprintf(
            f,
            c"%05d %s %s(".as_ptr(),
            i,
            ir_op_name.0[(*insn).op as usize],
            ir_type_name.0[(*insn).type_ as usize],
        );
        ir_print_const(ctx, insn, f, true);
        fprintf(f, c")\n".as_ptr());
        i += 1;
        insn = insn.add(1);
    }

    i = IR_UNUSED + 1;
    insn = (*ctx).ir_base.offset(i as isize);
    while i < (*ctx).insns_count {
        let flags = ir_op_flags[(*insn).op as usize];
        fprintf(f, c"%05d %s".as_ptr(), i, ir_op_name.0[(*insn).op as usize]);
        if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA)
            || (php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_MEM) && (*insn).type_ != IR_VOID)
        {
            fprintf(f, c" %s".as_ptr(), ir_type_name.0[(*insn).type_ as usize]);
        }
        let mut n = ir_operands_count(ctx, insn);
        let mut p = (insn as *mut ir_ref).add(1);
        let mut j: ir_ref = 1;
        while j <= 3 {
            let ref_ = *p;
            if php_zend_type_core::value_is_nonzero(ref_) {
                fprintf(f, c" %05d".as_ptr(), ref_);
            }
            j += 1;
            p = p.add(1);
        }
        if n > 3 {
            n -= 3;
            loop {
                i += 1;
                insn = insn.add(1);
                fprintf(f, c"\n%05d".as_ptr(), i);
                let mut j = 0;
                while j < 4 {
                    let ref_ = *p;
                    if php_zend_type_core::value_is_nonzero(ref_) {
                        fprintf(f, c" %05d".as_ptr(), ref_);
                    }
                    j += 1;
                    p = p.add(1);
                }
                n -= 4;
                if php_zend_type_core::value_is_nonpositive(n) {
                    break;
                }
            }
        }
        fprintf(f, c"\n".as_ptr());
        i += 1;
        insn = insn.add(1);
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_dump_dot(
    ctx: *const ir_ctx,
    name: *const c_char,
    comments: *const c_char,
    f: *mut libc::FILE,
) {
    let data_weight: c_int = 0;
    let control_weight: c_int = 5;
    let ref_weight: c_int = 4;
    let mut i: ir_ref;
    let mut insn: *mut ir_insn;

    fprintf(f, c"digraph %s {\n".as_ptr(), name);
    fprintf(f, c"\tlabelloc=t;\n".as_ptr());
    fprintf(f, c"\tlabel=\"".as_ptr());
    ir_print_func_proto(ctx, name, false, f);
    if php_zend_type_core::ptr_is_present(comments.is_null()) {
        fprintf(f, c" # %s".as_ptr(), comments);
    }
    fprintf(f, c"\"\n".as_ptr());
    fprintf(f, c"\trankdir=TB;\n".as_ptr());
    i = 1 - (*ctx).consts_count;
    insn = (*ctx).ir_base.offset(i as isize);
    while i < IR_UNUSED {
        fprintf(
            f,
            c"\tc%d [label=\"C%d: CONST %s(".as_ptr(),
            -i,
            -i,
            ir_type_name.0[(*insn).type_ as usize],
        );
        /* FIXME(tony): We still cannot handle strings with escaped double quote inside */
        ir_print_const(ctx, insn, f, false);
        fprintf(f, c")\",style=filled,fillcolor=yellow];\n".as_ptr());
        i += 1;
        insn = insn.add(1);
    }

    i = IR_UNUSED + 1;
    insn = (*ctx).ir_base.offset(i as isize);
    while i < (*ctx).insns_count {
        let flags = ir_op_flags[(*insn).op as usize];
        if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_CONTROL) {
            if (*insn).op == IR_START {
                fprintf(f, c"\t{rank=min; n%d [label=\"%d: %s\",shape=box,style=\"rounded,filled\",fillcolor=red];}\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize]);
            } else if (*insn).op == IR_ENTRY {
                fprintf(f, c"\t{n%d [label=\"%d: %s\",shape=box,style=\"rounded,filled\",fillcolor=red];}\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize]);
            } else if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_TERMINATOR) {
                fprintf(f, c"\t{rank=max; n%d [label=\"%d: %s\",shape=box,style=\"rounded,filled\",fillcolor=red];}\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize]);
            } else if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_MEM) {
                fprintf(f, c"\tn%d [label=\"%d: %s\",shape=box,style=filled,fillcolor=pink];\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize]);
            } else {
                fprintf(f, c"\tn%d [label=\"%d: %s\",shape=box,style=filled,fillcolor=lightcoral];\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize]);
            }
        } else if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA) {
            if ir_opnd_kind(flags, 1) == IR_OPND_DATA {
                /* not a leaf */
                fprintf(f, c"\tn%d [label=\"%d: %s\"".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize]);
                fprintf(f, c",shape=diamond,style=filled,fillcolor=deepskyblue];\n".as_ptr());
            } else if (*insn).op == IR_PARAM {
                fprintf(f, c"\tn%d [label=\"%d: %s %s \\\"%s\\\"\",style=filled,fillcolor=lightblue];\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize], ir_type_name.0[(*insn).type_ as usize], ir_get_str(ctx, (*insn).op2));
            } else if (*insn).op == IR_VAR {
                fprintf(f, c"\tn%d [label=\"%d: %s %s \\\"%s\\\"\"];\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize], ir_type_name.0[(*insn).type_ as usize], ir_get_str(ctx, (*insn).op2));
            } else {
                fprintf(f, c"\tn%d [label=\"%d: %s %s\",style=filled,fillcolor=deepskyblue];\n".as_ptr(), i, i, ir_op_name.0[(*insn).op as usize], ir_type_name.0[(*insn).type_ as usize]);
            }
        }
        let mut n = ir_operands_count(ctx, insn);
        let mut p = (insn as *mut ir_ref).add(1);
        let mut j: ir_ref = 1;
        while j <= n {
            let ref_ = *p;
            if php_zend_type_core::value_is_nonzero(ref_) {
                match ir_opnd_kind(flags, j) {
                    IR_OPND_DATA => {
                        if ir_is_const_ref(ref_) {
                            fprintf(f, c"\tc%d -> n%d [color=blue,weight=%d];\n".as_ptr(), -ref_, i, data_weight);
                        } else if (*insn).op == IR_PHI
                            && (*(*ctx).ir_base.offset((*insn).op1 as isize)).op == IR_LOOP_BEGIN
                            && (*(*ctx).ir_base.offset(ir_insn_op(
                                (*ctx).ir_base.offset((*insn).op1 as isize),
                                j - 1,
                            ) as isize))
                            .op
                                == IR_LOOP_END
                        {
                            fprintf(f, c"\tn%d -> n%d [color=blue,dir=back];\n".as_ptr(), i, ref_);
                        } else {
                            fprintf(f, c"\tn%d -> n%d [color=blue,weight=%d];\n".as_ptr(), ref_, i, data_weight);
                        }
                    }
                    IR_OPND_CONTROL => {
                        if (*insn).op == IR_LOOP_BEGIN
                            && (*(*ctx).ir_base.offset(ref_ as isize)).op == IR_LOOP_END
                        {
                            fprintf(f, c"\tn%d -> n%d [style=bold,color=red,dir=back];\n".as_ptr(), i, ref_);
                        } else if (*insn).op == IR_ENTRY {
                            fprintf(f, c"\tn%d -> n%d [style=bold,color=red,style=dashed,weight=%d];\n".as_ptr(), ref_, i, control_weight);
                        } else {
                            fprintf(f, c"\tn%d -> n%d [style=bold,color=red,weight=%d];\n".as_ptr(), ref_, i, control_weight);
                        }
                    }
                    IR_OPND_CONTROL_DEP | IR_OPND_CONTROL_REF | IR_OPND_CONTROL_GUARD => {
                        fprintf(f, c"\tn%d -> n%d [style=dashed,dir=back,weight=%d];\n".as_ptr(), ref_, i, ref_weight);
                    }
                    IR_OPND_LABEL_REF => {
                        if php_zend_type_core::value_is_nonzero(ref_) {
                            fprintf(f, c"\tc%d -> n%d [color=blue,weight=%d];\n".as_ptr(), -ref_, i, ref_weight);
                        }
                    }
                    _ => {}
                }
            }
            j += 1;
            p = p.add(1);
        }
        n = ir_insn_inputs_to_len(n as u32) as ir_ref;
        i += n;
        insn = insn.offset(n as isize);
    }
    fprintf(f, c"}\n".as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn ir_dump_use_lists(ctx: *const ir_ctx, f: *mut libc::FILE) {
    if php_zend_type_core::ptr_is_present((*ctx).use_lists.is_null()) {
        fprintf(f, c"{ # Use Lists\n".as_ptr());
        let mut i: ir_ref = 1;
        let mut list = (*ctx).use_lists.add(1);
        while i < (*ctx).insns_count {
            let n = (*list).count;
            if php_zend_type_core::value_is_positive(n) {
                let mut p = (*ctx).use_edges.offset((*list).refs as isize);
                fprintf(f, c"%05d(%d): [%05d".as_ptr(), i, n, *p);
                p = p.add(1);
                let mut j: ir_ref = 1;
                while j < n {
                    fprintf(f, c", %05d".as_ptr(), *p);
                    j += 1;
                    p = p.add(1);
                }
                fprintf(f, c"]\n".as_ptr());
            }
            i += 1;
            list = list.add(1);
        }
        fprintf(f, c"}\n".as_ptr());
    }
}

unsafe fn ir_dump_dessa_moves(ctx: *const ir_ctx, b: c_int, bb: *mut ir_block, f: *mut libc::FILE) {
    debug_assert!(php_zend_type_core::value_is_one((*bb).successors_count));
    let succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
    let succ_bb = (*ctx).cfg_blocks.add(succ as usize);
    debug_assert!((*succ_bb).predecessors_count > 1);
    let use_list = (*ctx).use_lists.offset((*succ_bb).start as isize);
    let k = ir_phi_input_number(ctx, succ_bb, b as u32);

    let mut i = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(i) {
        let use_ref = *p;
        let use_insn = (*ctx).ir_base.offset(use_ref as isize);
        if (*use_insn).op == IR_PHI {
            let input = ir_insn_op(use_insn, k as i32);
            if ir_is_const_ref(input) {
                fprintf(f, c"\t# DESSA MOV c_%d".as_ptr(), -input);
            } else if *(*ctx).vregs.offset(input as isize)
                != *(*ctx).vregs.offset(use_ref as isize)
            {
                fprintf(
                    f,
                    c"\t# DESSA MOV d_%d {R%d}".as_ptr(),
                    input,
                    *(*ctx).vregs.offset(input as isize) as c_int,
                );
            } else {
                p = p.add(1);
                i -= 1;
                continue;
            }
            if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                let regs = (*ctx).regs.offset(use_ref as isize) as *mut i8;
                let reg = *regs.add(k as usize);
                if reg != IR_REG_NONE {
                    fprintf(
                        f,
                        c" {%%%s%s}".as_ptr(),
                        ir_reg_name(
                            ir_reg_num(reg),
                            (*(*ctx).ir_base.offset(input as isize)).type_ as ir_type,
                        ),
                        if reg & (IR_REG_SPILL_LOAD | IR_REG_SPILL_SPECIAL) != 0 {
                            c":load".as_ptr()
                        } else {
                            c"".as_ptr()
                        },
                    );
                }
            }
            fprintf(
                f,
                c" -> d_%d {R%d}".as_ptr(),
                use_ref,
                *(*ctx).vregs.offset(use_ref as isize) as c_int,
            );
            if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                let reg = *((*ctx).regs.offset(use_ref as isize) as *mut i8);
                if reg != IR_REG_NONE {
                    fprintf(
                        f,
                        c" {%%%s%s}".as_ptr(),
                        ir_reg_name(
                            ir_reg_num(reg),
                            (*(*ctx).ir_base.offset(use_ref as isize)).type_ as ir_type,
                        ),
                        if reg & (IR_REG_SPILL_STORE | IR_REG_SPILL_SPECIAL) != 0 {
                            c":store".as_ptr()
                        } else {
                            c"".as_ptr()
                        },
                    );
                }
            }
            fprintf(f, c"\n".as_ptr());
        }
        p = p.add(1);
        i -= 1;
    }
}

unsafe fn ir_dump_cfg_block(ctx: *mut ir_ctx, f: *mut libc::FILE, b: u32, bb: *mut ir_block) {
    fprintf(f, c"BB%d:\n".as_ptr(), b as c_int);
    fprintf(f, c"\tstart=%d\n".as_ptr(), (*bb).start);
    fprintf(f, c"\tend=%d\n".as_ptr(), (*bb).end);
    if php_zend_type_core::value_is_nonzero((*bb).successors_count) {
        fprintf(
            f,
            c"\tsuccessors(%d) [BB%d".as_ptr(),
            (*bb).successors_count as c_int,
            *(*ctx).cfg_edges.add((*bb).successors as usize) as c_int,
        );
        let mut i: u32 = 1;
        while i < (*bb).successors_count {
            fprintf(
                f,
                c", BB%d".as_ptr(),
                *(*ctx).cfg_edges.add(((*bb).successors + i) as usize) as c_int,
            );
            i += 1;
        }
        fprintf(f, c"]\n".as_ptr());
    }
    if php_zend_type_core::value_is_nonzero((*bb).predecessors_count) {
        fprintf(
            f,
            c"\tpredecessors(%d) [BB%d".as_ptr(),
            (*bb).predecessors_count as c_int,
            *(*ctx).cfg_edges.add((*bb).predecessors as usize) as c_int,
        );
        let mut i: u32 = 1;
        while i < (*bb).predecessors_count {
            fprintf(
                f,
                c", BB%d".as_ptr(),
                *(*ctx).cfg_edges.add(((*bb).predecessors + i) as usize) as c_int,
            );
            i += 1;
        }
        fprintf(f, c"]\n".as_ptr());
    }
    if php_zend_type_core::value_is_positive((*bb).dom_parent) {
        fprintf(f, c"\tdom_parent=BB%d\n".as_ptr(), (*bb).dom_parent as c_int);
    }
    fprintf(f, c"\tdom_depth=%d\n".as_ptr(), (*bb).dom_depth as c_int);
    if php_zend_type_core::value_is_positive((*bb).dom_child) {
        let mut child = (*bb).dom_child as c_int;
        fprintf(f, c"\tdom_children [BB%d".as_ptr(), child);
        child = (*(*ctx).cfg_blocks.add(child as usize)).dom_next_child as c_int;
        while php_zend_type_core::value_is_positive(child) {
            fprintf(f, c", BB%d".as_ptr(), child);
            child = (*(*ctx).cfg_blocks.add(child as usize)).dom_next_child as c_int;
        }
        fprintf(f, c"]\n".as_ptr());
    }
    if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_ENTRY) {
        fprintf(f, c"\tENTRY\n".as_ptr());
    }
    if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_UNREACHABLE) {
        fprintf(f, c"\tUNREACHABLE\n".as_ptr());
    }
    if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER) {
        if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_WITH_ENTRY) {
            fprintf(f, c"\tLOOP_HEADER, LOOP_WITH_ENTRY\n".as_ptr());
        } else {
            fprintf(f, c"\tLOOP_HEADER\n".as_ptr());
        }
    }
    if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_IRREDUCIBLE_LOOP) {
        fprintf(stderr, c"\tIRREDUCIBLE_LOOP\n".as_ptr());
    }
    if php_zend_type_core::value_is_positive((*bb).loop_header) {
        fprintf(f, c"\tloop_header=BB%d\n".as_ptr(), (*bb).loop_header as c_int);
    }
    if php_zend_type_core::value_is_nonzero((*bb).loop_depth) {
        fprintf(f, c"\tloop_depth=%d\n".as_ptr(), (*bb).loop_depth as c_int);
    }
    if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_OSR_ENTRY_LOADS) {
        let list = (*ctx).osr_entry_loads as *mut ir_list;
        let mut pos: u32 = 0;
        let count: u32;
        debug_assert!(php_zend_type_core::ptr_is_present(list.is_null()));
        loop {
            let i = ir_list_at(list, pos);
            if b as ir_ref == i {
                break;
            }
            debug_assert!(php_zend_type_core::value_is_nonzero(i)); /* end marker */
            pos += 1;
            let cnt = ir_list_at(list, pos) as u32;
            pos += cnt + 1;
        }
        pos += 1;
        count = ir_list_at(list, pos) as u32;
        pos += 1;

        let mut i: u32 = 0;
        while i < count {
            let ref_ = ir_list_at(list, pos);
            fprintf(f, c"\tOSR_ENTRY_LOAD=d_%d\n".as_ptr(), ref_);
            i += 1;
            pos += 1;
        }
    }
    if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_DESSA_MOVES) {
        ir_dump_dessa_moves(ctx, b as c_int, bb, f);
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_dump_cfg(ctx: *mut ir_ctx, f: *mut libc::FILE) {
    if php_zend_type_core::ptr_is_present((*ctx).cfg_blocks.is_null()) {
        let bb_count = (*ctx).cfg_blocks_count;
        fprintf(f, c"{ # CFG\n".as_ptr());
        if php_zend_type_core::ptr_is_present((*ctx).cfg_schedule.is_null()) {
            let mut i: u32 = 1;
            while i <= bb_count {
                let b = *(*ctx).cfg_schedule.add(i as usize);
                let bb = (*ctx).cfg_blocks.add(b as usize);
                ir_dump_cfg_block(ctx, f, b, bb);
                i += 1;
            }
        } else {
            let mut bb = (*ctx).cfg_blocks.add(1);
            let mut b: u32 = 1;
            while b <= bb_count {
                ir_dump_cfg_block(ctx, f, b, bb);
                b += 1;
                bb = bb.add(1);
            }
        }
        fprintf(f, c"}\n".as_ptr());
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_dump_cfg_map(ctx: *const ir_ctx, f: *mut libc::FILE) {
    let blocks = (*ctx).cfg_map;
    if php_zend_type_core::ptr_is_present(blocks.is_null()) {
        fprintf(f, c"{ # CFG map (insn -> bb)\n".as_ptr());
        let mut i: ir_ref = IR_UNUSED + 1;
        while i < (*ctx).insns_count {
            fprintf(f, c"%d -> %d\n".as_ptr(), i, *blocks.offset(i as isize) as c_int);
            i += 1;
        }
        fprintf(f, c"}\n".as_ptr());
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_dump_live_ranges(ctx: *const ir_ctx, f: *mut libc::FILE) {
    if php_zend_type_core::ptr_is_absent((*ctx).live_intervals.is_null()) {
        return;
    }
    fprintf(
        f,
        c"{ # LIVE-RANGES (vregs_count=%d)\n".as_ptr(),
        (*ctx).vregs_count,
    );
    let mut i: ir_ref = 0;
    while i <= (*ctx).vregs_count {
        let mut ival = *(*ctx).live_intervals.offset(i as isize);
        if php_zend_type_core::ptr_is_present(ival.is_null()) {
            if php_zend_type_core::value_is_zero(i) {
                fprintf(f, c"TMP".as_ptr());
            } else {
                let mut j: ir_ref = 1;
                while j < (*ctx).insns_count {
                    if *(*ctx).vregs.offset(j as isize) == i as u32 {
                        break;
                    }
                    j += 1;
                }
                fprintf(f, c"R%d (d_%d".as_ptr(), i, j);
                j += 1;
                while j < (*ctx).insns_count {
                    if *(*ctx).vregs.offset(j as isize) == i as u32 {
                        fprintf(f, c", d_%d".as_ptr(), j);
                    }
                    j += 1;
                }
                fprintf(f, c")".as_ptr());
                if (*ival).stack_spill_pos() != -1 {
                    if php_zend_type_core::flags_any_set((*ival).flags as u32, IR_LIVE_INTERVAL_SPILL_SPECIAL) {
                        debug_assert!(php_zend_type_core::value_is_nonnegative((*ctx).spill_base));
                        fprintf(
                            f,
                            c" [SPILL=0x%x(%%%s)]".as_ptr(),
                            (*ival).stack_spill_pos(),
                            ir_reg_name((*ctx).spill_base as i8, IR_ADDR as ir_type),
                        );
                    } else {
                        fprintf(f, c" [SPILL=0x%x]".as_ptr(), (*ival).stack_spill_pos());
                    }
                }
            }
            if php_zend_type_core::ptr_is_present((*ival).next.is_null()) {
                fprintf(f, c"\n\t".as_ptr());
            } else if (*ival).reg != IR_REG_NONE {
                fprintf(f, c" ".as_ptr());
            }
            loop {
                if (*ival).reg != IR_REG_NONE {
                    fprintf(
                        f,
                        c"[%%%s]".as_ptr(),
                        ir_reg_name((*ival).reg, (*ival).type_ as ir_type),
                    );
                }
                let mut p = &mut (*ival).range as *mut ir_live_range;
                fprintf(
                    f,
                    c": [%d.%d-%d.%d)".as_ptr(),
                    ir_live_pos_to_ref((*p).start),
                    ir_live_pos_to_sub_ref((*p).start),
                    ir_live_pos_to_ref((*p).end),
                    ir_live_pos_to_sub_ref((*p).end),
                );
                if php_zend_type_core::value_is_zero(i) {
                    /* This is a TMP register */
                    if (*ival).tmp_ref() == ir_live_pos_to_ref((*p).start) {
                        fprintf(f, c"/%d".as_ptr(), (*ival).tmp_op_num());
                    } else {
                        fprintf(f, c"/%d.%d".as_ptr(), (*ival).tmp_ref(), (*ival).tmp_op_num());
                    }
                } else {
                    p = (*p).next;
                    while php_zend_type_core::ptr_is_present(p.is_null()) {
                        fprintf(
                            f,
                            c", [%d.%d-%d.%d)".as_ptr(),
                            ir_live_pos_to_ref((*p).start),
                            ir_live_pos_to_sub_ref((*p).start),
                            ir_live_pos_to_ref((*p).end),
                            ir_live_pos_to_sub_ref((*p).end),
                        );
                        p = (*p).next;
                    }
                }
                let mut use_pos = (*ival).use_pos;
                while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
                    if php_zend_type_core::flags_any_set((*use_pos).flags as u32, IR_PHI_USE) {
                        debug_assert!(php_zend_type_core::value_is_positive((*use_pos).op_num));
                        fprintf(
                            f,
                            c", PHI_USE(%d.%d, phi=d_%d/%d)".as_ptr(),
                            ir_live_pos_to_ref((*use_pos).pos),
                            ir_live_pos_to_sub_ref((*use_pos).pos),
                            -(*use_pos).hint_ref,
                            (*use_pos).op_num as c_int,
                        );
                    } else if php_zend_type_core::flags_any_set((*use_pos).flags as u32, IR_FUSED_USE) {
                        fprintf(
                            f,
                            c", USE(%d.%d/%d.%d".as_ptr(),
                            ir_live_pos_to_ref((*use_pos).pos),
                            ir_live_pos_to_sub_ref((*use_pos).pos),
                            -(*use_pos).hint_ref,
                            (*use_pos).op_num as c_int,
                        );
                        if php_zend_type_core::value_is_nonnegative((*use_pos).hint) {
                            fprintf(
                                f,
                                c", hint=%%%s".as_ptr(),
                                ir_reg_name((*use_pos).hint, (*ival).type_ as ir_type),
                            );
                        }
                        fprintf(f, c")".as_ptr());
                        if php_zend_type_core::flags_any_set((*use_pos).flags as u32, IR_USE_MUST_BE_IN_REG) {
                            fprintf(f, c"!".as_ptr());
                        }
                    } else {
                        if php_zend_type_core::value_is_zero((*use_pos).op_num) {
                            fprintf(
                                f,
                                c", DEF(%d.%d".as_ptr(),
                                ir_live_pos_to_ref((*use_pos).pos),
                                ir_live_pos_to_sub_ref((*use_pos).pos),
                            );
                        } else {
                            fprintf(
                                f,
                                c", USE(%d.%d/%d".as_ptr(),
                                ir_live_pos_to_ref((*use_pos).pos),
                                ir_live_pos_to_sub_ref((*use_pos).pos),
                                (*use_pos).op_num as c_int,
                            );
                        }
                        if php_zend_type_core::value_is_nonnegative((*use_pos).hint) {
                            fprintf(
                                f,
                                c", hint=%%%s".as_ptr(),
                                ir_reg_name((*use_pos).hint, (*ival).type_ as ir_type),
                            );
                        }
                        if php_zend_type_core::value_is_nonzero((*use_pos).hint_ref) {
                            fprintf(
                                f,
                                c", hint=R%d".as_ptr(),
                                *(*ctx).vregs.offset((*use_pos).hint_ref as isize) as c_int,
                            );
                        }
                        fprintf(f, c")".as_ptr());
                        if php_zend_type_core::flags_any_set((*use_pos).flags as u32, IR_USE_MUST_BE_IN_REG) {
                            fprintf(f, c"!".as_ptr());
                        }
                    }
                    use_pos = (*use_pos).next;
                }
                if php_zend_type_core::ptr_is_present((*ival).next.is_null()) {
                    fprintf(f, c"\n\t".as_ptr());
                }
                ival = (*ival).next;
                if php_zend_type_core::ptr_is_absent(ival.is_null()) {
                    break;
                }
            }
            fprintf(f, c"\n".as_ptr());
        }
        i += 1;
    }
    let n = (*ctx).vregs_count + 1 + IR_REG_SET_NUM as ir_ref;
    i = (*ctx).vregs_count + 1;
    while i < n {
        let ival = *(*ctx).live_intervals.offset(i as isize);
        if php_zend_type_core::ptr_is_present(ival.is_null()) {
            let mut p = &mut (*ival).range as *mut ir_live_range;
            fprintf(
                f,
                c"[%%%s] : [%d.%d-%d.%d)".as_ptr(),
                ir_reg_name((*ival).reg, (*ival).type_ as ir_type),
                ir_live_pos_to_ref((*p).start),
                ir_live_pos_to_sub_ref((*p).start),
                ir_live_pos_to_ref((*p).end),
                ir_live_pos_to_sub_ref((*p).end),
            );
            p = (*p).next;
            while php_zend_type_core::ptr_is_present(p.is_null()) {
                fprintf(
                    f,
                    c", [%d.%d-%d.%d)".as_ptr(),
                    ir_live_pos_to_ref((*p).start),
                    ir_live_pos_to_sub_ref((*p).start),
                    ir_live_pos_to_ref((*p).end),
                    ir_live_pos_to_sub_ref((*p).end),
                );
                p = (*p).next;
            }
            fprintf(f, c"\n".as_ptr());
        }
        i += 1;
    }
    fprintf(f, c"}\n".as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn ir_dump_codegen(ctx: *const ir_ctx, f: *mut libc::FILE) {
    fprintf(f, c"{\n".as_ptr());
    let mut i: ir_ref = IR_UNUSED + 1;
    let mut insn = (*ctx).ir_base.offset(-(i as isize));
    while i < (*ctx).consts_count {
        fprintf(
            f,
            c"\t%s c_%d = ".as_ptr(),
            ir_type_cname.0[(*insn).type_ as usize],
            i,
        );
        if (*insn).op == IR_FUNC {
            fprintf(f, c"func %s".as_ptr(), ir_get_str(ctx, (*insn).val().name));
            ir_print_proto(ctx, (*insn).proto() as ir_ref, f);
        } else if (*insn).op == IR_SYM {
            fprintf(f, c"sym(%s)".as_ptr(), ir_get_str(ctx, (*insn).val().name));
        } else if (*insn).op == IR_LABEL {
            fprintf(f, c"label(%s)".as_ptr(), ir_get_str(ctx, (*insn).val().name));
        } else if (*insn).op == IR_FUNC_ADDR {
            fprintf(f, c"func *".as_ptr());
            ir_print_const(ctx, insn, f, true);
            ir_print_proto(ctx, (*insn).proto() as ir_ref, f);
        } else {
            ir_print_const(ctx, insn, f, true);
        }
        fprintf(f, c";\n".as_ptr());
        i += 1;
        insn = insn.sub(1);
    }

    let mut _b: u32 = 1;
    while _b <= (*ctx).cfg_blocks_count {
        let b = if php_zend_type_core::ptr_is_present((*ctx).cfg_schedule.is_null()) {
            *(*ctx).cfg_schedule.add(_b as usize)
        } else {
            _b
        };
        let bb = (*ctx).cfg_blocks.add(b as usize);
        if (*bb).flags & (IR_BB_START | IR_BB_ENTRY | IR_BB_EMPTY) == IR_BB_EMPTY {
            _b += 1;
            continue;
        }

        fprintf(f, c"#BB%d: end=l_%d".as_ptr(), b as c_int, (*bb).end);
        if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_UNREACHABLE) {
            fprintf(f, c", U".as_ptr());
        }
        if php_zend_type_core::value_is_positive((*bb).dom_parent) {
            fprintf(
                f,
                c", idom=BB%d(%d)".as_ptr(),
                (*bb).dom_parent as c_int,
                (*bb).dom_depth as c_int,
            );
        }
        if php_zend_type_core::value_is_nonzero((*bb).loop_depth) {
            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER) {
                if php_zend_type_core::value_is_positive((*bb).loop_header) {
                    fprintf(
                        f,
                        c", loop=HDR,BB%d(%d)".as_ptr(),
                        (*bb).loop_header as c_int,
                        (*bb).loop_depth as c_int,
                    );
                } else {
                    debug_assert!(php_zend_type_core::value_is_one((*bb).loop_depth));
                    fprintf(f, c", loop=HDR(%d)".as_ptr(), (*bb).loop_depth as c_int);
                }
            } else {
                debug_assert!(php_zend_type_core::value_is_positive((*bb).loop_header));
                fprintf(
                    f,
                    c", loop=BB%d(%d)".as_ptr(),
                    (*bb).loop_header as c_int,
                    (*bb).loop_depth as c_int,
                );
            }
        }
        if php_zend_type_core::value_is_nonzero((*bb).predecessors_count) {
            fprintf(
                f,
                c", pred(%d)=[BB%d".as_ptr(),
                (*bb).predecessors_count as c_int,
                *(*ctx).cfg_edges.add((*bb).predecessors as usize) as c_int,
            );
            let mut i: u32 = 1;
            while i < (*bb).predecessors_count {
                fprintf(
                    f,
                    c", BB%d".as_ptr(),
                    *(*ctx).cfg_edges.add(((*bb).predecessors + i) as usize) as c_int,
                );
                i += 1;
            }
            fprintf(f, c"]".as_ptr());
        }
        if php_zend_type_core::value_is_nonzero((*bb).successors_count) {
            fprintf(
                f,
                c", succ(%d)=[BB%d".as_ptr(),
                (*bb).successors_count as c_int,
                *(*ctx).cfg_edges.add((*bb).successors as usize) as c_int,
            );
            let mut i: u32 = 1;
            while i < (*bb).successors_count {
                fprintf(
                    f,
                    c", BB%d".as_ptr(),
                    *(*ctx).cfg_edges.add(((*bb).successors + i) as usize) as c_int,
                );
                i += 1;
            }
            fprintf(f, c"]".as_ptr());
        }
        fprintf(f, c"\n".as_ptr());

        let mut i: ir_ref = (*bb).start;
        let mut insn = (*ctx).ir_base.offset(i as isize);
        while i <= (*bb).end {
            let flags = ir_op_flags[(*insn).op as usize];
            if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_CONTROL) {
                if flags & IR_OP_FLAG_MEM == 0 || (*insn).type_ == IR_VOID {
                    fprintf(f, c"\tl_%d = ".as_ptr(), i);
                } else {
                    fprintf(
                        f,
                        c"\t%s d_%d".as_ptr(),
                        ir_type_cname.0[(*insn).type_ as usize],
                        i,
                    );
                    if php_zend_type_core::ptr_is_present((*ctx).vregs.is_null()) && *(*ctx).vregs.offset(i as isize) != 0 {
                        fprintf(
                            f,
                            c" {R%d}".as_ptr(),
                            *(*ctx).vregs.offset(i as isize) as c_int,
                        );
                    }
                    if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                        let reg = *((*ctx).regs.offset(i as isize) as *mut i8);
                        if reg != IR_REG_NONE {
                            fprintf(
                                f,
                                c" {%%%s%s}".as_ptr(),
                                ir_reg_name(ir_reg_num(reg), (*insn).type_ as ir_type),
                                if reg & (IR_REG_SPILL_STORE | IR_REG_SPILL_SPECIAL) != 0 {
                                    c":store".as_ptr()
                                } else {
                                    c"".as_ptr()
                                },
                            );
                        }
                    }
                    fprintf(f, c", l_%d = ".as_ptr(), i);
                }
            } else {
                fprintf(f, c"\t".as_ptr());
                if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA) {
                    fprintf(
                        f,
                        c"%s d_%d".as_ptr(),
                        ir_type_cname.0[(*insn).type_ as usize],
                        i,
                    );
                    if php_zend_type_core::ptr_is_present((*ctx).vregs.is_null()) && *(*ctx).vregs.offset(i as isize) != 0 {
                        fprintf(
                            f,
                            c" {R%d}".as_ptr(),
                            *(*ctx).vregs.offset(i as isize) as c_int,
                        );
                    }
                    if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                        let reg = *((*ctx).regs.offset(i as isize) as *mut i8);
                        if reg != IR_REG_NONE {
                            fprintf(
                                f,
                                c" {%%%s%s}".as_ptr(),
                                ir_reg_name(ir_reg_num(reg), (*insn).type_ as ir_type),
                                if reg & (IR_REG_SPILL_STORE | IR_REG_SPILL_SPECIAL) != 0 {
                                    c":store".as_ptr()
                                } else {
                                    c"".as_ptr()
                                },
                            );
                        }
                    }
                    fprintf(f, c" = ".as_ptr());
                }
            }
            fprintf(f, c"%s".as_ptr(), ir_op_name.0[(*insn).op as usize]);
            let mut n = ir_operands_count(ctx, insn);
            if ((*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN) && n != 2 {
                fprintf(f, c"/%d".as_ptr(), n);
            } else if ((*insn).op == IR_CALL || (*insn).op == IR_TAILCALL) && n != 2 {
                fprintf(f, c"/%d".as_ptr(), n - 2);
            } else if (*insn).op == IR_PHI && n != 3 {
                fprintf(f, c"/%d".as_ptr(), n - 1);
            } else if (*insn).op == IR_SNAPSHOT {
                fprintf(f, c"/%d".as_ptr(), n - 1);
            }
            let mut first = true;
            let mut p = (insn as *mut ir_ref).add(1);
            let mut j: ir_ref = 1;
            while j <= n {
                let opnd_kind = ir_opnd_kind(flags, j);
                let ref_ = *p;
                if php_zend_type_core::value_is_nonzero(ref_) {
                    match opnd_kind {
                        IR_OPND_DATA => {
                            if ir_is_const_ref(ref_) {
                                fprintf(
                                    f,
                                    c"%sc_%d".as_ptr(),
                                    if first { c"(".as_ptr() } else { c", ".as_ptr() },
                                    -ref_,
                                );
                            } else {
                                fprintf(
                                    f,
                                    c"%sd_%d".as_ptr(),
                                    if first { c"(".as_ptr() } else { c", ".as_ptr() },
                                    ref_,
                                );
                            }
                            if php_zend_type_core::ptr_is_present((*ctx).vregs.is_null())
                                && php_zend_type_core::value_is_positive(ref_)
                                && *(*ctx).vregs.offset(ref_ as isize) != 0
                            {
                                fprintf(
                                    f,
                                    c" {R%d}".as_ptr(),
                                    *(*ctx).vregs.offset(ref_ as isize) as c_int,
                                );
                            }
                            if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                                let regs = (*ctx).regs.offset(i as isize) as *mut i8;
                                let reg = *regs.offset(j as isize);
                                if reg != IR_REG_NONE {
                                    fprintf(
                                        f,
                                        c" {%%%s%s}".as_ptr(),
                                        ir_reg_name(
                                            ir_reg_num(reg),
                                            (*(*ctx).ir_base.offset(ref_ as isize)).type_
                                                as ir_type,
                                        ),
                                        if reg & (IR_REG_SPILL_LOAD | IR_REG_SPILL_SPECIAL) != 0 {
                                            c":load".as_ptr()
                                        } else {
                                            c"".as_ptr()
                                        },
                                    );
                                }
                            }
                            first = false;
                        }
                        IR_OPND_CONTROL
                        | IR_OPND_CONTROL_DEP
                        | IR_OPND_CONTROL_REF
                        | IR_OPND_CONTROL_GUARD => {
                            fprintf(
                                f,
                                c"%sl_%d".as_ptr(),
                                if first { c"(".as_ptr() } else { c", ".as_ptr() },
                                ref_,
                            );
                            first = false;
                        }
                        IR_OPND_STR => {
                            fprintf(
                                f,
                                c"%s\"%s\"".as_ptr(),
                                if first { c"(".as_ptr() } else { c", ".as_ptr() },
                                ir_get_str(ctx, ref_),
                            );
                            first = false;
                        }
                        IR_OPND_PROTO => {
                            fprintf(
                                f,
                                c"%sfunc ".as_ptr(),
                                if first { c"(".as_ptr() } else { c", ".as_ptr() },
                            );
                            ir_print_proto(ctx, ref_, f);
                        }
                        IR_OPND_PROB => {
                            if php_zend_type_core::value_is_nonzero(ref_) {
                                fprintf(
                                    f,
                                    c"%s%d".as_ptr(),
                                    if first { c"(".as_ptr() } else { c", ".as_ptr() },
                                    ref_,
                                );
                                first = false;
                            }
                        }
                        IR_OPND_NUM => {
                            fprintf(
                                f,
                                c"%s%d".as_ptr(),
                                if first { c"(".as_ptr() } else { c", ".as_ptr() },
                                ref_,
                            );
                            first = false;
                        }
                        IR_OPND_LABEL_REF => {
                            debug_assert!(ir_is_const_ref(ref_));
                            fprintf(
                                f,
                                c"%sc_%d".as_ptr(),
                                if first { c"(".as_ptr() } else { c", ".as_ptr() },
                                -ref_,
                            );
                        }
                        _ => {}
                    }
                } else if opnd_kind == IR_OPND_NUM {
                    fprintf(
                        f,
                        c"%s%d".as_ptr(),
                        if first { c"(".as_ptr() } else { c", ".as_ptr() },
                        ref_,
                    );
                    first = false;
                } else if opnd_kind == IR_OPND_CONTROL_GUARD {
                    /* skip */
                } else if j != n
                    && (ir_is_ref_opnd_kind(opnd_kind)
                        || (opnd_kind == IR_OPND_UNUSED && *p.offset((n - j) as isize) != 0))
                {
                    fprintf(
                        f,
                        c"%snull".as_ptr(),
                        if first { c"(".as_ptr() } else { c", ".as_ptr() },
                    );
                    first = false;
                }
                j += 1;
                p = p.add(1);
            }
            if first {
                fprintf(f, c";".as_ptr());
            } else if php_zend_type_core::ptr_is_present((*ctx).value_params.is_null())
                && (*insn).op == IR_PARAM
                && (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).align != 0
            {
                fprintf(
                    f,
                    c") ByVal(%d, %d);".as_ptr(),
                    (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).size,
                    (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).align,
                );
            } else {
                fprintf(f, c");".as_ptr());
            }
            if (php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA)
                || (php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_MEM) && (*insn).type_ != IR_VOID))
                && php_zend_type_core::ptr_is_present((*ctx).binding.is_null())
            {
                let var = ir_binding_find(ctx, i);
                if php_zend_type_core::value_is_nonzero(var) {
                    debug_assert!(php_zend_type_core::value_is_negative(var));
                    fprintf(f, c" # BIND(0x%x);".as_ptr(), -var);
                }
            }
            if php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) {
                let rule = *(*ctx).rules.offset(i as isize);
                let id = rule & IR_RULE_MASK;
                if (id as usize) < IR_LAST_OP {
                    fprintf(f, c" # RULE(%s".as_ptr(), ir_op_name.0[id as usize]);
                } else {
                    debug_assert!(id as usize > IR_LAST_OP);
                    fprintf(
                        f,
                        c" # RULE(%s".as_ptr(),
                        ir_rule_name.0[id as usize - IR_LAST_OP],
                    );
                }
                if php_zend_type_core::flags_any_set(rule, IR_FUSED) {
                    fprintf(f, c":FUSED".as_ptr());
                }
                if php_zend_type_core::flags_any_set(rule, IR_SKIPPED) {
                    fprintf(f, c":SKIPPED".as_ptr());
                }
                if php_zend_type_core::flags_any_set(rule, IR_SIMPLE) {
                    fprintf(f, c":SIMPLE".as_ptr());
                }
                fprintf(f, c")".as_ptr());
            }
            fprintf(f, c"\n".as_ptr());
            n = ir_insn_inputs_to_len(n as u32) as ir_ref;
            i += n;
            insn = insn.offset(n as isize);
        }

        if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_DESSA_MOVES) {
            ir_dump_dessa_moves(ctx, b as c_int, bb, f);
        }

        let insn = (*ctx).ir_base.offset((*bb).end as isize);
        if (*insn).op == IR_END || (*insn).op == IR_LOOP_END {
            let mut succ: u32;
            if php_zend_type_core::value_is_one((*bb).successors_count) {
                succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
            } else {
                /* END may have a fake control edge to ENTRY */
                debug_assert!((*bb).successors_count == 2);
                succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
                if (*(*ctx)
                    .ir_base
                    .offset((*(*ctx).cfg_blocks.add(succ as usize)).start as isize))
                .op
                    == IR_ENTRY
                {
                    succ = *(*ctx).cfg_edges.add(((*bb).successors + 1) as usize);
                }
            }
            succ = ir_skip_empty_target_blocks(ctx, succ);
            if php_zend_type_core::ptr_is_present((*ctx).cfg_schedule.is_null()) {
                if _b == (*ctx).cfg_blocks_count
                    || succ != *(*ctx).cfg_schedule.add((_b + 1) as usize)
                {
                    fprintf(f, c"\t# GOTO BB%d\n".as_ptr(), succ as c_int);
                }
            } else if succ != b + 1 {
                fprintf(f, c"\t# GOTO BB%d\n".as_ptr(), succ as c_int);
            }
        } else if (*insn).op == IR_IF {
            let mut true_block: u32 = 0;
            let mut false_block: u32 = 0;
            ir_get_true_false_blocks(ctx, b, &mut true_block, &mut false_block);
            fprintf(
                f,
                c"\t# IF_TRUE BB%d, IF_FALSE BB%d\n".as_ptr(),
                true_block as c_int,
                false_block as c_int,
            );
        } else if (*insn).op == IR_SWITCH {
            fprintf(f, c"\t# SWITCH ...\n".as_ptr());
        }
        _b += 1;
    }
    fprintf(f, c"}\n".as_ptr());
}
