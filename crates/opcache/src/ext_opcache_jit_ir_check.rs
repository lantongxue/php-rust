//! Round 559 (JIT stage 2): faithful hand translation of
//! `ext/opcache/jit/ir/ir_check.c` (490 lines): IR verification
//! (ir_consistency_check / ir_check + static use/input-list
//! and domination helpers). IR_ASSERT is empty unless
//! IR_DEBUG; the final IR_ASSERT(ok) therefore maps to
//! debug_assert!, matching the non-debug C build (and
//! IR_CHECK_NO_ABORT is not defined). Compile-wired behind
//! the existing JIT degrade; not yet called.

#![allow(non_camel_case_types, dead_code)]

use ::core::ffi::{c_char, c_int};

use crate::ext_opcache_jit_ir::*;

extern "C" {
    fn fprintf(stream: *mut libc::FILE, format: *const c_char, ...) -> c_int;
    static mut stderr: *mut libc::FILE;
}

#[no_mangle]
pub unsafe extern "C" fn ir_consistency_check() {
    debug_assert!(php_zend_type_core::value_is_zero(IR_UNUSED));
    debug_assert!(php_zend_type_core::value_is_zero(IR_NOP));

    debug_assert!(IR_BOOL == IR_C_BOOL);
    debug_assert!(IR_U8 == IR_C_U8);
    debug_assert!(IR_U16 == IR_C_U16);
    debug_assert!(IR_U32 == IR_C_U32);
    debug_assert!(IR_U64 == IR_C_U64);
    debug_assert!(IR_ADDR == IR_C_ADDR);
    debug_assert!(IR_CHAR == IR_C_CHAR);
    debug_assert!(IR_I8 == IR_C_I8);
    debug_assert!(IR_I16 == IR_C_I16);
    debug_assert!(IR_I32 == IR_C_I32);
    debug_assert!(IR_I64 == IR_C_I64);
    debug_assert!(IR_DOUBLE == IR_C_DOUBLE);
    debug_assert!(IR_FLOAT == IR_C_FLOAT);

    debug_assert!((IR_EQ ^ 1) == IR_NE);
    debug_assert!((IR_LT ^ 3) == IR_GT);
    debug_assert!((IR_GT ^ 3) == IR_LT);
    debug_assert!((IR_LE ^ 3) == IR_GE);
    debug_assert!((IR_GE ^ 3) == IR_LE);
    debug_assert!((IR_ULT ^ 3) == IR_UGT);
    debug_assert!((IR_UGT ^ 3) == IR_ULT);
    debug_assert!((IR_ULE ^ 3) == IR_UGE);
    debug_assert!((IR_UGE ^ 3) == IR_ULE);
    debug_assert!((IR_ORDERED ^ 1) == IR_UNORDERED);

    debug_assert!(IR_ADD + 1 == IR_SUB);
}

struct ir_check_ctx {
    arena: *mut ir_arena,
    use_set: *mut ir_bitset,
    input_set: *mut ir_bitset,
}

unsafe fn ir_check_use_list(
    check_ctx: *mut ir_check_ctx,
    ctx: *const ir_ctx,
    from: ir_ref,
    to: ir_ref,
) -> bool {
    let use_list = (*ctx).use_lists.add(from as usize);
    let mut n = (*use_list).count;
    if n > 16 {
        // Avoid quadratic complexity by maintaining a temporary bit-set
        let mut set: ir_bitset;
        if php_zend_type_core::ptr_is_absent((*check_ctx).use_set.is_null())
            || {
                set = *(*check_ctx).use_set.add(from as usize);
                php_zend_type_core::ptr_is_absent(set.is_null())
            }
        {
            if php_zend_type_core::ptr_is_absent((*check_ctx).arena.is_null()) {
                (*check_ctx).arena = ir_arena_create(
                    ::core::mem::size_of::<ir_arena>()
                        + (*ctx).insns_count as usize
                            * ::core::mem::size_of::<ir_bitset>()
                        + ir_bitset_len((*ctx).insns_count as u32) as usize
                            * ::core::mem::size_of::<ir_bitset_base_t>(),
                );
            }
            if php_zend_type_core::ptr_is_absent((*check_ctx).use_set.is_null()) {
                (*check_ctx).use_set = ir_arena_alloc(
                    &mut (*check_ctx).arena,
                    (*ctx).insns_count as usize
                        * ::core::mem::size_of::<ir_bitset>(),
                ) as *mut ir_bitset;
                libc::memset(
                    (*check_ctx).use_set as *mut ::core::ffi::c_void,
                    0,
                    (*ctx).insns_count as usize
                        * ::core::mem::size_of::<ir_bitset>(),
                );
            }
            set = ir_arena_alloc(
                &mut (*check_ctx).arena,
                ir_bitset_len((*ctx).insns_count as u32) as usize
                    * ::core::mem::size_of::<ir_bitset_base_t>(),
            ) as ir_bitset;
            *(*check_ctx).use_set.add(from as usize) = set;
            libc::memset(
                set as *mut ::core::ffi::c_void,
                0,
                ir_bitset_len((*ctx).insns_count as u32) as usize
                    * ::core::mem::size_of::<ir_bitset_base_t>(),
            );
            let mut p = (*ctx).use_edges.add((*use_list).refs as usize);
            while php_zend_type_core::value_is_positive(n) {
                ir_bitset_incl(set, *p as u32);
                p = p.add(1);
                n -= 1;
            }
        }
        return ir_bitset_in(set, to as u32);
    }
    let mut p = (*ctx).use_edges.add((*use_list).refs as usize);
    while php_zend_type_core::value_is_positive(n) {
        if *p == to {
            return true;
        }
        p = p.add(1);
        n -= 1;
    }
    false
}

unsafe fn ir_check_input_list(
    check_ctx: *mut ir_check_ctx,
    ctx: *const ir_ctx,
    from: ir_ref,
    to: ir_ref,
) -> bool {
    let insn = (*ctx).ir_base.add(to as usize);
    let n = ir_input_edges_count(ctx, insn);
    if n > 16 {
        // Avoid quadratic complexity by maintaining a temporary bit-set
        let mut set: ir_bitset;
        if php_zend_type_core::ptr_is_absent((*check_ctx).input_set.is_null())
            || {
                set = *(*check_ctx).input_set.add(to as usize);
                php_zend_type_core::ptr_is_absent(set.is_null())
            }
        {
            if php_zend_type_core::ptr_is_absent((*check_ctx).arena.is_null()) {
                (*check_ctx).arena = ir_arena_create(
                    ::core::mem::size_of::<ir_arena>()
                        + (*ctx).insns_count as usize
                            * ::core::mem::size_of::<ir_bitset>()
                        + ir_bitset_len((*ctx).insns_count as u32) as usize
                            * ::core::mem::size_of::<ir_bitset_base_t>(),
                );
            }
            if php_zend_type_core::ptr_is_absent((*check_ctx).input_set.is_null()) {
                (*check_ctx).input_set = ir_arena_alloc(
                    &mut (*check_ctx).arena,
                    (*ctx).insns_count as usize
                        * ::core::mem::size_of::<ir_bitset>(),
                ) as *mut ir_bitset;
                libc::memset(
                    (*check_ctx).input_set as *mut ::core::ffi::c_void,
                    0,
                    (*ctx).insns_count as usize
                        * ::core::mem::size_of::<ir_bitset>(),
                );
            }
            set = ir_arena_alloc(
                &mut (*check_ctx).arena,
                ir_bitset_len((*ctx).insns_count as u32) as usize
                    * ::core::mem::size_of::<ir_bitset_base_t>(),
            ) as ir_bitset;
            *(*check_ctx).input_set.add(to as usize) = set;
            libc::memset(
                set as *mut ::core::ffi::c_void,
                0,
                ir_bitset_len((*ctx).insns_count as u32) as usize
                    * ::core::mem::size_of::<ir_bitset_base_t>(),
            );
            let mut j: ir_ref = 1;
            let mut p = (insn as *mut ir_ref).add(1);
            while j <= n {
                if *p > 0 {
                    ir_bitset_incl(set, *p as u32);
                }
                j += 1;
                p = p.add(1);
            }
        }
        return ir_bitset_in(set, from as u32);
    }
    let mut j: ir_ref = 1;
    let mut p = (insn as *mut ir_ref).add(1);
    while j <= n {
        if *p == from {
            return true;
        }
        j += 1;
        p = p.add(1);
    }
    false
}

unsafe fn ir_check_domination(ctx: *const ir_ctx, def: ir_ref, use_: ir_ref) -> bool {
    let b1 = *(*ctx).cfg_map.add(def as usize);
    let mut b2 = *(*ctx).cfg_map.add(use_ as usize);
    let blocks = (*ctx).cfg_blocks;
    let b1_depth = (*blocks.add(b1 as usize)).dom_depth;
    let mut bb2 = blocks.add(b2 as usize) as *const ir_block;

    if b1 == b2 {
        return def < use_;
    }
    while (*bb2).dom_depth > b1_depth {
        b2 = (*bb2).dom_parent;
        bb2 = blocks.add(b2 as usize);
    }
    b1 == b2
}

#[no_mangle]
pub unsafe extern "C" fn ir_check(ctx: *const ir_ctx) -> bool {
    let mut i: ir_ref;
    let mut insn: *mut ir_insn;
    let mut ok = true;
    let mut check_ctx = ir_check_ctx {
        arena: ::core::ptr::null_mut(),
        use_set: ::core::ptr::null_mut(),
        input_set: ::core::ptr::null_mut(),
    };

    if (*ctx).insns_count < 1 || (*(*ctx).ir_base.add(1)).op != IR_START {
        fprintf(
            stderr,
            c"ir_base[1].op invalid opcode (%d)\n".as_ptr(),
            if (*ctx).insns_count < 1 {
                IR_NOP as c_int
            } else {
                (*(*ctx).ir_base).op as c_int
            },
        );
        ok = false;
    }

    i = IR_UNUSED + 1;
    insn = (*ctx).ir_base.add(i as usize);
    while i < (*ctx).insns_count {
        if (*insn).op as usize >= IR_LAST_OP {
            fprintf(
                stderr,
                c"ir_base[%d].op invalid opcode (%d)\n".as_ptr(),
                i,
                (*insn).op as c_int,
            );
            ok = false;
            break;
        }
        let flags = ir_op_flags_of((*insn).op);
        let mut n = ir_input_edges_count(ctx, insn);
        let mut j: ir_ref = 1;
        let mut p = (insn as *mut ir_ref).add(1);
        while j <= n {
            let use_ = *p;
            if use_ != IR_UNUSED {
                if ir_is_const_ref(use_) {
                    if ir_opnd_kind(flags, j) != IR_OPND_DATA {
                        fprintf(
                            stderr,
                            c"ir_base[%d].ops[%d] reference (%d) must not be constant\n"
                                .as_ptr(),
                            i,
                            j,
                            use_,
                        );
                        ok = false;
                    } else if use_ >= (*ctx).consts_count {
                        // C compares the (negative) const ref
                        // against consts_count as written.
                        fprintf(
                            stderr,
                            c"ir_base[%d].ops[%d] constant reference (%d) is out of range\n"
                                .as_ptr(),
                            i,
                            j,
                            use_,
                        );
                        ok = false;
                    }
                } else {
                    if use_ >= (*ctx).insns_count {
                        fprintf(
                            stderr,
                            c"ir_base[%d].ops[%d] insn reference (%d) is out of range\n"
                                .as_ptr(),
                            i,
                            j,
                            use_,
                        );
                        ok = false;
                    }
                    let use_insn = (*ctx).ir_base.add(use_ as usize);
                    match ir_opnd_kind(flags, j) {
                        IR_OPND_DATA => {
                            if ir_op_flags_of((*use_insn).op)
                                & IR_OP_FLAG_DATA
                                == 0
                                && (ir_op_flags_of((*use_insn).op)
                                    & IR_OP_FLAG_MEM
                                    == 0
                                    || (*use_insn).type_ == IR_VOID)
                            {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] reference (%d) must be DATA\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                );
                                ok = false;
                            }
                            if php_zend_type_core::flags_any_set((*ctx).flags2, IR_LINEAR)
                                && use_ >= i
                                && !((*insn).op == IR_PHI
                                    && (*(*ctx)
                                        .ir_base
                                        .add((*insn).op1 as usize))
                                    .op
                                        == IR_LOOP_BEGIN)
                            {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] invalid forward reference (%d)\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                );
                                ok = false;
                            }
                            if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA) {
                                let check_type = match (*insn).op {
                                    IR_COND => j != 1,
                                    IR_ADD | IR_SUB | IR_MUL | IR_DIV
                                    | IR_MOD | IR_NEG | IR_ABS | IR_ADD_OV
                                    | IR_SUB_OV | IR_MUL_OV | IR_NOT | IR_OR
                                    | IR_AND | IR_XOR | IR_SHL | IR_SHR
                                    | IR_SAR | IR_ROL | IR_ROR | IR_BSWAP
                                    | IR_MIN | IR_MAX | IR_PHI | IR_COPY
                                    | IR_PI => true,
                                    _ => false,
                                };
                                if check_type
                                    && (*insn).type_ != (*use_insn).type_
                                {
                                    let exempt = (j == 2
                                        && ((*insn).op == IR_SHL
                                            || (*insn).op == IR_SHR
                                            || (*insn).op == IR_SAR
                                            || (*insn).op == IR_ROL
                                            || (*insn).op == IR_ROR)
                                        && ir_type_size
                                            [(*use_insn).type_ as usize]
                                            < ir_type_size
                                                [(*insn).type_ as usize])
                                        || ((*insn).op == IR_NOT
                                            && (*insn).type_ == IR_BOOL)
                                        || ((*insn).type_ == IR_ADDR
                                            && ((*use_insn).type_
                                                == IR_UINTPTR_T
                                                || (*use_insn).type_
                                                    == IR_INTPTR_T))
                                        || ((*use_insn).type_ == IR_ADDR
                                            && ((*insn).type_
                                                == IR_UINTPTR_T
                                                || (*insn).type_
                                                    == IR_INTPTR_T));
                                    if !exempt {
                                        fprintf(
                                            stderr,
                                            c"ir_base[%d].ops[%d] (%d) type is incompatible with result type (%d != %d)\n"
                                                .as_ptr(),
                                            i,
                                            j,
                                            use_,
                                            (*use_insn).type_ as c_int,
                                            (*insn).type_ as c_int,
                                        );
                                        ok = false;
                                    }
                                }
                            }
                            if php_zend_type_core::flags_any_set((*ctx).flags2, IR_LINEAR)
                                && php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null())
                                && (*insn).op != IR_PHI
                                && !ir_check_domination(ctx, use_, i)
                            {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] -> %d, %d doesn't dominate %d\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                    use_,
                                    i,
                                );
                                ok = false;
                            }
                        }
                        IR_OPND_CONTROL => {
                            if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_BB_START) {
                                if ir_op_flags_of((*use_insn).op)
                                    & IR_OP_FLAG_BB_END
                                    == 0
                                {
                                    fprintf(
                                        stderr,
                                        c"ir_base[%d].ops[%d] reference (%d) must be BB_END\n"
                                            .as_ptr(),
                                        i,
                                        j,
                                        use_,
                                    );
                                    ok = false;
                                }
                            } else if ir_op_flags_of((*use_insn).op)
                                & IR_OP_FLAG_BB_END
                                != 0
                            {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] reference (%d) must not be BB_END\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                );
                                ok = false;
                            }
                            if php_zend_type_core::flags_any_set((*ctx).flags2, IR_LINEAR)
                                && use_ >= i
                                && (*insn).op != IR_LOOP_BEGIN
                            {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] invalid forward reference (%d)\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                );
                                ok = false;
                            }
                        }
                        IR_OPND_CONTROL_DEP => {
                            if php_zend_type_core::flags_any_set((*ctx).flags2, IR_LINEAR) && use_ >= i {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] invalid forward reference (%d)\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                );
                                ok = false;
                            } else if (*insn).op == IR_PHI {
                                let merge_insn =
                                    (*ctx).ir_base.add((*insn).op1 as usize);
                                if (*merge_insn).op != IR_MERGE
                                    && (*merge_insn).op != IR_LOOP_BEGIN
                                {
                                    fprintf(
                                        stderr,
                                        c"ir_base[%d].ops[%d] reference (%d) must be MERGE or LOOP_BEGIN\n"
                                            .as_ptr(),
                                        i,
                                        j,
                                        use_,
                                    );
                                    ok = false;
                                }
                            }
                        }
                        IR_OPND_CONTROL_REF => {
                            if ir_op_flags_of((*use_insn).op)
                                & IR_OP_FLAG_CONTROL
                                == 0
                            {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] reference (%d) must be CONTROL\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                );
                                ok = false;
                            }
                        }
                        IR_OPND_CONTROL_GUARD => {
                            if ir_op_flags_of((*use_insn).op)
                                & IR_OP_FLAG_BB_START
                                == 0
                                && (*use_insn).op != IR_GUARD
                                && (*use_insn).op != IR_GUARD_NOT
                            {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].ops[%d] reference (%d) must be BB_START or GUARD\n"
                                        .as_ptr(),
                                    i,
                                    j,
                                    use_,
                                );
                                ok = false;
                            }
                        }
                        _ => {
                            fprintf(
                                stderr,
                                c"ir_base[%d].ops[%d] reference (%d) of unsupported kind\n"
                                    .as_ptr(),
                                i,
                                j,
                                use_,
                            );
                            ok = false;
                        }
                    }
                }
            } else if ((*insn).op == IR_RETURN || (*insn).op == IR_UNREACHABLE)
                && j == 2
            {
                // pass (function returns void)
            } else if (*insn).op == IR_BEGIN && php_zend_type_core::value_is_one(j) {
                // pass (start of unreachable basic block)
            } else if ir_opnd_kind(flags, j) == IR_OPND_CONTROL_GUARD {
                // reference to control guard is optional
            } else if ir_opnd_kind(flags, j) != IR_OPND_CONTROL_REF
                && ((*insn).op != IR_SNAPSHOT || php_zend_type_core::value_is_one(j))
            {
                fprintf(
                    stderr,
                    c"ir_base[%d].ops[%d] missing reference (%d)\n".as_ptr(),
                    i,
                    j,
                    use_,
                );
                ok = false;
            }
            if php_zend_type_core::ptr_is_present((*ctx).use_lists.is_null())
                && php_zend_type_core::value_is_positive(use_)
                && !ir_check_use_list(&mut check_ctx, ctx, use_, i)
            {
                fprintf(
                    stderr,
                    c"ir_base[%d].ops[%d] is not in use list (%d)\n".as_ptr(),
                    i,
                    j,
                    use_,
                );
                ok = false;
            }
            j += 1;
            p = p.add(1);
        }

        match (*insn).op {
            IR_PHI => {
                if (*insn).inputs_count
                    != (*(*ctx).ir_base.add((*insn).op1 as usize)).inputs_count
                        + 1
                {
                    fprintf(
                        stderr,
                        c"ir_base[%d] inconsistent PHI inputs_count (%d != %d)\n"
                            .as_ptr(),
                        i,
                        (*insn).inputs_count as c_int,
                        (*(*ctx).ir_base.add((*insn).op1 as usize))
                            .inputs_count as c_int
                            + 1,
                    );
                    ok = false;
                }
            }
            IR_LOAD | IR_LOAD_v | IR_STORE | IR_STORE_v => {
                let type_ = (*(*ctx).ir_base.add((*insn).op2 as usize)).type_;
                if type_ != IR_ADDR
                    && (!ir_is_type_int(type_)
                        || ir_type_size[type_ as usize]
                            != ir_type_size[IR_ADDR as usize])
                {
                    fprintf(
                        stderr,
                        c"ir_base[%d].op2 must have ADDR type (%s)\n".as_ptr(),
                        i,
                        ir_type_name.0[type_ as usize],
                    );
                    ok = false;
                }
            }
            IR_VLOAD | IR_VLOAD_v | IR_VSTORE | IR_VSTORE_v => {
                if (*(*ctx).ir_base.add((*insn).op2 as usize)).op != IR_VAR {
                    fprintf(
                        stderr,
                        c"ir_base[%d].op2 must be 'VAR' (%s)\n".as_ptr(),
                        i,
                        ir_op_name.0
                            [(*(*ctx).ir_base.add((*insn).op2 as usize)).op
                                as usize],
                    );
                    ok = false;
                }
            }
            IR_RETURN => {
                if (*ctx).ret_type
                    != if php_zend_type_core::value_is_nonzero((*insn).op2) {
                        (*(*ctx).ir_base.add((*insn).op2 as usize)).type_
                            as ir_type
                    } else {
                        IR_VOID as ir_type
                    }
                {
                    fprintf(
                        stderr,
                        c"ir_base[%d].type incompatible return type\n".as_ptr(),
                        i,
                    );
                    ok = false;
                }
            }
            IR_TAILCALL => {
                if (*ctx).ret_type != (*insn).type_ as ir_type {
                    fprintf(
                        stderr,
                        c"ir_base[%d].type incompatible return type\n".as_ptr(),
                        i,
                    );
                    ok = false;
                }
            }
            IR_PARAM => {
                if i > 2 && (*(*ctx).ir_base.add((i - 1) as usize)).op != IR_PARAM
                {
                    fprintf(
                        stderr,
                        c"ir_base[%d].op PARAMs must be used only right after START\n"
                            .as_ptr(),
                        i,
                    );
                    ok = false;
                }
            }
            _ => {}
        }

        if php_zend_type_core::ptr_is_present((*ctx).use_lists.is_null()) {
            let use_list = (*ctx).use_lists.add(i as usize);
            let mut cnt = (*use_list).count;
            let mut p = (*ctx).use_edges.add((*use_list).refs as usize);
            while php_zend_type_core::value_is_positive(cnt) {
                let use_ = *p;
                if !ir_check_input_list(&mut check_ctx, ctx, i, use_) {
                    fprintf(
                        stderr,
                        c"ir_base[%d] is in use list of ir_base[%d]\n".as_ptr(),
                        use_,
                        i,
                    );
                    ok = false;
                }
                p = p.add(1);
                cnt -= 1;
            }

            if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_CONTROL) && php_zend_type_core::flags_are_clear(flags, IR_OP_FLAG_MEM) {
                match (*insn).op {
                    IR_SWITCH => {
                        // may have many successors
                        if (*use_list).count < 1 {
                            fprintf(
                                stderr,
                                c"ir_base[%d].op (SWITCH) must have at least 1 successor (%d)\n"
                                    .as_ptr(),
                                i,
                                (*use_list).count,
                            );
                            ok = false;
                        }
                    }
                    IR_IF => {
                        if (*use_list).count != 2 {
                            fprintf(
                                stderr,
                                c"ir_base[%d].op (IF) must have 2 successors (%d)\n"
                                    .as_ptr(),
                                i,
                                (*use_list).count,
                            );
                            ok = false;
                        }
                    }
                    IR_UNREACHABLE | IR_RETURN | IR_IJMP => {
                        let mut bad = true;
                        if (*insn).op != IR_IJMP && php_zend_type_core::value_is_one((*use_list).count) {
                            // UNREACHABLE and RETURN may be linked with
                            // the following ENTRY by a fake edge
                            if (*(*ctx).ir_base.add(
                                *(*ctx)
                                    .use_edges
                                    .add((*use_list).refs as usize)
                                    as usize,
                            ))
                            .op
                                == IR_ENTRY
                            {
                                bad = false;
                            }
                        }
                        if bad && php_zend_type_core::value_is_nonzero((*use_list).count) {
                            fprintf(
                                stderr,
                                c"ir_base[%d].op (%s) must not have successors (%d)\n"
                                    .as_ptr(),
                                i,
                                ir_op_name.0[(*insn).op as usize],
                                (*use_list).count,
                            );
                            ok = false;
                        }
                    }
                    IR_IGOTO | IR_ASM_GOTO => {}
                    _ => {
                        // skip data references
                        let mut count = (*use_list).count;
                        let mut cnt = (*use_list).count;
                        let mut p =
                            (*ctx).use_edges.add((*use_list).refs as usize);
                        while php_zend_type_core::value_is_positive(cnt) {
                            let use_ = *p;
                            if ir_op_flags_of((*(*ctx).ir_base.add(use_ as usize)).op)
                                & IR_OP_FLAG_CONTROL
                                == 0
                            {
                                count -= 1;
                            }
                            p = p.add(1);
                            cnt -= 1;
                        }
                        if php_zend_type_core::value_is_not_one(count) {
                            let mut bad = true;
                            if (*insn).op == IR_CALL && count == 2 {
                                // result of CALL may be used as data
                                // in control instruction
                                bad = false;
                            }
                            if bad
                                && ((*insn).op == IR_LOOP_END
                                    || (*insn).op == IR_END)
                                && count == 2
                            {
                                // LOOP_END/END may be linked with the
                                // following ENTRY by a fake edge
                                if (*(*ctx).ir_base.add(
                                    *(*ctx)
                                        .use_edges
                                        .add((*use_list).refs as usize)
                                        as usize,
                                ))
                                .op
                                    == IR_ENTRY
                                {
                                    count -= 1;
                                }
                                if (*(*ctx).ir_base.add(
                                    *(*ctx).use_edges.add(
                                        ((*use_list).refs + 1) as usize,
                                    ) as usize,
                                ))
                                .op
                                    == IR_ENTRY
                                {
                                    count -= 1;
                                }
                                if php_zend_type_core::value_is_one(count) {
                                    bad = false;
                                }
                            }
                            if bad
                                && php_zend_type_core::value_is_zero(count)
                                && ((*insn).op == IR_END
                                    || (*insn).op == IR_LOOP_END)
                            {
                                // Dead block
                                bad = false;
                            }
                            if bad {
                                fprintf(
                                    stderr,
                                    c"ir_base[%d].op (%s) must have 1 successor (%d)\n"
                                        .as_ptr(),
                                    i,
                                    ir_op_name.0[(*insn).op as usize],
                                    count,
                                );
                                ok = false;
                            }
                        }
                    }
                }
            }
        }
        n = ir_insn_inputs_to_len(n as u32) as ir_ref;
        i += n;
        insn = insn.add(n as usize);
    }

    if php_zend_type_core::ptr_is_present(check_ctx.arena.is_null()) {
        ir_arena_free(check_ctx.arena);
    }

    debug_assert!(ok); // IR_ASSERT(ok), unless IR_CHECK_NO_ABORT

    ok
}
