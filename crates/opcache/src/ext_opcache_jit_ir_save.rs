//! Round 559 (JIT stage 2): faithful hand translation of
//! `ext/opcache/jit/ir/ir_save.c` (457 lines): IR text saver
//! (ir_print_proto / ir_print_proto_ex / ir_print_func_proto /
//! ir_save + static ir_print_call_conv / ir_save_dessa_moves),
//! x86_64 calling-convention names. Compile-wired behind the
//! existing JIT degrade; not yet called.

#![allow(non_camel_case_types, dead_code)]

use ::core::ffi::{c_char, c_int, c_uint};

use crate::ext_opcache_jit_ir::*;

unsafe extern "C" {
    fn fprintf(stream: *mut libc::FILE, format: *const c_char, ...) -> c_int;
}

pub fn ir_print_proto(
    ctx: *const ir_ctx,
    func_proto: ir_ref,
    f: *mut libc::FILE,
) {
    {
    if php_zend_type_core::value_is_nonzero(func_proto) {
        let proto = ir_get_str(ctx, func_proto) as *const ir_proto_t;
        ir_print_proto_ex(
            php_zend_helpers::ptr_mut_c(proto).flags,
            php_zend_helpers::ptr_mut_c(proto).ret_type as ir_type,
            php_zend_helpers::ptr_mut_c(proto).params_count as u32,
            php_zend_helpers::ptr_mut_c(proto).param_types.as_ptr(),
            f,
        );
    } else {
        php_zend_helpers::c_fprintf0(f, c"(): int32_t".as_ptr());
    }
    }
}

fn ir_print_call_conv(flags: u32, f: *mut libc::FILE) {
    {
    match flags & IR_CALL_CONV_MASK {
        IR_CC_BUILTIN => {
            php_zend_helpers::c_fprintf0(f, c" __builtin".as_ptr());
        }
        IR_CC_FASTCALL => {
            php_zend_helpers::c_fprintf0(f, c" __fastcall".as_ptr());
        }
        IR_CC_PRESERVE_NONE => {
            php_zend_helpers::c_fprintf0(f, c" __preserve_none".as_ptr());
        }
        IR_CC_X86_64_SYSV => {
            php_zend_helpers::c_fprintf0(f, c" __sysv".as_ptr());
        }
        IR_CC_X86_64_MS => {
            php_zend_helpers::c_fprintf0(f, c" __win64".as_ptr());
        }
        _ => {
            debug_assert!((flags & IR_CALL_CONV_MASK) == IR_CC_DEFAULT);
        }
    }
    }
}

pub fn ir_print_proto_ex(
    flags: u8,
    ret_type: ir_type,
    params_count: u32,
    param_types: *const u8,
    f: *mut libc::FILE,
) {
    unsafe {
    fprintf(f, c"(".as_ptr());
    if php_zend_type_core::value_is_positive(params_count) {
        fprintf(
            f,
            c"%s".as_ptr(),
            ir_type_cname.0[*param_types as usize],
        );
        let mut j: u32 = 1;
        while j < params_count {
            fprintf(
                f,
                c", %s".as_ptr(),
                ir_type_cname.0[*param_types.add(j as usize) as usize],
            );
            j += 1;
        }
        if php_zend_type_core::flags_any_set(flags as u32, IR_VARARG_FUNC) {
            fprintf(f, c", ...".as_ptr());
        }
    } else if php_zend_type_core::flags_any_set(flags as u32, IR_VARARG_FUNC) {
        fprintf(f, c"...".as_ptr());
    }
    fprintf(f, c"): %s".as_ptr(), ir_type_cname.0[ret_type as usize]);
    ir_print_call_conv(flags as u32, f);
    if php_zend_type_core::flags_any_set(flags as u32, IR_CONST_FUNC) {
        fprintf(f, c" __const".as_ptr());
    } else if php_zend_type_core::flags_any_set(flags as u32, IR_PURE_FUNC) {
        fprintf(f, c" __pure".as_ptr());
    }
    }
}

pub fn ir_print_func_proto(
    ctx: *const ir_ctx,
    name: *const c_char,
    prefix: bool,
    f: *mut libc::FILE,
) {
    unsafe {
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_STATIC) {
        fprintf(f, c"static ".as_ptr());
    }
    fprintf(
        f,
        c"func %s%s(".as_ptr(),
        if prefix { c"@".as_ptr() } else { c"".as_ptr() },
        name,
    );
    if (*(*ctx).ir_base.add(2)).op == IR_PARAM {
        let mut insn = (*ctx).ir_base.add(2);
        fprintf(f, c"%s".as_ptr(), ir_type_cname.0[(*insn).type_ as usize]);
        insn = insn.add(1);
        while (*insn).op == IR_PARAM {
            fprintf(
                f,
                c", %s".as_ptr(),
                ir_type_cname.0[(*insn).type_ as usize],
            );
            insn = insn.add(1);
        }
        if php_zend_type_core::flags_any_set((*ctx).flags, IR_VARARG_FUNC) {
            fprintf(f, c", ...".as_ptr());
        }
    } else if php_zend_type_core::flags_any_set((*ctx).flags, IR_VARARG_FUNC) {
        fprintf(f, c"...".as_ptr());
    }
    fprintf(
        f,
        c"): %s".as_ptr(),
        ir_type_cname.0[if (*ctx).ret_type != -1 {
            (*ctx).ret_type as usize
        } else {
            IR_VOID as usize
        }],
    );
    ir_print_call_conv((*ctx).flags, f);
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_CONST_FUNC) {
        fprintf(f, c" __const".as_ptr());
    } else if php_zend_type_core::flags_any_set((*ctx).flags, IR_PURE_FUNC) {
        fprintf(f, c" __pure".as_ptr());
    }
    }
}

fn ir_save_dessa_moves(
    ctx: *const ir_ctx,
    b: c_int,
    bb: *mut ir_block,
    f: *mut libc::FILE,
) {
    unsafe {
    debug_assert!(php_zend_type_core::value_is_one((*bb).successors_count));
    let succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
    let succ_bb = (*ctx).cfg_blocks.add(succ as usize);
    debug_assert!((*succ_bb).predecessors_count > 1);
    let use_list = (*ctx).use_lists.add((*succ_bb).start as usize);
    let k = ir_phi_input_number(ctx, succ_bb, b as u32) as ir_ref;

    let mut i = (*use_list).count;
    let mut p = (*ctx).use_edges.add((*use_list).refs as usize);
    while php_zend_type_core::value_is_positive(i) {
        let use_ref = *p;
        let use_insn = (*ctx).ir_base.add(use_ref as usize);
        if (*use_insn).op == IR_PHI {
            let input = ir_insn_op(use_insn, k);
            if ir_is_const_ref(input) {
                fprintf(f, c"\t# DESSA MOV c_%d".as_ptr(), -input);
            } else if *(*ctx).vregs.add(input as usize)
                != *(*ctx).vregs.add(use_ref as usize)
            {
                fprintf(
                    f,
                    c"\t# DESSA MOV d_%d {R%d}".as_ptr(),
                    input,
                    *(*ctx).vregs.add(input as usize),
                );
            } else {
                p = p.add(1);
                i -= 1;
                continue;
            }
            if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                let regs = (*(*ctx).regs.add(use_ref as usize)).as_ptr();
                let reg = *regs.add(k as usize);
                if reg != IR_REG_NONE {
                    fprintf(
                        f,
                        c" {%%%s%s}".as_ptr(),
                        ir_reg_name(
                            ir_reg_num(reg),
                            (*(*ctx).ir_base.add(input as usize)).type_ as ir_type,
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
                *(*ctx).vregs.add(use_ref as usize),
            );
            if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                let reg = (*(*ctx).regs.add(use_ref as usize))[0];
                if reg != IR_REG_NONE {
                    fprintf(
                        f,
                        c" {%%%s%s}".as_ptr(),
                        ir_reg_name(
                            ir_reg_num(reg),
                            (*(*ctx).ir_base.add(use_ref as usize)).type_ as ir_type,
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
}

pub fn ir_save(
    ctx: *const ir_ctx,
    save_flags: u32,
    f: *mut libc::FILE,
) {
    unsafe {
    let mut i: ir_ref;
    let mut insn: *mut ir_insn;

    fprintf(f, c"{\n".as_ptr());
    i = IR_UNUSED + 1;
    insn = (*ctx).ir_base.sub(i as usize);
    while i < (*ctx).consts_count {
        fprintf(
            f,
            c"\t%s c_%d = ".as_ptr(),
            ir_type_cname.0[(*insn).type_ as usize],
            i,
        );
        if (*insn).op == IR_FUNC {
            fprintf(
                f,
                c"func %s%s".as_ptr(),
                if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_SAFE_NAMES) {
                    c"@".as_ptr()
                } else {
                    c"".as_ptr()
                },
                ir_get_str(ctx, (*insn).val().name),
            );
            ir_print_proto(ctx, (*insn).proto() as ir_ref, f);
        } else if (*insn).op == IR_SYM {
            fprintf(
                f,
                c"sym(%s%s)".as_ptr(),
                if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_SAFE_NAMES) {
                    c"@".as_ptr()
                } else {
                    c"".as_ptr()
                },
                ir_get_str(ctx, (*insn).val().name),
            );
        } else if (*insn).op == IR_LABEL {
            fprintf(
                f,
                c"label(%s%s)".as_ptr(),
                if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_SAFE_NAMES) {
                    c"@".as_ptr()
                } else {
                    c"".as_ptr()
                },
                ir_get_str(ctx, (*insn).val().name),
            );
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

    i = IR_UNUSED + 1;
    insn = (*ctx).ir_base.add(i as usize);
    while i < (*ctx).insns_count {
        let flags = ir_op_flags_of((*insn).op);
        let mut first: bool;

        if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_CFG)
            && php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null())
            && *(*ctx).cfg_map.add(i as usize) as i32 > 0
            && (*(*ctx)
                .cfg_blocks
                .add(*(*ctx).cfg_map.add(i as usize) as usize))
            .start
                == i
        {
            let b = *(*ctx).cfg_map.add(i as usize);
            let bb = (*ctx).cfg_blocks.add(b as usize);
            fprintf(f, c"#BB%d: end=l_%d".as_ptr(), b, (*bb).end);
            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_UNREACHABLE) {
                fprintf(f, c", U".as_ptr());
            }
            if php_zend_type_core::value_is_positive((*bb).dom_parent) {
                fprintf(
                    f,
                    c", idom=BB%d(%d)".as_ptr(),
                    (*bb).dom_parent,
                    (*bb).dom_depth,
                );
            }
            if php_zend_type_core::value_is_nonzero((*bb).loop_depth) {
                if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_LOOP_HEADER) {
                    if php_zend_type_core::value_is_positive((*bb).loop_header) {
                        fprintf(
                            f,
                            c", loop=HDR,BB%d(%d)".as_ptr(),
                            (*bb).loop_header,
                            (*bb).loop_depth,
                        );
                    } else {
                        debug_assert!(php_zend_type_core::value_is_one((*bb).loop_depth));
                        fprintf(f, c", loop=HDR(%d)".as_ptr(), (*bb).loop_depth);
                    }
                } else {
                    debug_assert!(php_zend_type_core::value_is_positive((*bb).loop_header));
                    fprintf(
                        f,
                        c", loop=BB%d(%d)".as_ptr(),
                        (*bb).loop_header,
                        (*bb).loop_depth,
                    );
                }
            }
            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_IRREDUCIBLE_LOOP) {
                fprintf(f, c", IRREDUCIBLE".as_ptr());
            }
            if php_zend_type_core::value_is_nonzero((*bb).predecessors_count) {
                fprintf(
                    f,
                    c", pred(%d)=[BB%d".as_ptr(),
                    (*bb).predecessors_count,
                    *(*ctx).cfg_edges.add((*bb).predecessors as usize),
                );
                let mut j: u32 = 1;
                while j < (*bb).predecessors_count {
                    fprintf(
                        f,
                        c", BB%d".as_ptr(),
                        *(*ctx)
                            .cfg_edges
                            .add(((*bb).predecessors + j) as usize),
                    );
                    j += 1;
                }
                fprintf(f, c"]".as_ptr());
            }
            if php_zend_type_core::value_is_nonzero((*bb).successors_count) {
                fprintf(
                    f,
                    c", succ(%d)=[BB%d".as_ptr(),
                    (*bb).successors_count,
                    *(*ctx).cfg_edges.add((*bb).successors as usize),
                );
                let mut j: u32 = 1;
                while j < (*bb).successors_count {
                    fprintf(
                        f,
                        c", BB%d".as_ptr(),
                        *(*ctx).cfg_edges.add(((*bb).successors + j) as usize),
                    );
                    j += 1;
                }
                fprintf(f, c"]".as_ptr());
            }
            fprintf(f, c"\n".as_ptr());
        }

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
                if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_REGS) {
                    if php_zend_type_core::ptr_is_present((*ctx).vregs.is_null())
                        && *(*ctx).vregs.add(i as usize) != 0
                    {
                        fprintf(
                            f,
                            c" {R%d}".as_ptr(),
                            *(*ctx).vregs.add(i as usize),
                        );
                    }
                    if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                        let reg = (*(*ctx).regs.add(i as usize))[0];
                        if reg != IR_REG_NONE {
                            fprintf(
                                f,
                                c" {%%%s%s}".as_ptr(),
                                ir_reg_name(ir_reg_num(reg), (*insn).type_ as ir_type),
                                if reg
                                    & (IR_REG_SPILL_STORE | IR_REG_SPILL_SPECIAL)
                                    != 0
                                {
                                    c":store".as_ptr()
                                } else {
                                    c"".as_ptr()
                                },
                            );
                        }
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
                if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_REGS) {
                    if php_zend_type_core::ptr_is_present((*ctx).vregs.is_null())
                        && *(*ctx).vregs.add(i as usize) != 0
                    {
                        fprintf(
                            f,
                            c" {R%d}".as_ptr(),
                            *(*ctx).vregs.add(i as usize),
                        );
                    }
                    if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                        let reg = (*(*ctx).regs.add(i as usize))[0];
                        if reg != IR_REG_NONE {
                            fprintf(
                                f,
                                c" {%%%s%s}".as_ptr(),
                                ir_reg_name(ir_reg_num(reg), (*insn).type_ as ir_type),
                                if reg
                                    & (IR_REG_SPILL_STORE | IR_REG_SPILL_SPECIAL)
                                    != 0
                                {
                                    c":store".as_ptr()
                                } else {
                                    c"".as_ptr()
                                },
                            );
                        }
                    }
                }
                fprintf(f, c" = ".as_ptr());
            }
        }
        fprintf(f, c"%s".as_ptr(), ir_op_name.0[(*insn).op as usize]);
        let mut n = ir_operands_count(ctx, insn);
        if ((*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN) && n != 2 {
            fprintf(f, c"/%d".as_ptr(), n);
        } else if ((*insn).op == IR_CALL
            || (*insn).op == IR_TAILCALL
            || (*insn).op == IR_ASM)
            && n != 2
        {
            fprintf(f, c"/%d".as_ptr(), n - 2);
        } else if (*insn).op == IR_PHI && n != 3 {
            fprintf(f, c"/%d".as_ptr(), n - 1);
        } else if (*insn).op == IR_SNAPSHOT {
            fprintf(f, c"/%d".as_ptr(), n - 1);
        }
        first = true;
        let mut j: ir_ref = 1;
        let mut p = (insn as *mut ir_ref).add(1);
        while j <= n {
            let opnd_kind = ir_opnd_kind(flags, j);
            let ref_ = *p;
            if php_zend_type_core::value_is_nonzero(ref_) {
                match opnd_kind {
                    IR_OPND_DATA => {
                        if ir_is_const_ref(ref_) {
                            fprintf(
                                f,
                                if first {
                                    c"(c_%d".as_ptr()
                                } else {
                                    c", c_%d".as_ptr()
                                },
                                -ref_,
                            );
                        } else {
                            fprintf(
                                f,
                                if first {
                                    c"(d_%d".as_ptr()
                                } else {
                                    c", d_%d".as_ptr()
                                },
                                ref_,
                            );
                        }
                        if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_REGS) {
                            if php_zend_type_core::ptr_is_present((*ctx).vregs.is_null())
                                && php_zend_type_core::value_is_positive(ref_)
                                && *(*ctx).vregs.add(ref_ as usize) != 0
                            {
                                fprintf(
                                    f,
                                    c" {R%d}".as_ptr(),
                                    *(*ctx).vregs.add(ref_ as usize),
                                );
                            }
                            if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
                                let regs =
                                    (*(*ctx).regs.add(i as usize)).as_ptr();
                                let reg = *regs.add(j as usize);
                                if reg != IR_REG_NONE {
                                    fprintf(
                                        f,
                                        c" {%%%s%s}".as_ptr(),
                                        ir_reg_name(
                                            ir_reg_num(reg),
                                            (*(*ctx)
                                                .ir_base
                                                .add(ref_ as usize))
                                            .type_
                                                as ir_type,
                                        ),
                                        if reg
                                            & (IR_REG_SPILL_LOAD
                                                | IR_REG_SPILL_SPECIAL)
                                            != 0
                                        {
                                            c":load".as_ptr()
                                        } else {
                                            c"".as_ptr()
                                        },
                                    );
                                }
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
                            if first {
                                c"(l_%d".as_ptr()
                            } else {
                                c", l_%d".as_ptr()
                            },
                            ref_,
                        );
                        first = false;
                    }
                    IR_OPND_STR => {
                        fprintf(
                            f,
                            if first {
                                c"(\"%s\"".as_ptr()
                            } else {
                                c", \"%s\"".as_ptr()
                            },
                            ir_get_str(ctx, ref_),
                        );
                        first = false;
                    }
                    IR_OPND_PROTO => {
                        fprintf(
                            f,
                            if first {
                                c"(func ".as_ptr()
                            } else {
                                c", func ".as_ptr()
                            },
                        );
                        ir_print_proto(ctx, ref_, f);
                        // C does not clear `first` here.
                    }
                    IR_OPND_PROB | IR_OPND_NUM => {
                        // IR_OPND_PROB with php_zend_type_core::value_is_zero(ref) is unreachable
                        // here (php_zend_type_core::value_is_nonzero(ref)); C falls through to NUM.
                        fprintf(
                            f,
                            if first {
                                c"(%d".as_ptr()
                            } else {
                                c", %d".as_ptr()
                            },
                            ref_,
                        );
                        first = false;
                    }
                    IR_OPND_LABEL_REF => {
                        debug_assert!(ir_is_const_ref(ref_));
                        fprintf(
                            f,
                            if first {
                                c"(c_%d".as_ptr()
                            } else {
                                c", c_%d".as_ptr()
                            },
                            -ref_,
                        );
                        first = false;
                    }
                    _ => {}
                }
            } else if opnd_kind == IR_OPND_NUM {
                fprintf(
                    f,
                    if first {
                        c"(%d".as_ptr()
                    } else {
                        c", %d".as_ptr()
                    },
                    ref_,
                );
                first = false;
            } else if opnd_kind == IR_OPND_CONTROL_GUARD {
                // skip
            } else if j != n
                && (ir_is_ref_opnd_kind(opnd_kind)
                    || (opnd_kind == IR_OPND_UNUSED
                        && *p.add((n - j) as usize) != 0))
            {
                fprintf(
                    f,
                    if first {
                        c"(null".as_ptr()
                    } else {
                        c", null".as_ptr()
                    },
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
            && (*(*ctx).value_params.add(((*insn).op3 - 1) as usize)).align != 0
        {
            fprintf(
                f,
                c") ByVal(%d, %d);".as_ptr(),
                (*(*ctx).value_params.add(((*insn).op3 - 1) as usize)).size,
                (*(*ctx).value_params.add(((*insn).op3 - 1) as usize)).align,
            );
        } else {
            fprintf(f, c");".as_ptr());
        }
        first = true;
        if (php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA)
            || (php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_MEM) && (*insn).type_ != IR_VOID))
            && php_zend_type_core::ptr_is_present((*ctx).binding.is_null())
        {
            let var = ir_binding_find(ctx, i);
            if php_zend_type_core::value_is_nonzero(var) {
                debug_assert!(php_zend_type_core::value_is_negative(var));
                fprintf(f, c" # BIND(0x%x);".as_ptr(), -var as c_uint);
                first = false;
            }
        }

        if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_CFG_MAP)
            && php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null())
            && *(*ctx).cfg_map.add(i as usize) > 0
        {
            if first {
                fprintf(f, c" #".as_ptr());
                first = false;
            }
            fprintf(
                f,
                c" BLOCK=BB%d;".as_ptr(),
                *(*ctx).cfg_map.add(i as usize),
            );
        }

        if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_RULES) && php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) {
            let rule = *(*ctx).rules.add(i as usize);
            let id = rule & IR_RULE_MASK;
            if first {
                fprintf(f, c" #".as_ptr());
                first = false;
            }
            if (id as usize) < IR_LAST_OP {
                fprintf(f, c" RULE(%s".as_ptr(), ir_op_name.0[id as usize]);
            } else {
                debug_assert!((id as usize) > IR_LAST_OP);
                fprintf(
                    f,
                    c" RULE(%s".as_ptr(),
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
            fprintf(f, c");".as_ptr());
        }

        if php_zend_type_core::flags_any_set(save_flags, IR_SAVE_USE_LISTS)
            && php_zend_type_core::ptr_is_present((*ctx).use_lists.is_null())
            && (*(*ctx).use_lists.add(i as usize)).count != 0
        {
            let use_list = (*ctx).use_lists.add(i as usize);
            let mut cnt = (*use_list).count;
            let mut p = (*ctx).use_edges.add((*use_list).refs as usize);
            if first {
                fprintf(f, c" #".as_ptr());
                first = false;
            }
            fprintf(f, c" USE_LIST(%d)=[%05d".as_ptr(), cnt, *p);
            p = p.add(1);
            cnt -= 1;
            while php_zend_type_core::value_is_nonzero(cnt) {
                fprintf(f, c", %05d".as_ptr(), *p);
                p = p.add(1);
                cnt -= 1;
            }
            fprintf(f, c"];".as_ptr());
        }
        fprintf(f, c"\n".as_ptr());

        if save_flags & (IR_SAVE_CFG | IR_SAVE_REGS) == (IR_SAVE_CFG | IR_SAVE_REGS)
            && php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null())
            && *(*ctx).cfg_map.add(i as usize) != 0
            && (*(*ctx)
                .cfg_blocks
                .add(*(*ctx).cfg_map.add(i as usize) as usize))
            .end
                == i
        {
            let b = *(*ctx).cfg_map.add(i as usize);
            let bb = (*ctx).cfg_blocks.add(b as usize);
            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_DESSA_MOVES) {
                ir_save_dessa_moves(ctx, b as c_int, bb, f);
            }
        }

        n = ir_insn_inputs_to_len(n as u32) as ir_ref;
        i += n;
        insn = insn.add(n as usize);
    }
    fprintf(f, c"}\n".as_ptr());
    }
}
